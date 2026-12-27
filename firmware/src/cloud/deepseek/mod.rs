//! DeepSeek Chat Completions 流式客户端。只编排 HTTP 读取与事件解码。

use log::info;

use super::http::{self, HttpPost};
use super::secrets;
use crate::config::deepseek;
use crate::core::{CancelToken, LlmProvider, Message, SseAssembler};

mod decode;
mod request;

pub use crate::core::{ChatDecoder, ChatEvent, ToolSpec};

#[derive(Clone, Debug)]
pub struct DeepseekConfig {
    pub model: String,
    pub timeout_ms: u32,
    pub max_reply_bytes: usize,
}

impl DeepseekConfig {
    pub fn from_runtime() -> Self {
        let live = crate::config::snapshot();
        Self {
            model: live.deepseek.model,
            timeout_ms: live.deepseek.timeout_ms,
            max_reply_bytes: live.deepseek.max_reply_bytes,
        }
    }
}

pub struct DeepseekClient {
    config: DeepseekConfig,
}

impl DeepseekClient {
    pub fn new(config: DeepseekConfig) -> Self {
        Self { config }
    }

    pub fn from_runtime() -> Self {
        Self::new(DeepseekConfig::from_runtime())
    }
}

impl LlmProvider for DeepseekClient {
    fn stream_chat(
        &mut self,
        messages: &[Message],
        tools: &[ToolSpec],
        cancel: &CancelToken,
        emit: &mut dyn FnMut(ChatEvent),
    ) -> Result<(), String> {
        stream_chat(&self.config, messages, tools, cancel, emit)
    }
}

pub fn stream_chat(
    config: &DeepseekConfig,
    messages: &[Message],
    tools: &[ToolSpec],
    cancel: &CancelToken,
    mut emit: impl FnMut(ChatEvent),
) -> Result<(), String> {
    let api_key = secrets::deepseek_api_key();
    if api_key.is_empty() {
        return Err("DEEPSEEK_API_KEY missing".into());
    }
    if messages.is_empty() {
        return Err("empty messages".into());
    }
    cancel.check()?;

    let body = request::encode(&config.model, messages, tools)?;
    let content_len = body.len().to_string();
    let auth = format!("Bearer {api_key}");
    let headers = [
        ("Authorization", auth.as_str()),
        ("Content-Type", "application/json"),
        ("Accept", "text/event-stream"),
        ("Content-Length", content_len.as_str()),
        ("user-agent", "yukumobotics-esp32s3"),
    ];

    info!("llm: POST {} model={}", deepseek::URL, config.model);
    let mut client = http::post(HttpPost {
        url: deepseek::URL,
        headers: &headers,
        body: body.as_bytes(),
        timeout_ms: config.timeout_ms,
        buffer_size: deepseek::BUFFER_SIZE,
    })?;

    let status = client.status();
    info!("llm: HTTP {status}");
    if status != 200 {
        let body = http::read_text(&mut client, 2048)?;
        return Err(format!("HTTP {status}: {body}"));
    }

    info!("llm: streaming");
    read_stream(&mut client, config.max_reply_bytes, cancel, &mut emit)
}

fn read_stream(
    client: &mut esp_idf_svc::http::client::EspHttpConnection,
    max_reply_bytes: usize,
    cancel: &CancelToken,
    emit: &mut impl FnMut(ChatEvent),
) -> Result<(), String> {
    let mut sse = SseAssembler::new();
    let mut decoder = ChatDecoder::new(max_reply_bytes);
    let mut buf = [0u8; 1024];
    let mut parse_error: Option<String> = None;

    loop {
        cancel.check()?;
        let n = client
            .read(&mut buf)
            .map_err(|e| format!("read stream: {e}"))?;
        if n == 0 {
            break;
        }
        sse.push(&buf[..n], |payload| {
            if parse_error.is_none()
                && let Err(err) = decoder.push_payload(payload, emit)
            {
                parse_error = Some(err);
            }
        });
        if parse_error.is_some() || decoder.saw_done() {
            break;
        }
    }

    sse.finish(|payload| {
        if parse_error.is_none()
            && let Err(err) = decoder.push_payload(payload, emit)
        {
            parse_error = Some(err);
        }
    });

    if let Some(err) = parse_error {
        return Err(err);
    }
    if decoder.finish_reason().is_none() {
        return Err("truncated stream".into());
    }
    Ok(())
}
