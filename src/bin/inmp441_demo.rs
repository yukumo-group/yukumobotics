//! INMP441 + WS2812 声控灯实验：cargo run --bin inmp441_demo
//! VDD -> 3V3, GND/LR -> GND, SCK -> GPIO15, WS -> GPIO16, SD -> GPIO18。
//! 功放和舵机暂时断开。板载 RGB: GPIO48 / RMT_CH0。

#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use esp_hal::{
    clock::CpuClock,
    dma_rx_stream_buffer,
    i2s::master::I2s,
    rmt::{Rmt, RmtConfig},
    timer::timg::TimerGroup,
};
use panic_rtt_target as _;
use yukumobotics::{
    audio_level::{BrightnessFilter, RmsAccumulator},
    inmp441::{Inmp441, Inmp441Config},
    ws2812::{Hsv, Ws2812},
};

esp_bootloader_esp_idf::esp_app_desc!();

const SAMPLE_RATE: u32 = 16_000;
const WINDOW_FRAMES: u32 = 800; // 50 ms
const LOG_EVERY_WINDOWS: u32 = 10;
const NOISE_FLOOR: u32 = 40_000;
const LOUD_LEVEL: u32 = 200_000; // 用户校准：100000 -> 200000
const MAX_BRIGHTNESS: u32 = 64;
const LED_HUE: u16 = 180;
const LED_SATURATION: u8 = 255;

fn rms_to_brightness(rms: u32) -> u8 {
    let level = rms.clamp(NOISE_FLOOR, LOUD_LEVEL) - NOISE_FLOOR;
    (level * MAX_BRIGHTNESS / (LOUD_LEVEL - NOISE_FLOOR)) as u8
}

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    rtt_target::rtt_init_defmt!();
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let p = esp_hal::init(config);
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 65536);
    let timg0 = TimerGroup::new(p.TIMG0);
    esp_rtos::start(timg0.timer0);

    let rmt = Rmt::new(p.RMT, RmtConfig::default()).unwrap();
    let mut led = Ws2812::new(&rmt, p.RMT_CH0, p.GPIO48).unwrap();
    led.off().unwrap();

    let mic_config = Inmp441Config::default().with_sample_rate(SAMPLE_RATE);
    let i2s = I2s::new(p.I2S0, p.DMA_CH0, mic_config.i2s_config())
        .unwrap()
        .into_async();
    let rx = i2s.i2s_rx
        .with_bclk(p.GPIO15)
        .with_ws(p.GPIO16)
        .with_din(p.GPIO18)
        .build();
    let mic = Inmp441::new(rx, mic_config);
    let mut stream = mic.start(dma_rx_stream_buffer!(8192, 1024)).ok().unwrap();

    let mut scratch = [0u8; 1024];
    let mut acc = RmsAccumulator::new();
    let mut filter = BrightnessFilter::new();
    let mut window_count = 0u32;

    info!("INMP441 + WS2812 ready; 16kHz RX, 20Hz RMS LED");

    loop {
        stream.read_samples(&mut scratch, |sample| {
            acc.add(sample);
            if acc.count() >= WINDOW_FRAMES {
                let rms = acc.rms();
                let target = rms_to_brightness(rms);
                let brightness = filter.update(target);
                led.set_hsv(Hsv::new(LED_HUE, LED_SATURATION, brightness)).unwrap();
                window_count += 1;
                if window_count >= LOG_EVERY_WINDOWS {
                    info!("rms={} target={} brightness={}", rms, target, brightness);
                    window_count = 0;
                }
                acc.reset();
            }
        }).await.unwrap();
    }
}
