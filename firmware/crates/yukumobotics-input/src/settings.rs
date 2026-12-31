//! Live settings supplied by the application.
use yukumobotics_config::View;
use yukumobotics_core::settings::{AgentRuntime, UtteranceRuntime, WakeRuntime};

pub static UTTERANCE: View<UtteranceRuntime> = View::new();
pub static WAKE: View<WakeRuntime> = View::new();
pub static AGENT: View<AgentRuntime> = View::new();
