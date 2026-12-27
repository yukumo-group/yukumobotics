//! 运行时配置的结构体和编译期缺省值。

use serde::{Deserialize, Serialize};

use super::devices_cfg::DevicesRuntime;
use super::gpio_cfg::PinsRuntime;
use super::prompts::PromptsRuntime;
use crate::{asr, deepseek, feedback, utterance, wake, wifi};

fn default_trim() -> u32 {
    1000
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RuntimeConfig {
    #[serde(default = "default_trim")]
    pub battery_trim_permille: u32,
    pub utterance: UtteranceRuntime,
    pub wake: WakeRuntime,
    pub wifi: WifiRuntime,
    pub asr: AsrRuntime,
    pub deepseek: DeepseekRuntime,
    pub agent: AgentRuntime,
    pub speech: SpeechRuntime,
    #[serde(default = "default_tts")]
    pub tts: TtsRuntime,
    pub led: LedRuntime,
    #[serde(default = "default_feedback")]
    pub feedback: FeedbackRuntime,
    pub servos: Vec<ServoAxis>,
    pub web_port: u16,
    #[serde(default = "default_pins")]
    pub pins: PinsRuntime,
    #[serde(default = "default_devices")]
    pub devices: DevicesRuntime,
    #[serde(default = "default_prompts")]
    pub prompts: PromptsRuntime,
}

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
    #[serde(default = "default_warn")]
    pub warn: [u8; 3],
    pub boot_breathe_period_ms: u32,
    pub listen_breathe_period_ms: u32,
    pub breathe_step_ms: u32,
    pub breathe_min: u8,
    pub breathe_max: u8,
    pub error_hold_ms: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServoAxis {
    #[serde(default)]
    pub calibrated: bool,
    pub channel: u8,
    pub min_us: u32,
    pub max_us: u32,
    pub mid_us: u32,
    pub name: String,
    pub description: String,
}

impl RuntimeConfig {
    pub fn defaults() -> Self {
        Self {
            utterance: UtteranceRuntime {
                min_record_ms: utterance::MIN_RECORD_MS,
                silence_end_ms: utterance::SILENCE_END_MS,
                no_speech_ms: utterance::NO_SPEECH_MS,
                follow_up_no_text_ms: utterance::FOLLOW_UP_NO_TEXT_MS,
                asr_stable_end_ms: utterance::ASR_STABLE_END_MS,
                noise_sample_interval_ms: utterance::NOISE_SAMPLE_INTERVAL_MS,
                min_speech_margin: utterance::MIN_SPEECH_MARGIN,
                continue_margin: utterance::CONTINUE_MARGIN,
            },
            wake: WakeRuntime {
                cooldown_ms: wake::COOLDOWN_MS,
            },
            wifi: WifiRuntime {
                cached_connect_timeout_ms: wifi::CACHED_CONNECT_TIMEOUT_MS,
                connect_timeout_ms: wifi::CONNECT_TIMEOUT_MS,
                retry_delay_ms: wifi::RETRY_DELAY_MS,
            },
            asr: AsrRuntime {
                connect_timeout_ms: asr::CONNECT_TIMEOUT_MS,
                result_timeout_ms: asr::RESULT_TIMEOUT_MS,
                network_timeout_ms: asr::NETWORK_TIMEOUT_MS,
            },
            deepseek: DeepseekRuntime {
                model: deepseek::MODEL.to_string(),
                prompt: deepseek::PROMPT.to_string(),
                timeout_ms: deepseek::TIMEOUT_MS,
                max_reply_bytes: deepseek::MAX_REPLY_BYTES,
            },
            agent: super::defaults_parts::agent_defaults(),
            speech: super::defaults_parts::speech_defaults(),
            tts: default_tts(),
            led: super::defaults_parts::led_defaults(),
            feedback: default_feedback(),
            servos: default_servos(),
            battery_trim_permille: default_trim(),
            web_port: 80,
            pins: default_pins(),
            devices: default_devices(),
            prompts: default_prompts(),
        }
    }
}

fn default_pins() -> PinsRuntime {
    super::gpio_cfg::defaults()
}

fn default_devices() -> DevicesRuntime {
    super::devices_cfg::defaults()
}

fn default_warn() -> [u8; 3] {
    crate::led::WARN
}

fn default_prompts() -> PromptsRuntime {
    super::prompts::defaults()
}

fn default_tts() -> TtsRuntime {
    TtsRuntime {
        backend: crate::tts::BACKEND.to_string(),
        url: crate::tts::URL.to_string(),
        resource_id: crate::tts::RESOURCE_ID.to_string(),
        speaker: crate::tts::SPEAKER.to_string(),
        timeout_ms: crate::tts::TIMEOUT_MS,
        max_response_bytes: crate::tts::MAX_RESPONSE_BYTES,
    }
}

fn default_feedback() -> FeedbackRuntime {
    FeedbackRuntime {
        cooldown_ms: feedback::COOLDOWN_MS,
        hold_ms: feedback::HOLD_MS,
        touch: feedback::TOUCH,
        radar: feedback::RADAR,
    }
}

pub fn default_servos() -> Vec<ServoAxis> {
    super::servo_defaults::from_compiled()
}
