//! AFE 验收：播放提示音同时采集，打印原始参考电平和消回声后的 VAD。
//! 运行：cargo run --release --bin afe_demo
//!
//! INMP441 (I2S0): SCK=GPIO15, WS=GPIO16, SD=GPIO17。
//! MAX98357A (I2S1): BCLK=GPIO6, LRC=GPIO7, DIN=GPIO8。

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use esp_idf_svc::hal::gpio::AnyIOPin;
use esp_idf_svc::hal::i2s::I2sDriver;
use esp_idf_svc::hal::peripherals::Peripherals;
use log::info;
use yukumobotics::audio::capture::CaptureHandle;
use yukumobotics::audio::inmp441::{Inmp441, Inmp441Config};
use yukumobotics::audio::max98357a::{Max98357a, Max98357aConfig};
use yukumobotics::audio::pcm::PcmChunk;
use yukumobotics::audio::playback::PlaybackHandle;
use yukumobotics::audio::reference::PlaybackReference;
use yukumobotics::audio::utterance::SAMPLE_RATE;

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let p = Peripherals::take().unwrap();
    let reference = PlaybackReference::new();
    let amp = Max98357a::new(
        p.i2s1,
        p.pins.gpio6,
        p.pins.gpio7,
        p.pins.gpio8,
        Max98357aConfig::default().with_sample_rate(SAMPLE_RATE),
    )
    .unwrap();
    let playback = PlaybackHandle::start(amp, reference.clone()).expect("playback");
    playback.begin_turn(1);

    let mic_config = Inmp441Config::default().with_sample_rate(SAMPLE_RATE);
    let rx = I2sDriver::new_std_rx(
        p.i2s0,
        &mic_config.i2s_config(),
        p.pins.gpio15,
        p.pins.gpio17,
        AnyIOPin::none(),
        p.pins.gpio16,
    )
    .unwrap();
    let mic = Inmp441::new(rx, mic_config);
    let capture = CaptureHandle::start(mic, reference).expect("capture");

    let speech_frames = Arc::new(AtomicU32::new(0));
    let play = playback.clone();
    thread::Builder::new()
        .name("afe-tone".into())
        .stack_size(4096)
        .spawn(move || {
            loop {
                let chunk = tone_chunk();
                if play.enqueue(chunk).is_err() {
                    break;
                }
                thread::sleep(Duration::from_millis(800));
            }
        })
        .expect("tone thread");

    info!("afe_demo: playing tone, watching AFE VAD");
    let mut last = Instant::now();
    let mut frames = 0u32;
    let mut voiced = 0u32;
    let mut energy = 0u64;
    loop {
        let frame = capture.recv().expect("capture");
        frames += 1;
        if frame.speech {
            voiced += 1;
            speech_frames.fetch_add(1, Ordering::Relaxed);
        }
        for sample in &frame.pcm {
            energy += sample.unsigned_abs() as u64;
        }
        if last.elapsed() >= Duration::from_secs(1) {
            let mean = if frames == 0 {
                0
            } else {
                energy / (frames as u64 * frame.pcm.len().max(1) as u64)
            };
            info!(
                "afe: frames={frames} vad_speech={voiced} mean_abs={mean} total_speech={}",
                speech_frames.load(Ordering::Relaxed)
            );
            last = Instant::now();
            frames = 0;
            voiced = 0;
            energy = 0;
        }
    }
}

fn tone_chunk() -> PcmChunk {
    let mut samples = Vec::with_capacity(SAMPLE_RATE as usize / 2);
    for i in 0..(SAMPLE_RATE as usize / 2) {
        let phase = (i as u32 * 500 / SAMPLE_RATE) % 2;
        samples.push(if phase == 0 { 1200 } else { -1200 });
    }
    PcmChunk {
        turn_id: 1,
        samples,
    }
}
