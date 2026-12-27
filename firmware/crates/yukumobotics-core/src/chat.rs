//! 对话流事件、工具声明和 SSE 负载解码。

use log::warn;
use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChatEvent {
    TextDelta(String),
    ToolDelta {
        index: u32,
        id: String,
        name: String,
        arguments: String,
    },
    Finished {
        reason: String,
    },
}

#[derive(Clone, Debug, Serialize)]
pub struct ToolSpec {
    #[serde(rename = "type")]
    kind: &'static str,
    function: ToolFunction,
}

#[derive(Clone, Debug, Serialize)]
struct ToolFunction {
    name: String,
    description: String,
    parameters: Value,
}

impl ToolSpec {
    pub fn function(
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: Value,
    ) -> Self {
        Self {
            kind: "function",
            function: ToolFunction {
                name: name.into(),
                description: description.into(),
                parameters,
            },
        }
    }
}

#[derive(Default)]
struct ToolAcc {
    id: String,
    name: String,
    arguments: String,
}

pub struct ChatDecoder {
    tools: Vec<ToolAcc>,
    text_bytes: usize,
    max_reply_bytes: usize,
    finish_reason: Option<String>,
    saw_done: bool,
}

impl ChatDecoder {
    pub fn new(max_reply_bytes: usize) -> Self {
        Self {
            tools: Vec::new(),
            text_bytes: 0,
            max_reply_bytes,
            finish_reason: None,
            saw_done: false,
        }
    }

    pub fn saw_done(&self) -> bool {
        self.saw_done
    }

    pub fn finish_reason(&self) -> Option<&str> {
        self.finish_reason.as_deref()
    }

    pub fn push_payload(
        &mut self,
        payload: &str,
        emit: &mut impl FnMut(ChatEvent),
    ) -> Result<(), String> {
        if payload == "[DONE]" {
            self.saw_done = true;
            return Ok(());
        }
        let value: Value = serde_json::from_str(payload).map_err(|e| format!("sse json: {e}"))?;
        if value.get("error").is_some() {
            warn!("llm stream event: {payload}");
            return Err("llm stream error".into());
        }
        let Some(choice) = value.pointer("/choices/0") else {
            return Ok(());
        };
        if let Some(delta) = choice.get("delta") {
            self.push_delta(delta, emit)?;
        }
        if let Some(reason) = choice.get("finish_reason").and_then(Value::as_str)
            && !reason.is_empty()
        {
            self.finish_reason = Some(reason.to_string());
            emit(ChatEvent::Finished {
                reason: reason.to_string(),
            });
        }
        Ok(())
    }

    fn push_delta(
        &mut self,
        delta: &Value,
        emit: &mut impl FnMut(ChatEvent),
    ) -> Result<(), String> {
        if let Some(text) = delta.get("content").and_then(Value::as_str) {
            self.push_text(text, emit);
        }
        let Some(calls) = delta.get("tool_calls").and_then(Value::as_array) else {
            return Ok(());
        };
        for call in calls {
            self.push_tool(call, emit)?;
        }
        Ok(())
    }

    fn push_text(&mut self, text: &str, emit: &mut impl FnMut(ChatEvent)) {
        if text.is_empty() {
            return;
        }
        let remain = self.max_reply_bytes.saturating_sub(self.text_bytes);
        if remain == 0 {
            return;
        }
        let clipped = clip_utf8(text, remain);
        self.text_bytes += clipped.len();
        emit(ChatEvent::TextDelta(clipped.to_string()));
    }

    fn push_tool(&mut self, call: &Value, emit: &mut impl FnMut(ChatEvent)) -> Result<(), String> {
        let index = call.get("index").and_then(Value::as_u64).unwrap_or(0) as u32;
        let slot = index as usize;
        if self.tools.len() <= slot {
            self.tools.resize_with(slot + 1, ToolAcc::default);
        }
        let acc = &mut self.tools[slot];
        if let Some(id) = call.get("id").and_then(Value::as_str)
            && !id.is_empty()
        {
            acc.id = id.to_string();
        }
        if let Some(name) = call.pointer("/function/name").and_then(Value::as_str)
            && !name.is_empty()
        {
            acc.name.push_str(name);
        }
        if let Some(args) = call.pointer("/function/arguments").and_then(Value::as_str) {
            acc.arguments.push_str(args);
        }
        emit(ChatEvent::ToolDelta {
            index,
            id: acc.id.clone(),
            name: acc.name.clone(),
            arguments: acc.arguments.clone(),
        });
        Ok(())
    }
}

fn clip_utf8(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
