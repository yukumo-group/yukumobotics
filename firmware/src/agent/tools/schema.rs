//! 工具参数校验。实现位于 [`crate::core`]。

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
    crate::core::schema::validate_limited(schema, arguments, max_bytes)
}
