//! 工具回合：先收要播报的原文，speak 假名按句立刻合成。成功播报后结束本轮，不再二次请求模型。

use std::collections::BTreeMap;

use log::{info, warn};

use super::history::History;
use super::tools::{LedSink, ServoSink, SpeakSink, ToolRegistry};
use crate::serial;
use yukumobotics_core::LlmProvider;
use yukumobotics_core::{CancelToken, Message};

mod collect;
mod collect_flush;
pub(crate) mod limits;
mod stream;

pub use collect::{CollectedTurn, StreamCollect};

pub fn run_turn(
    llm: &mut dyn LlmProvider,
    history: &mut History,
    registry: &ToolRegistry,
    led: &mut dyn LedSink,
    speak: &mut dyn SpeakSink,
    servo: &mut dyn ServoSink,
    cancel: &CancelToken,
) -> Result<String, String> {
    let specs = registry.specs();
    let mut limits = limits::TurnLimits::new();
    let mut executed: BTreeMap<String, String> = BTreeMap::new();
    let mut nudges = 0u32;
    let mut extra_user = None;
    let mut last_reply = String::new();
    let mut spoke = false;
    let mut speak_rounds = 0u32;

    loop {
        cancel.check()?;
        limits.check_time()?;
        let outcome = stream::stream_once(
            llm,
            history,
            &specs,
            cancel,
            extra_user.take(),
            &mut stream::StreamSinks {
                registry,
                speak,
                already_printed: &last_reply,
            },
        )?;
        executed.extend(outcome.early);
        let collected = outcome.collected;
        let line = collected.text.trim().to_string();
        if !line.is_empty() {
            if !outcome.text_printed && line != last_reply {
                print_lines(&line);
            }
            last_reply = line.clone();
        }
        if collected.tool_calls.is_empty() {
            if !line.is_empty() {
                history.push(Message::assistant_text(line.clone()));
            }
            if !spoke && nudges < yukumobotics_tts::speak::MAX_NUDGES {
                nudges = nudges.saturating_add(1);
                info!("speak nudge {nudges}");
                extra_user = Some(yukumobotics_tts::speak::continue_prompt());
                continue;
            }
            if spoke {
                return Ok(last_reply);
            }
            return Err("speak required".into());
        }

        let speaking = collected
            .tool_calls
            .iter()
            .any(|call| call.function.name == crate::tools::SPEAK);
        if speaking && line.is_empty() && nudges < yukumobotics_tts::speak::MAX_NUDGES {
            nudges = nudges.saturating_add(1);
            info!("speak text nudge {nudges}");
            extra_user = Some(yukumobotics_tts::speak::text_first_prompt());
            continue;
        }

        validate_all(registry, &collected)?;
        if speaking && speak_rounds >= yukumobotics_config::snapshot().agent.max_speak_rounds {
            info!("speak rounds reached, stop turn");
            history.push(Message::assistant_turn(
                if line.is_empty() { None } else { Some(line) },
                collected.tool_calls.clone(),
            ));
            for call in &collected.tool_calls {
                history.push(Message::tool(
                    call.id.clone(),
                    "已播报。本轮结束。".to_string(),
                ));
            }
            return Ok(last_reply);
        }
        history.push(Message::assistant_turn(
            if line.is_empty() { None } else { Some(line) },
            collected.tool_calls.clone(),
        ));
        for call in &collected.tool_calls {
            cancel.check()?;
            limits.note_calls(1)?;
            let already = executed.contains_key(&call.id);
            let result = match executed.get(&call.id) {
                Some(done) => done.clone(),
                None => run_one(registry, call, led, speak, servo, &mut executed),
            };
            if !already {
                info!("tool: {} -> {result}", call.function.name);
            }
            if call.function.name == crate::tools::SPEAK && !result.starts_with("失败:") {
                spoke = true;
            }
            history.push(Message::tool(call.id.clone(), result));
        }
        if speaking {
            speak_rounds = speak_rounds.saturating_add(1);
        }
        if spoke {
            return Ok(last_reply);
        }
    }
}

fn run_one(
    registry: &ToolRegistry,
    call: &yukumobotics_core::ToolCall,
    led: &mut dyn LedSink,
    speak: &mut dyn SpeakSink,
    servo: &mut dyn ServoSink,
    executed: &mut BTreeMap<String, String>,
) -> String {
    let raw = match registry.execute(
        &call.function.name,
        &call.function.arguments,
        led,
        speak,
        servo,
    ) {
        Ok(text) => text,
        Err(err) => format!("失败: {err}"),
    };
    let clipped = limits::TurnLimits::new().clip_result(raw);
    executed.insert(call.id.clone(), clipped.clone());
    clipped
}

fn print_lines(text: &str) {
    for line in text.lines() {
        let line = line.trim();
        if !line.is_empty() {
            serial::print_final("llm", line);
        }
    }
}

fn validate_all(registry: &ToolRegistry, collected: &CollectedTurn) -> Result<(), String> {
    for call in &collected.tool_calls {
        if let Err(err) = registry.validate(&call.function.name, &call.function.arguments) {
            warn!("tool reject {}: {err}", call.function.name);
            return Err(err);
        }
    }
    Ok(())
}
