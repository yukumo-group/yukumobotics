//! TTS：本地 AquesTalk10、远端豆包合成，以及 speak 工具与合成流水线。

pub mod aqtk;
pub mod doubao;
pub mod pipeline;
pub mod speak;

pub use aqtk::{
    Aqtk10Voice, AqtkTts, Wav, apply_dev_key_now, init, set_dev_key, synthesize_utf8,
    wav_pcm16_mono, wav_sample_rate,
};
pub use doubao::{DoubaoTts, set_api_key};
pub use pipeline::SpeechEngine;
pub use pipeline::speech;
pub use pipeline::synth;
pub use speak::{
    SpeakSink, execute as speak_execute, parameters as speak_parameters, prepare_chunks,
    prompt as speak_prompt,
};

#[allow(dead_code)] // Each consumer uses a subset of the generated tuning tables.
pub(crate) mod tuning {
    include!(concat!(env!("OUT_DIR"), "/tuning.rs"));
}

pub mod settings;
