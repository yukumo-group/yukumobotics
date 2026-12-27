//! 按运行时 GPIO 编号领取引脚。调用前必须已经 `Peripherals::take`。
//! 未启用的设备不领脚，对应字段为 `None`。

use esp_idf_svc::hal::gpio::{AnyIOPin, Gpio1, Pins};

use yukumobotics_config::snapshot;

pub struct Claimed {
    pub led: Option<AnyIOPin<'static>>,
    pub boot: Option<AnyIOPin<'static>>,
    pub i2c_sda: Option<AnyIOPin<'static>>,
    pub i2c_scl: Option<AnyIOPin<'static>>,
    pub pca9685_oe: Option<AnyIOPin<'static>>,
    pub mpr121_irq: Option<AnyIOPin<'static>>,
    pub mpu6050_int: Option<AnyIOPin<'static>>,
    pub ld017_a_out: Option<AnyIOPin<'static>>,
    pub ld017_b_out: Option<AnyIOPin<'static>>,
    pub ld017_b_sda: Option<AnyIOPin<'static>>,
    pub ld017_b_scl: Option<AnyIOPin<'static>>,
    pub inmp441_sck: Option<AnyIOPin<'static>>,
    pub inmp441_ws: Option<AnyIOPin<'static>>,
    pub inmp441_sd: Option<AnyIOPin<'static>>,
    pub max98357a_bclk: Option<AnyIOPin<'static>>,
    pub max98357a_lrc: Option<AnyIOPin<'static>>,
    pub max98357a_din: Option<AnyIOPin<'static>>,
    pub max98357a_sd: Option<AnyIOPin<'static>>,
}

pub fn claim(pins: Pins) -> (Gpio1<'static>, Claimed) {
    let live = snapshot();
    let cfg = live.pins;
    let devices = live.devices;
    // Keep ADC1 typed. All remaining runtime pins are validated and exclude GPIO1.
    let battery_voltage = pins.gpio1;
    unsafe {
        (
            battery_voltage,
            Claimed {
                led: devices.ws2812.then(|| AnyIOPin::steal(cfg.led)),
                boot: devices.boot.then(|| AnyIOPin::steal(cfg.boot)),
                i2c_sda: devices.i2c_needed().then(|| AnyIOPin::steal(cfg.i2c_sda)),
                i2c_scl: devices.i2c_needed().then(|| AnyIOPin::steal(cfg.i2c_scl)),
                pca9685_oe: devices.pca9685.then(|| AnyIOPin::steal(cfg.pca9685_oe)),
                mpr121_irq: devices.mpr121.then(|| AnyIOPin::steal(cfg.mpr121_irq)),
                mpu6050_int: devices.mpu6050.then(|| AnyIOPin::steal(cfg.mpu6050_int)),
                ld017_a_out: devices.ld017.then(|| AnyIOPin::steal(cfg.ld017_a_out)),
                ld017_b_out: devices.ld017.then(|| AnyIOPin::steal(cfg.ld017_b_out)),
                ld017_b_sda: devices.ld017.then(|| AnyIOPin::steal(cfg.ld017_b_sda)),
                ld017_b_scl: devices.ld017.then(|| AnyIOPin::steal(cfg.ld017_b_scl)),
                inmp441_sck: devices.inmp441.then(|| AnyIOPin::steal(cfg.inmp441_sck)),
                inmp441_ws: devices.inmp441.then(|| AnyIOPin::steal(cfg.inmp441_ws)),
                inmp441_sd: devices.inmp441.then(|| AnyIOPin::steal(cfg.inmp441_sd)),
                max98357a_bclk: devices
                    .max98357a
                    .then(|| AnyIOPin::steal(cfg.max98357a_bclk)),
                max98357a_lrc: devices
                    .max98357a
                    .then(|| AnyIOPin::steal(cfg.max98357a_lrc)),
                max98357a_din: devices
                    .max98357a
                    .then(|| AnyIOPin::steal(cfg.max98357a_din)),
                max98357a_sd: devices.max98357a.then(|| AnyIOPin::steal(cfg.max98357a_sd)),
            },
        )
    }
}

/// Rev.A dedicates these outputs even when a device is disabled. Preload the
/// latches before enabling the pads. Hardware bias covers reset and power loss.
pub fn safe_start() -> Result<(), esp_idf_svc::sys::EspError> {
    use esp_idf_svc::sys::*;
    const OE: gpio_num_t = 18;
    const SD: gpio_num_t = 47;
    // No peripheral driver owns these pins yet. On panic the process aborts,
    // so a Drop guard alone would not make the hardware safe.
    unsafe {
        esp!(gpio_set_level(OE, 1))?;
        esp!(gpio_set_level(SD, 0))?;
        // Configure the GPIO mux as well as output enable before any bus probes.
        esp!(gpio_config(&gpio_config_t {
            pin_bit_mask: (1u64 << OE) | (1u64 << SD),
            mode: gpio_mode_t_GPIO_MODE_OUTPUT,
            ..Default::default()
        }))?;
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        unsafe {
            gpio_set_level(OE, 1);
            gpio_set_level(SD, 0);
        }
        previous(panic);
    }));
    Ok(())
}
