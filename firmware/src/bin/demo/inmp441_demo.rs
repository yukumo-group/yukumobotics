//! INMP441 + WS2812 声控灯实验：cargo run --bin inmp441_demo
//! VDD -> 3V3, GND/LR -> GND, SCK -> GPIO15, WS -> GPIO16, SD -> GPIO17。
//! 功放和舵机暂时断开。板载 RGB: GPIO48。

use esp_idf_svc::hal::gpio::AnyIOPin;
use esp_idf_svc::hal::i2s::I2sDriver;
use esp_idf_svc::hal::peripherals::Peripherals;
use log::info;
use yukumobotics::config::{audio, demo, pins};
use yukumobotics_input::inmp441::{Inmp441, Inmp441Config};
use yukumobotics_input::level::{BrightnessFilter, RmsAccumulator};
use yukumobotics_output::ws2812::{Hsv, Ws2812};

const SAMPLE_RATE: u32 = audio::SAMPLE_RATE;
const WINDOW_FRAMES: u32 = demo::inmp441::WINDOW_FRAMES as u32;
const LOG_EVERY_WINDOWS: u32 = demo::inmp441::LOG_EVERY_WINDOWS as u32;
const NOISE_FLOOR: u32 = demo::inmp441::NOISE_FLOOR as u32;
const LOUD_LEVEL: u32 = demo::inmp441::LOUD_LEVEL as u32;
const MAX_BRIGHTNESS: u32 = demo::inmp441::MAX_BRIGHTNESS as u32;
const LED_HUE: u16 = demo::inmp441::LED_HUE;
const LED_SATURATION: u8 = demo::inmp441::LED_SATURATION;

fn rms_to_brightness(rms: u32) -> u8 {
    let level = rms.clamp(NOISE_FLOOR, LOUD_LEVEL) - NOISE_FLOOR;
    (level * MAX_BRIGHTNESS / (LOUD_LEVEL - NOISE_FLOOR)) as u8
}

fn main() {
    yukumobotics::startup();

    let p = Peripherals::take().unwrap();
    let (_, mut board_pins) = yukumobotics_board::gpio_map::BoardPins::new(p.pins);

    let mut led = Ws2812::new(board_pins.take(pins::LED)).unwrap();
    led.off().unwrap();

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
    let mut stream = mic.start().unwrap();

    let mut scratch = [0u8; 1024];
    let mut acc = RmsAccumulator::new();
    let mut filter = BrightnessFilter::new();
    let mut window_count = 0u32;

    info!("INMP441 + WS2812 ready; 16kHz RX, 20Hz RMS LED");

    loop {
        stream
            .read_samples(&mut scratch, |sample| {
                acc.add(sample);
                if acc.count() >= WINDOW_FRAMES {
                    let rms = acc.rms();
                    let target = rms_to_brightness(rms);
                    let brightness = filter.update(target);
                    led.set_hsv(Hsv::new(LED_HUE, LED_SATURATION, brightness))
                        .unwrap();
                    window_count += 1;
                    if window_count >= LOG_EVERY_WINDOWS {
                        info!("rms={} target={} brightness={}", rms, target, brightness);
                        window_count = 0;
                    }
                    acc.reset();
                }
            })
            .unwrap();
    }
}
