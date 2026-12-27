//! `fumofumo` 唤醒监听：封装 microWakeWord 检测与冷却。

use std::time::{Duration, Instant};

pub mod mic;
pub mod word;

use word::WakeWord;

use yukumobotics_config::wake;

/// 约 0.80 * 255，放宽语速和声调后的起始阈值，板上可再调。
pub const PROBABILITY_CUTOFF: u8 = wake::PROBABILITY_CUTOFF;
pub const SLIDING_WINDOW: usize = wake::SLIDING_WINDOW;
fn cooldown() -> Duration {
    Duration::from_millis(yukumobotics_config::live::wake_cooldown_ms() as u64)
}

pub struct WakeEngine {
    detector: WakeWord,
    model_len: usize,
    cooldown_until: Option<Instant>,
}

impl WakeEngine {
    pub fn new(model: &'static [u8]) -> Result<Self, esp_idf_svc::sys::EspError> {
        Ok(Self {
            detector: WakeWord::new(model, PROBABILITY_CUTOFF, SLIDING_WINDOW)?,
            model_len: model.len(),
            cooldown_until: None,
        })
    }

    pub fn model_len(&self) -> usize {
        self.model_len
    }

    /// 喂入 16 kHz PCM16。命中且不在冷却期内时返回 true。
    pub fn listen(&mut self, pcm: &[i16]) -> bool {
        if pcm.is_empty() {
            return false;
        }
        let detected = self.detector.process(pcm);
        let now = Instant::now();
        if detected && self.cooldown_until.is_none_or(|until| now >= until) {
            self.cooldown_until = Some(now + cooldown());
            true
        } else {
            false
        }
    }

    pub fn arm_cooldown(&mut self) {
        self.cooldown_until = Some(Instant::now() + cooldown());
    }
}
