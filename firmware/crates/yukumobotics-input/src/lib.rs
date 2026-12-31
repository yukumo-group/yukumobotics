//! 输入硬件：麦克风、BOOT、触摸、雷达、IMU，以及采集、录音、VAD 和唤醒。

pub mod audio;
pub mod battery;
pub mod boot;
pub mod inmp441;
pub mod ld017;
pub mod mpr121;
pub mod mpu6050;
pub mod wake;

pub use audio::{
    AmbientNoise, CaptureFrame, CaptureHandle, PsramPcmBuffer, SharedPcm, VadCapture, capture,
    frame, level, record, vad,
};
pub use battery as battery_voltage;
pub use boot::trigger as boot_trigger;
pub use boot::trigger::BootTrigger;
pub use ld017::trigger as ld017_trigger;
pub use ld017::trigger::{Ld017Trigger, RADAR_KOE, RadarSample};
pub use mpr121::trigger as mpr121_trigger;
pub use mpr121::trigger::{Mpr121Trigger, TOUCH_KOE};
pub use wake::WakeEngine;
pub use wake::mic as wake_mic;
pub use wake::mic::WakeMicTrigger;

#[allow(dead_code)] // Each consumer uses a subset of the generated tuning tables.
pub(crate) mod tuning {
    include!(concat!(env!("OUT_DIR"), "/tuning.rs"));
}

pub mod settings;
