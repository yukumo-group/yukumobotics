//! 有界对话历史。按完整轮次裁剪，保留系统提示和当前调用链。

use super::message::Message;

fn agent() -> crate::config::RuntimeConfig {
    crate::config::snapshot()
}

pub struct History {
    system: String,
    messages: Vec<Message>,
}

impl History {
    pub fn new(system: impl Into<String>) -> Self {
        Self {
            system: clip_to(system.into(), agent().agent.max_system_bytes),
            messages: Vec::new(),
        }
    }

    pub fn push(&mut self, message: Message) {
        self.messages.push(clip_owned(message));
        self.trim();
    }

    pub fn set_system(&mut self, system: impl Into<String>) {
        self.system = clip_to(system.into(), agent().agent.max_system_bytes);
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
        let limits = agent();
        while self.turn_count() > limits.agent.max_turns as usize
            || self.byte_len() > limits.agent.max_history_bytes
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

fn clip_owned(message: Message) -> Message {
    match message {
        Message::System { content } => {
            Message::system(clip_to(content, agent().agent.max_system_bytes))
        }
        Message::User { content } => Message::user(clip_message(content)),
        Message::Assistant {
            content,
            tool_calls,
        } => Message::Assistant {
            content: content.map(clip_message),
            tool_calls,
        },
        Message::Tool {
            tool_call_id,
            content,
        } => Message::tool(tool_call_id, clip_message(content)),
    }
}

fn clip_message(text: String) -> String {
    clip_to(text, agent().agent.max_message_bytes)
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
