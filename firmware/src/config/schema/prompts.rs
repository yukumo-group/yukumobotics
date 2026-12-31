//! 角色提示和运行时工具 prompt 覆盖。出厂工具文本从已注册模块收集。

pub use yukumobotics_core::settings::PromptsRuntime;

pub const ROLE: &str = "你是fumo。";

pub const MAX_PROMPT: usize = 4096;
pub const MAX_TOOL_PROMPT: usize = 1024;

pub fn defaults() -> PromptsRuntime {
    PromptsRuntime {
        role: ROLE.to_string(),
        speak: factory("speak"),
        set_led: factory("set_led"),
        pose: factory("pose"),
        animation: factory("animation"),
    }
}

pub fn factory(id: &str) -> String {
    for decl in crate::config::module_decls() {
        for prompt in decl.prompts {
            if prompt.id == id {
                return prompt.text.to_string();
            }
        }
    }
    String::new()
}

pub fn fill_empty(prompts: &mut PromptsRuntime) {
    if prompts.role.trim().is_empty() {
        prompts.role = ROLE.to_string();
    }
    for (name, text) in [
        ("speak", &mut prompts.speak),
        ("set_led", &mut prompts.set_led),
        ("pose", &mut prompts.pose),
        ("animation", &mut prompts.animation),
    ] {
        if text.trim().is_empty() {
            *text = factory(name);
        }
    }
}
