//! 唯一合成 worker：一次一块 koe，产出 PCM 后立刻释放 WAV。

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Instant;

use log::{info, warn};

use super::aqtk10::{self, Aqtk10Voice};
use super::koe;
use crate::audio::pcm::PcmChunk;
use crate::audio::playback::PlaybackHandle;
use crate::config::speech;

struct SynthJob {
    turn_id: u32,
    koe: String,
}

struct Shared {
    queue: Mutex<VecDeque<SynthJob>>,
    cv: Condvar,
    live_turn: AtomicU32,
    pending: AtomicU32,
    busy: AtomicBool,
    idle: (Mutex<()>, Condvar),
}

#[derive(Clone)]
pub struct SynthHandle {
    shared: Arc<Shared>,
}

impl SynthHandle {
    pub fn start(playback: PlaybackHandle) -> Result<Self, String> {
        let shared = Arc::new(Shared {
            queue: Mutex::new(VecDeque::new()),
            cv: Condvar::new(),
            live_turn: AtomicU32::new(0),
            pending: AtomicU32::new(0),
            busy: AtomicBool::new(false),
            idle: (Mutex::new(()), Condvar::new()),
        });
        let worker = Arc::clone(&shared);
        thread::Builder::new()
            .name("speech-synth".into())
            .stack_size(speech::SYNTH_STACK as usize)
            .spawn(move || synth_loop(worker, playback))
            .map_err(|err| format!("synth thread: {err}"))?;
        Ok(Self { shared })
    }

    pub fn begin_turn(&self, turn_id: u32) {
        self.shared.live_turn.store(turn_id, Ordering::Relaxed);
    }

    pub fn interrupt(&self) {
        self.shared.live_turn.store(0, Ordering::Relaxed);
        if let Ok(mut queue) = self.shared.queue.lock() {
            let dropped = queue.len() as u32;
            queue.clear();
            if dropped > 0 {
                let _ = self.shared.pending.try_update(
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                    |pending| Some(pending.saturating_sub(dropped)),
                );
            }
        }
        self.shared.cv.notify_all();
        self.shared.idle.1.notify_all();
        info!("synth: interrupt");
    }

    pub fn submit(&self, turn_id: u32, koe: &str) -> Result<(), String> {
        let koe = koe::prepare(koe)?;
        if turn_id == 0 || turn_id != self.shared.live_turn.load(Ordering::Relaxed) {
            return Ok(());
        }
        let mut queue = self
            .shared
            .queue
            .lock()
            .map_err(|_| "synth queue poisoned".to_string())?;
        while queue.len() >= speech::KOE_QUEUE as usize {
            if turn_id != self.shared.live_turn.load(Ordering::Relaxed) {
                return Ok(());
            }
            queue = self
                .shared
                .cv
                .wait(queue)
                .map_err(|_| "synth queue poisoned".to_string())?;
        }
        if turn_id != self.shared.live_turn.load(Ordering::Relaxed) {
            return Ok(());
        }
        self.shared.pending.fetch_add(1, Ordering::Relaxed);
        queue.push_back(SynthJob { turn_id, koe });
        self.shared.cv.notify_all();
        Ok(())
    }

    pub fn wait_idle(&self, timeout_ms: u32) -> Result<(), String> {
        let turn_id = self.shared.live_turn.load(Ordering::Relaxed);
        let deadline = Instant::now() + std::time::Duration::from_millis(timeout_ms as u64);
        let (lock, cv) = &self.shared.idle;
        let mut guard = lock.lock().map_err(|_| "synth idle poisoned".to_string())?;
        while turn_id != 0
            && turn_id == self.shared.live_turn.load(Ordering::Relaxed)
            && (self.shared.pending.load(Ordering::Relaxed) > 0
                || self.shared.busy.load(Ordering::Relaxed))
        {
            let now = Instant::now();
            if now >= deadline {
                return Err("synth drain timeout".into());
            }
            let wait = deadline.saturating_duration_since(now);
            let (next, timeout) = cv
                .wait_timeout(guard, wait)
                .map_err(|_| "synth idle poisoned".to_string())?;
            guard = next;
            if timeout.timed_out() && turn_id == self.shared.live_turn.load(Ordering::Relaxed) {
                return Err("synth drain timeout".into());
            }
        }
        Ok(())
    }
}

fn synth_loop(shared: Arc<Shared>, playback: PlaybackHandle) {
    aqtk10::init();
    loop {
        let job = {
            let mut queue = match shared.queue.lock() {
                Ok(queue) => queue,
                Err(_) => return,
            };
            while queue.is_empty() {
                queue = match shared.cv.wait(queue) {
                    Ok(queue) => queue,
                    Err(_) => return,
                };
            }
            queue.pop_front()
        };
        let Some(job) = job else {
            continue;
        };
        shared.cv.notify_all();
        shared.busy.store(true, Ordering::Relaxed);
        let live = shared.live_turn.load(Ordering::Relaxed);
        if job.turn_id != 0 && job.turn_id == live {
            match synthesize_chunk(&job.koe) {
                Ok(pcm) => {
                    if job.turn_id == shared.live_turn.load(Ordering::Relaxed) {
                        if let Err(err) = playback.enqueue(pcm.with_turn(job.turn_id)) {
                            warn!("synth enqueue: {err}");
                        }
                    } else {
                        info!("synth: drop stale turn {}", job.turn_id);
                    }
                }
                Err(err) => warn!("synth: {err} koe={}", job.koe),
            }
        }
        shared.pending.fetch_sub(1, Ordering::Relaxed);
        shared.busy.store(false, Ordering::Relaxed);
        shared.idle.1.notify_all();
        thread::yield_now();
    }
}

fn synthesize_chunk(koe: &str) -> Result<PcmChunk, String> {
    let started = Instant::now();
    let wav = aqtk10::synthesize_utf8(Aqtk10Voice::F1.with_vol(speech::VOL as i32), koe)
        .map_err(|code| format!("aqtk {code}"))?;
    let bytes = wav.as_bytes();
    let pcm = aqtk10::wav_pcm16_mono(bytes).ok_or_else(|| "wav pcm missing".to_string())?;
    let mut chunk = PcmChunk::from_le_bytes(pcm).ok_or_else(|| "pcm align".to_string())?;
    let synth_ms = started.elapsed().as_millis();
    let audio_ms = chunk.duration_ms().max(1);
    chunk.append_silence(speech::SENTENCE_PAUSE_MS);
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
