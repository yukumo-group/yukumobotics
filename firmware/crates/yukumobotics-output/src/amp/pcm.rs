//! 一块 16 kHz、16 bit、单声道 PCM。

use yukumobotics_config::audio;

#[derive(Clone, Debug)]
pub struct PcmChunk {
    pub turn_id: u32,
    pub samples: Vec<i16>,
}

impl PcmChunk {
    pub fn from_samples(samples: Vec<i16>) -> Option<Self> {
        if samples.is_empty() {
            return None;
        }
        Some(Self {
            turn_id: 0,
            samples,
        })
    }

    pub fn from_le_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 2 || !bytes.len().is_multiple_of(2) {
            return None;
        }
        let mut samples = Vec::with_capacity(bytes.len() / 2);
        for pair in bytes.as_chunks::<2>().0 {
            samples.push(i16::from_le_bytes(*pair));
        }
        Some(Self {
            turn_id: 0,
            samples,
        })
    }

    pub fn with_turn(mut self, turn_id: u32) -> Self {
        self.turn_id = turn_id;
        self
    }

    pub fn duration_ms(&self) -> u32 {
        if audio::SAMPLE_RATE == 0 {
            return 0;
        }
        (self.samples.len() as u32 * 1000) / audio::SAMPLE_RATE
    }

    pub fn append_silence(&mut self, duration_ms: u32) {
        if duration_ms == 0 || audio::SAMPLE_RATE == 0 {
            return;
        }
        let count = (audio::SAMPLE_RATE as u64 * duration_ms as u64 / 1000) as usize;
        self.samples.resize(self.samples.len() + count, 0);
    }
}
