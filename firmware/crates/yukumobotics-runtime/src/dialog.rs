//! 一轮对话：写入 user，跑工具循环，再等播放排空。纯文本由回合循环打印。

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use log::info;

use super::prompt;
use crate::history::{History, HistoryLimits};
use crate::tools::{LedSink, ServoSink, SpeakSink, ToolRegistry};
use crate::turn;
use yukumobotics_core::LlmProvider;
use yukumobotics_core::{CancelToken, Message};
use yukumobotics_output::motion::{Keyframe, ServoHandle};
use yukumobotics_tts::SpeechEngine;

#[derive(Clone)]
pub struct InterruptHandle {
    speech: SpeechEngine,
    servo: ServoHandle,
    cancel: Arc<Mutex<Option<CancelToken>>>,
    llm_busy: Arc<AtomicBool>,
}

impl InterruptHandle {
    pub fn interrupt(&self) {
        self.speech.interrupt();
        self.servo.stop();
        if let Ok(slot) = self.cancel.lock()
            && let Some(token) = slot.as_ref()
        {
            token.cancel();
        }
    }

    pub fn is_playing(&self) -> bool {
        self.speech.is_playing()
    }

    pub fn llm_busy(&self) -> bool {
        self.llm_busy.load(Ordering::Relaxed)
    }

    pub fn set_llm_busy(&self, busy: bool) {
        self.llm_busy.store(busy, Ordering::Relaxed);
    }
}

pub struct Dialog {
    history: History,
    registry: ToolRegistry,
    next_turn: AtomicU32,
    cancel_slot: Arc<Mutex<Option<CancelToken>>>,
    llm_busy: Arc<AtomicBool>,
    speech: SpeechEngine,
    servo: ServoHandle,
    llm: Box<dyn LlmProvider>,
}

impl Dialog {
    pub fn start(speech: SpeechEngine, servo: ServoHandle, llm: Box<dyn LlmProvider>) -> Self {
        Self {
            registry: ToolRegistry::local(),
            history: History::new(prompt::system_prompt()),
            next_turn: AtomicU32::new(1),
            cancel_slot: Arc::new(Mutex::new(None)),
            llm_busy: Arc::new(AtomicBool::new(false)),
            speech,
            servo,
            llm,
        }
    }

    pub fn clear_history(&mut self) {
        self.history.clear_turns();
        self.history.set_limits(HistoryLimits::from_runtime());
        self.history.set_system(prompt::system_prompt());
        super::context::publish(&self.history);
    }

    pub fn interrupt_handle(&self) -> InterruptHandle {
        InterruptHandle {
            speech: self.speech.clone(),
            servo: self.servo.clone(),
            cancel: Arc::clone(&self.cancel_slot),
            llm_busy: Arc::clone(&self.llm_busy),
        }
    }

    pub fn reply(&mut self, user_text: &str, led: &mut dyn LedSink) -> Result<String, String> {
        let user_text = user_text.trim();
        if user_text.is_empty() {
            self.llm_busy.store(false, Ordering::Relaxed);
            return Err("empty transcript".into());
        }
        self.history.set_limits(HistoryLimits::from_runtime());
        self.history.set_system(prompt::system_prompt());
        let turn_id = self.next_turn.fetch_add(1, Ordering::Relaxed);
        let cancel = CancelToken::new();
        if let Ok(mut slot) = self.cancel_slot.lock() {
            *slot = Some(cancel.clone());
        }
        self.speech.begin_turn(turn_id);
        self.history.push(Message::user(user_text));
        super::context::publish(&self.history);
        self.llm_busy.store(true, Ordering::Relaxed);
        let text = {
            let mut speak = EngineSpeak(&self.speech);
            let mut servo = EngineServo(self.servo.clone());
            turn::run_turn(
                self.llm.as_mut(),
                &mut self.history,
                &self.registry,
                led,
                &mut speak,
                &mut servo,
                &cancel,
            )
        };
        self.llm_busy.store(false, Ordering::Relaxed);
        let text = match text {
            Ok(text) => text,
            Err(err) => {
                self.history.close_cancelled_turn();
                super::context::publish(&self.history);
                self.finish_turn(&cancel, true);
                return Err(err);
            }
        };
        // A completed model/tool turn remains valid even if the next message
        // interrupts its audio. Show it before waiting for the speaker to drain.
        super::context::publish(&self.history);
        if let Err(err) = self.speech.wait_done() {
            self.finish_turn(&cancel, true);
            return Err(err);
        }
        if cancel.is_cancelled() {
            self.finish_turn(&cancel, true);
            return Err("cancelled".into());
        }
        self.finish_turn(&cancel, false);
        info!("llm: done");
        Ok(text)
    }

    fn finish_turn(&mut self, cancel: &CancelToken, failed: bool) {
        if failed || cancel.is_cancelled() {
            self.speech.interrupt();
            self.servo.stop();
        }
        if let Ok(mut slot) = self.cancel_slot.lock() {
            *slot = None;
        }
    }
}

struct EngineSpeak<'a>(&'a SpeechEngine);

impl SpeakSink for EngineSpeak<'_> {
    fn enqueue_koe(&mut self, koe: &str) -> Result<(), String> {
        self.0.submit_koe(koe)
    }
}

struct EngineServo(ServoHandle);

impl ServoSink for EngineServo {
    fn pose(&mut self, axes: &[(String, u32)]) -> Result<(), String> {
        self.0.pose(axes.to_vec())
    }

    fn animate(&mut self, frames: &[Keyframe]) -> Result<(), String> {
        self.0.animate(frames.to_vec())
    }
}
