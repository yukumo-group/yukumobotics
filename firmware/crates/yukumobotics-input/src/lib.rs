//! 输入硬件：麦克风、BOOT、触摸、雷达、IMU，以及对应触发器。

pub mod battery_voltage;
pub mod boot;
pub mod boot_trigger;
pub mod inmp441;
pub mod ld017;
pub mod ld017_trigger;
pub mod mpr121;
pub mod mpr121_trigger;
pub mod mpu6050;
pub mod wake_mic;

pub use boot_trigger::BootTrigger;
pub use ld017_trigger::{Ld017Trigger, RADAR_KOE, RadarSample};
pub use mpr121_trigger::{Mpr121Trigger, TOUCH_KOE};
pub use wake_mic::WakeMicTrigger;
