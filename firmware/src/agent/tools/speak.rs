//! 本地 speak：校验 koe 后交给合成队列。

use serde_json::{Value, json};

use super::schema;
use crate::agent::koe_spec;
use crate::tts::koe_chunk;

pub const NAME: &str = "speak";
pub const DESCRIPTION: &str = koe_spec::TOOL_DESCRIPTION;

pub trait SpeakSink {
    fn enqueue_koe(&mut self, koe: &str) -> Result<(), String>;
}

pub fn parameters() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["koe"],
        "properties": {
            "koe": {
                "type": "string",
                "maxLength": crate::config::live::max_speak_arg_bytes()
            }
        }
    })
}

pub fn execute(arguments: &str, speak: &mut dyn SpeakSink) -> Result<String, String> {
    let value = schema::validate_limited(
        &parameters(),
        arguments,
        crate::config::live::max_speak_arg_bytes(),
    )?;
    let koe = value
        .get("koe")
        .and_then(Value::as_str)
        .ok_or_else(|| "koe must be a string".to_string())?;
    let chunks = koe_chunk::prepare_chunks(koe)?;
    for chunk in &chunks {
        speak.enqueue_koe(chunk)?;
    }
    if chunks.len() == 1 {
        Ok("已播报。没有新内容就结束本轮，不要再 speak。".into())
    } else {
        Ok(format!(
            "已播报{}块。没有新内容就结束本轮，不要再 speak。",
            chunks.len()
        ))
    }
}
