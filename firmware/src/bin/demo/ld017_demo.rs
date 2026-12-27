//! 双 LD017 雷达实验：cargo run --release --bin ld017_demo
//!
//! 两颗模块地址都是 0x28，不能共用同一条 I²C。
//! 雷达 A：VIN=3V3，GND=GND，OUT=GPIO11，P2/SCK=GPIO4，P3/SDA=GPIO5。
//! 与 MPU6050 / MPR121 / PCA9685 共用现有 I²C。这三块可以不断开。
//! 雷达 B：VIN=3V3，GND=GND，OUT=GPIO14，P2/SCK=GPIO12，P3/SDA=GPIO13。
//! 走独立 I2C1，避开已占用针脚。板载 RGB: GPIO48。
//!
//! 上电后先等自检结束。随后雷达 A 感应亮绿灯，雷达 B 感应亮蓝灯，两颗同时感应亮青灯。
//! 两颗天线保持平行，不要对射，间距大于 1 m。

use std::thread;
use std::time::{Duration, Instant};

use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::FromValueType;
use log::{info, warn};
use yukumobotics::config::{board, demo, pins};
use yukumobotics_input::ld017::{Ld017, Ld017Config};
use yukumobotics_output::ws2812::{Rgb, Ws2812};

const POLL: Duration = Duration::from_millis(demo::ld017::POLL_INTERVAL_MS as u64);
const LOG_EVERY: Duration = Duration::from_millis(demo::ld017::LOG_EVERY_MS as u64);
const IDLE_WAIT: Duration = Duration::from_millis(demo::ld017::SELF_CHECK_WAIT_MS as u64);

const IDLE_COLOR: Rgb = Rgb::new(
    demo::ld017::IDLE[0],
    demo::ld017::IDLE[1],
    demo::ld017::IDLE[2],
);
const RADAR_A_COLOR: Rgb = Rgb::new(
    demo::ld017::RADAR_A[0],
    demo::ld017::RADAR_A[1],
    demo::ld017::RADAR_A[2],
);
const RADAR_B_COLOR: Rgb = Rgb::new(
    demo::ld017::RADAR_B[0],
    demo::ld017::RADAR_B[1],
    demo::ld017::RADAR_B[2],
);
const BOTH_COLOR: Rgb = Rgb::new(
    demo::ld017::BOTH[0],
    demo::ld017::BOTH[1],
    demo::ld017::BOTH[2],
);

fn color_for(a: bool, b: bool) -> Rgb {
    match (a, b) {
        (true, true) => BOTH_COLOR,
        (true, false) => RADAR_A_COLOR,
        (false, true) => RADAR_B_COLOR,
        (false, false) => IDLE_COLOR,
    }
}

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    yukumobotics_board::gpio_map::safe_start().expect("Rev.A output interlock");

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

    let mut led = Ws2812::new(peripherals.pins.gpio48).unwrap();
    led.off().unwrap();

    let i2c_a = I2cDriver::new(
        peripherals.i2c0,
        peripherals.pins.gpio5,
        peripherals.pins.gpio4,
        &I2cConfig::new().baudrate((pins::I2C_BAUD_KHZ as u32).kHz().into()),
    )
    .unwrap();
    let i2c_b = I2cDriver::new(
        peripherals.i2c1,
        peripherals.pins.gpio13,
        peripherals.pins.gpio12,
        &I2cConfig::new().baudrate((board::ld017::I2C_BAUD_KHZ as u32).kHz().into()),
    )
    .unwrap();

    let mut radar_a = Ld017::new(i2c_a, peripherals.pins.gpio11, Ld017Config::default()).unwrap();
    let mut radar_b = Ld017::new(i2c_b, peripherals.pins.gpio14, Ld017Config::default()).unwrap();

    let a_ready = match radar_a.init_with_retry(5) {
        Ok(()) => {
            info!(
                "LD017 A ready, addr=0x{:02X}, OUT GPIO{}, shared I2C SCL GPIO4 SDA GPIO5",
                radar_a.config().addr,
                pins::LD017_A_OUT
            );
            true
        }
        Err(err) => {
            warn!("LD017 A init failed: {err:?}; polling OUT only");
            false
        }
    };
    let b_ready = match radar_b.init_with_retry(5) {
        Ok(()) => {
            info!(
                "LD017 B ready, addr=0x{:02X}, OUT GPIO{}, I2C1 SCL GPIO{} SDA GPIO{}",
                radar_b.config().addr,
                pins::LD017_B_OUT,
                pins::LD017_B_SCL,
                pins::LD017_B_SDA
            );
            true
        }
        Err(err) => {
            warn!("LD017 B init failed: {err:?}; polling OUT only");
            false
        }
    };

    info!("Waiting for radar self-check");
    led.set_rgb(Rgb::new(8, 8, 8)).unwrap();
    if a_ready {
        if let Err(err) = radar_a.wait_idle(IDLE_WAIT) {
            warn!("LD017 A self-check still high: {err:?}");
        }
    }
    if b_ready {
        if let Err(err) = radar_b.wait_idle(IDLE_WAIT) {
            warn!("LD017 B self-check still high: {err:?}");
        }
    }
    if !a_ready && !b_ready {
        thread::sleep(IDLE_WAIT);
    }

    info!("Watching both OUT pins. A=green, B=blue, both=cyan.");
    let mut last_a = radar_a.motion();
    let mut last_b = radar_b.motion();
    let mut last_log = Instant::now() - LOG_EVERY;
    led.set_rgb(color_for(last_a, last_b)).unwrap();

    loop {
        let motion_a = radar_a.motion();
        let motion_b = radar_b.motion();
        if motion_a != last_a || motion_b != last_b {
            info!(
                "radar: A={} B={}",
                if motion_a { "motion" } else { "idle" },
                if motion_b { "motion" } else { "idle" }
            );
            led.set_rgb(color_for(motion_a, motion_b)).unwrap();
            last_a = motion_a;
            last_b = motion_b;
        }

        let now = Instant::now();
        if now.duration_since(last_log) >= LOG_EVERY {
            info!(
                "OUT A={} B={}",
                if motion_a { 1 } else { 0 },
                if motion_b { 1 } else { 0 }
            );
            last_log = now;
        }
        thread::sleep(POLL);
    }
}
