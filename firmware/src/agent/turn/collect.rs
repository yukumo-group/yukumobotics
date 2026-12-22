//! 工具优先：暂存文本增量，按调用索引拼出完整 tool_calls。

use crate::agent::message::ToolCall;
use crate::agent::tools::SPEAK;
use crate::cloud::deepseek::ChatEvent;

#[derive(Default)]
struct CallAcc {
    id: String,
    name: String,
    arguments: String,
    submitted: bool,
}

pub struct StreamCollect {
    text: String,
    tools: Vec<CallAcc>,
    finish_reason: Option<String>,
}

pub struct CollectedTurn {
    pub text: String,
    pub tool_calls: Vec<ToolCall>,
    pub finish_reason: String,
}

impl StreamCollect {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            tools: Vec::new(),
            finish_reason: None,
        }
    }
}

impl Default for StreamCollect {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamCollect {
    pub fn push(&mut self, event: ChatEvent) {
        match event {
            ChatEvent::TextDelta(delta) => self.text.push_str(&delta),
            ChatEvent::ToolDelta {
                index,
                id,
                name,
                arguments,
            } => self.store_tool(index, id, name, arguments),
            ChatEvent::Finished { reason } => self.finish_reason = Some(reason),
        }
    }

    pub fn take_ready_speak(&mut self) -> Vec<ToolCall> {
        let last = self.tools.len().saturating_sub(1);
        let finished = self.finish_reason.is_some();
        let mut ready = Vec::new();
        for (index, acc) in self.tools.iter_mut().enumerate() {
            if acc.submitted || acc.name != SPEAK {
                continue;
            }
            let complete = finished || index < last;
            if !complete || acc.id.is_empty() || acc.name.is_empty() {
                continue;
            }
            if serde_json::from_str::<serde_json::Value>(&acc.arguments).is_err() {
                continue;
            }
            acc.submitted = true;
            ready.push(ToolCall::new(
                acc.id.clone(),
                acc.name.clone(),
                acc.arguments.clone(),
            ));
        }
        ready
    }

    pub fn finish(self) -> Result<CollectedTurn, String> {
        let Some(reason) = self.finish_reason else {
            return Err("missing finish_reason".into());
        };
        let mut tool_calls = Vec::new();
        for (index, acc) in self.tools.into_iter().enumerate() {
            if acc.id.is_empty() && acc.name.is_empty() && acc.arguments.is_empty() {
                continue;
            }
            if acc.id.is_empty() || acc.name.is_empty() {
                return Err(format!("incomplete tool call {index}"));
            }
            if serde_json::from_str::<serde_json::Value>(&acc.arguments).is_err() {
                return Err("incomplete tool arguments".into());
            }
            tool_calls.push(ToolCall::new(acc.id, acc.name, acc.arguments));
        }
        if !tool_calls.is_empty() && reason != "tool_calls" && reason != "stop" {
            return Err(format!("unexpected finish_reason {reason}"));
        }
        Ok(CollectedTurn {
            text: self.text,
            tool_calls,
            finish_reason: reason,
        })
    }

    fn store_tool(&mut self, index: u32, id: String, name: String, arguments: String) {
        let slot = index as usize;
        if self.tools.len() <= slot {
            self.tools.resize_with(slot + 1, CallAcc::default);
        }
        let acc = &mut self.tools[slot];
        if !id.is_empty() {
            acc.id = id;
        }
        if !name.is_empty() {
            acc.name = name;
        }
        acc.arguments = arguments;
    }
}
