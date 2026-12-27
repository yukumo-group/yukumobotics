//! 流式收取一轮回复。先收到要播报的原文，speak 假名按完整句子立刻入队。

use std::collections::BTreeMap;

use log::{info, warn};

use super::collect::{CollectedTurn, StreamCollect};
use crate::agent::cancel::CancelToken;
use crate::agent::history::History;
use crate::agent::message::Message;
use crate::agent::tools::{SPEAK, SpeakSink, ToolRegistry};
use crate::agent::turn::limits::TurnLimits;
use crate::cloud::serial;
use crate::core::{LlmProvider, ToolSpec};

pub struct StreamOutcome {
    pub collected: CollectedTurn,
    pub early: BTreeMap<String, String>,
    pub text_printed: bool,
}

pub struct StreamSinks<'a> {
    pub registry: &'a ToolRegistry,
    pub speak: &'a mut dyn SpeakSink,
    pub already_printed: &'a str,
}

pub fn stream_once(
    llm: &mut dyn LlmProvider,
    history: &History,
    specs: &[ToolSpec],
    cancel: &CancelToken,
    extra_user: Option<&str>,
    sinks: &mut StreamSinks<'_>,
) -> Result<StreamOutcome, String> {
    let mut messages = history.request_messages();
    if let Some(text) = extra_user {
        messages.push(Message::user(text));
    }
    let mut collect = StreamCollect::new();
    let mut early = BTreeMap::new();
    let mut early_error = None;
    let stream_result = llm.stream_chat(&messages, specs, cancel, &mut |event| {
        collect.push(event);
        print_ready_text(&mut collect, sinks.already_printed);
        if early_error.is_some() {
            return;
        }
        if let Err(err) = cancel.check() {
            early_error = Some(err);
            return;
        }
        if collect.spoken_text().trim().is_empty() {
            return;
        }
        flush_ready_speak(&mut collect, sinks, &mut early);
    });
    print_ready_text(&mut collect, sinks.already_printed);
    let text_printed = collect.text_printed();
    stream_result?;
    if let Some(err) = early_error {
        return Err(err);
    }
    Ok(StreamOutcome {
        collected: collect.finish()?,
        early,
        text_printed,
    })
}

fn print_ready_text(collect: &mut StreamCollect, already_printed: &str) {
    if !collect.text_ready_to_print() {
        return;
    }
    let text = collect.spoken_text().trim();
    if text != already_printed {
        for line in text.lines() {
            let line = line.trim();
            if !line.is_empty() {
                serial::print_final("llm", line);
            }
        }
    }
    collect.mark_text_printed();
}

fn flush_ready_speak(
    collect: &mut StreamCollect,
    sinks: &mut StreamSinks<'_>,
    early: &mut BTreeMap<String, String>,
) {
    for flush in collect.peek_speak_flush() {
        if !flush.delta.is_empty() {
            match enqueue_speak_delta(sinks.speak, &flush.delta) {
                Ok(chunks) => {
                    collect.commit_speak_flush(&flush.id, flush.delta.len(), chunks, false);
                }
                Err(err) if !flush.json_complete => {
                    warn!("speak partial: {err}");
                    continue;
                }
                Err(err) => {
                    warn!("tool reject speak: {err}");
                    let result = TurnLimits::new().clip_result(format!("失败: {err}"));
                    info!("tool: speak -> {result}");
                    early.insert(flush.id.clone(), result);
                    collect.commit_speak_flush(&flush.id, 0, 0, true);
                    continue;
                }
            }
        }
        if !flush.json_complete {
            continue;
        }
        if sinks.registry.validate(SPEAK, &flush.arguments).is_err() {
            continue;
        }
        let result = speak_result(collect.queued_speak_chunks(&flush.id));
        info!("tool: speak -> {result}");
        early.insert(flush.id.clone(), result);
        collect.commit_speak_flush(&flush.id, 0, 0, true);
    }
}

fn enqueue_speak_delta(speak: &mut dyn SpeakSink, delta: &str) -> Result<u32, String> {
    let chunks = crate::tts::koe_chunk::prepare_chunks(delta)?;
    let count = chunks.len() as u32;
    for chunk in chunks {
        speak.enqueue_koe(&chunk)?;
    }
    Ok(count)
}

fn speak_result(chunks: u32) -> String {
    if chunks <= 1 {
        "已播报。没有新内容就结束本轮，不要再 speak。".into()
    } else {
        format!("已播报{chunks}块。没有新内容就结束本轮，不要再 speak。")
    }
}
