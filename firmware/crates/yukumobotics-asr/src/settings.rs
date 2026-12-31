//! Live settings supplied by the application.
use yukumobotics_config::View;
use yukumobotics_core::settings::AsrRuntime;

pub static ASR: View<AsrRuntime> = View::new();
