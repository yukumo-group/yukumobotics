//! 单轮工具循环的次数、耗时和返回字节上限。

use std::time::Instant;

pub struct TurnLimits {
    started: Instant,
    calls: u32,
    timeout_ms: u32,
    max_calls: u32,
    max_result_bytes: usize,
}

impl TurnLimits {
    pub fn new() -> Self {
        let agent = yukumobotics_config::snapshot().agent;
        Self {
            started: Instant::now(),
            calls: 0,
            timeout_ms: agent.turn_timeout_ms,
            max_calls: agent.max_tool_calls,
            max_result_bytes: agent.max_result_bytes,
        }
    }

    pub fn check_time(&self) -> Result<(), String> {
        if self.started.elapsed().as_millis() as u32 > self.timeout_ms {
            Err("turn timeout".into())
        } else {
            Ok(())
        }
    }

    pub fn note_calls(&mut self, count: usize) -> Result<(), String> {
        self.calls = self.calls.saturating_add(count as u32);
        if self.calls > self.max_calls {
            Err("too many tool calls".into())
        } else {
            Ok(())
        }
    }

    pub fn clip_result(&self, text: String) -> String {
        let max = self.max_result_bytes;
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
