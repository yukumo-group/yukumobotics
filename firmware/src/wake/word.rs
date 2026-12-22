//! microWakeWord 流式检测的 Rust 封装。模型为 16 kHz / PCM16 / micro_speech 特征。

use std::ffi::c_int;

use esp_idf_svc::sys::EspError;

unsafe extern "C" {
    fn mww_init(
        model: *const u8,
        model_len: usize,
        probability_cutoff: u8,
        sliding_window_size: usize,
    ) -> c_int;
    fn mww_process(pcm: *const i16, sample_count: usize) -> bool;
    fn mww_last_average_probability() -> u8;
    fn mww_last_probability() -> u8;
}

pub struct WakeWord {
    _private: (),
}

impl WakeWord {
    pub fn new(
        model: &'static [u8],
        probability_cutoff: u8,
        sliding_window_size: usize,
    ) -> Result<Self, EspError> {
        let rc = unsafe {
            mww_init(
                model.as_ptr(),
                model.len(),
                probability_cutoff,
                sliding_window_size,
            )
        };
        if rc != 0 {
            return Err(EspError::from_infallible::<{ esp_idf_svc::sys::ESP_FAIL }>());
        }
        Ok(Self { _private: () })
    }

    pub fn process(&mut self, pcm: &[i16]) -> bool {
        if pcm.is_empty() {
            return false;
        }
        unsafe { mww_process(pcm.as_ptr(), pcm.len()) }
    }

    pub fn last_average_probability(&self) -> u8 {
        unsafe { mww_last_average_probability() }
    }

    pub fn last_probability(&self) -> u8 {
        unsafe { mww_last_probability() }
    }
}
