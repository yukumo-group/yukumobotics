//! 播放参考环形缓冲。保存真正送往 I2S 的单声道采样，含静音。

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

const MAX_SAMPLES: usize = 16_000;

#[derive(Clone, Default)]
pub struct PlaybackReference {
    inner: Arc<Mutex<VecDeque<i16>>>,
}

impl PlaybackReference {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(VecDeque::with_capacity(MAX_SAMPLES))),
        }
    }

    pub fn push(&self, sample: i16) {
        if let Ok(mut buf) = self.inner.lock() {
            if buf.len() >= MAX_SAMPLES {
                buf.pop_front();
            }
            buf.push_back(sample);
        }
    }

    pub fn pop_exact(&self, out: &mut [i16]) {
        let Ok(mut buf) = self.inner.lock() else {
            out.fill(0);
            return;
        };
        for slot in out.iter_mut() {
            *slot = buf.pop_front().unwrap_or(0);
        }
    }
}
