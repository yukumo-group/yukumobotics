//! 独立音阶实验：cargo run --bin max98357a_demo
//! BCLK=GPIO6 -> BCLK; LRC=GPIO7 -> LRC; DIN=GPIO8 -> DIN; GAIN NC, SD=GPIO47 via U3/R12.
//! VIN=AMP_VDD, GND 共地; 扬声器只接 SPK+ / SPK-。

use esp_idf_svc::hal::peripherals::Peripherals;
use log::info;
use yukumobotics::config::pins;
use yukumobotics::config::{audio, demo};
use yukumobotics_output::max98357a::{Max98357a, Max98357aConfig};

const SAMPLE_RATE: u32 = audio::SAMPLE_RATE;
const AMPLITUDE: i32 = demo::max98357a::AMPLITUDE;
const NOTE_DURATION_MS: usize = demo::max98357a::NOTE_DURATION_MS;
const FRAMES_PER_NOTE: usize = SAMPLE_RATE as usize * NOTE_DURATION_MS / 1000;
const NOTES: [u32; 8] = demo::max98357a::NOTES;

struct Oscillator {
    phase: u32,
    phase_step: u32,
}

impl Oscillator {
    fn new(freq: u32, sample_rate: u32) -> Self {
        let mut osc = Self {
            phase: 0,
            phase_step: 0,
        };
        osc.set_frequency(freq, sample_rate);
        osc
    }

    fn set_frequency(&mut self, freq: u32, sample_rate: u32) {
        assert!(sample_rate > 0 && (freq as u64) * 2 < sample_rate as u64);
        self.phase_step = (((freq as u64) << 32) / sample_rate as u64) as u32;
    }

    fn next_sample(&mut self) -> i16 {
        // Rising sawtooth: phase 0 -> -AMPLITUDE, end of cycle -> +AMPLITUDE.
        let sample = (((self.phase as u64) * (2 * AMPLITUDE as u64) / (1u64 << 32)) as i32
            - AMPLITUDE) as i16;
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
        Self {
            osc,
            note_index,
            remaining_frames: FRAMES_PER_NOTE,
        }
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

fn main() {
    yukumobotics::startup();

    let peripherals = Peripherals::take().unwrap();
    let (_, mut board_pins) = yukumobotics_board::gpio_map::BoardPins::new(peripherals.pins);

    let amp = Max98357a::new(
        peripherals.i2s0,
        board_pins.take(pins::MAX98357A_BCLK), // BCLK
        board_pins.take(pins::MAX98357A_LRC),  // LRC / WS
        board_pins.take(pins::MAX98357A_DIN),  // DIN on amplifier
        board_pins.take(pins::MAX98357A_SD),   // SD, high enables the amp
        Max98357aConfig::default().with_sample_rate(SAMPLE_RATE),
    )
    .unwrap();

    let mut seq = Sequencer::new();
    let mut stream = amp.start_mono(move || seq.next_sample()).unwrap();

    info!("MAX98357A: C4-C5 sawtooth, 250ms/note");
    loop {
        stream.refill().unwrap();
    }
}
