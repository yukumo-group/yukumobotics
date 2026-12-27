//! 运行时配置的短读取。调用方拿到当前快照里的用户项。

use super::snapshot;

pub fn silence_end_ms() -> u32 {
    snapshot().utterance.silence_end_ms
}

pub fn no_speech_ms() -> u32 {
    snapshot().utterance.no_speech_ms
}

pub fn follow_up_no_text_ms() -> u32 {
    snapshot().utterance.follow_up_no_text_ms
}

pub fn asr_stable_end_ms() -> u32 {
    snapshot().utterance.asr_stable_end_ms
}

pub fn min_record_ms() -> u32 {
    snapshot().utterance.min_record_ms
}

pub fn min_speech_margin() -> u32 {
    snapshot().utterance.min_speech_margin
}

pub fn continue_margin() -> u32 {
    snapshot().utterance.continue_margin
}

pub fn noise_sample_interval_ms() -> u32 {
    snapshot().utterance.noise_sample_interval_ms
}

pub fn wake_cooldown_ms() -> u32 {
    snapshot().wake.cooldown_ms
}

pub fn follow_up() -> bool {
    snapshot().agent.follow_up
}

pub fn self_check() -> bool {
    snapshot().agent.self_check
}

pub fn speech_vol() -> u32 {
    snapshot().speech.vol
}

pub fn sentence_pause_ms() -> u32 {
    snapshot().speech.sentence_pause_ms
}

pub fn max_koe_bytes() -> usize {
    snapshot().speech.max_koe_bytes
}

pub fn max_speak_arg_bytes() -> usize {
    snapshot().speech.max_speak_arg_bytes
}

pub fn drain_timeout_ms() -> u32 {
    snapshot().speech.drain_timeout_ms
}

pub fn tts_backend() -> String {
    snapshot().tts.backend
}

pub fn tts_doubao() -> bool {
    snapshot().tts.backend == "doubao"
}
