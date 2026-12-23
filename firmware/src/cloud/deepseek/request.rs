//! 把结构化消息和工具定义序列化成 Chat Completions 请求体。

use serde::Serialize;
use serde_json::Value;

use crate::agent::message::Message;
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

pub fn encode(messages: &[Message], tools: &[ToolSpec]) -> Result<String, String> {
    let model = crate::config::snapshot().deepseek.model;
    let body = ChatRequest {
        model: &model,
        stream: true,
        thinking: Thinking { kind: "disabled" },
        messages,
        tools,
    };
    serde_json::to_string(&body).map_err(|e| format!("encode chat request: {e}"))
}
