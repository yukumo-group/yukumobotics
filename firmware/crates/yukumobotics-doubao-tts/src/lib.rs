//! 豆包 TTS Provider。密钥由本模块声明，运行时可由装配根覆盖。

mod b64;
mod client;

use std::sync::{Mutex, OnceLock};

use yukumobotics_core::{
    CancelToken, ConfigField, EnvKey, ModuleDecl, ModuleRole, PromptTemplate, TtsProvider,
};

static API_KEY: OnceLock<Mutex<String>> = OnceLock::new();

pub const SPEAK_PROMPT: PromptTemplate = PromptTemplate {
    id: "speak",
    text: "向用户播报。text 使用要说的那种语言原文，中文写汉字。",
};

pub const DECL: ModuleDecl = ModuleDecl::new("doubao-tts", ModuleRole::Tts)
    .with_fields(&[
        ConfigField {
            path: "tts.backend",
            title: "合成后端",
            hint: "aqtk 用本地假名，doubao 用远端原文",
        },
        ConfigField {
            path: "tts.speaker",
            title: "音色",
            hint: "豆包发音人",
        },
    ])
    .with_prompts(&[SPEAK_PROMPT])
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

pub struct DoubaoTts;

impl TtsProvider for DoubaoTts {
    fn synthesize(&mut self, input: &str, cancel: &CancelToken) -> Result<Vec<i16>, String> {
        client::synthesize_pcm(input, cancel)
    }
}
