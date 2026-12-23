//! 从流式 speak 参数里取出尚未入队的完整假名。

use super::collect::StreamCollect;
use super::speak_stream;
use crate::agent::tools::SPEAK;

pub struct SpeakFlush {
    pub id: String,
    pub arguments: String,
    pub delta: String,
    pub json_complete: bool,
    pub queued_chunks: u32,
}

impl StreamCollect {
    pub fn peek_speak_flush(&self) -> Vec<SpeakFlush> {
        let mut ready = Vec::new();
        for acc in &self.tools {
            if acc.submitted || acc.name != SPEAK || acc.id.is_empty() {
                continue;
            }
            let Some(parsed) = speak_stream::decode_koe(&acc.arguments) else {
                continue;
            };
            let prefix = speak_stream::ready_prefix(&parsed.text, parsed.complete);
            if prefix.len() < acc.submitted_koe || !prefix.is_char_boundary(acc.submitted_koe) {
                continue;
            }
            let delta = prefix[acc.submitted_koe..].to_string();
            if delta.is_empty() && !parsed.complete {
                continue;
            }
            ready.push(SpeakFlush {
                id: acc.id.clone(),
                arguments: acc.arguments.clone(),
                delta,
                json_complete: parsed.complete
                    && serde_json::from_str::<serde_json::Value>(&acc.arguments).is_ok(),
                queued_chunks: acc.queued_chunks,
            });
        }
        ready
    }

    pub fn commit_speak_flush(&mut self, id: &str, delta_len: usize, chunks: u32, complete: bool) {
        let Some(acc) = self.tools.iter_mut().find(|acc| acc.id == id) else {
            return;
        };
        acc.submitted_koe = acc.submitted_koe.saturating_add(delta_len);
        acc.queued_chunks = acc.queued_chunks.saturating_add(chunks);
        if complete {
            acc.submitted = true;
        }
    }

    pub fn queued_speak_chunks(&self, id: &str) -> u32 {
        self.tools
            .iter()
            .find(|acc| acc.id == id)
            .map(|acc| acc.queued_chunks)
            .unwrap_or(0)
    }
}
