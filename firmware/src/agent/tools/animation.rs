//! 本地 animation：提交关键帧列表，由动画线程播放。

use serde_json::{Value, json};

use super::pose::ServoSink;
use super::schema;
use crate::motion::Keyframe;

pub const NAME: &str = "animation";
pub const DESCRIPTION: &str = "播放一段姿势动画。keyframes 每项包含时间 t_ms、轴名称 axis 和脉宽 us。t_ms 从动画开始计，单位毫秒。";
pub const MAX_ARG_BYTES: usize = 8192;

pub fn parameters() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["keyframes"],
        "properties": {
            "keyframes": {
                "type": "array",
                "minItems": 1,
                "maxItems": 64,
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["t_ms", "axis", "us"],
                    "properties": {
                        "t_ms": { "type": "integer", "minimum": 0, "maximum": 60000 },
                        "axis": { "type": "string", "maxLength": 32 },
                        "us": { "type": "integer", "minimum": 0, "maximum": 20000 }
                    }
                }
            }
        }
    })
}

pub fn execute(arguments: &str, servo: &mut dyn ServoSink) -> Result<String, String> {
    let value = schema::validate_limited(&parameters(), arguments, MAX_ARG_BYTES)?;
    let frames = parse_frames(&value)?;
    servo.animate(&frames)?;
    Ok(format!("已开始播放{}个关键帧", frames.len()))
}

fn parse_frames(value: &Value) -> Result<Vec<Keyframe>, String> {
    let items = value
        .get("keyframes")
        .and_then(Value::as_array)
        .ok_or_else(|| "keyframes must be an array".to_string())?;
    let mut out = Vec::new();
    for item in items {
        let t_ms = item
            .get("t_ms")
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| "t_ms out of range".to_string())?;
        let axis = item
            .get("axis")
            .and_then(Value::as_str)
            .ok_or_else(|| "axis must be a string".to_string())?
            .to_string();
        let us = item
            .get("us")
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| "us out of range".to_string())?;
        out.push(Keyframe { t_ms, axis, us });
    }
    Ok(out)
}
