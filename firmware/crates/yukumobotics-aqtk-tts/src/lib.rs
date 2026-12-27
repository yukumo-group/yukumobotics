//! AquesTalk10 本地 TTS Provider。开发许可密钥由本模块声明。

mod engine;

use std::sync::{Mutex, OnceLock};

use yukumobotics_core::{CancelToken, ConfigField, EnvKey, ModuleDecl, ModuleRole, TtsProvider};

pub use engine::{
    Aqtk10Voice, Wav, apply_dev_key_now, init, synthesize_utf8, wav_pcm16_mono, wav_sample_rate,
};

static DEV_KEY: OnceLock<Mutex<String>> = OnceLock::new();

pub const DECL: ModuleDecl = ModuleDecl::new("aqtk-tts", ModuleRole::Tts)
    .with_fields(&[ConfigField {
        path: "speech.vol",
        title: "音量",
        hint: "AquesTalk10 音量，0-100",
    }])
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
        let wav = synthesize_utf8(self.voice, input).map_err(|code| format!("aqtk {code}"))?;
        let bytes = wav.as_bytes();
        let pcm = wav_pcm16_mono(bytes).ok_or_else(|| "wav pcm missing".to_string())?;
        Ok(pcm
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
            .collect())
    }
}
