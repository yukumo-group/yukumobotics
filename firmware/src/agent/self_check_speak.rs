//! 启动自检：speak 参数守卫和流式提交时机。

use crate::core::ChatEvent;
use yukumobotics_runtime::tools::{FakeSpeak, speak_execute};
use yukumobotics_runtime::turn::StreamCollect;
pub fn check_speak() -> Result<(), String> {
    let mut speak = FakeSpeak::default();
    speak_execute("{\"koe\":\"こんにちは。\"}", &mut speak)?;
    if speak.calls != 1 {
        return Err("valid speak should queue once".into());
    }
    speak_execute("{\"koe\":\"ニーハオ，\"}", &mut speak)?;
    if speak.calls != 2 || speak.last.as_deref() != Some("ニーハオ、") {
        return Err("chinese comma should sanitize".into());
    }
    speak_execute(
        "{\"koe\":\"でんわわ、<NUM VAL=01-2345>です。\"}",
        &mut speak,
    )?;
    if speak.calls != 3 {
        return Err("num tag should queue".into());
    }
    speak_execute("{\"koe\":\"ヂャン。\"}", &mut speak)?;
    if speak.calls != 4 || speak.last.as_deref() != Some("ジャン。") {
        return Err("invalid dja should fold to ja".into());
    }
    speak_execute("{\"koe\":\"ニーハオ'。\"}", &mut speak)?;
    if speak.calls != 5 || speak.last.as_deref() != Some("ニーハオ'。") {
        return Err("accent mark should be kept".into());
    }
    speak_execute("{\"koe\":\"ニーハオ'、ウォー'ザイティン。\"}", &mut speak)?;
    if speak.calls != 6 || speak.last.as_deref() != Some("ニーハオ'、ウォー'ザイティン。")
    {
        return Err("natural pause should be kept".into());
    }
    speak_execute("{\"koe\":\"シー'、ジャー'、ワン'、シー'。\"}", &mut speak)?;
    if speak.calls != 7 || speak.last.as_deref() != Some("シー'ジャー'ワン'シー'。") {
        return Err("dense顿号 should collapse".into());
    }
    speak_execute("{\"koe\":\"ラン・イーゴ。\"}", &mut speak)?;
    if speak.calls != 8 || speak.last.as_deref() != Some("ラン、イーゴ。") {
        return Err("middle dot should become pause".into());
    }
    speak_execute("{\"koe\":\"ジュシィーティン。\"}", &mut speak)?;
    if speak.calls != 9 || speak.last.as_deref() != Some("ジュシーティン。") {
        return Err("unknown small kana should drop".into());
    }
    let long = "ニーハオ。".repeat(12);
    speak_execute(&format!("{{\"koe\":\"{long}\"}}"), &mut speak)?;
    if speak.calls <= 9 {
        return Err("long koe should split by punctuation".into());
    }
    if speak
        .last
        .as_ref()
        .is_none_or(|koe| koe.len() > crate::config::live::max_koe_bytes())
    {
        return Err("split chunk exceeds max koe bytes".into());
    }
    for bad in [
        "{\"koe\":\"\"}",
        "{\"koe\":\"今日は\"}",
        "{\"koe\":\"fumo。\"}",
        "{\"koe\":\"ヷ。\"}",
        "{\"koe\":\"こんにち",
    ] {
        let before = speak.calls;
        if speak_execute(bad, &mut speak).is_ok() {
            return Err(format!("bad speak accepted: {bad}"));
        }
        if speak.calls != before {
            return Err("bad speak caused side effect".into());
        }
    }
    Ok(())
}

pub fn check_stream_speak() -> Result<(), String> {
    let mut collect = StreamCollect::new();
    if !collect.spoken_text().is_empty() {
        return Err("spoken text should start empty".into());
    }
    collect.push(ChatEvent::TextDelta("你好。".into()));
    if collect.spoken_text() != "你好。" {
        return Err("spoken text missing".into());
    }
    collect.push(ChatEvent::ToolDelta {
        index: 0,
        id: "call_a".into(),
        name: "speak".into(),
        arguments: "{\"koe\":\"こん".into(),
    });
    if !collect.take_ready_speak().is_empty() {
        return Err("partial speak submitted".into());
    }
    collect.push(ChatEvent::ToolDelta {
        index: 0,
        id: String::new(),
        name: String::new(),
        arguments: "{\"koe\":\"こんにちは。\"}".into(),
    });
    let ready = collect.take_ready_speak();
    if ready.len() != 1 || ready[0].id != "call_a" {
        return Err("complete speak json should be ready".into());
    }
    collect.push(ChatEvent::ToolDelta {
        index: 1,
        id: "call_b".into(),
        name: "speak".into(),
        arguments: "{\"koe\":\"わたしわ。\"}".into(),
    });
    let ready = collect.take_ready_speak();
    if ready.len() != 1 || ready[0].id != "call_b" {
        return Err("second speak not ready".into());
    }
    collect.push(ChatEvent::Finished {
        reason: "tool_calls".into(),
    });
    if !collect.take_ready_speak().is_empty() {
        return Err("speak submitted twice".into());
    }
    check_partial_speak()?;
    Ok(())
}

fn check_partial_speak() -> Result<(), String> {
    let mut collect = StreamCollect::new();
    collect.push(ChatEvent::TextDelta("你好。".into()));
    collect.push(ChatEvent::ToolDelta {
        index: 0,
        id: "call_p".into(),
        name: "speak".into(),
        arguments: "{\"koe\":\"ニーハオ'。ウォー".into(),
    });
    let flush = collect.peek_speak_flush();
    if flush.len() != 1 || flush[0].delta != "ニーハオ'。" || flush[0].json_complete {
        return Err("partial speak should flush first sentence".into());
    }
    collect.commit_speak_flush("call_p", flush[0].delta.len(), 1, false);
    collect.push(ChatEvent::ToolDelta {
        index: 0,
        id: String::new(),
        name: String::new(),
        arguments: "{\"koe\":\"ニーハオ'。ウォー'ザイティン。\"}".into(),
    });
    let flush = collect.peek_speak_flush();
    if flush.len() != 1 || flush[0].delta != "ウォー'ザイティン。" || !flush[0].json_complete
    {
        return Err("complete speak should flush remainder".into());
    }
    Ok(())
}
