//! 轮次调度：Idle / Listening / Thinking / Speaking。播放期间用 BOOT 取消本轮。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use log::{error, info};

use super::dialog::{Dialog, InterruptHandle};
use super::worker::DialogWorker;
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
    let led = yukumobotics_config::snapshot().led;
    if degraded {
        rgb(led.warn)
    } else {
        rgb(led.idle)
    }
}

fn wake_color() -> Rgb {
    rgb(yukumobotics_config::snapshot().led.wake)
}

fn busy_color() -> Rgb {
    rgb(yukumobotics_config::snapshot().led.busy)
}

fn error_color() -> Rgb {
    rgb(yukumobotics_config::snapshot().led.error)
}

fn error_hold() -> Duration {
    Duration::from_millis(yukumobotics_config::snapshot().led.error_hold_ms as u64)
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
        let led_cfg = yukumobotics_config::snapshot().led;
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

pub fn run(
    capture: &CaptureHandle,
    wake: &mut WakeEngine,
    dialog: Dialog,
    led_hw: LedHandle,
    recording: &mut PsramPcmBuffer,
    dialog_busy_flag: Arc<AtomicBool>,
    degraded: bool,
) {
    let led = SharedLed::new(led_hw);
    let interrupt = dialog.interrupt_handle();
    let dialog_worker = DialogWorker::start(dialog).expect("dialog thread");
    let mut ambient = AmbientNoise::new();
    let mut state = State::Idle;
    let mut follow_up = false;
    let mut preroll = Vec::new();
    let mut dialog_busy = false;
    let mut idle_logged = false;
    let mut asr_prefetch = None;
    diag::log_stacks("dispatcher start");

    loop {
        if dialog_busy && let Some(result) = dialog_worker.try_recv() {
            dialog_busy = false;
            dialog_busy_flag.store(false, Ordering::Relaxed);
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
                follow_up = yukumobotics_config::live::follow_up();
                state = if follow_up {
                    State::Listening
                } else {
                    wake.arm_cooldown();
                    State::Idle
                };
                idle_logged = false;
            }
        }

        if state == State::Listening {
            led.listen();
            let captured = session::capture_utterance(
                capture,
                recording,
                ambient.level(),
                &preroll,
                follow_up,
                asr_prefetch.take(),
            );
            preroll.clear();
            diag::log_stacks("after utterance");
            diag::log_heap("after utterance");
            let Some(text) = captured.text else {
                follow_up = false;
                wake.arm_cooldown();
                state = State::Idle;
                idle_logged = false;
                continue;
            };
            led.set_rgb(busy_color());
            if dialog_busy {
                interrupt.interrupt();
                while dialog_worker.try_recv().is_none() {
                    thread::sleep(Duration::from_millis(10));
                }
                dialog_busy = false;
            }
            if let Err(err) = dialog_worker.submit(text, led.clone()) {
                error!("dialog: {err}");
                led.set_rgb(error_color());
                thread::sleep(error_hold());
                follow_up = false;
                wake.arm_cooldown();
                state = State::Idle;
                idle_logged = false;
                asr_prefetch = None;
                continue;
            }
            dialog_busy = true;
            dialog_busy_flag.store(true, Ordering::Relaxed);
            state = State::Thinking;
            if yukumobotics_config::live::follow_up() && asr_prefetch.is_none() {
                asr_prefetch = Some(session::prefetch_asr());
            }
            continue;
        }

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
            wake,
            preroll: &mut preroll,
            follow_up: &mut follow_up,
            interrupt: &interrupt,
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
