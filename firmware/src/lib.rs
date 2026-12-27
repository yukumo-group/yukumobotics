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

pub use audio::{capture, level as audio_level, record, vad};
pub use board::{ld017, mpr121, mpu6050, pca9685, sg90, ws2812};
pub use cloud::{secrets, wifi};
pub use wake::word as wakeword;
pub use yukumobotics_asr as asr;
pub use yukumobotics_input::inmp441;
pub use yukumobotics_llm as deepseek;
pub use yukumobotics_output::max98357a;
pub use yukumobotics_tts::aqtk as aqtk10;
pub use yukumobotics_tts::doubao as doubao_tts;

// Cargo.toml disables libtest for the ESP-IDF target.
#[cfg(all(test, target_os = "espidf"))]
fn main() {
    esp_idf_svc::sys::link_patches();
    board::gpio_map::safe_start().expect("Rev.A output interlock");
    board::safety::tests::run();
    println!("Rev.A safety checks passed");
}
