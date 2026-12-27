//! 本地 speak：按当前合成后端校验参数后交给合成队列。

mod chunk;

use serde_json::{Value, json};

pub use chunk::prepare_chunks;

pub const NAME: &str = "speak";

pub trait SpeakSink {
    fn enqueue_koe(&mut self, koe: &str) -> Result<(), String>;
}

pub fn parameters() -> Value {
    if yukumobotics_config::live::tts_doubao() {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["text"],
            "properties": {
                "text": {
                    "type": "string",
                    "maxLength": yukumobotics_config::live::max_speak_arg_bytes()
                }
            }
        })
    } else {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["koe"],
            "properties": {
                "koe": {
                    "type": "string",
                    "maxLength": yukumobotics_config::live::max_speak_arg_bytes()
                }
            }
        })
    }
}

pub fn execute(arguments: &str, speak: &mut dyn SpeakSink) -> Result<String, String> {
    let value = yukumobotics_core::schema::validate_limited(
        &parameters(),
        arguments,
        yukumobotics_config::live::max_speak_arg_bytes(),
    )?;
    let line = speak_line(&value)?;
    let chunks = prepare_chunks(line)?;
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

fn speak_line(value: &Value) -> Result<&str, String> {
    if yukumobotics_config::live::tts_doubao() {
        value
            .get("text")
            .and_then(Value::as_str)
            .ok_or_else(|| "text must be a string".to_string())
    } else {
        value
            .get("koe")
            .and_then(Value::as_str)
            .ok_or_else(|| "koe must be a string".to_string())
    }
}
