//! Live settings supplied by the application.
use yukumobotics_config::View;
use yukumobotics_core::settings::{
    AgentRuntime, DeepseekRuntime, FeedbackRuntime, LedRuntime, PromptsRuntime, SpeechRuntime,
};

pub static PROMPTS: View<PromptsRuntime> = View::new();
pub static FEEDBACK: View<FeedbackRuntime> = View::new();
pub static AGENT: View<AgentRuntime> = View::new();
pub static DEEPSEEK: View<DeepseekRuntime> = View::new();
pub static LED: View<LedRuntime> = View::new();
pub static SPEECH: View<SpeechRuntime> = View::new();
pub static CALIBRATED_AXES: View<&'static [yukumobotics_output::servo::ServoAxis]> = View::new();
