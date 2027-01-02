//! 语音流水线入口：合成提交、排空等待和按轮次取消。

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use super::synth::SynthHandle;
use yukumobotics_output::max98357a::Max98357a;
use yukumobotics_output::playback::PlaybackHandle;

#[derive(Clone)]
pub struct SpeechEngine {
    playback: Option<PlaybackHandle>,
    synth: Option<SynthHandle>,
    live_turn: Arc<AtomicU32>,
}

impl SpeechEngine {
    pub fn start(amp: Max98357a<'static>) -> Result<Self, String> {
        let playback = PlaybackHandle::start(amp)?;
        let synth = SynthHandle::start(playback.clone())?;
        Ok(Self {
            playback: Some(playback),
            synth: Some(synth),
            live_turn: Arc::new(AtomicU32::new(0)),
        })
    }

    pub fn offline() -> Self {
        Self {
            playback: None,
            synth: None,
            live_turn: Arc::new(AtomicU32::new(0)),
        }
    }

    pub fn is_ready(&self) -> bool {
        self.playback.is_some() && self.synth.is_some()
    }

    pub fn begin_turn(&self, turn_id: u32) {
        self.live_turn.store(turn_id, Ordering::Relaxed);
        if let Some(playback) = &self.playback {
            playback.begin_turn(turn_id);
        }
        if let Some(synth) = &self.synth {
            synth.begin_turn(turn_id);
        }
    }

    pub fn interrupt(&self) {
        self.live_turn.store(0, Ordering::Relaxed);
        if let Some(playback) = &self.playback {
            playback.interrupt();
        }
        if let Some(synth) = &self.synth {
            synth.interrupt();
        }
    }

    pub fn live_turn(&self) -> u32 {
        self.live_turn.load(Ordering::Relaxed)
    }

    pub fn is_playing(&self) -> bool {
        self.playback
            .as_ref()
            .is_some_and(PlaybackHandle::is_playing)
    }

    pub fn speak_local(&self, koe: &str) -> Result<(), String> {
        if !self.is_ready() || self.is_playing() {
            return Ok(());
        }
        const LOCAL_TURN: u32 = u32::MAX - 1;
        if self.live_turn() != 0 && self.live_turn() != LOCAL_TURN {
            return Ok(());
        }
        self.begin_turn(LOCAL_TURN);
        for chunk in crate::aqtk::koe_chunk::prepare_chunks(koe)? {
            self.submit_koe(&chunk)?;
        }
        Ok(())
    }

    pub fn submit_koe(&self, koe: &str) -> Result<(), String> {
        let Some(synth) = &self.synth else {
            return Err("amplifier unavailable".into());
        };
        synth.submit(self.live_turn(), koe)
    }

    pub fn wait_done(&self) -> Result<(), String> {
        let (Some(synth), Some(playback)) = (&self.synth, &self.playback) else {
            return Ok(());
        };
        let turn_id = self.live_turn();
        let timeout = crate::settings::SPEECH.get().drain_timeout_ms;
        synth.wait_idle(timeout)?;
        if turn_id == 0 || turn_id != self.live_turn() {
            return Ok(());
        }
        playback.wait_idle(timeout)
    }
}
