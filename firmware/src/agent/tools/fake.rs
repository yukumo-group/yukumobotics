//! 假 LED / speak 执行器，统计副作用次数，供启动自检使用。

use super::LedSink;
use super::speak::SpeakSink;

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
