//! DeepSeek 流式对话 Provider。密钥由本模块声明，运行时可由装配根覆盖。

mod deepseek;

use std::sync::{Mutex, OnceLock};

use yukumobotics_core::{ConfigField, EnvKey, ModuleDecl, ModuleRole};

pub use deepseek::{DeepseekClient, DeepseekConfig, stream_chat};
pub use yukumobotics_core::{ChatDecoder, ChatEvent, ToolSpec};

static API_KEY: OnceLock<Mutex<String>> = OnceLock::new();

pub const DECL: ModuleDecl = ModuleDecl::new("deepseek", ModuleRole::Llm)
    .with_sections(&["deepseek"])
    .with_fields(&[
        ConfigField {
            path: "deepseek.model",
            title: "模型",
            hint: "Chat Completions 模型名",
        },
        ConfigField {
            path: "deepseek.timeout_ms",
            title: "超时",
            hint: "整轮 HTTP 超时，单位毫秒",
        },
    ])
    .with_env_keys(&[EnvKey {
        name: "DEEPSEEK_API_KEY",
        required: true,
    }]);

pub fn set_api_key(key: String) {
    let slot = API_KEY.get_or_init(|| Mutex::new(compiled_api_key()));
    if let Ok(mut current) = slot.lock() {
        *current = key;
    }
}

pub fn api_key() -> String {
    API_KEY
        .get_or_init(|| Mutex::new(compiled_api_key()))
        .lock()
        .map(|key| key.clone())
        .unwrap_or_else(|_| compiled_api_key())
}

fn compiled_api_key() -> String {
    env!("DEEPSEEK_API_KEY").to_string()
}

#[allow(dead_code)] // Each consumer uses a subset of the generated tuning tables.
pub(crate) mod tuning {
    include!(concat!(env!("OUT_DIR"), "/tuning.rs"));
}

pub mod settings;
