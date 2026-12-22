//! 轮次调度：Idle / Listening / Thinking / Speaking，以及 AFE VAD 打断。

use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use log::{error, info};

use super::dialog::{Dialog, InterruptHandle};
use super::tools::LedSink;
use crate::audio::afe::AfeFrame;
use crate::audio::capture::CaptureHandle;
use crate::audio::utterance::{AmbientNoise, PsramPcmBuffer, SAMPLE_RATE};
use crate::board::ws2812::{Rgb, Ws2812, breathe_level};
use crate::config::{agent, barge_in, led};
use crate::session::{self};
use crate::wake::WakeEngine;

const IDLE_COLOR: Rgb = Rgb::new(led::IDLE[0], led::IDLE[1], led::IDLE[2]);
const WAKE_COLOR: Rgb = Rgb::new(led::WAKE[0], led::WAKE[1], led::WAKE[2]);
const BUSY_COLOR: Rgb = Rgb::new(led::BUSY[0], led::BUSY[1], led::BUSY[2]);
const ERROR_COLOR: Rgb = Rgb::new(led::ERROR[0], led::ERROR[1], led::ERROR[2]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    Idle,
    Listening,
    Thinking,
    Speaking,
}

struct BargeIn {
    preroll: VecDeque<i16>,
    preroll_limit: usize,
    voiced_ms: u32,
    ignore_until: Option<Instant>,
}

impl BargeIn {
    fn new() -> Self {
        let preroll_limit =
            (SAMPLE_RATE as usize * barge_in::PRE_ROLL_MS as usize / 1000).max(1);
        Self {
            preroll: VecDeque::with_capacity(preroll_limit),
            preroll_limit,
            voiced_ms: 0,
            ignore_until: None,
        }
    }

    fn observe(&mut self, frame: &AfeFrame) -> bool {
        for &sample in &frame.pcm {
            if self.preroll.len() >= self.preroll_limit {
                self.preroll.pop_front();
            }
            self.preroll.push_back(sample);
        }
        if self
            .ignore_until
            .is_some_and(|until| Instant::now() < until)
        {
            self.voiced_ms = 0;
            return false;
        }
        let frame_ms = (frame.pcm.len() as u32 * 1000 / SAMPLE_RATE).max(1);
        if frame.speech {
            self.voiced_ms = self.voiced_ms.saturating_add(frame_ms);
        } else {
            self.voiced_ms = 0;
        }
        barge_in::ENABLED && self.voiced_ms >= barge_in::SPEECH_CONFIRM_MS
    }

    fn take_preroll(&mut self) -> Vec<i16> {
        self.voiced_ms = 0;
        self.preroll.drain(..).collect()
    }

    fn arm_echo_tail(&mut self) {
        self.voiced_ms = 0;
        self.ignore_until =
            Some(Instant::now() + Duration::from_millis(barge_in::ECHO_TAIL_MS as u64));
    }
}

#[derive(Clone)]
pub struct SharedLed {
    tx: Sender<Rgb>,
}

impl SharedLed {
    pub fn new(tx: Sender<Rgb>) -> Self {
        Self { tx }
    }

    pub fn set_rgb(&self, color: Rgb) {
        let _ = self.tx.send(color);
    }
}

impl LedSink for SharedLed {
    fn set_rgb(&mut self, r: u8, g: u8, b: u8) -> Result<(), String> {
        self.tx
            .send(Rgb::new(r, g, b))
            .map_err(|err| format!("led: {err}"))
    }
}

fn drain_led(led: &mut Ws2812<'static>, rx: &Receiver<Rgb>) {
    while let Ok(color) = rx.try_recv() {
        let _ = led.set_rgb(color);
    }
}

pub fn run(
    capture: &CaptureHandle,
    wake: &mut WakeEngine,
    dialog: Dialog,
    led_hw: &mut Ws2812<'static>,
    recording: &mut PsramPcmBuffer,
) {
    let (led_tx, led_rx) = mpsc::channel();
    let led = SharedLed::new(led_tx);
    let mut dialog = Some(dialog);
    let interrupt = dialog.as_ref().unwrap().interrupt_handle();
    let mut ambient = AmbientNoise::new();
    let mut barge = BargeIn::new();
    let mut state = State::Idle;
    let mut follow_up = false;
    let mut preroll = Vec::new();
    let mut worker: Option<JoinHandle<(Dialog, Result<String, String>)>> = None;
    let boot_at = Instant::now();
    let mut last_breathe = Instant::now();
    let mut idle_logged = false;

    loop {
        drain_led(led_hw, &led_rx);
        if let Some(handle) = worker.as_ref()
            && handle.is_finished()
        {
            let handle = worker.take().unwrap();
            match handle.join() {
                Ok((returned, result)) => {
                    dialog = Some(returned);
                    match result {
                        Ok(_) => info!("llm: done"),
                        Err(err) if err == "cancelled" => info!("llm: interrupted"),
                        Err(err) => {
                            error!("llm: {err}");
                            led.set_rgb(ERROR_COLOR);
                            thread::sleep(Duration::from_millis(led::ERROR_HOLD_MS as u64));
                        }
                    }
                }
                Err(_) => error!("dialog worker panicked"),
            }
            barge.arm_echo_tail();
            if state != State::Listening {
                follow_up = agent::FOLLOW_UP;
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
            led.set_rgb(WAKE_COLOR);
            drain_led(led_hw, &led_rx);
            let captured = session::capture_utterance(
                capture,
                recording,
                ambient.level(),
                &preroll,
                follow_up,
            );
            preroll.clear();
            let Some(text) = captured.text else {
                follow_up = false;
                wake.arm_cooldown();
                state = State::Idle;
                idle_logged = false;
                continue;
            };
            led.set_rgb(BUSY_COLOR);
            drain_led(led_hw, &led_rx);
            if let Some(handle) = worker.take() {
                match handle.join() {
                    Ok((returned, result)) => {
                        dialog = Some(returned);
                        if let Err(err) = result
                            && err != "cancelled"
                        {
                            error!("llm: {err}");
                        }
                    }
                    Err(_) => error!("dialog worker panicked"),
                }
            }
            let mut owned = dialog.take().expect("dialog missing");
            let mut led_sink = led.clone();
            worker = Some(
                thread::Builder::new()
                    .name("dialog".into())
                    .stack_size(agent_stack())
                    .spawn(move || {
                        let result = owned.reply(&text, &mut led_sink);
                        (owned, result)
                    })
                    .expect("dialog thread"),
            );
            state = State::Thinking;
            continue;
        }

        let frame = match capture.recv_timeout(Duration::from_millis(40)) {
            Ok(Some(frame)) => frame,
            Ok(None) => {
                if state == State::Idle
                    && led::BREATHE
                    && last_breathe.elapsed() >= Duration::from_millis(led::BREATHE_STEP_MS as u64)
                {
                    show_idle(&led, boot_at);
                    last_breathe = Instant::now();
                }
                continue;
            }
            Err(err) => {
                error!("capture: {err}");
                continue;
            }
        };

        for &pcm in &frame.pcm {
            ambient.observe_pcm16(pcm);
        }

        match state {
            State::Idle => {
                let _ = barge.observe(&frame);
                if !idle_logged {
                    show_idle(&led, boot_at);
                    idle_logged = true;
                    last_breathe = Instant::now();
                    info!("Listening for fumofumo");
                } else if led::BREATHE
                    && last_breathe.elapsed() >= Duration::from_millis(led::BREATHE_STEP_MS as u64)
                {
                    show_idle(&led, boot_at);
                    last_breathe = Instant::now();
                }
                if wake.listen(&frame.pcm) {
                    info!("wake: fumofumo noise={}", ambient.level());
                    preroll = frame.pcm.clone();
                    follow_up = false;
                    state = State::Listening;
                    idle_logged = false;
                }
            }
            State::Listening => {}
            State::Thinking | State::Speaking => {
                if state == State::Thinking && dialog_is_speaking(&interrupt) {
                    state = State::Speaking;
                }
                if barge.observe(&frame) {
                    info!("barge-in: speech confirmed");
                    interrupt.interrupt();
                    preroll = barge.take_preroll();
                    follow_up = true;
                    state = State::Listening;
                }
            }
        }
    }
}

fn dialog_is_speaking(interrupt: &InterruptHandle) -> bool {
    interrupt.is_playing()
}

fn agent_stack() -> usize {
    32 * 1024
}

fn show_idle(led: &SharedLed, boot_at: Instant) {
    if led::BREATHE {
        let level = breathe_level(
            boot_at.elapsed().as_millis() as u32,
            led::BREATHE_PERIOD_MS,
            led::BREATHE_MIN,
            led::BREATHE_MAX,
        );
        led.set_rgb(Rgb::new(level, level, level));
    } else {
        led.set_rgb(IDLE_COLOR);
    }
}
