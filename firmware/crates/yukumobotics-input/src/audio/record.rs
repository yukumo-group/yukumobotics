//! PSRAM 录音缓冲。采集侧追加并发布长度，ASR 侧只读已发布前缀。

use std::mem::{align_of, size_of};
use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;
use std::slice;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use esp_idf_svc::sys::{MALLOC_CAP_8BIT, MALLOC_CAP_SPIRAM, heap_caps_free, heap_caps_malloc};

use yukumobotics_config::{audio, utterance};

pub const SAMPLE_RATE: u32 = audio::SAMPLE_RATE;
const MAX_RECORD_SECONDS: usize = utterance::MAX_RECORD_SECONDS;
pub const MAX_SAMPLES: usize = SAMPLE_RATE as usize * MAX_RECORD_SECONDS;

struct RecordingInner {
    ptr: NonNull<i16>,
    len: usize,
    written: AtomicUsize,
    done: AtomicBool,
}

// 采集侧只追加写入，ASR 只读已发布前缀。指针在 Arc 存活期间有效。
unsafe impl Send for RecordingInner {}
unsafe impl Sync for RecordingInner {}

impl Drop for RecordingInner {
    fn drop(&mut self) {
        unsafe {
            heap_caps_free(self.ptr.as_ptr().cast());
        }
    }
}

pub struct PsramPcmBuffer {
    inner: Arc<RecordingInner>,
}

/// ASR 线程只读句柄。长度用 Acquire 读取，对应写入侧的 Release 发布。
#[derive(Clone)]
pub struct SharedPcm {
    inner: Arc<RecordingInner>,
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
            inner: Arc::new(RecordingInner {
                ptr,
                len: max_samples,
                written: AtomicUsize::new(0),
                done: AtomicBool::new(false),
            }),
        })
    }

    pub fn share(&self) -> SharedPcm {
        SharedPcm {
            inner: Arc::clone(&self.inner),
        }
    }

    pub fn begin_utterance(&self) {
        self.inner.written.store(0, Ordering::Release);
        self.inner.done.store(false, Ordering::Release);
    }

    pub fn publish(&self, written: usize) {
        let written = written.min(self.inner.len);
        self.inner.written.store(written, Ordering::Release);
    }

    pub fn finish_utterance(&self, written: usize) {
        self.publish(written);
        self.inner.done.store(true, Ordering::Release);
    }
}

impl SharedPcm {
    pub fn pcm(&self) -> &[i16] {
        let n = self
            .inner
            .written
            .load(Ordering::Acquire)
            .min(self.inner.len);
        unsafe { slice::from_raw_parts(self.inner.ptr.as_ptr(), n) }
    }

    pub fn publish(&self, written: usize) {
        let written = written.min(self.inner.len);
        self.inner.written.store(written, Ordering::Release);
    }

    pub fn is_done(&self) -> bool {
        self.inner.done.load(Ordering::Acquire)
    }
}

impl Deref for PsramPcmBuffer {
    type Target = [i16];

    fn deref(&self) -> &[i16] {
        unsafe { slice::from_raw_parts(self.inner.ptr.as_ptr(), self.inner.len) }
    }
}

impl DerefMut for PsramPcmBuffer {
    fn deref_mut(&mut self) -> &mut [i16] {
        unsafe { slice::from_raw_parts_mut(self.inner.ptr.as_ptr(), self.inner.len) }
    }
}
