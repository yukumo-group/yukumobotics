//! 轮次调度：Idle / Listening / Thinking / Speaking。播放期间用 BOOT 取消本轮。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use log::{error, info};

use super::dialog::Dialog;
use super::worker::DialogWorker;
use crate::context::{self, Request};
use crate::diag;
use crate::session;
use crate::tools::LedSink;
use yukumobotics_input::WakeEngine;
use yukumobotics_input::capture::CaptureHandle;
use yukumobotics_input::record::PsramPcmBuffer;
use yukumobotics_input::vad::AmbientNoise;
use yukumobotics_output::ws2812::{LedHandle, Rgb};

mod frame;

fn rgb(channels: [u8; 3]) -> Rgb {
    Rgb::new(channels[0], channels[1], channels[2])
}

fn idle_color(degraded: bool) -> Rgb {
    let led = crate::settings::LED.get();
    if degraded {
        rgb(led.warn)
    } else {
        rgb(led.idle)
    }
}

fn wake_color() -> Rgb {
    rgb(crate::settings::LED.get().wake)
}

fn busy_color() -> Rgb {
    rgb(crate::settings::LED.get().busy)
}

fn error_color() -> Rgb {
    rgb(crate::settings::LED.get().error)
}

fn error_hold() -> Duration {
    Duration::from_millis(crate::settings::LED.get().error_hold_ms as u64)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    Idle,
    Listening,
    Thinking,
    Speaking,
}

#[derive(Clone)]
pub struct SharedLed {
    led: LedHandle,
    last: Arc<std::sync::Mutex<Rgb>>,
}

impl SharedLed {
    pub fn new(led: LedHandle) -> Self {
        Self {
            led,
            last: Arc::new(std::sync::Mutex::new(Rgb::new(0, 0, 0))),
        }
    }

    pub fn set_rgb(&self, color: Rgb) {
        if let Ok(mut last) = self.last.lock() {
            *last = color;
        }
        self.led.solid(color);
    }

    pub fn restore(&self) {
        let color = self
            .last
            .lock()
            .ok()
            .map(|last| *last)
            .unwrap_or_else(|| Rgb::new(0, 0, 0));
        self.led.solid(color);
    }

    pub fn listen(&self) {
        let led_cfg = crate::settings::LED.get();
        if let Ok(mut last) = self.last.lock() {
            *last = wake_color();
        }
        self.led.breathe(
            wake_color(),
            led_cfg.listen_breathe_period_ms,
            led_cfg.breathe_min,
            led_cfg.breathe_max,
            led_cfg.breathe_step_ms,
        );
    }
}

impl LedSink for SharedLed {
    fn set_rgb(&mut self, r: u8, g: u8, b: u8) -> Result<(), String> {
        SharedLed::set_rgb(self, Rgb::new(r, g, b));
        Ok(())
    }
}

pub struct VoiceInput<'a> {
    pub capture: &'a CaptureHandle,
    pub wake: &'a mut WakeEngine,
    pub recording: &'a mut PsramPcmBuffer,
}

pub fn run(
    mut voice: Option<VoiceInput<'_>>,
    dialog: Dialog,
    led_hw: LedHandle,
    dialog_busy_flag: Arc<AtomicBool>,
    degraded: bool,
) -> ! {
    let led = SharedLed::new(led_hw);
    let interrupt = dialog.interrupt_handle();
    let dialog_worker = DialogWorker::start(dialog).expect("dialog thread");
    let mut ambient = AmbientNoise::new();
    let mut state = State::Idle;
    let mut follow_up = false;
    let mut preroll = Vec::new();
    let mut dialog_busy = false;
    let mut web_turn = false;
    let mut idle_logged = false;
    let mut asr_prefetch = None;
    diag::log_stacks("dispatcher start");

    loop {
        if state == State::Thinking && interrupt.is_playing() {
            state = State::Speaking;
            context::speaking();
        }
        // Prefetch the follow-up ASR socket only after the LLM HTTPS session
        // closes. Opening both TLS sessions together exhausts internal RAM.
        if dialog_busy
            && !web_turn
            && crate::settings::AGENT.get().follow_up
            && !interrupt.llm_busy()
            && asr_prefetch.is_none()
        {
            asr_prefetch = Some(session::prefetch_asr());
        }
        if dialog_busy && let Some(result) = dialog_worker.try_recv() {
            dialog_busy = false;
            dialog_busy_flag.store(false, Ordering::Relaxed);
            context::finish(result.as_ref().err().map(String::as_str));
            match result {
                Ok(_) => info!("llm: done"),
                Err(err) if err == "cancelled" => info!("llm: interrupted"),
                Err(err) => {
                    error!("llm: {err}");
                    led.set_rgb(error_color());
                    thread::sleep(error_hold());
                }
            }
            diag::log_stacks("after dialog");
            diag::log_heap("after dialog");
            if state != State::Listening && state != State::Idle {
                // A web request must not turn on the microphone.
                follow_up = !web_turn && crate::settings::AGENT.get().follow_up;
                state = if follow_up {
                    State::Listening
                } else {
                    if let Some(input) = voice.as_mut() {
                        input.wake.arm_cooldown();
                    }
                    State::Idle
                };
                idle_logged = false;
            }
        }

        let request = context::take_request();
        let text = if let Some(request) = request {
            match request {
                Request::Clear => {
                    if let Err(err) = dialog_worker.clear() {
                        context::finish(Some(&err));
                    }
                    continue;
                }
                Request::Text(text) => {
                    web_turn = true;
                    follow_up = false;
                    preroll.clear();
                    asr_prefetch = None;
                    Some(text)
                }
            }
        } else if state == State::Listening {
            if !context::start_listening() {
                state = State::Idle;
                preroll.clear();
                continue;
            }
            let input = voice.as_mut().expect("listening requires a microphone");
            web_turn = false;
            led.listen();
            let captured = session::capture_utterance(
                input.capture,
                input.recording,
                ambient.level(),
                &preroll,
                follow_up,
                asr_prefetch.take(),
            );
            preroll.clear();
            diag::log_stacks("after utterance");
            diag::log_heap("after utterance");
            let Some(text) = captured.text else {
                context::finish(None);
                follow_up = false;
                input.wake.arm_cooldown();
                state = State::Idle;
                idle_logged = false;
                continue;
            };
            Some(text)
        } else {
            None
        };
        if let Some(text) = text {
            // Drain the cancelled turn's completion before handing the very same
            // worker a new turn. Never race two LLM/tool or speech pipelines.
            if dialog_busy {
                interrupt.interrupt();
                while dialog_worker.try_recv().is_none() {
                    thread::sleep(Duration::from_millis(10));
                }
                dialog_busy = false;
            } else if interrupt.is_playing() {
                interrupt.interrupt();
            }
            led.set_rgb(busy_color());
            interrupt.set_llm_busy(true);
            if let Err(err) = dialog_worker.submit(text, led.clone()) {
                interrupt.set_llm_busy(false);
                dialog_busy_flag.store(false, Ordering::Relaxed);
                context::finish(Some(&err));
                error!("dialog: {err}");
                led.set_rgb(error_color());
                thread::sleep(error_hold());
                follow_up = false;
                if let Some(input) = voice.as_mut() {
                    input.wake.arm_cooldown();
                }
                state = State::Idle;
                idle_logged = false;
                asr_prefetch = None;
                continue;
            }
            dialog_busy = true;
            dialog_busy_flag.store(true, Ordering::Relaxed);
            state = State::Thinking;
            continue;
        }

        let Some(input) = voice.as_mut() else {
            if !idle_logged && state == State::Idle {
                led.set_rgb(idle_color(degraded));
                idle_logged = true;
            }
            thread::sleep(Duration::from_millis(40));
            continue;
        };
        let capture = input.capture;
        let frame = match capture.recv_timeout(Duration::from_millis(40)) {
            Ok(Some(frame)) => frame,
            Ok(None) => continue,
            Err(err) => {
                error!("capture: {err}");
                continue;
            }
        };

        let mut ctx = frame::FrameCtx {
            state: &mut state,
            idle_logged: &mut idle_logged,
            led: &led,
            ambient: &mut ambient,
            wake: input.wake,
            preroll: &mut preroll,
            follow_up: &mut follow_up,
            asr_prefetch: &mut asr_prefetch,
            degraded,
        };
        if frame::process_frame(&frame, &mut ctx) {
            thread::sleep(Duration::from_millis(1));
            continue;
        }

        loop {
            match capture.try_recv() {
                Ok(Some(frame)) => {
                    if frame::process_frame(&frame, &mut ctx) {
                        break;
                    }
                }
                Ok(None) => break,
                Err(err) => {
                    error!("capture: {err}");
                    break;
                }
            }
        }
        // Wake inference can keep the main task busy; a 1 ms block lets IDLE0 run.
        thread::sleep(Duration::from_millis(1));
    }
}
