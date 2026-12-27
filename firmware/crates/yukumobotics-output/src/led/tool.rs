//! 本地 set_led：只接受 r/g/b，通过 LedSink 写灯。

use serde_json::{Value, json};

pub const NAME: &str = "set_led";

pub trait LedSink {
    fn set_rgb(&mut self, r: u8, g: u8, b: u8) -> Result<(), String>;
}

pub fn parameters() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["r", "g", "b"],
        "properties": {
            "r": { "type": "integer", "minimum": 0, "maximum": 255 },
            "g": { "type": "integer", "minimum": 0, "maximum": 255 },
            "b": { "type": "integer", "minimum": 0, "maximum": 255 }
        }
    })
}

pub fn execute(arguments: &str, led: &mut dyn LedSink) -> Result<String, String> {
    let value = yukumobotics_core::schema::validate_limited(
        &parameters(),
        arguments,
        yukumobotics_config::snapshot().agent.max_arg_bytes,
    )?;
    let r = channel(&value, "r")?;
    let g = channel(&value, "g")?;
    let b = channel(&value, "b")?;
    led.set_rgb(r, g, b)?;
    Ok(format!("已设置 r={r} g={g} b={b}"))
}

fn channel(value: &Value, name: &str) -> Result<u8, String> {
    value
        .get(name)
        .and_then(Value::as_u64)
        .and_then(|n| u8::try_from(n).ok())
        .ok_or_else(|| format!("{name} out of range"))
}
