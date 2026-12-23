//! 单轮工具循环的次数、耗时和返回字节上限。

use std::time::Instant;

pub struct TurnLimits {
    started: Instant,
    calls: u32,
}

impl TurnLimits {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            calls: 0,
        }
    }

    pub fn check_time(&self) -> Result<(), String> {
        if self.started.elapsed().as_millis() as u32
            > crate::config::snapshot().agent.turn_timeout_ms
        {
            Err("turn timeout".into())
        } else {
            Ok(())
        }
    }

    pub fn note_calls(&mut self, count: usize) -> Result<(), String> {
        self.calls = self.calls.saturating_add(count as u32);
        if self.calls > crate::config::snapshot().agent.max_tool_calls {
            Err("too many tool calls".into())
        } else {
            Ok(())
        }
    }

    pub fn clip_result(text: String) -> String {
        let max = crate::config::snapshot().agent.max_result_bytes;
        if text.len() <= max {
            return text;
        }
        let mut end = max;
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        text[..end].to_string()
    }
}
