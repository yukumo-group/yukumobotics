//! 网页与语音共享一个对话线程。锁内只更新快照，不做网络 I/O。

use std::sync::mpsc::SyncSender;
use std::sync::{Mutex, OnceLock};

use serde::Serialize;

use crate::History;
use yukumobotics_core::Message;

#[derive(Clone, Serialize)]
pub struct ContextLine {
    pub role: String,
    pub text: String,
    #[serde(skip)]
    tools: String,
}

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Offline,
    Idle,
    Listening,
    Queued,
    Replying,
    Speaking,
    Clearing,
}

#[derive(Clone)]
pub(crate) enum Request {
    Text(String),
    Clear,
}

#[derive(Clone, Serialize)]
pub struct View {
    pub phase: Phase,
    pub items: Vec<ContextLine>,
    pub error: Option<&'static str>,
    pub preview: String,
    #[serde(skip)]
    pending: Option<Request>,
}

static VIEW: Mutex<View> = Mutex::new(View {
    phase: Phase::Offline,
    items: Vec::new(),
    error: None,
    preview: String::new(),
    pending: None,
});
static CHANGED: OnceLock<SyncSender<()>> = OnceLock::new();

pub fn subscribe(notify: SyncSender<()>) {
    let _ = CHANGED.set(notify);
}

fn changed() {
    if let Some(tx) = CHANGED.get() {
        // A queued notification already covers all intervening changes.
        let _ = tx.try_send(());
    }
}

pub fn live() -> View {
    let mut view = VIEW.lock().unwrap().clone();
    view.items
        .retain(|line| line.role != "tool" && !line.text.is_empty());
    view
}

pub fn snapshot() -> Vec<ContextLine> {
    let mut items = VIEW.lock().unwrap().items.clone();
    for line in &mut items {
        line.text.push_str(&line.tools);
    }
    items
}

pub fn request_clear() -> Result<(), &'static str> {
    enqueue(Request::Clear)
}

pub fn send(text: &str) -> Result<(), &'static str> {
    let text = text.trim();
    if text.is_empty() || text.len() > crate::settings::AGENT.get().max_message_bytes {
        return Err("消息为空或超出设备长度限制");
    }
    enqueue(Request::Text(text.to_owned()))
}

fn enqueue(job: Request) -> Result<(), &'static str> {
    let mut view = VIEW.lock().unwrap();
    view.phase = match (&job, view.phase) {
        (_, Phase::Offline) => return Err("对话服务尚未就绪"),
        (Request::Clear, Phase::Idle) => Phase::Clearing,
        (Request::Text(_), Phase::Idle | Phase::Speaking) => Phase::Queued,
        _ => return Err("设备正在对话，请稍后再试"),
    };
    view.pending = Some(job);
    view.error = None;
    view.preview.clear();
    changed();
    Ok(())
}

pub(crate) fn take_request() -> Option<Request> {
    VIEW.lock().unwrap().pending.take()
}

pub(crate) fn speaking() {
    let mut view = VIEW.lock().unwrap();
    if view.phase == Phase::Replying {
        view.phase = Phase::Speaking;
        changed();
    }
}

// ASR hypotheses and the spoken text are transient until committed to history.
pub(crate) fn preview(text: &str) {
    let mut view = VIEW.lock().unwrap();
    if matches!(
        view.phase,
        Phase::Listening | Phase::Replying | Phase::Speaking
    ) && view.preview != text
    {
        view.preview.clear();
        view.preview.push_str(text);
        changed();
    }
}

pub(crate) fn start_listening() -> bool {
    let mut view = VIEW.lock().unwrap();
    if view.phase != Phase::Idle {
        return false;
    }
    view.phase = Phase::Listening;
    view.error = None;
    changed();
    true
}

pub(crate) fn finish(error: Option<&str>) {
    let mut view = VIEW.lock().unwrap();
    // A web message can arrive between the last playback frame and completion.
    if view.pending.is_some() {
        return;
    }
    view.phase = Phase::Idle;
    view.preview.clear();
    // Provider errors can contain raw HTTP bodies. Only expose safe summaries.
    view.error = error.map(|err| match err {
        "cancelled" => "对话已取消",
        "DEEPSEEK_API_KEY missing" => "请先在设置中填写 DeepSeek 密钥",
        _ => "回复失败，请检查网络和服务配置",
    });
    changed();
}

pub fn publish(history: &History) {
    let lines = history.messages().iter().filter_map(line_of).collect();
    let mut view = VIEW.lock().unwrap();
    view.items = lines;
    view.preview.clear();
    if matches!(history.messages().last(), Some(Message::User { .. }))
        && matches!(view.phase, Phase::Listening | Phase::Queued)
        && view.pending.is_none()
    {
        view.phase = Phase::Replying;
    }
    changed();
}

fn line_of(message: &Message) -> Option<ContextLine> {
    let mut tools = String::new();
    let (role, text) = match message {
        Message::User { content } => ("user", content.clone()),
        Message::Assistant {
            content,
            tool_calls,
        } => {
            for call in tool_calls {
                tools.push_str(&format!(" [{}]", call.function.name));
            }
            ("assistant", content.clone().unwrap_or_default())
        }
        Message::Tool { content, .. } => ("tool", clip(content)),
        Message::System { .. } => return None,
    };
    Some(ContextLine {
        role: role.to_string(),
        text,
        tools,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::HistoryLimits;

    #[test]
    fn voice_and_web_share_one_turn_and_only_playback_can_be_replaced() {
        let mut history = History::with_limits(
            "system",
            HistoryLimits {
                max_turns: 4,
                max_history_bytes: 8192,
                max_message_bytes: 2048,
                max_system_bytes: 512,
            },
        );
        let text = || Request::Text("下一句".to_owned());
        assert!(enqueue(text()).is_err());
        finish(None);
        assert!(start_listening());
        preview("正在识别");
        assert_eq!(live().preview, "正在识别");
        assert!(enqueue(text()).is_err());
        history.push(Message::user("你好"));
        publish(&history);
        assert!(live().preview.is_empty());
        assert!(live().phase == Phase::Replying);
        assert!(enqueue(text()).is_err());
        let reply = "中文长回复".repeat(32);
        history.push(Message::assistant_text(reply.clone()));
        publish(&history);
        assert_eq!(live().items[1].text, reply);
        speaking();
        assert!(request_clear().is_err());
        enqueue(text()).unwrap();
        assert!(enqueue(text()).is_err());
        // The old completion must not release a reserved replacement turn.
        finish(Some("cancelled"));
        assert!(live().phase == Phase::Queued);
        assert!(!start_listening());
        assert!(matches!(take_request(), Some(Request::Text(s)) if s == "下一句"));
        assert!(take_request().is_none());
        history.push(Message::user("下一句"));
        publish(&history);
        assert!(live().phase == Phase::Replying);
        finish(Some("HTTP 500: private body"));
        assert!(!live().error.unwrap().contains("private"));
        request_clear().unwrap();
        assert!(matches!(take_request(), Some(Request::Clear)));
        history.clear_turns();
        publish(&history);
        finish(None);
        assert!(live().items.is_empty());
        assert!(live().phase == Phase::Idle);
    }
}
