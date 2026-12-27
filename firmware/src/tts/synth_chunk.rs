//! 单块 koe 合成：产出 PCM，并在句尾追加静音。

use std::time::Instant;

use log::info;

use crate::audio::pcm::PcmChunk;
use yukumobotics_aqtk_tts::{self as aqtk10, Aqtk10Voice};
use yukumobotics_core::TtsProvider;

pub(super) fn synthesize_chunk(koe: &str, turn_id: u32) -> Result<PcmChunk, String> {
    let started = Instant::now();
    let local_kana = turn_id == u32::MAX || turn_id == u32::MAX - 1;
    let mut chunk = if crate::config::live::tts_doubao() && !local_kana {
        let pcm =
            yukumobotics_doubao_tts::DoubaoTts.synthesize(koe, &crate::core::CancelToken::new())?;
        PcmChunk::from_samples(pcm).ok_or_else(|| "pcm empty".to_string())?
    } else {
        let wav = aqtk10::synthesize_utf8(
            Aqtk10Voice::F1.with_vol(crate::config::live::speech_vol() as i32),
            koe,
        )
        .map_err(|code| format!("aqtk {code}"))?;
        let bytes = wav.as_bytes();
        let pcm = aqtk10::wav_pcm16_mono(bytes).ok_or_else(|| "wav pcm missing".to_string())?;
        PcmChunk::from_le_bytes(pcm).ok_or_else(|| "pcm align".to_string())?
    };
    let synth_ms = started.elapsed().as_millis();
    let audio_ms = chunk.duration_ms().max(1);
    chunk.append_silence(crate::config::live::sentence_pause_ms());
    info!(
        "synth: koe={koe} ({} B) pcm={} samples synth={} ms audio={} ms rtf={:.3}",
        koe.len(),
        chunk.samples.len(),
        synth_ms,
        audio_ms,
        synth_ms as f32 / audio_ms as f32
    );
    Ok(chunk)
}
