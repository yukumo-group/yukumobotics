//! 把结构化消息和工具定义序列化成 Chat Completions 请求体。

use serde::Serialize;

use yukumobotics_core::{Message, ToolSpec};

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    stream: bool,
    thinking: Thinking,
    messages: &'a [Message],
    #[serde(skip_serializing_if = "<[ToolSpec]>::is_empty")]
    tools: &'a [ToolSpec],
}

#[derive(Serialize)]
struct Thinking {
    #[serde(rename = "type")]
    kind: &'static str,
}

pub fn encode(model: &str, messages: &[Message], tools: &[ToolSpec]) -> Result<String, String> {
    let body = ChatRequest {
        model,
        stream: true,
        thinking: Thinking { kind: "disabled" },
        messages,
        tools,
    };
    serde_json::to_string(&body).map_err(|e| format!("encode chat request: {e}"))
}
