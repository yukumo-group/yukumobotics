//! 播放线程：持续 refill，从有界队列取 PCM，空队列写静音。

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use log::{error, info};

use super::max98357a::Max98357a;
use super::pcm::PcmChunk;
use yukumobotics_config::speech;
use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};

static FIRST_AUDIO_HOOK: OnceLock<fn()> = OnceLock::new();

pub fn set_first_audio_hook(hook: fn()) {
    let _ = FIRST_AUDIO_HOOK.set(hook);
}

fn log_first_audio() {
    if let Some(hook) = FIRST_AUDIO_HOOK.get() {
        hook();
    }
}

struct Shared {
    queue: Mutex<VecDeque<PcmChunk>>,
    cv: Condvar,
    live_turn: AtomicU32,
    playing: AtomicBool,
    failed: AtomicBool,
    flush: AtomicBool,
    expecting: AtomicBool,
    gap: AtomicBool,
    underruns: AtomicU32,
    first_audio: Mutex<Option<u128>>,
    started: Instant,
}

#[derive(Clone)]
pub struct PlaybackHandle {
    shared: Arc<Shared>,
}

impl PlaybackHandle {
    pub fn start(amp: Max98357a<'static>) -> Result<Self, String> {
        let shared = Arc::new(Shared {
            queue: Mutex::new(VecDeque::new()),
            cv: Condvar::new(),
            live_turn: AtomicU32::new(0),
            playing: AtomicBool::new(false),
            failed: AtomicBool::new(false),
            flush: AtomicBool::new(false),
            expecting: AtomicBool::new(false),
            gap: AtomicBool::new(false),
            underruns: AtomicU32::new(0),
            first_audio: Mutex::new(None),
            started: Instant::now(),
        });
        let worker = Arc::clone(&shared);
        fw_thread::spawn(
            ThreadConfig::new("speech-play", speech::PLAY_STACK as usize)
                .with_core(speech::PLAY_CORE as i32)
                .with_prio(speech::PLAY_PRIO as usize),
            move || play_loop(amp, worker),
        )?;
        Ok(Self { shared })
    }

    pub fn begin_turn(&self, turn_id: u32) {
        self.shared.live_turn.store(turn_id, Ordering::Relaxed);
        self.shared.expecting.store(false, Ordering::Relaxed);
        self.shared.gap.store(false, Ordering::Relaxed);
        if let Ok(mut first) = self.shared.first_audio.lock() {
            *first = None;
        }
    }

    pub fn interrupt(&self) {
        self.shared.live_turn.store(0, Ordering::Relaxed);
        self.shared.flush.store(true, Ordering::Release);
        if let Ok(mut queue) = self.shared.queue.lock() {
            queue.clear();
        }
        self.shared.expecting.store(false, Ordering::Relaxed);
        self.shared.playing.store(false, Ordering::Relaxed);
        self.shared.cv.notify_all();
        info!("play: interrupt");
    }

    pub fn live_turn(&self) -> u32 {
        self.shared.live_turn.load(Ordering::Relaxed)
    }

    pub fn is_playing(&self) -> bool {
        self.shared.playing.load(Ordering::Relaxed)
    }

    fn check_output(&self) -> Result<(), String> {
        if self.shared.failed.load(Ordering::Acquire) {
            return Err("amplifier offline after I2S fault".into());
        }
        Ok(())
    }

    pub fn enqueue(&self, chunk: PcmChunk) -> Result<(), String> {
        self.check_output()?;
        if chunk.samples.is_empty() {
            return Err("empty pcm".into());
        }
        if chunk.turn_id == 0 || chunk.turn_id != self.live_turn() {
            return Ok(());
        }
        self.shared.expecting.store(true, Ordering::Relaxed);
        let mut queue = self
            .shared
            .queue
            .lock()
            .map_err(|_| "pcm queue poisoned".to_string())?;
        while queue.len() >= speech::PCM_QUEUE as usize {
            self.check_output()?;
            if chunk.turn_id != self.live_turn() {
                return Ok(());
            }
            queue = self
                .shared
                .cv
                .wait(queue)
                .map_err(|_| "pcm queue poisoned".to_string())?;
        }
        if chunk.turn_id != self.live_turn() {
            return Ok(());
        }
        self.check_output()?;
        queue.push_back(chunk);
        self.shared.cv.notify_all();
        Ok(())
    }

    pub fn wait_idle(&self, timeout_ms: u32) -> Result<(), String> {
        self.check_output()?;
        let turn_id = self.live_turn();
        let deadline = Instant::now() + std::time::Duration::from_millis(timeout_ms as u64);
        let mut queue = self
            .shared
            .queue
            .lock()
            .map_err(|_| "pcm queue poisoned".to_string())?;
        while turn_id != 0
            && turn_id == self.live_turn()
            && (!queue.is_empty() || self.shared.playing.load(Ordering::Relaxed))
        {
            self.check_output()?;
            let now = Instant::now();
            if now >= deadline {
                return Err("playback drain timeout".into());
            }
            let wait = deadline.saturating_duration_since(now);
            let (next, timeout) = self
                .shared
                .cv
                .wait_timeout(queue, wait)
                .map_err(|_| "pcm queue poisoned".to_string())?;
            queue = next;
            if timeout.timed_out() && turn_id == self.live_turn() {
                return Err("playback drain timeout".into());
            }
        }
        self.check_output()?;
        if turn_id != self.live_turn() {
            return Ok(());
        }
        self.shared.expecting.store(false, Ordering::Relaxed);
        drop(queue);
        // 软件队列排空后，I2S DMA 里还有尾音。等喇叭播完再进入跟听。
        thread::sleep(Duration::from_millis(
            yukumobotics_config::snapshot().speech.dma_drain_ms.max(260) as u64,
        ));
        self.check_output()?;
        if turn_id != self.live_turn() {
            return Ok(());
        }
        let first = self.shared.first_audio.lock().ok().and_then(|slot| *slot);
        info!(
            "play: idle underruns={} first_audio_ms={first:?}",
            self.shared.underruns.load(Ordering::Relaxed)
        );
        Ok(())
    }
}

fn play_loop(amp: Max98357a<'static>, shared: Arc<Shared>) {
    let fail = || {
        // Publish failure under the queue lock so a blocked producer cannot miss it.
        let mut queue = shared.queue.lock().unwrap_or_else(|e| e.into_inner());
        shared.failed.store(true, Ordering::Release);
        shared.playing.store(false, Ordering::Relaxed);
        shared.expecting.store(false, Ordering::Relaxed);
        queue.clear();
        shared.cv.notify_all();
    };
    let mut source = PlaySource {
        shared: Arc::clone(&shared),
        current: Vec::new(),
        current_turn: 0,
        index: 0,
    };
    let mut stream = match amp.start_mono(move || source.next_sample()) {
        Ok(stream) => stream,
        Err(err) => {
            fail();
            error!("play start: {err}");
            return;
        }
    };
    loop {
        let started = Instant::now();
        let result = if shared.flush.swap(false, Ordering::AcqRel) {
            stream.flush_muted()
        } else {
            stream.refill().map(|_| ())
        };
        if let Err(err) = result {
            let _ = stream.mute();
            fail();
            error!("playback stopped, amp muted: {err}");
            return;
        }
        if started.elapsed() < Duration::from_millis(2) {
            thread::sleep(Duration::from_millis(1));
        }
    }
}

struct PlaySource {
    shared: Arc<Shared>,
    current: Vec<i16>,
    current_turn: u32,
    index: usize,
}

impl PlaySource {
    fn next_sample(&mut self) -> i16 {
        if self.current_turn != 0
            && self.current_turn != self.shared.live_turn.load(Ordering::Relaxed)
        {
            self.drop_current();
        }
        if self.index < self.current.len() {
            let sample = self.current[self.index];
            self.index += 1;
            return sample;
        }
        self.finish_chunk();
        if self.take_chunk() {
            return self.next_sample();
        }
        if self.shared.expecting.load(Ordering::Relaxed)
            && !self.shared.gap.swap(true, Ordering::Relaxed)
        {
            self.shared.underruns.fetch_add(1, Ordering::Relaxed);
        }
        0
    }

    fn drop_current(&mut self) {
        self.current.clear();
        self.index = 0;
        self.current_turn = 0;
        self.shared.playing.store(false, Ordering::Relaxed);
        self.shared.cv.notify_all();
    }

    fn finish_chunk(&mut self) {
        if self.current.is_empty() {
            return;
        }
        self.drop_current();
    }

    fn take_chunk(&mut self) -> bool {
        let Ok(mut queue) = self.shared.queue.lock() else {
            return false;
        };
        let live = self.shared.live_turn.load(Ordering::Relaxed);
        while let Some(chunk) = queue.pop_front() {
            if chunk.turn_id == 0 || chunk.turn_id != live {
                continue;
            }
            // 先标正在播放再放锁，避免 wait_idle 在空队列且 playing=false 时提前返回。
            self.shared.playing.store(true, Ordering::Relaxed);
            self.shared.gap.store(false, Ordering::Relaxed);
            drop(queue);
            self.shared.cv.notify_all();
            if let Ok(mut first) = self.shared.first_audio.lock()
                && first.is_none()
            {
                *first = Some(self.shared.started.elapsed().as_millis());
                log_first_audio();
            }
            self.current = chunk.samples;
            self.current_turn = chunk.turn_id;
            self.index = 0;
            return true;
        }
        false
    }
}
