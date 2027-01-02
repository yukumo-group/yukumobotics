//! 本地 speak：按当前合成后端校验参数后交给合成队列。

mod chunk;
mod stream;

use serde_json::{Value, json};

pub use chunk::prepare_chunks;
pub use stream::{PartialSpeak, decode as decode_stream, ready_prefix};

pub const NAME: &str = "speak";
pub const MAX_NUDGES: u32 = 3;

const CONTINUE_AQTK: &str = "\
刚才已经写出要播报的原文，但没有 speak。不要重复那段原文，直接调用 speak，中文把同一段原文写入 koe，其他语言用对应的假名。";
const CONTINUE_DOUBAO: &str = "\
刚才已经写出要播报的原文，但没有 speak。不要重复那段原文，直接调用 speak，把同一段话写入 text。";
const TEXT_FIRST_AQTK: &str = "\
刚才调用了 speak，但没有先写出要播报的原文。请先在助手正文输出要说的完整内容，再调用 speak，koe 必须对应这段原文。";
const TEXT_FIRST_DOUBAO: &str = "\
刚才调用了 speak，但没有先写出要播报的原文。请先在助手正文输出要说的完整内容，再调用 speak，text 必须对应这段原文。";

pub fn continue_prompt() -> &'static str {
    if crate::settings::TTS.get().backend == "doubao" {
        CONTINUE_DOUBAO
    } else {
        CONTINUE_AQTK
    }
}

pub fn text_first_prompt() -> &'static str {
    if crate::settings::TTS.get().backend == "doubao" {
        TEXT_FIRST_DOUBAO
    } else {
        TEXT_FIRST_AQTK
    }
}

pub fn prompt() -> String {
    let saved = crate::settings::PROMPTS.get().speak;
    let stale_local = saved.contains("不要调用 speak") || saved.contains("本地会把正文转成语音");
    if crate::settings::TTS.get().backend == "doubao"
        && (saved == crate::aqtk::SPEAK || saved.contains("音译假名") || stale_local)
    {
        crate::doubao::SPEAK_TEXT.to_string()
    } else if stale_local || saved == crate::aqtk::LEGACY_SPEAK {
        crate::aqtk::SPEAK.to_string()
    } else {
        saved
    }
}

pub trait SpeakSink {
    fn enqueue_koe(&mut self, koe: &str) -> Result<(), String>;
}

pub fn is_break(ch: char) -> bool {
    matches!(
        ch,
        '，' | '；' | '、' | '。' | '？' | '！' | ',' | '.' | '?' | '!' | '/' | ';' | '+' | '@'
    )
}

pub fn parameters() -> Value {
    if crate::settings::TTS.get().backend == "doubao" {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["text"],
            "properties": {
                "text": {
                    "type": "string",
                    "maxLength": crate::settings::SPEECH.get().max_speak_arg_bytes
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
                    "maxLength": crate::settings::SPEECH.get().max_speak_arg_bytes
                }
            }
        })
    }
}

pub fn execute(arguments: &str, speak: &mut dyn SpeakSink) -> Result<String, String> {
    let value = yukumobotics_core::schema::validate_limited(
        &parameters(),
        arguments,
        crate::settings::SPEECH.get().max_speak_arg_bytes,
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
    if crate::settings::TTS.get().backend == "doubao" {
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
