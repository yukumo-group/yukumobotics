//! 独立音阶实验：cargo run --bin max98357a_demo
//! BCLK=GPIO15 -> BCLK; WS=GPIO16 -> LRC; DOUT=GPIO17 -> DIN.
//! VIN=稳定 5V, GND 共地; 扬声器只接 SPK+ / SPK-。
#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use esp_hal::clock::CpuClock;
use esp_hal::dma_tx_stream_buffer;
use esp_hal::timer::timg::TimerGroup;
use panic_rtt_target as _;
use yukumobotics::max98357a::{Max98357a, Max98357aConfig};

esp_bootloader_esp_idf::esp_app_desc!();

const SAMPLE_RATE: u32 = 16_000;
const AMPLITUDE: i32 = 1000;
const NOTE_DURATION_MS: usize = 250;
const FRAMES_PER_NOTE: usize = SAMPLE_RATE as usize * NOTE_DURATION_MS / 1000;
const NOTES: [u32; 8] = [262, 294, 330, 349, 392, 440, 494, 523];

const ONE: i32 = 1 << 30;
const K: i32 = 652_032_874;
const ATAN: [i32; 16] = [
    134217728, 79233351, 41864727, 21251189,
    10666833, 5338616, 2669960, 1335061,
    667541, 333772, 166886, 83443,
    41722, 20861, 10430, 5215,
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
        let mut osc = Self { phase: 0, phase_step: 0 };
        osc.set_frequency(freq, sample_rate);
        osc
    }

    fn set_frequency(&mut self, freq: u32, sample_rate: u32) {
        assert!(sample_rate > 0 && (freq as u64) * 2 < sample_rate as u64);
        self.phase_step = (((freq as u64) << 32) / sample_rate as u64) as u32;
    }

    fn next_sample(&mut self) -> i16 {
        let index = (self.phase >> 24) as usize;
        let sample = SINE_LUT[index];
        self.phase = self.phase.wrapping_add(self.phase_step);
        sample
    }
}

struct Sequencer {
    osc: Oscillator,
    note_index: usize,
    remaining_frames: usize,
}

impl Sequencer {
    fn new() -> Self {
        let note_index = 0;
        let osc = Oscillator::new(NOTES[note_index], SAMPLE_RATE);
        Self { osc, note_index, remaining_frames: FRAMES_PER_NOTE }
    }

    fn next_sample(&mut self) -> i16 {
        if self.remaining_frames == 0 {
            self.note_index = (self.note_index + 1) % NOTES.len();
            self.osc.set_frequency(NOTES[self.note_index], SAMPLE_RATE);
            self.remaining_frames = FRAMES_PER_NOTE;
        }
        self.remaining_frames -= 1;
        self.osc.next_sample()
    }
}

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    rtt_target::rtt_init_defmt!();
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 65536);
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    let amp = Max98357a::new(
        peripherals.I2S0,
        peripherals.DMA_CH0,
        peripherals.GPIO15, // BCLK
        peripherals.GPIO16, // LRC / WS
        peripherals.GPIO17, // DIN on amplifier
        Max98357aConfig::default().with_sample_rate(SAMPLE_RATE),
    ).unwrap();

    // 使用已经在方波实验中验证过的 DMA 布局。
    let buffer = dma_tx_stream_buffer!(4092 * 4, 2048);
    let mut seq = Sequencer::new();
    let mut stream = amp.start_mono(buffer, move || seq.next_sample()).unwrap();

    info!("MAX98357A: C4-C5, 250ms/note");
    loop {
        stream.refill().await.unwrap();
    }
}
