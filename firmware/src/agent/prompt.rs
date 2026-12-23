//! 组装系统提示：角色设定加上口播和 set_led 工具 prompt。

use crate::config::snapshot;

pub fn system_prompt() -> String {
    let cfg = snapshot();
    format!(
        "{}\n\n{}\n\n{}",
        cfg.prompts.role, cfg.prompts.speak, cfg.prompts.set_led
    )
}
