//! 假 LED / speak 执行器，统计副作用次数，供启动自检使用。

use super::LedSink;
use super::pose::ServoSink;
use super::speak::SpeakSink;
use crate::motion::Keyframe;

#[derive(Default)]
pub struct FakeLed {
    pub calls: u32,
    pub last: Option<(u8, u8, u8)>,
}

impl LedSink for FakeLed {
    fn set_rgb(&mut self, r: u8, g: u8, b: u8) -> Result<(), String> {
        self.calls = self.calls.saturating_add(1);
        self.last = Some((r, g, b));
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeSpeak {
    pub calls: u32,
    pub last: Option<String>,
}

impl SpeakSink for FakeSpeak {
    fn enqueue_koe(&mut self, koe: &str) -> Result<(), String> {
        self.calls = self.calls.saturating_add(1);
        self.last = Some(koe.to_string());
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeServo {
    pub pose_calls: u32,
    pub animation_calls: u32,
}

impl ServoSink for FakeServo {
    fn pose(&mut self, _axes: &[(String, u32)]) -> Result<(), String> {
        self.pose_calls = self.pose_calls.saturating_add(1);
        Ok(())
    }

    fn animate(&mut self, _frames: &[Keyframe]) -> Result<(), String> {
        self.animation_calls = self.animation_calls.saturating_add(1);
        Ok(())
    }
}
