//! 采集线程送出的一帧麦克风 PCM16。采样放在 PSRAM，避免占内部 RAM。

use std::fmt;
use std::ops::Deref;
use std::ptr::NonNull;

use esp_idf_svc::sys::{MALLOC_CAP_8BIT, MALLOC_CAP_SPIRAM, heap_caps_free, heap_caps_malloc};

#[derive(Clone)]
pub struct CaptureFrame {
    pub pcm: PsramSamples,
}

pub struct PsramSamples {
    ptr: NonNull<i16>,
    len: usize,
}

impl Clone for PsramSamples {
    fn clone(&self) -> Self {
        Self::from_slice(self).expect("PSRAM sample clone")
    }
}

unsafe impl Send for PsramSamples {}
unsafe impl Sync for PsramSamples {}

impl PsramSamples {
    pub fn from_slice(samples: &[i16]) -> Option<Self> {
        let bytes = samples.len().checked_mul(std::mem::size_of::<i16>())?;
        let raw = unsafe {
            heap_caps_malloc(
                bytes.max(std::mem::size_of::<i16>()),
                MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT,
            )
        };
        let ptr = NonNull::new(raw.cast::<i16>())?;
        if !samples.is_empty() {
            unsafe {
                std::ptr::copy_nonoverlapping(samples.as_ptr(), ptr.as_ptr(), samples.len());
            }
        }
        Some(Self {
            ptr,
            len: samples.len(),
        })
    }
}

impl Deref for PsramSamples {
    type Target = [i16];

    fn deref(&self) -> &[i16] {
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl<'a> IntoIterator for &'a PsramSamples {
    type Item = &'a i16;
    type IntoIter = std::slice::Iter<'a, i16>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Drop for PsramSamples {
    fn drop(&mut self) {
        unsafe {
            heap_caps_free(self.ptr.as_ptr().cast());
        }
    }
}

impl fmt::Debug for PsramSamples {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
