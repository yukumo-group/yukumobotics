//! 豆包 TTS Provider。密钥由本模块声明，运行时可由装配根覆盖。

mod b64;
mod client;

use std::sync::{Mutex, OnceLock};

use yukumobotics_core::{
    CancelToken, ConfigField, EnvKey, ModuleDecl, ModuleRole, PromptTemplate, TtsProvider,
};

static API_KEY: OnceLock<Mutex<String>> = OnceLock::new();

pub const SPEAK_TEXT: &str = "\
向用户播报。用户听不到纯文本，每轮必须先在助手正文写出要播报的完整原文，再调用本工具。\
text 用要说的那种语言书写：中文就写汉字，朗读诗词也先写出原诗。不要只交 speak。\
用户听不到这段原文，喇叭只播 text。原文用来固定要说的话，并留在对话历史里。\
text 必须对应刚才写出的原文，不能另写一套。\
本轮要说的话一次 speak 完。工具返回已播报后结束本轮，不要重复自我介绍或重说同一件事。\
用户说继续时，根据历史里上次写出的原文，从没念完的地方接着写原文并 speak。没听清就先写「我在听。」再 speak。";

pub const SPEAK_PROMPT: PromptTemplate = PromptTemplate {
    id: "speak_text",
    text: SPEAK_TEXT,
};

pub const DECL: ModuleDecl = ModuleDecl::new("doubao-tts", ModuleRole::Tts)
    .with_sections(&["tts"])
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
