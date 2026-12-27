//! 网页查看和清空当前对话上下文。历史仍由对话线程持有。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use serde::Serialize;

use crate::core::Message;
use yukumobotics_runtime::History;

#[derive(Clone, Serialize)]
pub struct ContextLine {
    pub role: String,
    pub text: String,
}

static CLEAR: AtomicBool = AtomicBool::new(false);
static VIEW: OnceLock<Mutex<Vec<ContextLine>>> = OnceLock::new();

pub fn request_clear() {
    CLEAR.store(true, Ordering::Relaxed);
}

pub fn take_clear() -> bool {
    CLEAR.swap(false, Ordering::Relaxed)
}

pub fn snapshot() -> Vec<ContextLine> {
    VIEW.get()
        .and_then(|lock| lock.lock().ok().map(|lines| lines.clone()))
        .unwrap_or_default()
}

pub fn publish(history: &History) {
    let lines = history.messages().iter().filter_map(line_of).collect();
    let lock = VIEW.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut slot) = lock.lock() {
        *slot = lines;
    }
}

fn line_of(message: &Message) -> Option<ContextLine> {
    let (role, text) = match message {
        Message::User { content } => ("user", content.clone()),
        Message::Assistant {
            content,
            tool_calls,
        } => {
            let mut text = content.clone().unwrap_or_default();
            for call in tool_calls {
                text.push_str(&format!(" [{}]", call.function.name));
            }
            ("assistant", text)
        }
        Message::Tool { content, .. } => ("tool", content.clone()),
        Message::System { .. } => return None,
    };
    Some(ContextLine {
        role: role.to_string(),
        text: clip(&text),
    })
}

fn clip(text: &str) -> String {
    let max = 240;
    if text.len() <= max {
        return text.to_string();
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &text[..end])
}
