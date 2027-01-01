//! Live settings supplied by the application.
use yukumobotics_config::View;
use yukumobotics_core::settings::{AgentRuntime, LedRuntime, SpeechRuntime};

pub static SPEECH: View<SpeechRuntime> = View::new();
pub static AGENT: View<AgentRuntime> = View::new();
pub static LED: View<LedRuntime> = View::new();
