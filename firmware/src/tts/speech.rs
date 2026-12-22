//! 语音流水线入口：合成提交、排空等待和按轮次打断。

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use super::synth::SynthHandle;
use crate::audio::max98357a::Max98357a;
use crate::audio::playback::PlaybackHandle;
use crate::audio::reference::PlaybackReference;
use crate::config::speech;

#[derive(Clone)]
pub struct SpeechEngine {
    playback: PlaybackHandle,
    synth: SynthHandle,
    live_turn: Arc<AtomicU32>,
}

impl SpeechEngine {
    pub fn start(amp: Max98357a<'static>, reference: PlaybackReference) -> Result<Self, String> {
        let playback = PlaybackHandle::start(amp, reference)?;
        let synth = SynthHandle::start(playback.clone())?;
        Ok(Self {
            playback,
            synth,
            live_turn: Arc::new(AtomicU32::new(0)),
        })
    }

    pub fn begin_turn(&self, turn_id: u32) {
        self.live_turn.store(turn_id, Ordering::Relaxed);
        self.playback.begin_turn(turn_id);
        self.synth.begin_turn(turn_id);
    }

    pub fn interrupt(&self) {
        self.live_turn.store(0, Ordering::Relaxed);
        self.playback.interrupt();
        self.synth.interrupt();
    }

    pub fn live_turn(&self) -> u32 {
        self.live_turn.load(Ordering::Relaxed)
    }

    pub fn is_playing(&self) -> bool {
        self.playback.is_playing()
    }

    pub fn submit_koe(&self, koe: &str) -> Result<(), String> {
        self.synth.submit(self.live_turn(), koe)
    }

    pub fn wait_done(&self) -> Result<(), String> {
        let turn_id = self.live_turn();
        self.synth.wait_idle(speech::DRAIN_TIMEOUT_MS)?;
        if turn_id == 0 || turn_id != self.live_turn() {
            return Ok(());
        }
        self.playback.wait_idle(speech::DRAIN_TIMEOUT_MS)
    }
}
