//! 按工具 JSON Schema 校验参数对象、必填字段、类型和范围。

use serde_json::Value;

use crate::config::agent;

pub fn validate(schema: &Value, arguments: &str) -> Result<Value, String> {
    validate_limited(schema, arguments, agent::MAX_ARG_BYTES)
}

pub fn validate_limited(
    schema: &Value,
    arguments: &str,
    max_bytes: usize,
) -> Result<Value, String> {
    if arguments.len() > max_bytes {
        return Err("arguments too large".into());
    }
    let value: Value =
        serde_json::from_str(arguments).map_err(|_| "arguments json incomplete".to_string())?;
    let Some(object) = value.as_object() else {
        return Err("arguments must be an object".into());
    };
    if schema.get("additionalProperties") == Some(&Value::Bool(false))
        && let Some(properties) = schema.get("properties").and_then(Value::as_object)
    {
        for key in object.keys() {
            if !properties.contains_key(key) {
                return Err(format!("unknown field {key}"));
            }
        }
    }
    if let Some(required) = schema.get("required").and_then(Value::as_array) {
        for field in required {
            let Some(name) = field.as_str() else {
                continue;
            };
            if !object.contains_key(name) {
                return Err(format!("missing field {name}"));
            }
        }
    }
    if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
        for (name, spec) in properties {
            if let Some(field) = object.get(name) {
                check_field(name, spec, field)?;
            }
        }
    }
    Ok(value)
}

fn check_field(name: &str, spec: &Value, field: &Value) -> Result<(), String> {
    match spec.get("type").and_then(Value::as_str) {
        Some("integer") => {
            let Some(number) = field.as_i64().or_else(|| field.as_u64().map(|n| n as i64)) else {
                return Err(format!("{name} must be an integer"));
            };
            if let Some(min) = spec.get("minimum").and_then(Value::as_i64)
                && number < min
            {
                return Err(format!("{name} below minimum"));
            }
            if let Some(max) = spec.get("maximum").and_then(Value::as_i64)
                && number > max
            {
                return Err(format!("{name} above maximum"));
            }
            Ok(())
        }
        Some("string") => {
            let Some(text) = field.as_str() else {
                return Err(format!("{name} must be a string"));
            };
            if let Some(max) = spec.get("maxLength").and_then(Value::as_u64)
                && text.len() as u64 > max
            {
                return Err(format!("{name} too long"));
            }
            Ok(())
        }
        Some("object") | None => Ok(()),
        Some(other) => Err(format!("{name} unsupported type {other}")),
    }
}
