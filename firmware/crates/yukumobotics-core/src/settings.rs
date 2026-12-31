//! Read-only settings contracts shared by application and service crates.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UtteranceRuntime {
    pub min_record_ms: u32,
    pub silence_end_ms: u32,
    pub no_speech_ms: u32,
    pub follow_up_no_text_ms: u32,
    pub asr_stable_end_ms: u32,
    pub noise_sample_interval_ms: u32,
    pub min_speech_margin: u32,
    pub continue_margin: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WakeRuntime {
    pub cooldown_ms: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WifiRuntime {
    pub cached_connect_timeout_ms: u32,
    pub connect_timeout_ms: u32,
    pub retry_delay_ms: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AsrRuntime {
    pub connect_timeout_ms: u32,
    pub result_timeout_ms: u32,
    pub network_timeout_ms: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeepseekRuntime {
    pub model: String,
    pub prompt: String,
    pub timeout_ms: u32,
    pub max_reply_bytes: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgentRuntime {
    pub max_turns: u32,
    pub max_history_bytes: usize,
    pub max_message_bytes: usize,
    pub max_system_bytes: usize,
    pub max_tool_calls: u32,
    pub max_speak_rounds: u32,
    pub turn_timeout_ms: u32,
    pub max_arg_bytes: usize,
    pub max_result_bytes: usize,
    pub self_check: bool,
    pub follow_up: bool,
    pub boot_debounce_ms: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpeechRuntime {
    pub max_koe_bytes: usize,
    pub max_speak_arg_bytes: usize,
    pub drain_timeout_ms: u32,
    pub dma_drain_ms: u32,
    pub vol: u32,
    pub sentence_pause_ms: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FeedbackRuntime {
    pub cooldown_ms: u32,
    pub hold_ms: u32,
    pub touch: [u8; 3],
    pub radar: [u8; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TtsRuntime {
    pub backend: String,
    pub url: String,
    pub resource_id: String,
    pub speaker: String,
    pub timeout_ms: u32,
    pub max_response_bytes: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LedRuntime {
    pub boot: [u8; 3],
    pub idle: [u8; 3],
    pub wake: [u8; 3],
    pub busy: [u8; 3],
    pub error: [u8; 3],
    pub warn: [u8; 3],
    pub boot_breathe_period_ms: u32,
    pub listen_breathe_period_ms: u32,
    pub breathe_step_ms: u32,
    pub breathe_min: u8,
    pub breathe_max: u8,
    pub error_hold_ms: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PromptsRuntime {
    pub role: String,
    pub speak: String,
    pub set_led: String,
    pub pose: String,
    pub animation: String,
}
