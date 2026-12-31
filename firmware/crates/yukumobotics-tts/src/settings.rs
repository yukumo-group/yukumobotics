//! Live settings supplied by the application.
use yukumobotics_config::View;
use yukumobotics_core::settings::{PromptsRuntime, SpeechRuntime, TtsRuntime};

pub static TTS: View<TtsRuntime> = View::new();
pub static SPEECH: View<SpeechRuntime> = View::new();
pub static PROMPTS: View<PromptsRuntime> = View::new();
