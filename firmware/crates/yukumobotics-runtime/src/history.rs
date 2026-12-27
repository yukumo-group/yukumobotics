//! 有界对话历史。按完整轮次裁剪，保留系统提示和当前调用链。

use yukumobotics_core::Message;

#[derive(Clone, Copy, Debug)]
pub struct HistoryLimits {
    pub max_turns: u32,
    pub max_history_bytes: usize,
    pub max_message_bytes: usize,
    pub max_system_bytes: usize,
}

impl HistoryLimits {
    pub fn from_runtime() -> Self {
        let agent = yukumobotics_config::snapshot().agent;
        Self {
            max_turns: agent.max_turns,
            max_history_bytes: agent.max_history_bytes,
            max_message_bytes: agent.max_message_bytes,
            max_system_bytes: agent.max_system_bytes,
        }
    }
}

pub struct History {
    system: String,
    messages: Vec<Message>,
    limits: HistoryLimits,
}

impl History {
    pub fn new(system: impl Into<String>) -> Self {
        Self::with_limits(system, HistoryLimits::from_runtime())
    }

    pub fn with_limits(system: impl Into<String>, limits: HistoryLimits) -> Self {
        Self {
            system: clip_to(system.into(), limits.max_system_bytes),
            messages: Vec::new(),
            limits,
        }
    }

    pub fn push(&mut self, message: Message) {
        self.messages.push(clip_owned(message, self.limits));
        self.trim();
    }

    pub fn set_system(&mut self, system: impl Into<String>) {
        self.system = clip_to(system.into(), self.limits.max_system_bytes);
    }

    pub fn set_limits(&mut self, limits: HistoryLimits) {
        self.limits = limits;
    }

    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    pub fn clear_turns(&mut self) {
        self.messages.clear();
    }

    pub fn request_messages(&self) -> Vec<Message> {
        let mut out = Vec::with_capacity(self.messages.len() + 1);
        out.push(Message::system(self.system.clone()));
        out.extend(self.messages.iter().cloned());
        out
    }

    /// 打断后保留已写入的 user，丢掉未完成的 assistant/tool 链。
    pub fn close_cancelled_turn(&mut self) {
        let Some(start) = self
            .messages
            .iter()
            .rposition(|message| matches!(message, Message::User { .. }))
        else {
            self.messages.clear();
            return;
        };
        self.messages.truncate(start + 1);
    }

    pub fn trim(&mut self) {
        while self.turn_count() > self.limits.max_turns as usize
            || self.byte_len() > self.limits.max_history_bytes
        {
            if !self.drop_oldest_turn() {
                break;
            }
        }
        self.drop_orphan_prefix();
    }

    fn turn_count(&self) -> usize {
        self.messages
            .iter()
            .filter(|message| matches!(message, Message::User { .. }))
            .count()
    }

    fn byte_len(&self) -> usize {
        self.system.len()
            + self
                .messages
                .iter()
                .map(Message::content_bytes)
                .sum::<usize>()
    }

    fn drop_oldest_turn(&mut self) -> bool {
        let Some(start) = self
            .messages
            .iter()
            .position(|message| matches!(message, Message::User { .. }))
        else {
            return false;
        };
        let end = self.messages[start + 1..]
            .iter()
            .position(|message| matches!(message, Message::User { .. }))
            .map(|offset| start + 1 + offset)
            .unwrap_or(self.messages.len());
        if end <= start {
            return false;
        }
        self.messages.drain(start..end);
        true
    }

    fn drop_orphan_prefix(&mut self) {
        while matches!(
            self.messages.first(),
            Some(Message::Tool { .. } | Message::Assistant { .. })
        ) {
            self.messages.remove(0);
        }
    }
}

fn clip_owned(message: Message, limits: HistoryLimits) -> Message {
    match message {
        Message::System { content } => Message::system(clip_to(content, limits.max_system_bytes)),
        Message::User { content } => Message::user(clip_to(content, limits.max_message_bytes)),
        Message::Assistant {
            content,
            tool_calls,
        } => Message::Assistant {
            content: content.map(|text| clip_to(text, limits.max_message_bytes)),
            tool_calls,
        },
        Message::Tool {
            tool_call_id,
            content,
        } => Message::tool(tool_call_id, clip_to(content, limits.max_message_bytes)),
    }
}

fn clip_to(text: String, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}
