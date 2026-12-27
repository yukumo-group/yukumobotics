//! 舵机姿态与关键帧动画。硬件写入集中在独立线程。

mod interp;
mod thread;

pub use thread::{Keyframe, ServoHandle, start};
