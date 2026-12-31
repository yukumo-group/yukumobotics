//! 能量 VAD：待命估底噪，唤醒后按静音、转写稳定或超时截句。

use std::time::{Duration, Instant};

use log::info;

use super::record::{SAMPLE_RATE, SharedPcm};
use crate::tuning::utterance;

const MAX_RECORD_SECONDS: usize = utterance::MAX_RECORD_SECONDS;
const BLOCK_SAMPLES: usize = utterance::BLOCK_SAMPLES;
const SPEECH_BLOCKS: u32 = utterance::SPEECH_BLOCKS as u32;
const START_IGNORE_BLOCKS: usize = utterance::START_IGNORE_BLOCKS;

fn min_record() -> Duration {
    Duration::from_millis(crate::settings::UTTERANCE.get().min_record_ms as u64)
}

fn silence_end() -> Duration {
    Duration::from_millis(crate::settings::UTTERANCE.get().silence_end_ms as u64)
}

fn asr_stable_end() -> Duration {
    Duration::from_millis(crate::settings::UTTERANCE.get().asr_stable_end_ms as u64)
}

fn no_speech() -> Duration {
    Duration::from_millis(crate::settings::UTTERANCE.get().no_speech_ms as u64)
}

fn follow_up_no_text() -> Duration {
    Duration::from_millis(crate::settings::UTTERANCE.get().follow_up_no_text_ms as u64)
}

fn min_speech_margin() -> u32 {
    crate::settings::UTTERANCE.get().min_speech_margin
}

fn continue_margin() -> u32 {
    crate::settings::UTTERANCE.get().continue_margin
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
    idle_floor: u32,
}

impl AmbientNoise {
    pub fn new() -> Self {
        let block_ms = (BLOCK_SAMPLES as u32 * 1000 / SAMPLE_RATE).max(1);
        let sample_every_blocks = (crate::settings::UTTERANCE.get().noise_sample_interval_ms
            / block_ms)
            .max(START_IGNORE_BLOCKS as u32) as usize;
        Self {
            noise: min_speech_margin(),
            block_sum: 0,
            block_len: 0,
            window: [0; START_IGNORE_BLOCKS],
            window_count: 0,
            blocks_since_sample: 0,
            sample_every_blocks,
            sampled_once: false,
            idle_floor: min_speech_margin(),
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
            self.idle_floor = self.noise;
            self.window_count = 0;
            self.blocks_since_sample = 0;
            self.sampled_once = true;
        }
    }

    pub fn level(&self) -> u32 {
        self.noise.max(self.idle_floor).max(1)
    }

    fn is_ambient(&self, mean_abs: u32) -> bool {
        if !self.sampled_once {
            return true;
        }
        mean_abs
            <= self
                .noise
                .saturating_add(self.noise / 2)
                .max(self.noise + min_speech_margin())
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
    publisher: Option<SharedPcm>,
    no_text_limit: Option<Duration>,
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
            publisher: None,
            no_text_limit: None,
        }
    }

    pub fn set_follow_up(&mut self, follow_up: bool) {
        self.no_text_limit = follow_up.then_some(follow_up_no_text());
    }

    pub fn set_publisher(&mut self, publisher: SharedPcm) {
        self.publisher = Some(publisher);
        self.publish_written();
    }

    pub fn push_pcm16(&mut self, pcm: i16) {
        if self.finished || self.recorded >= self.buf.len() {
            return;
        }
        self.buf[self.recorded] = pcm;
        self.recorded += 1;
        self.publish_written();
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

    /// 唤醒预卷标记本轮已开始。句尾静音仍由能量 VAD 判断。
    pub fn mark_started(&mut self) {
        self.heard_speech = true;
        self.last_speech = Instant::now();
    }

    pub fn poll_timeout(&mut self) {
        let elapsed = self.started.elapsed();
        if !self.heard_speech && elapsed >= no_speech() {
            self.mark_finished("nospeech");
        } else if self.heard_speech
            && elapsed >= min_record()
            && Instant::now().duration_since(self.last_speech) >= silence_end()
        {
            self.mark_finished("silence");
        } else if self.asr_stable_elapsed() {
            self.mark_finished("asr");
        } else if self.no_text_elapsed() {
            self.mark_finished("notext");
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

    pub fn recorded(&self) -> usize {
        self.recorded
    }

    pub fn heard_speech(&self) -> bool {
        self.heard_speech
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

    fn publish_written(&self) {
        if let Some(publisher) = &self.publisher {
            publisher.publish(self.recorded);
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
            && elapsed >= min_record()
            && now.duration_since(self.last_speech) >= silence_end()
        {
            self.mark_finished("silence");
        } else if self.asr_stable_elapsed() {
            self.mark_finished("asr");
        } else if self.no_text_elapsed() {
            self.mark_finished("notext");
        } else if !self.heard_speech && elapsed >= no_speech() {
            self.mark_finished("nospeech");
        } else if elapsed >= Duration::from_secs(MAX_RECORD_SECONDS as u64) {
            self.mark_finished("max");
        }
    }

    fn no_text_elapsed(&self) -> bool {
        if !self.asr_text.is_empty() {
            return false;
        }
        let Some(limit) = self.no_text_limit else {
            return false;
        };
        let elapsed = self.started.elapsed();
        if elapsed < limit {
            return false;
        }
        // 跟听里用户已经开口时，等能量静音或转写稳定，避免半句话被 4 秒无文本截断。
        // 能量一直起伏但始终没有识别文本时，仍按无人说话时限结束，防止跟听挂住。
        if self.heard_speech && self.last_speech.elapsed() < silence_end() && elapsed < no_speech()
        {
            return false;
        }
        true
    }

    fn asr_stable_elapsed(&self) -> bool {
        if self.asr_text.is_empty() {
            return false;
        }
        let Some(changed) = self.last_asr_change else {
            return false;
        };
        self.started.elapsed() >= min_record() && changed.elapsed() >= asr_stable_end()
    }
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
        .saturating_add((noise / 2).max(min_speech_margin()))
        .max(min_speech_margin())
}

fn continue_threshold(noise: u32) -> u32 {
    noise
        .saturating_add((noise * 2 / 5).max(continue_margin()))
        .max(continue_margin())
}
