//! 按字节拼接完整 SSE 事件。网络读取可能切开行和 UTF-8 字符。

const MAX_LINE: usize = 16 * 1024;

pub struct SseAssembler {
    line: Vec<u8>,
    data: String,
}

impl SseAssembler {
    pub fn new() -> Self {
        Self {
            line: Vec::with_capacity(512),
            data: String::new(),
        }
    }

    pub fn push(&mut self, bytes: &[u8], mut on_event: impl FnMut(&str)) {
        for &byte in bytes {
            if byte == b'\n' {
                self.finish_line(&mut on_event);
            } else if byte != b'\r' && self.line.len() < MAX_LINE {
                self.line.push(byte);
            }
        }
    }

    pub fn finish(&mut self, mut on_event: impl FnMut(&str)) {
        if !self.line.is_empty() {
            self.finish_line(&mut on_event);
        }
        self.dispatch(&mut on_event);
    }

    fn finish_line(&mut self, on_event: &mut impl FnMut(&str)) {
        let line = String::from_utf8_lossy(&self.line).into_owned();
        self.line.clear();
        if line.is_empty() {
            self.dispatch(on_event);
            return;
        }
        if let Some(payload) = line.strip_prefix("data:") {
            let payload = payload.strip_prefix(' ').unwrap_or(payload);
            if !self.data.is_empty() {
                self.data.push('\n');
            }
            self.data.push_str(payload);
        }
    }

    fn dispatch(&mut self, on_event: &mut impl FnMut(&str)) {
        if self.data.is_empty() {
            return;
        }
        on_event(&self.data);
        self.data.clear();
    }
}

impl Default for SseAssembler {
    fn default() -> Self {
        Self::new()
    }
}
