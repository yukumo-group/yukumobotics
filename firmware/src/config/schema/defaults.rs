//! 运行时配置的结构体和编译期缺省值。

use serde::{Deserialize, Serialize};

use super::devices_cfg::DevicesRuntime;
use super::gpio_cfg::PinsRuntime;
use super::prompts::PromptsRuntime;
use crate::config::{asr, deepseek, feedback, utterance, wake, wifi};

// Flatten component-owned fields into the existing JSON/NVS object.
macro_rules! hardware_settings {
    ($($key:ident: $default:literal, $min:literal..=$max:literal);*) => {
        #[derive(Clone, Debug, Serialize, Deserialize)]
        #[serde(default)]
        pub struct HardwareSettings { $(pub $key: u32),* }

        impl Default for HardwareSettings {
            fn default() -> Self { Self { $($key: $default),* } }
        }

        impl HardwareSettings {
            pub(crate) fn validate(&self) -> Result<(), String> {
                $(if !($min..=$max).contains(&self.$key) {
                    return Err(format!("{} must be {}-{}", stringify!($key), $min, $max));
                })*
                Ok(())
            }
        }
    };
}
include!(concat!(env!("OUT_DIR"), "/hardware_settings.rs"));

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(flatten)]
    pub hardware: HardwareSettings,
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

pub use yukumobotics_core::settings::*;
pub use yukumobotics_output::servo::ServoAxis;

impl AppConfig {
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
            hardware: HardwareSettings::default(),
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

fn default_prompts() -> PromptsRuntime {
    super::prompts::defaults()
}

fn default_tts() -> TtsRuntime {
    TtsRuntime {
        backend: crate::config::tts::BACKEND.to_string(),
        url: crate::config::tts::URL.to_string(),
        resource_id: crate::config::tts::RESOURCE_ID.to_string(),
        speaker: crate::config::tts::SPEAKER.to_string(),
        timeout_ms: crate::config::tts::TIMEOUT_MS,
        max_response_bytes: crate::config::tts::MAX_RESPONSE_BYTES,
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
    include!(concat!(env!("OUT_DIR"), "/servo_defaults.rs"))
}
