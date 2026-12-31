//! AquesTalk10 本地合成实验：cargo run --release --bin aqtk10_demo
//! MAX98357A: VIN=AMP_VDD, GND 共地, GAIN=NC, SD=GPIO47 via U3/R12,
//!     BCLK=GPIO6, LRC=GPIO7, DIN=GPIO8.
//! 扬声器只接 SPK+ / SPK-。`AQTK10_DEV_KEY` 留空时按评价版运行，ナ行/マ行读成ヌ。

use std::thread;
use std::time::Instant;
use yukumobotics::config::pins;

use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::sys::{uxTaskGetStackHighWaterMark, xTaskGetCurrentTaskHandle};
use log::{error, info};
use yukumobotics::config::{demo, speech};
use yukumobotics_output::max98357a::{Max98357a, Max98357aConfig};
use yukumobotics_tts::aqtk::{self as aqtk10, Aqtk10Voice};

fn main() {
    yukumobotics::startup();

    let koe = demo::aqtk10::KOE;
    let stack = demo::aqtk10::TASK_STACK;
    let worker = thread::Builder::new()
        .name("aqtk10".into())
        .stack_size(stack)
        .spawn(move || synthesize_and_play(koe))
        .expect("spawn aqtk10 thread");
    if let Err(err) = worker.join() {
        error!("aqtk10 thread panicked: {err:?}");
    }
}

fn synthesize_and_play(koe: &str) {
    info!("AquesTalk10 synthesize: {koe}");
    let started = Instant::now();
    let wav = match aqtk10::synthesize_utf8(Aqtk10Voice::F1.with_vol(speech::VOL as i32), koe) {
        Ok(wav) => wav,
        Err(code) => {
            error!("AquesTalk10 failed: {code}");
            return;
        }
    };
    let elapsed_ms = started.elapsed().as_millis();
    let bytes = wav.as_bytes();
    let sample_rate = aqtk10::wav_sample_rate(bytes).unwrap_or(0);
    let pcm = aqtk10::wav_pcm16_mono(bytes).unwrap_or(&[]);
    let samples = pcm.len() / 2;
    let duration_ms = if sample_rate == 0 {
        0
    } else {
        samples as u128 * 1000 / sample_rate as u128
    };
    info!(
        "WAV {} bytes, {} Hz, {} samples, synth {} ms, audio {} ms",
        bytes.len(),
        sample_rate,
        samples,
        elapsed_ms,
        duration_ms
    );
    log_stack("after-synth");

    if sample_rate == 0 || pcm.len() < 2 {
        error!("WAV header/PCM missing");
        return;
    }

    let peripherals = Peripherals::take().unwrap();
    let (_, mut board_pins) = yukumobotics_board::gpio_map::BoardPins::new(peripherals.pins);
    let amp = Max98357a::new(
        peripherals.i2s0,
        board_pins.take(pins::MAX98357A_BCLK),
        board_pins.take(pins::MAX98357A_LRC),
        board_pins.take(pins::MAX98357A_DIN),
        board_pins.take(pins::MAX98357A_SD),
        Max98357aConfig::default().with_sample_rate(sample_rate),
    )
    .unwrap();

    let mut index = 0usize;
    let mut stream = amp
        .start_mono(move || {
            if index + 1 >= pcm.len() {
                return 0;
            }
            let sample = i16::from_le_bytes([pcm[index], pcm[index + 1]]);
            index += 2;
            sample
        })
        .unwrap();

    let play_until = samples + sample_rate as usize / 3;
    for _ in 0..play_until.div_ceil(yukumobotics::config::audio::MAX98357A_TX_CHUNK_BYTES / 4) {
        stream.refill().unwrap();
    }
    let _ = stream.stop().expect("stop muted TX");
    info!("playback done");
    log_stack("after-play");
}

fn log_stack(tag: &str) {
    let handle = unsafe { xTaskGetCurrentTaskHandle() };
    // ESP-IDF 把 StackType_t 定义成 u8，high water mark 的单位已经是字节。
    let unused_bytes = unsafe { uxTaskGetStackHighWaterMark(handle) } as usize;
    let stack_bytes = demo::aqtk10::TASK_STACK;
    info!(
        "stack {tag}: unused {unused_bytes} bytes, used {} of {stack_bytes}",
        stack_bytes.saturating_sub(unused_bytes)
    );
}
