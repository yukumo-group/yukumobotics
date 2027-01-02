//! AquesTalk10 本地 TTS Provider。开发许可密钥由本模块声明。

mod engine;
pub mod koe;
pub mod koe_chunk;
pub mod koe_mora;
pub mod koe_table;
pub mod mandarin;

use std::sync::{Mutex, OnceLock};

use yukumobotics_core::{
    CancelToken, ConfigField, EnvKey, ModuleDecl, ModuleRole, PromptTemplate, TtsProvider,
};

pub use engine::{
    Aqtk10Voice, Wav, apply_dev_key_now, init, synthesize_utf8, wav_pcm16_mono, wav_sample_rate,
};

static DEV_KEY: OnceLock<Mutex<String>> = OnceLock::new();

pub(crate) const LEGACY_SPEAK: &str = "\
向用户播报。用户听不到纯文本，每轮必须先在助手正文写出要播报的完整原文，再调用本工具。\
原文用要说的那种语言书写：中文就写汉字，朗读诗词也先写出原诗。不要只交 speak。\
用户听不到这段原文，喇叭只播 koe。原文用来固定要说的话，并留在对话历史里。\
koe 必须对应刚才写出的原文，不能另写一套，必须是对应语言的音译假名，不能写汉字、拼音或英文单词。fumo→フモ。\
只能用音声記号列読み記号表里的音。不要写シィ，写シ或シー。\
中文按普通话写假名，英语按英语发音写假名，日语才按日语写。\
假名按语句连续书写。顿号只放在较长的自然停顿，不要每个字或每个词后面都加顿号。\
中英日都要标重音：半角 ' 写在该音节最后一个假名后。ニー'，不要ニ'ー。拗音写成じゅ'。\
示例：先写「你好。」再 speak ニーハオ'。我在听→ウォー'ザイティン。hello→ハロー'。こんにちは。\
可用假名和 、。？ 及 ' / ; + ,。不要用 ・。句末用。或？。超长 koe 本地会拆块，不要一句一次调用。\
本轮要说的话一次 speak 完。工具返回已播报后结束本轮，不要重复自我介绍或重说同一件事。\
用户说继续时，根据历史里上次写出的原文，从没念完的地方接着写原文并 speak。没听清就先写「我在听。」再 speak：ウォー'ザイティン。";

pub const SPEAK: &str = "\
向用户播报。每轮先在助手正文写出完整原文，再调用一次 speak。\
中文把同一句原文放在 koe 里，例如「我在听。」。设备会在板上查拼音并生成油库里拟音。\
日语和其他语言用音译假名，可用 AQ10 重音和句切记号。超长输入会在板上分块。\
工具返回已播报后结束本轮，避免重复播报。";

pub const SPEAK_PROMPT: PromptTemplate = PromptTemplate {
    id: "speak",
    text: SPEAK,
};

pub const DECL: ModuleDecl = ModuleDecl::new("aqtk-tts", ModuleRole::Tts)
    .with_sections(&["speech"])
    .with_fields(&[ConfigField {
        path: "speech.vol",
        title: "音量",
        hint: "AquesTalk10 音量，0-100",
    }])
    .with_prompts(&[SPEAK_PROMPT])
    .with_env_keys(&[EnvKey {
        name: "AQTK10_DEV_KEY",
        required: false,
    }]);

pub fn set_dev_key(key: String) {
    let slot = DEV_KEY.get_or_init(|| Mutex::new(compiled_dev_key()));
    if let Ok(mut current) = slot.lock() {
        *current = key;
    }
}

pub fn dev_key() -> String {
    DEV_KEY
        .get_or_init(|| Mutex::new(compiled_dev_key()))
        .lock()
        .map(|key| key.clone())
        .unwrap_or_else(|_| compiled_dev_key())
}

fn compiled_dev_key() -> String {
    env!("AQTK10_DEV_KEY").to_string()
}

pub struct AqtkTts {
    voice: Aqtk10Voice,
}

impl AqtkTts {
    pub fn new(voice: Aqtk10Voice) -> Self {
        Self { voice }
    }
}

impl TtsProvider for AqtkTts {
    fn synthesize(&mut self, input: &str, cancel: &CancelToken) -> Result<Vec<i16>, String> {
        cancel.check()?;
        let mut samples = Vec::new();
        if mandarin::has_hanzi(input) {
            for chunk in koe_chunk::prepare_chunks(input)? {
                cancel.check()?;
                self.append_pcm(&chunk, &mut samples)?;
            }
        } else {
            self.append_pcm(input, &mut samples)?;
        }
        Ok(samples)
    }
}

impl AqtkTts {
    fn append_pcm(&self, koe: &str, samples: &mut Vec<i16>) -> Result<(), String> {
        let wav = synthesize_utf8(self.voice, koe).map_err(|code| format!("aqtk {code}"))?;
        let pcm = wav_pcm16_mono(wav.as_bytes()).ok_or_else(|| "wav pcm missing".to_string())?;
        samples.extend(
            pcm.chunks_exact(2)
                .map(|pair| i16::from_le_bytes([pair[0], pair[1]])),
        );
        Ok(())
    }
}
