//! 按工具 JSON Schema 校验参数对象、必填字段、类型和范围。

use serde_json::Value;

pub fn validate(schema: &Value, arguments: &str) -> Result<Value, String> {
    validate_limited(
        schema,
        arguments,
        crate::config::snapshot().agent.max_arg_bytes,
    )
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
    check_value("arguments", schema, &value)?;
    Ok(value)
}

fn check_value(name: &str, spec: &Value, field: &Value) -> Result<(), String> {
    match spec.get("type").and_then(Value::as_str) {
        Some("integer") => check_integer(name, spec, field),
        Some("string") => check_string(name, spec, field),
        Some("object") | None => check_object(name, spec, field),
        Some("array") => check_array(name, spec, field),
        Some(other) => Err(format!("{name} unsupported type {other}")),
    }
}

fn check_integer(name: &str, spec: &Value, field: &Value) -> Result<(), String> {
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

fn check_string(name: &str, spec: &Value, field: &Value) -> Result<(), String> {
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

fn check_object(name: &str, schema: &Value, field: &Value) -> Result<(), String> {
    let Some(object) = field.as_object() else {
        return Err(format!("{name} must be an object"));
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
        for required_field in required {
            let Some(field_name) = required_field.as_str() else {
                continue;
            };
            if !object.contains_key(field_name) {
                return Err(format!("missing field {field_name}"));
            }
        }
    }
    if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
        for (field_name, field_spec) in properties {
            if let Some(child) = object.get(field_name) {
                check_value(field_name, field_spec, child)?;
            }
        }
    }
    Ok(())
}

fn check_array(name: &str, spec: &Value, field: &Value) -> Result<(), String> {
    let Some(items) = field.as_array() else {
        return Err(format!("{name} must be an array"));
    };
    if let Some(min) = spec.get("minItems").and_then(Value::as_u64)
        && (items.len() as u64) < min
    {
        return Err(format!("{name} too short"));
    }
    if let Some(max) = spec.get("maxItems").and_then(Value::as_u64)
        && (items.len() as u64) > max
    {
        return Err(format!("{name} too long"));
    }
    if let Some(item_spec) = spec.get("items") {
        for (index, item) in items.iter().enumerate() {
            check_value(&format!("{name}[{index}]"), item_spec, item)?;
        }
    }
    Ok(())
}
