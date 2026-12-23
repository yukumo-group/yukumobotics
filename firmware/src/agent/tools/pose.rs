//! 本地 pose：按轴名设置一组脉宽。

use serde_json::{Value, json};

use super::schema;

pub const NAME: &str = "pose";
pub const DESCRIPTION: &str =
    "设置一个或多个舵机的当前姿态。axes 里每项是轴名称和脉宽 µs。轴名必须是配置里的 unique 名称。";
pub const MAX_ARG_BYTES: usize = 2048;

pub trait ServoSink {
    fn pose(&mut self, axes: &[(String, u32)]) -> Result<(), String>;
    fn animate(&mut self, frames: &[crate::motion::Keyframe]) -> Result<(), String>;
}

pub fn parameters() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["axes"],
        "properties": {
            "axes": {
                "type": "array",
                "minItems": 1,
                "maxItems": 16,
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["axis", "us"],
                    "properties": {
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
    let axes = parse_axes(&value)?;
    servo.pose(&axes)?;
    Ok(format!("已设置{}轴姿态", axes.len()))
}

fn parse_axes(value: &Value) -> Result<Vec<(String, u32)>, String> {
    let items = value
        .get("axes")
        .and_then(Value::as_array)
        .ok_or_else(|| "axes must be an array".to_string())?;
    let mut out = Vec::new();
    for item in items {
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
        out.push((axis, us));
    }
    Ok(out)
}
