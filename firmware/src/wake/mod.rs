//! 唤醒模型由应用嵌入，检测与冷却在 input crate。

pub use yukumobotics_input::wake::{PROBABILITY_CUTOFF, SLIDING_WINDOW, WakeEngine, word};

pub const MODEL: &[u8] = include_bytes!("../../models/fumofumo.tflite");
