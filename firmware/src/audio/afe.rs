//! ESP-SR AFE 的 Rust 封装。只处理 PCM 和 VAD 结果。

use std::ffi::c_int;
use std::sync::Mutex;

unsafe extern "C" {
    fn fumo_afe_init() -> c_int;
    fn fumo_afe_feed_size() -> c_int;
    fn fumo_afe_feed(mic: *const i16, reference: *const i16, samples: c_int) -> c_int;
    fn fumo_afe_fetch(
        output: *mut i16,
        capacity: c_int,
        samples: *mut c_int,
        vad_state: *mut c_int,
        timeout_ms: c_int,
    ) -> c_int;
    fn fumo_afe_destroy();
}

static AFE_LOCK: Mutex<()> = Mutex::new(());

pub struct AfeEngine {
    feed_size: usize,
}

#[derive(Clone, Debug)]
pub struct AfeFrame {
    pub pcm: Vec<i16>,
    pub speech: bool,
}

impl AfeEngine {
    pub fn new() -> Result<Self, String> {
        let _guard = AFE_LOCK.lock().map_err(|_| "afe lock poisoned".to_string())?;
        let rc = unsafe { fumo_afe_init() };
        if rc != 0 {
            return Err("afe init failed".into());
        }
        let feed_size = unsafe { fumo_afe_feed_size() };
        if feed_size <= 0 {
            return Err("afe feed size invalid".into());
        }
        Ok(Self {
            feed_size: feed_size as usize,
        })
    }

    pub fn feed_size(&self) -> usize {
        self.feed_size
    }

    pub fn feed(&self, mic: &[i16], reference: &[i16]) -> Result<(), String> {
        if mic.len() != self.feed_size || reference.len() != self.feed_size {
            return Err("afe feed size mismatch".into());
        }
        let rc = unsafe { fumo_afe_feed(mic.as_ptr(), reference.as_ptr(), self.feed_size as c_int) };
        if rc != 0 {
            Err("afe feed failed".into())
        } else {
            Ok(())
        }
    }

    pub fn fetch(&self, timeout_ms: i32) -> Result<Option<AfeFrame>, String> {
        let mut pcm = vec![0i16; self.feed_size.max(1024)];
        let mut samples = 0;
        let mut vad_state = 0;
        let rc = unsafe {
            fumo_afe_fetch(
                pcm.as_mut_ptr(),
                pcm.len() as c_int,
                &mut samples,
                &mut vad_state,
                timeout_ms,
            )
        };
        if rc != 0 {
            return Ok(None);
        }
        pcm.truncate(samples.max(0) as usize);
        Ok(Some(AfeFrame {
            pcm,
            speech: vad_state != 0,
        }))
    }
}

impl Drop for AfeEngine {
    fn drop(&mut self) {
        if let Ok(_guard) = AFE_LOCK.lock() {
            unsafe { fumo_afe_destroy() };
        }
    }
}
