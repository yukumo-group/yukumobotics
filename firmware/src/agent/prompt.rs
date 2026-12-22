//! 组装系统提示：对话规则加上 koe_spec 中的口播与音声記号要求。

use super::koe_spec;
use crate::config::deepseek;

pub fn system_prompt() -> String {
    format!("{}\n\n{}", deepseek::PROMPT, koe_spec::TEXT)
}
