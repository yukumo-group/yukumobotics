//! Live settings supplied by the application.
use yukumobotics_config::View;
use yukumobotics_core::settings::WifiRuntime;

pub static WIFI: View<WifiRuntime> = View::new();
