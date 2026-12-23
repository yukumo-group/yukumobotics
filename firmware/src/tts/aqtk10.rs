//! AquesTalk10 Xtensa 打包的 Rust FFI。合成结果是带 WAV 头的完整文件。

use std::ffi::CString;
use std::os::raw::{c_char, c_int};
use std::sync::Once;

use log::warn;

use crate::secrets;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Aqtk10Voice {
    pub bas: i32,
    pub spd: i32,
    pub vol: i32,
    pub pit: i32,
    pub acc: i32,
    pub lmd: i32,
    pub fsc: i32,
}

impl Aqtk10Voice {
    /// 官方 F1 预设：bas/spd/vol/pit/acc/lmd/fsc 全 100 档中的女声。
    pub const F1: Self = Self {
        bas: 0,
        spd: 100,
        vol: 100,
        pit: 100,
        acc: 100,
        lmd: 100,
        fsc: 100,
    };

    pub const fn with_vol(mut self, vol: i32) -> Self {
        self.vol = vol;
        self
    }
}

unsafe extern "C" {
    fn aqtk_init();
    fn aqtk_synthe_utf8(voice: *const Aqtk10Voice, koe: *const c_char, size: *mut c_int)
    -> *mut u8;
    fn aqtk_free_wave(wav: *mut u8);
    fn aqtk_set_dev_key(key: *const c_char) -> c_int;
}

static INIT: Once = Once::new();

pub fn init() {
    INIT.call_once(|| {
        unsafe { aqtk_init() }
        apply_dev_key();
    });
}

fn apply_dev_key() {
    apply_dev_key_now();
}

pub fn apply_dev_key_now() {
    let dev_key = secrets::aqtk10_dev_key();
    if dev_key.is_empty() {
        return;
    }
    let Ok(key) = CString::new(dev_key) else {
        warn!("AquesTalk10 development license key is invalid");
        return;
    };
    let rc = unsafe { aqtk_set_dev_key(key.as_ptr()) };
    if rc != 0 {
        warn!("AquesTalk10 development license key was rejected");
    }
}

pub struct Wav {
    ptr: *mut u8,
    len: usize,
}

impl Wav {
    pub fn as_bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}

impl Drop for Wav {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe { aqtk_free_wave(self.ptr) }
        }
    }
}

pub fn synthesize_utf8(voice: Aqtk10Voice, koe: &str) -> Result<Wav, i32> {
    init();
    let cstr = CString::new(koe).map_err(|_| 0x68)?;
    let mut size: c_int = 0;
    let ptr = unsafe { aqtk_synthe_utf8(&voice, cstr.as_ptr(), &mut size) };
    if ptr.is_null() || size <= 0 {
        return Err(if size != 0 { size } else { -1 });
    }
    Ok(Wav {
        ptr,
        len: size as usize,
    })
}

pub fn wav_sample_rate(wav: &[u8]) -> Option<u32> {
    if wav.len() < 28 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return None;
    }
    Some(u32::from_le_bytes(wav[24..28].try_into().ok()?))
}

pub fn wav_pcm16_mono(wav: &[u8]) -> Option<&[u8]> {
    if wav.len() < 44 || &wav[0..4] != b"RIFF" {
        return None;
    }
    let mut offset = 12;
    while offset + 8 <= wav.len() {
        let id = &wav[offset..offset + 4];
        let size = u32::from_le_bytes(wav[offset + 4..offset + 8].try_into().ok()?) as usize;
        let data_at = offset + 8;
        if id == b"data" {
            let end = data_at.checked_add(size)?;
            return wav.get(data_at..end.min(wav.len()));
        }
        offset = data_at.checked_add(size)?.checked_add(size % 2)?;
    }
    None
}
