//! 采集、PSRAM 帧、录音缓冲、能量 VAD 和电平分析。

pub mod capture;
pub mod frame;
pub mod level;
pub mod record;
pub mod vad;

pub use capture::CaptureHandle;
pub use frame::CaptureFrame;
pub use record::{PsramPcmBuffer, SharedPcm};
pub use vad::{AmbientNoise, VadCapture};
