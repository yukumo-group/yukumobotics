//! CH0-5 sweep together between each axis min and max. UBEC to screw terminal, never J5.6.
//! Unload the linkage first. Reset or I2C fault leaves OE high.
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::FromValueType;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use log::info;
use yukumobotics::config::{self, ServoAxis, pins, runtime};
use yukumobotics_output::pca9685::Pca9685;

const DEMO_CHANNELS: [u8; 6] = [0, 1, 2, 3, 4, 5];

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    yukumobotics_board::gpio_map::safe_start().expect("Rev.A output interlock");
    if let Err(err) = run() {
        log::error!("PCA demo stopped, outputs disabled: {err}");
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let p = Peripherals::take()?;
    config::register_factory_modules();
    runtime::init(Some(EspDefaultNvsPartition::take()?));
    let axes = demo_axes();
    for axis in &axes {
        info!(
            "PCA demo: ch{} {} min={} mid={} max={}",
            axis.channel, axis.name, axis.min_us, axis.mid_us, axis.max_us
        );
    }
    let i2c = I2cDriver::new(
        p.i2c0,
        p.pins.gpio5,
        p.pins.gpio4,
        &I2cConfig::new().baudrate(u32::from(pins::I2C_BAUD_KHZ).kHz().into()),
    )?;
    let mut driver = Pca9685::new(i2c, p.pins.gpio18)?;
    driver.init_with_retry(3)?;
    info!("PCA demo: CH0-5 sweep min/max together");
    driver.demo_sweep(&axes)?;
    Ok(())
}

fn demo_axes() -> Vec<ServoAxis> {
    let saved = config::snapshot().servos;
    DEMO_CHANNELS
        .iter()
        .copied()
        .map(|channel| {
            saved
                .iter()
                .find(|axis| axis.channel == channel)
                .cloned()
                .unwrap_or_else(|| ServoAxis {
                    calibrated: false,
                    channel,
                    min_us: if channel <= 3 { 500 } else { 1400 },
                    max_us: if channel <= 3 { 2800 } else { 1600 },
                    mid_us: 1500,
                    name: format!("ch{channel}"),
                    description: String::new(),
                })
        })
        .map(|mut axis| {
            if axis.channel <= 3 {
                axis.min_us = 500;
                axis.max_us = 2800;
                if !(axis.min_us < axis.mid_us && axis.mid_us < axis.max_us) {
                    axis.mid_us = 1500;
                }
            }
            axis
        })
        .collect()
}
