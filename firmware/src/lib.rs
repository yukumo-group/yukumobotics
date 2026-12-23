pub mod agent;
pub mod audio;
pub mod board;
pub mod cloud;
pub mod config;
pub mod diag;
pub mod motion;
pub mod session;
pub mod thread;
pub mod timing;
pub mod tts;
pub mod wake;

pub use audio::{capture, inmp441, level as audio_level, max98357a, record, vad};
pub use board::{ld017, mpr121, mpu6050, pca9685, sg90, ws2812};
pub use cloud::{asr, deepseek, secrets, wifi};
pub use tts::aqtk10;
pub use wake::word as wakeword;
