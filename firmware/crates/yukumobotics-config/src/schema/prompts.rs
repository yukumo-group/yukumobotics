//! 角色提示和运行时工具 prompt 覆盖。出厂工具文本从已注册模块收集。

use serde::{Deserialize, Serialize};

pub const ROLE: &str = "你是fumo。";

pub const MAX_PROMPT: usize = 4096;
pub const MAX_TOOL_PROMPT: usize = 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PromptsRuntime {
    #[serde(default = "default_role")]
    pub role: String,
    #[serde(default = "default_speak")]
    pub speak: String,
    #[serde(default = "default_set_led")]
    pub set_led: String,
    #[serde(default = "default_pose")]
    pub pose: String,
    #[serde(default = "default_animation")]
    pub animation: String,
    #[serde(default, skip_serializing)]
    pub context: String,
}

pub fn defaults() -> PromptsRuntime {
    PromptsRuntime {
        role: ROLE.to_string(),
        speak: factory("speak"),
        set_led: factory("set_led"),
        pose: factory("pose"),
        animation: factory("animation"),
        context: String::new(),
    }
}

pub fn normalize(prompts: &mut PromptsRuntime, legacy_prompt: &str) {
    if prompts.role.trim().is_empty() {
        prompts.role = if is_legacy_mixed(legacy_prompt) {
            ROLE.to_string()
        } else if !legacy_prompt.trim().is_empty() {
            legacy_prompt.to_string()
        } else {
            ROLE.to_string()
        };
    }
    if prompts.speak.trim().is_empty() {
        prompts.speak = factory("speak");
    } else if !prompts.context.trim().is_empty() && !prompts.speak.contains("用户听不到纯文本")
    {
        let merged = format!("{}\n{}", prompts.speak.trim(), prompts.context.trim());
        if merged.len() <= MAX_PROMPT {
            prompts.speak = merged;
        }
    }
    if prompts.set_led.trim().is_empty() {
        prompts.set_led = factory("set_led");
    }
    if prompts.pose.trim().is_empty() {
        prompts.pose = factory("pose");
    }
    if prompts.animation.trim().is_empty() {
        prompts.animation = factory("animation");
    }
    prompts.context.clear();
}

pub fn factory(id: &str) -> String {
    for decl in crate::module_decls() {
        for prompt in decl.prompts {
            if prompt.id == id {
                return prompt.text.to_string();
            }
        }
    }
    String::new()
}

fn is_legacy_mixed(prompt: &str) -> bool {
    prompt.contains("再调用 speak") || prompt.contains("调用 set_led")
}

fn default_role() -> String {
    ROLE.to_string()
}
fn default_speak() -> String {
    factory("speak")
}
fn default_set_led() -> String {
    factory("set_led")
}
fn default_pose() -> String {
    factory("pose")
}
fn default_animation() -> String {
    factory("animation")
}
