//! TTS Provider：本地 AquesTalk10 与远端豆包合成。

pub mod aqtk;
pub mod doubao;

pub use aqtk::{
    Aqtk10Voice, AqtkTts, Wav, apply_dev_key_now, init, set_dev_key, synthesize_utf8,
    wav_pcm16_mono, wav_sample_rate,
};
pub use doubao::{DoubaoTts, set_api_key};
