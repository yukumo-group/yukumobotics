//! 唤醒后按能量 VAD 截取一句 PCM16，缓冲放在 PSRAM。

use std::mem::{align_of, size_of};
use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;
use std::slice;
use std::time::{Duration, Instant};

use esp_idf_svc::sys::{MALLOC_CAP_8BIT, MALLOC_CAP_SPIRAM, heap_caps_free, heap_caps_malloc};
use log::info;

use super::inmp441::{Inmp441Stream, pcm24_to_pcm16};
use crate::config::{audio, utterance};

pub const SAMPLE_RATE: u32 = audio::SAMPLE_RATE;
const MAX_RECORD_SECONDS: usize = utterance::MAX_RECORD_SECONDS;
pub const MAX_SAMPLES: usize = SAMPLE_RATE as usize * MAX_RECORD_SECONDS;
const BLOCK_SAMPLES: usize = utterance::BLOCK_SAMPLES;
const SPEECH_BLOCKS: u32 = utterance::SPEECH_BLOCKS as u32;
const START_IGNORE_BLOCKS: usize = utterance::START_IGNORE_BLOCKS;
const NOISE_SAMPLE_INTERVAL_MS: u32 = utterance::NOISE_SAMPLE_INTERVAL_MS;
const MIN_RECORD: Duration = Duration::from_millis(utterance::MIN_RECORD_MS as u64);
const SILENCE_END: Duration = Duration::from_millis(utterance::SILENCE_END_MS as u64);
const ASR_STABLE_END: Duration = Duration::from_millis(utterance::ASR_STABLE_END_MS as u64);
const NO_SPEECH: Duration = Duration::from_millis(utterance::NO_SPEECH_MS as u64);
const MIN_SPEECH_MARGIN: u32 = utterance::MIN_SPEECH_MARGIN;
const CONTINUE_MARGIN: u32 = utterance::CONTINUE_MARGIN;

pub struct PsramPcmBuffer {
    ptr: NonNull<i16>,
    len: usize,
}

impl PsramPcmBuffer {
    pub fn allocate(max_samples: usize) -> Option<Self> {
        let bytes = max_samples.checked_mul(size_of::<i16>())?;
        let raw = unsafe { heap_caps_malloc(bytes, MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT) };
        if raw.is_null() {
            return None;
        }
        assert!(
            (raw as usize).is_multiple_of(align_of::<i16>()),
            "unaligned PSRAM allocation"
        );
        unsafe {
            std::ptr::write_bytes(raw.cast::<u8>(), 0, bytes);
        }
        let ptr = NonNull::new(raw.cast::<i16>())?;
        Some(Self {
            ptr,
            len: max_samples,
        })
    }
}

impl Deref for PsramPcmBuffer {
    type Target = [i16];

    fn deref(&self) -> &[i16] {
        unsafe { slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl DerefMut for PsramPcmBuffer {
    fn deref_mut(&mut self) -> &mut [i16] {
        unsafe { slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

impl Drop for PsramPcmBuffer {
    fn drop(&mut self) {
        unsafe {
            heap_caps_free(self.ptr.as_ptr().cast());
        }
    }
}

pub struct Utterance {
    pub samples: usize,
    pub heard_speech: bool,
}

/// 待命期间周期性采样环境底噪，供唤醒后的 VAD 直接使用。
pub struct AmbientNoise {
    noise: u32,
    block_sum: u32,
    block_len: usize,
    window: [u32; START_IGNORE_BLOCKS],
    window_count: usize,
    blocks_since_sample: usize,
    sample_every_blocks: usize,
    sampled_once: bool,
}

impl AmbientNoise {
    pub fn new() -> Self {
        let block_ms = (BLOCK_SAMPLES as u32 * 1000 / SAMPLE_RATE).max(1);
        let sample_every_blocks =
            (NOISE_SAMPLE_INTERVAL_MS / block_ms).max(START_IGNORE_BLOCKS as u32) as usize;
        Self {
            noise: MIN_SPEECH_MARGIN,
            block_sum: 0,
            block_len: 0,
            window: [0; START_IGNORE_BLOCKS],
            window_count: 0,
            blocks_since_sample: 0,
            sample_every_blocks,
            sampled_once: false,
        }
    }

    pub fn observe_pcm16(&mut self, pcm: i16) {
        self.block_sum = self.block_sum.saturating_add(pcm.unsigned_abs() as u32);
        self.block_len += 1;
        if self.block_len < BLOCK_SAMPLES {
            return;
        }

        let mean_abs = (self.block_sum / BLOCK_SAMPLES as u32).max(1);
        self.block_sum = 0;
        self.block_len = 0;
        self.blocks_since_sample = self.blocks_since_sample.saturating_add(1);

        if self.is_ambient(mean_abs) && self.window_count < START_IGNORE_BLOCKS {
            self.window[self.window_count] = mean_abs;
            self.window_count += 1;
        }

        if self.blocks_since_sample >= self.sample_every_blocks
            && self.window_count == START_IGNORE_BLOCKS
        {
            self.noise = noise_from_ignore(&self.window);
            self.window_count = 0;
            self.blocks_since_sample = 0;
            self.sampled_once = true;
        }
    }

    pub fn level(&self) -> u32 {
        self.noise.max(1)
    }

    fn is_ambient(&self, mean_abs: u32) -> bool {
        if !self.sampled_once {
            return true;
        }
        mean_abs
            <= self
                .noise
                .saturating_add(self.noise / 2)
                .max(self.noise + MIN_SPEECH_MARGIN)
    }
}

impl Default for AmbientNoise {
    fn default() -> Self {
        Self::new()
    }
}

pub struct VadCapture<'a> {
    buf: &'a mut [i16],
    started: Instant,
    recorded: usize,
    block_sum: u32,
    block_len: usize,
    speech_run: u32,
    heard_speech: bool,
    last_speech: Instant,
    last_asr_change: Option<Instant>,
    asr_text: String,
    idle_noise: u32,
    noise: u32,
    peak: u32,
    threshold: u32,
    finished: bool,
    end_reason: &'static str,
}

impl<'a> VadCapture<'a> {
    pub fn new(buf: &'a mut [i16], noise: u32) -> Self {
        let started = Instant::now();
        let noise = noise.max(1);
        Self {
            buf,
            started,
            recorded: 0,
            block_sum: 0,
            block_len: 0,
            speech_run: 0,
            heard_speech: false,
            last_speech: started,
            last_asr_change: None,
            asr_text: String::new(),
            idle_noise: noise,
            noise,
            peak: 0,
            threshold: speech_threshold(noise),
            finished: false,
            end_reason: "max",
        }
    }

    pub fn push_pcm24(&mut self, sample: i32) {
        self.push_pcm16(pcm24_to_pcm16(sample));
    }

    pub fn push_pcm16(&mut self, pcm: i16) {
        if self.finished || self.recorded >= self.buf.len() {
            return;
        }
        self.buf[self.recorded] = pcm;
        self.recorded += 1;
        self.block_sum = self.block_sum.saturating_add(pcm.unsigned_abs() as u32);
        self.block_len += 1;
        if self.block_len < BLOCK_SAMPLES {
            return;
        }
        self.finish_block();
    }

    pub fn push_pcm16_slice(&mut self, pcm: &[i16]) {
        for &sample in pcm {
            self.push_pcm16(sample);
        }
    }

    /// AFE VAD 已确认说话时，直接记为听到人声，避免能量阈值漏掉轻声。
    pub fn note_afe_speech(&mut self, speech: bool) {
        if speech {
            self.heard_speech = true;
            self.last_speech = Instant::now();
        }
    }

    pub fn poll_timeout(&mut self) {
        let elapsed = self.started.elapsed();
        if !self.heard_speech && elapsed >= NO_SPEECH {
            self.mark_finished("nospeech");
        } else if self.heard_speech
            && elapsed >= MIN_RECORD
            && Instant::now().duration_since(self.last_speech) >= SILENCE_END
        {
            self.mark_finished("silence");
        } else if self.asr_stable_elapsed() {
            self.mark_finished("asr");
        } else if elapsed >= Duration::from_secs(MAX_RECORD_SECONDS as u64)
            || self.recorded >= self.buf.len()
        {
            self.mark_finished("max");
        }
    }

    /// ASR 已经给出文本时，即使能量 VAD 没判到说话，也按有话处理。
    pub fn note_asr_text(&mut self, text: &str) {
        let text = text.trim();
        if text.is_empty() || text == self.asr_text {
            return;
        }
        self.asr_text.clear();
        self.asr_text.push_str(text);
        self.last_asr_change = Some(Instant::now());
        self.heard_speech = true;
        self.last_speech = Instant::now();
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    pub fn heard_speech(&self) -> bool {
        self.heard_speech
    }

    pub fn pcm(&self) -> &[i16] {
        &self.buf[..self.recorded]
    }

    pub fn finish(self) -> Utterance {
        info!(
            "utterance: {} samples, {} ms, speech={} peak={} noise={} thresh={} end={}",
            self.recorded,
            self.recorded * 1000 / SAMPLE_RATE as usize,
            self.heard_speech,
            self.peak,
            self.noise,
            self.threshold,
            self.end_reason
        );
        Utterance {
            samples: self.recorded,
            heard_speech: self.heard_speech,
        }
    }

    fn mark_finished(&mut self, reason: &'static str) {
        if !self.finished {
            self.finished = true;
            self.end_reason = reason;
        }
    }

    fn finish_block(&mut self) {
        let mean_abs = self.block_sum / BLOCK_SAMPLES as u32;
        self.block_sum = 0;
        self.block_len = 0;
        self.peak = self.peak.max(mean_abs);

        let now = Instant::now();
        let elapsed = now.duration_since(self.started);
        self.threshold = if self.heard_speech {
            continue_threshold(self.noise)
        } else {
            speech_threshold(self.noise)
        };
        if mean_abs >= self.threshold {
            self.speech_run = self.speech_run.saturating_add(1);
            if self.heard_speech || self.speech_run >= SPEECH_BLOCKS {
                self.heard_speech = true;
                self.last_speech = now;
            }
        } else {
            self.speech_run = 0;
            // 说话前后都跟踪环境底噪，避免把房间噪声当成还在说话。
            if mean_abs
                <= self
                    .noise
                    .saturating_add(self.noise / 3)
                    .max(self.noise + 12)
            {
                self.noise = if self.noise == 0 {
                    mean_abs.max(1)
                } else {
                    ((self.noise * 7) + mean_abs) / 8
                }
                .max(self.idle_noise)
                .max(1);
            }
        }

        if self.heard_speech
            && elapsed >= MIN_RECORD
            && now.duration_since(self.last_speech) >= SILENCE_END
        {
            self.mark_finished("silence");
        } else if self.asr_stable_elapsed() {
            self.mark_finished("asr");
        } else if !self.heard_speech && elapsed >= NO_SPEECH {
            self.mark_finished("nospeech");
        } else if elapsed >= Duration::from_secs(MAX_RECORD_SECONDS as u64) {
            self.mark_finished("max");
        }
    }

    fn asr_stable_elapsed(&self) -> bool {
        if self.asr_text.is_empty() {
            return false;
        }
        let Some(changed) = self.last_asr_change else {
            return false;
        };
        self.started.elapsed() >= MIN_RECORD && changed.elapsed() >= ASR_STABLE_END
    }
}

/// 从当前麦克风流录音，直到静音、超时或缓冲写满。
pub fn record_utterance(
    stream: &mut Inmp441Stream<'_>,
    scratch: &mut [u8],
    buf: &mut [i16],
) -> Utterance {
    let mut capture = VadCapture::new(buf, MIN_SPEECH_MARGIN);
    while !capture.finished() {
        stream
            .read_samples(scratch, |sample| capture.push_pcm24(sample))
            .unwrap();
        capture.poll_timeout();
    }
    capture.finish()
}

fn noise_from_ignore(levels: &[u32; START_IGNORE_BLOCKS]) -> u32 {
    let mut sorted = *levels;
    sorted.sort_unstable();
    // 用偏低的一半做底噪，避开唤醒尾音，也不取最小值以免低估环境声。
    let half = START_IGNORE_BLOCKS / 2;
    let sum: u32 = sorted[..half].iter().copied().sum();
    (sum / half as u32).max(1)
}

fn speech_threshold(noise: u32) -> u32 {
    noise
        .saturating_add((noise / 2).max(MIN_SPEECH_MARGIN))
        .max(MIN_SPEECH_MARGIN)
}

fn continue_threshold(noise: u32) -> u32 {
    noise
        .saturating_add((noise * 2 / 5).max(CONTINUE_MARGIN))
        .max(CONTINUE_MARGIN)
}
