pub mod agent;
pub mod audio;
pub mod board;
#[cfg(esp_idf_bt_nimble_enabled)]
pub mod cart;
pub mod cloud;
pub mod config;
pub mod diag;
pub mod motion;
pub mod session;
pub mod timing;
pub mod tts;
pub mod wake;

pub use yukumobotics_core as core;
pub use yukumobotics_platform::thread;

pub use audio::{capture, inmp441, level as audio_level, max98357a, record, vad};
pub use board::{ld017, mpr121, mpu6050, pca9685, sg90, ws2812};
pub use cloud::{asr, deepseek, secrets, wifi};
pub use tts::aqtk10;
pub use wake::word as wakeword;

// Cargo.toml disables libtest for the ESP-IDF target.
#[cfg(all(test, target_os = "espidf"))]
fn main() {
    esp_idf_svc::sys::link_patches();
    board::gpio_map::safe_start().expect("Rev.A output interlock");
    board::safety::tests::run();
    println!("Rev.A safety checks passed");
}
