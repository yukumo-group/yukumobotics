//! 一轮交互的首音计时：说话结束、唤醒到第一句播报。

use std::sync::Mutex;
use std::time::Instant;

use log::info;

struct Marks {
    wake_at: Option<Instant>,
    speech_end_at: Option<Instant>,
}

static MARKS: Mutex<Marks> = Mutex::new(Marks {
    wake_at: None,
    speech_end_at: None,
});

pub fn mark_wake() {
    if let Ok(mut marks) = MARKS.lock() {
        marks.wake_at = Some(Instant::now());
        marks.speech_end_at = None;
    }
}

pub fn mark_speech_end() {
    if let Ok(mut marks) = MARKS.lock() {
        marks.speech_end_at = Some(Instant::now());
    }
}

pub fn log_first_audio() {
    let Ok(mut marks) = MARKS.lock() else {
        return;
    };
    let now = Instant::now();
    if let Some(end) = marks.speech_end_at.take() {
        info!(
            "timing: speech_end_to_first_audio_ms={}",
            now.duration_since(end).as_millis()
        );
    }
    if let Some(wake) = marks.wake_at.take() {
        info!(
            "timing: wake_to_first_audio_ms={}",
            now.duration_since(wake).as_millis()
        );
    }
}
