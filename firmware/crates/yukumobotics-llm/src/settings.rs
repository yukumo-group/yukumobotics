//! Live settings supplied by the application.
use yukumobotics_config::View;
use yukumobotics_core::settings::DeepseekRuntime;

pub static DEEPSEEK: View<DeepseekRuntime> = View::new();
