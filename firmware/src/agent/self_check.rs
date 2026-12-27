//! 启动时重放拆包 SSE、历史裁剪和假执行器样例。

use log::{error, info};

use crate::core::{ChatDecoder, ChatEvent, SseAssembler};
use crate::core::{Message, ToolCall};
use yukumobotics_runtime::history::History;
use yukumobotics_runtime::tools::{FakeLed, set_led_execute};
use yukumobotics_runtime::turn::StreamCollect;
pub fn run() {
    if !crate::config::live::self_check() {
        return;
    }
    match check_all() {
        Ok(()) => info!("self-check: ok"),
        Err(err) => error!("self-check: {err}"),
    }
}

fn check_all() -> Result<(), String> {
    check_sse_split()?;
    check_history_trim()?;
    check_history_cancel()?;
    check_fake_led()?;
    super::self_check_speak::check_speak()?;
    super::self_check_speak::check_stream_speak()?;
    Ok(())
}

fn check_sse_split() -> Result<(), String> {
    let stream = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"你好\"},\"finish_reason\":null}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"，世界\"},\"finish_reason\":\"stop\"}]}\n\n",
        "data: [DONE]\n\n"
    );
    let bytes = stream.as_bytes();
    let mut assembler = SseAssembler::new();
    let mut payloads = Vec::new();
    for chunk in bytes.chunks(5) {
        assembler.push(chunk, |payload| payloads.push(payload.to_string()));
    }
    assembler.finish(|payload| payloads.push(payload.to_string()));
    if payloads.len() != 3 {
        return Err(format!("sse events {}", payloads.len()));
    }
    let mut text = String::new();
    let mut decoder = ChatDecoder::new(crate::config::snapshot().deepseek.max_reply_bytes);
    for payload in &payloads {
        decoder.push_payload(payload, &mut |event| {
            if let ChatEvent::TextDelta(delta) = event {
                text.push_str(&delta);
            }
        })?;
    }
    if text != "你好，世界" {
        return Err(format!("sse text {text}"));
    }
    Ok(())
}

fn check_history_trim() -> Result<(), String> {
    let mut history = History::new("sys");
    let max_turns = crate::config::snapshot().agent.max_turns;
    for index in 0..=max_turns {
        history.push(Message::user(format!("轮次{index}")));
        if index == 0 {
            history.push(Message::assistant_tools(vec![ToolCall::new(
                "call_1",
                "set_led",
                "{\"r\":1,\"g\":0,\"b\":0}",
            )]));
            history.push(Message::tool("call_1", "已设置"));
        }
        history.push(Message::assistant_text("好"));
    }
    let messages = history.request_messages();
    if !matches!(messages.first(), Some(Message::System { .. })) {
        return Err("history lost system".into());
    }
    let users = messages
        .iter()
        .filter(|message| matches!(message, Message::User { .. }))
        .count();
    if users > max_turns as usize {
        return Err(format!("history kept {users} turns"));
    }
    let has_tool = messages
        .iter()
        .any(|message| matches!(message, Message::Tool { .. }));
    let has_call = messages.iter().any(|message| {
        matches!(
            message,
            Message::Assistant { tool_calls, .. } if !tool_calls.is_empty()
        )
    });
    if has_tool && !has_call {
        return Err("orphan tool result".into());
    }
    Ok(())
}

fn check_history_cancel() -> Result<(), String> {
    let mut history = History::new("sys");
    history.push(Message::user("现在几点"));
    history.push(Message::assistant_tools(vec![ToolCall::new(
        "call_1",
        "speak",
        "{\"koe\":\"サンジデス。\"}",
    )]));
    history.close_cancelled_turn();
    let messages = history.request_messages();
    if messages.len() != 2 {
        return Err(format!("cancel kept {} messages", messages.len()));
    }
    if !matches!(messages.get(1), Some(Message::User { content }) if content == "现在几点") {
        return Err("cancel lost user".into());
    }
    Ok(())
}

fn check_fake_led() -> Result<(), String> {
    let mut led = FakeLed::default();
    set_led_execute("{\"r\":255,\"g\":0,\"b\":0}", &mut led)?;
    if led.calls != 1 {
        return Err("valid set_led should run once".into());
    }
    for bad in [
        "{\"r\":255}",
        "{\"r\":300,\"g\":0,\"b\":0}",
        "{\"r\":1,\"g\":0",
    ] {
        let before = led.calls;
        if set_led_execute(bad, &mut led).is_ok() {
            return Err(format!("bad args accepted: {bad}"));
        }
        if led.calls != before {
            return Err("bad args caused side effect".into());
        }
    }
    let mut collect = StreamCollect::new();
    collect.push(ChatEvent::ToolDelta {
        index: 0,
        id: "call_x".into(),
        name: "set_led".into(),
        arguments: "{\"r\":1".into(),
    });
    if collect.finish().is_ok() {
        return Err("truncated tool args accepted".into());
    }
    Ok(())
}
