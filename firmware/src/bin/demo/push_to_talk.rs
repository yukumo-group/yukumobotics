//! Lab 7: hold BOOT to record, release to play back. ESP32-S3 N16R8.
//! Run with:
//! cargo run --release --bin push_to_talk
//!
//! INMP441 (I2S0): VDD=3V3, GND=GND, L/R=GND,
//!     SCK=GPIO15, WS=GPIO16, SD=GPIO17.
//! MAX98357A (I2S1): VIN=AMP_VDD, GND=common GND, GAIN=NC, SD=GPIO47 via U3/R12,
//!     BCLK=GPIO6, LRC=GPIO7, DIN=GPIO8.
//! Speaker only across SPK+ and SPK-. Disconnect servos for this lab.
//! BOOT=GPIO0 active low; release BOOT before reset/power-on.
//!
//! BLUE: ready. RED: recording. YELLOW: limit reached, release to play.
//! GREEN: playing. OFF: microphone warming up.

use std::cell::Cell;
use std::mem::{align_of, size_of};
use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;
use std::slice;
use std::thread;
use std::time::{Duration, Instant};
use yukumobotics::config::pins;

use esp_idf_svc::hal::gpio::{AnyIOPin, Input, PinDriver, Pull};
use esp_idf_svc::hal::i2s::I2sDriver;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::sys::{
    MALLOC_CAP_8BIT, MALLOC_CAP_SPIRAM, heap_caps_free, heap_caps_get_total_size, heap_caps_malloc,
};
use log::{info, warn};
use yukumobotics::config::{audio, demo};
use yukumobotics_input::inmp441::{Inmp441, Inmp441Config, Inmp441Stream, pcm24_to_pcm16};
use yukumobotics_output::max98357a::{Max98357a, Max98357aConfig};
use yukumobotics_output::ws2812::{Rgb, Ws2812};

const SAMPLE_RATE: u32 = audio::SAMPLE_RATE;
const MAX_RECORD_SECONDS: usize = demo::push_to_talk::MAX_RECORD_SECONDS;
const MAX_SAMPLES: usize = SAMPLE_RATE as usize * MAX_RECORD_SECONDS;
// Enqueue extra silence before disabling TX so the last recorded sample finishes playing.
const DRAIN_SAMPLES: usize = demo::push_to_talk::DRAIN_SAMPLES;
const DEBOUNCE: Duration = Duration::from_millis(demo::push_to_talk::DEBOUNCE_MS as u64);
const PLAYBACK_GAIN: i32 = demo::push_to_talk::PLAYBACK_GAIN;

/// PSRAM 中分配的 PCM16 录音缓冲区
struct PsramPcmBuffer {
    ptr: NonNull<i16>,
    len: usize,
}

impl PsramPcmBuffer {
    fn allocate(max_samples: usize) -> Option<Self> {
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

/// Consume RX data while waiting for a debounced button state.
/// Without draining DMA, its RX ring could fill before recording even begins.
fn wait_button(
    mic: &mut Inmp441Stream<'_>,
    scratch: &mut [u8],
    boot: &PinDriver<'_, Input>,
    pressed: bool,
) {
    let mut since = None;
    loop {
        if boot.is_low() == pressed {
            let start = *since.get_or_insert_with(Instant::now);
            if start.elapsed() >= DEBOUNCE {
                return;
            }
        } else {
            since = None;
        }
        mic.read_samples(scratch, |_| {}).unwrap();
    }
}

fn playback_sample(sample: i16) -> i16 {
    (sample as i32 * PLAYBACK_GAIN).clamp(i16::MIN as i32, i16::MAX as i32) as i16
}

fn main() {
    yukumobotics::startup();

    let p = Peripherals::take().unwrap();
    let (_, mut board_pins) = yukumobotics_board::gpio_map::BoardPins::new(p.pins);

    let psram_total = unsafe { heap_caps_get_total_size(MALLOC_CAP_SPIRAM) };
    info!("Detected PSRAM: {} bytes", psram_total);
    if psram_total == 0 {
        warn!("PSRAM unavailable; check board/module and sdkconfig.defaults PSRAM mode");
        loop {
            thread::sleep(Duration::from_secs(1));
        }
    }

    let mut recording = PsramPcmBuffer::allocate(MAX_SAMPLES)
        .expect("Failed to allocate recording buffer in PSRAM");
    info!(
        "Recording buffer: {} bytes, max {} ms",
        recording.len() * size_of::<i16>(),
        recording.len() * 1000 / SAMPLE_RATE as usize
    );

    let boot = PinDriver::input(board_pins.take(pins::BOOT), Pull::Up).unwrap();
    let mut led = Ws2812::new(board_pins.take(pins::LED)).unwrap();

    let mic_config = Inmp441Config::default().with_sample_rate(SAMPLE_RATE);
    let rx = I2sDriver::new_std_rx(
        p.i2s0,
        &mic_config.i2s_config(),
        board_pins.take(pins::INMP441_SCK),
        board_pins.take(pins::INMP441_SD),
        AnyIOPin::none(),
        board_pins.take(pins::INMP441_WS),
    )
    .unwrap();
    let mut mic = Inmp441::new(rx, mic_config);

    let mut amp = Max98357a::new(
        p.i2s1,
        board_pins.take(pins::MAX98357A_BCLK),
        board_pins.take(pins::MAX98357A_LRC),
        board_pins.take(pins::MAX98357A_DIN),
        board_pins.take(pins::MAX98357A_SD),
        Max98357aConfig::default().with_sample_rate(SAMPLE_RATE),
    )
    .unwrap();
    let mut scratch = [0u8; 1024];

    loop {
        // WARMUP: discard until driver's 500ms warmup completes.
        led.off().unwrap();
        let mut rx = mic.start().unwrap();
        while rx.read_samples(&mut scratch, |_| {}).unwrap() == 0 {}

        // Require a released button first. Ignore presses during playback/warmup.
        wait_button(&mut rx, &mut scratch, &boot, false);
        led.set_rgb(Rgb::new(0, 0, 24)).unwrap();
        info!("Ready: hold BOOT to record");
        wait_button(&mut rx, &mut scratch, &boot, true);

        // RECORD: only mono PCM16 is stored, not raw 32-bit stereo DMA data.
        led.set_rgb(Rgb::new(32, 0, 0)).unwrap();
        info!("Recording");
        let mut recorded = 0usize;
        let mut release_since = None;
        while recorded < recording.len() {
            if boot.is_low() {
                release_since = None;
            } else {
                let start = *release_since.get_or_insert_with(Instant::now);
                if start.elapsed() >= DEBOUNCE {
                    break;
                }
            }
            rx.read_samples(&mut scratch, |sample| {
                if recorded < recording.len() {
                    recording[recorded] = pcm24_to_pcm16(sample);
                    recorded += 1;
                }
            })
            .unwrap();
        }

        // FULL: stop writing; continue draining DMA until user releases BOOT.
        if recorded == recording.len() {
            led.set_rgb(Rgb::new(32, 20, 0)).unwrap();
            info!("Recording limit reached; release BOOT");
            wait_button(&mut rx, &mut scratch, &boot, false);
        }

        info!(
            "Recorded {} samples, {} ms",
            recorded,
            recorded * 1000 / SAMPLE_RATE as usize
        );
        mic = rx.stop().unwrap(); // No listening during playback; avoid feedback.

        // PLAY: source callback feeds recorded samples then silence.
        if recorded != 0 {
            led.set_rgb(Rgb::new(0, 32, 0)).unwrap();
            let samples = &recording[..recorded];
            let sent = Cell::new(0usize);
            let mut tx = amp
                .start_mono(|| {
                    let i = sent.get();
                    sent.set(i + 1);
                    if i < samples.len() {
                        playback_sample(samples[i])
                    } else {
                        0
                    }
                })
                .unwrap();

            // "Enqueued" != "already played". Drain with extra silence first.
            while sent.get() < samples.len() + DRAIN_SAMPLES {
                tx.refill().unwrap();
            }
            let (returned_amp, _) = tx.stop().unwrap();
            amp = returned_amp;
            info!("Playback complete");
        }
        // Loop returns to WARMUP; next press overwrites the previous clip.
    }
}
