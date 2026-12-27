//! 舵机姿态与关键帧动画。硬件写入集中在 output crate 的独立线程。

pub use yukumobotics_output::motion::{Keyframe, ServoHandle, start};
