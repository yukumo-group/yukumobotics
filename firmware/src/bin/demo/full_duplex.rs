//! Full-duplex audio demo: simultaneous 500Hz sine playback + INMP441 capture.
//! Run with:
//! cargo run --release --bin full_duplex
//!
//! INMP441 (I2S0): VDD=3V3, GND=GND, L/R=GND,
//!     SCK=GPIO15, WS=GPIO16, SD=GPIO17.
//! MAX98357A (I2S1): VIN=AMP_VDD, GND=common GND, GAIN=NC, SD=GPIO47 via U3/R12,
//!     BCLK=GPIO6, LRC=GPIO7, DIN=GPIO8.
//! Speaker only across SPK+ and SPK-. Disconnect servos for this lab.
//! BOOT=GPIO0 active low: press to toggle playback mute (recording unaffected).
//! WS2812 (GPIO48): displays microphone RMS brightness.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use yukumobotics::config::pins;

use esp_idf_svc::hal::gpio::{AnyIOPin, PinDriver, Pull};
use esp_idf_svc::hal::i2s::I2sDriver;
use esp_idf_svc::hal::peripherals::Peripherals;
use log::{info, warn};
use yukumobotics::config::{audio, demo};
use yukumobotics_input::inmp441::{Inmp441, Inmp441Config};
use yukumobotics_input::level::{BrightnessFilter, RmsAccumulator};
use yukumobotics_output::max98357a::{Max98357a, Max98357aConfig};
use yukumobotics_output::ws2812::{Hsv, Ws2812};

const SAMPLE_RATE: u32 = audio::SAMPLE_RATE;
const TONE_HZ: u32 = demo::full_duplex::TONE_HZ;
const AMPLITUDE: i32 = demo::full_duplex::AMPLITUDE;

const WINDOW_FRAMES: u32 = demo::full_duplex::WINDOW_FRAMES as u32;
const NOISE_FLOOR: u32 = demo::full_duplex::NOISE_FLOOR as u32;
const LOUD_LEVEL: u32 = demo::full_duplex::LOUD_LEVEL as u32;
const MAX_BRIGHTNESS: u32 = demo::full_duplex::MAX_BRIGHTNESS as u32;
const LED_HUE: u16 = demo::full_duplex::LED_HUE;
const LED_SATURATION: u8 = demo::full_duplex::LED_SATURATION;

const DEBOUNCE: Duration = Duration::from_millis(demo::full_duplex::DEBOUNCE_MS as u64);
const POLL_INTERVAL: Duration = Duration::from_millis(demo::full_duplex::POLL_INTERVAL_MS as u64);
const STATS_INTERVAL: Duration = Duration::from_millis(demo::full_duplex::STATS_INTERVAL_MS as u64);

static TX_MUTED: AtomicBool = AtomicBool::new(false);
static RX_FRAMES: AtomicU32 = AtomicU32::new(0);
static TX_FRAMES: AtomicU32 = AtomicU32::new(0);
static RX_ERRORS: AtomicU32 = AtomicU32::new(0);
static TX_ERRORS: AtomicU32 = AtomicU32::new(0);
static LAST_RMS: AtomicU32 = AtomicU32::new(0);

const ONE: i32 = 1 << 30;
const K: i32 = 652_032_874;
const ATAN: [i32; 16] = [
    134217728, 79233351, 41864727, 21251189, 10666833, 5338616, 2669960, 1335061, 667541, 333772,
    166886, 83443, 41722, 20861, 10430, 5215,
];

const fn cordic_sin(mut z: i32) -> i32 {
    let mut x = K;
    let mut y = 0i32;
    let mut i = 0;
    while i < ATAN.len() {
        let d = if z >= 0 { 1 } else { -1 };
        let next_x = x - d * (y >> i);
        let next_y = y + d * (x >> i);
        z -= d * ATAN[i];
        x = next_x;
        y = next_y;
        i += 1;
    }
    y
}

const fn make_sine_lut() -> [i16; 256] {
    let mut lut = [0i16; 256];
    let mut i = 0;
    while i < 256 {
        let mut z = (i as i32) << 22; // Q30 turns
        let quarter = ONE / 4;
        let half = ONE / 2;
        if z > quarter && z < 3 * quarter {
            z = half - z;
        } else if z >= 3 * quarter {
            z -= ONE;
        }
        lut[i] = (cordic_sin(z) as i64 * AMPLITUDE as i64 / ONE as i64) as i16;
        i += 1;
    }
    lut
}

const SINE_LUT: [i16; 256] = make_sine_lut();

struct Oscillator {
    phase: u32,
    phase_step: u32,
}

impl Oscillator {
    fn new(freq: u32, sample_rate: u32) -> Self {
        assert!(sample_rate > 0 && (freq as u64) * 2 < sample_rate as u64);
        let phase_step = (((freq as u64) << 32) / sample_rate as u64) as u32;
        Self {
            phase: 0,
            phase_step,
        }
    }

    fn next_sample(&mut self) -> i16 {
        let index = (self.phase >> 24) as usize;
        let sample = SINE_LUT[index];
        self.phase = self.phase.wrapping_add(self.phase_step);
        sample
    }
}

fn rms_to_brightness(rms: u32) -> u8 {
    let level = rms.clamp(NOISE_FLOOR, LOUD_LEVEL) - NOISE_FLOOR;
    (level * MAX_BRIGHTNESS / (LOUD_LEVEL - NOISE_FLOOR)) as u8
}

fn audio_rx_thread(mic: Inmp441<'static>, led_pin: esp_idf_svc::hal::gpio::AnyIOPin<'static>) {
    let mut led = Ws2812::new(led_pin).unwrap();
    led.off().unwrap();
    let mut stream = mic.start().unwrap();
    let mut scratch = [0u8; 1024];
    let mut acc = RmsAccumulator::new();
    let mut filter = BrightnessFilter::new();

    loop {
        match stream.read_samples(&mut scratch, |sample| {
            acc.add(sample);
            if acc.count() >= WINDOW_FRAMES {
                let rms = acc.rms();
                LAST_RMS.store(rms, Ordering::Relaxed);
                let target = rms_to_brightness(rms);
                let brightness = filter.update(target);
                if led
                    .set_hsv(Hsv::new(LED_HUE, LED_SATURATION, brightness))
                    .is_err()
                {
                    RX_ERRORS.fetch_add(1, Ordering::Relaxed);
                }
                acc.reset();
            }
        }) {
            Ok(frames) => {
                RX_FRAMES.fetch_add(frames as u32, Ordering::Relaxed);
            }
            Err(err) => {
                RX_ERRORS.fetch_add(1, Ordering::Relaxed);
                warn!("RX DMA error: {:?}", err);
            }
        }
    }
}

fn audio_tx_thread(amp: Max98357a<'static>) {
    let mut osc = Oscillator::new(TONE_HZ, SAMPLE_RATE);
    let mut stream = amp
        .start_mono(move || {
            let sample = osc.next_sample();
            TX_FRAMES.fetch_add(1, Ordering::Relaxed);
            if TX_MUTED.load(Ordering::Relaxed) {
                0
            } else {
                sample
            }
        })
        .unwrap();

    loop {
        if TX_MUTED.load(Ordering::Relaxed) && stream.mute().is_err() {
            break;
        }
        if let Err(err) = stream.refill() {
            TX_ERRORS.fetch_add(1, Ordering::Relaxed);
            warn!("TX DMA error, muted: {:?}", err);
            break;
        }
    }
}

fn main() {
    yukumobotics::startup();

    let p = Peripherals::take().unwrap();
    let (_, mut board_pins) = yukumobotics_board::gpio_map::BoardPins::new(p.pins);

    let boot = PinDriver::input(board_pins.take(pins::BOOT), Pull::Up).unwrap();
    let led_pin = board_pins.take(pins::LED);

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
    let mic = Inmp441::new(rx, mic_config);

    let amp = Max98357a::new(
        p.i2s1,
        board_pins.take(pins::MAX98357A_BCLK),
        board_pins.take(pins::MAX98357A_LRC),
        board_pins.take(pins::MAX98357A_DIN),
        board_pins.take(pins::MAX98357A_SD),
        Max98357aConfig::default().with_sample_rate(SAMPLE_RATE),
    )
    .unwrap();

    info!(
        "Full-duplex ready: {}Hz sine TX + {}Hz mic RX; press BOOT to toggle mute",
        TONE_HZ, SAMPLE_RATE
    );

    thread::Builder::new()
        .name("audio_rx".into())
        .stack_size(demo::full_duplex::TASK_STACK)
        .spawn(move || audio_rx_thread(mic, led_pin))
        .unwrap();

    thread::Builder::new()
        .name("audio_tx".into())
        .stack_size(demo::full_duplex::TASK_STACK)
        .spawn(move || audio_tx_thread(amp))
        .unwrap();

    let mut press_since: Option<Instant> = None;
    let mut toggled_for_press = false;
    let mut last_report = Instant::now();

    loop {
        if boot.is_low() {
            let start = *press_since.get_or_insert_with(Instant::now);
            if !toggled_for_press && start.elapsed() >= DEBOUNCE {
                let muted = !TX_MUTED.load(Ordering::Relaxed);
                TX_MUTED.store(muted, Ordering::Relaxed);
                toggled_for_press = true;
                info!("Playback muted={}", muted);
            }
        } else {
            press_since = None;
            toggled_for_press = false;
        }

        if last_report.elapsed() >= STATS_INTERVAL {
            last_report = Instant::now();
            let rx_frames = RX_FRAMES.swap(0, Ordering::Relaxed);
            let tx_frames = TX_FRAMES.swap(0, Ordering::Relaxed);
            let rx_err = RX_ERRORS.swap(0, Ordering::Relaxed);
            let tx_err = TX_ERRORS.swap(0, Ordering::Relaxed);
            let muted = TX_MUTED.load(Ordering::Relaxed);
            let rms = LAST_RMS.load(Ordering::Relaxed);
            info!(
                "1s stats: rx_frames={} tx_frames={} rx_err={} tx_err={} muted={} rms={}",
                rx_frames, tx_frames, rx_err, tx_err, muted, rms
            );
        }

        thread::sleep(POLL_INTERVAL);
    }
}
