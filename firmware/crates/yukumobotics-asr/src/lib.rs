//! 豆包 ASR Provider。密钥由本模块声明，运行时可由装配根覆盖。

mod doubao;

use std::io::{self, Write};
use std::sync::{Mutex, OnceLock};

use yukumobotics_core::{AsrProvider, CancelToken, ConfigField, EnvKey, ModuleDecl, ModuleRole};

pub use doubao::{AsrSession, transcribe_and_print};

static API_KEY: OnceLock<Mutex<String>> = OnceLock::new();

pub const DECL: ModuleDecl = ModuleDecl::new("doubao-asr", ModuleRole::Asr)
    .with_sections(&["asr"])
    .with_fields(&[
        ConfigField {
            path: "asr.connect_timeout_ms",
            title: "连接超时",
            hint: "WebSocket 连接超时，单位毫秒",
        },
        ConfigField {
            path: "asr.result_timeout_ms",
            title: "结果超时",
            hint: "等待最终转写的超时，单位毫秒",
        },
    ])
    .with_env_keys(&[EnvKey {
        name: "VOICE_API_KEY",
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
    env!("VOICE_API_KEY").to_string()
}

pub(crate) fn print_progress(text: &str) {
    if text.is_empty() {
        return;
    }
    println!("{text}");
    let _ = io::stdout().flush();
}

pub struct DoubaoAsr;

impl AsrProvider for DoubaoAsr {
    fn transcribe_pcm(&mut self, pcm: &[i16], cancel: &CancelToken) -> Result<String, String> {
        cancel.check()?;
        transcribe_and_print(pcm)
    }
}

#[allow(dead_code)] // Each consumer uses a subset of the generated tuning tables.
pub(crate) mod tuning {
    include!(concat!(env!("OUT_DIR"), "/tuning.rs"));
}

pub mod settings;
