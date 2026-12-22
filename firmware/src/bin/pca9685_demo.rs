//! PCA9685A 单轴实验：cargo run --release --bin pca9685_demo
//!
//! VCC -> 3V3，GND -> GND，SDA -> GPIO5，SCL -> GPIO4，OE -> GPIO18。
//! 舵机插 CH0–CH5（棕/黑 = GND，红 = V+，黄/橙 = 信号）。
//! 舵机 5 V 只接驱动板 V+ 螺丝端子，负极和 ESP 共地，不要接开发板 5 V 或 3V3。
//! 上电后 CH0–CH5 停在中位，再于实测限位 500–2800 µs 之间一起来回。摆臂先卸掉。

use std::thread;
use std::time::Duration;

use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::FromValueType;
use log::info;
use yukumobotics::config::{demo, pins};
use yukumobotics::pca9685::{Pca9685, Pca9685Config};

const CHANNELS: std::ops::Range<u8> = 0..demo::pca9685::CHANNEL_COUNT;
const CENTER_US: u32 = demo::pca9685::CENTER_US;
const MIN_US: u32 = demo::pca9685::MIN_US;
const MAX_US: u32 = demo::pca9685::MAX_US;
const STEP_US: i32 = demo::pca9685::STEP_US;

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take().unwrap();

    let _psram_pins = (
        peripherals.pins.gpio27,
        peripherals.pins.gpio28,
        peripherals.pins.gpio29,
        peripherals.pins.gpio30,
        peripherals.pins.gpio31,
        peripherals.pins.gpio32,
        peripherals.pins.gpio33,
        peripherals.pins.gpio34,
        peripherals.pins.gpio35,
        peripherals.pins.gpio36,
        peripherals.pins.gpio37,
    );

    let i2c = I2cDriver::new(
        peripherals.i2c0,
        peripherals.pins.gpio5,
        peripherals.pins.gpio4,
        &I2cConfig::new().baudrate((pins::I2C_BAUD_KHZ as u32).kHz().into()),
    )
    .unwrap();

    let mut pca = Pca9685::new(
        i2c,
        Pca9685Config::default().with_pulse_range(MIN_US, MAX_US),
    )
    .with_oe(peripherals.pins.gpio18)
    .unwrap();
    pca.init_with_retry(5).expect("PCA9685 init failed");
    for channel in CHANNELS {
        pca.set_pulse_us(channel, CENTER_US).unwrap();
    }
    pca.enable_outputs().unwrap();
    info!("PCA9685 ready, CH0-5 at {CENTER_US} us (OE on GPIO18)");

    let mut pulse = CENTER_US;
    let mut step = STEP_US;
    loop {
        for channel in CHANNELS {
            pca.set_pulse_us(channel, pulse).unwrap();
        }
        info!("CH0-5 pulse = {pulse} us");
        let next = pulse as i32 + step;
        if next < MIN_US as i32 || next > MAX_US as i32 {
            step = -step;
        }
        pulse = (pulse as i32 + step) as u32;
        thread::sleep(Duration::from_millis(80));
    }
}
