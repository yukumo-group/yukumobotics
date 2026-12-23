//! 按运行时 GPIO 编号领取引脚。调用前必须已经 `Peripherals::take`。
//! 未启用的设备不领脚，对应字段为 `None`。

use esp_idf_svc::hal::gpio::{AnyIOPin, Pins};

use crate::config::snapshot;

pub struct Claimed {
    pub led: Option<AnyIOPin<'static>>,
    pub boot: Option<AnyIOPin<'static>>,
    pub i2c_sda: Option<AnyIOPin<'static>>,
    pub i2c_scl: Option<AnyIOPin<'static>>,
    pub pca9685_oe: Option<AnyIOPin<'static>>,
    pub mpr121_irq: Option<AnyIOPin<'static>>,
    pub mpu6050_int: Option<AnyIOPin<'static>>,
    pub inmp441_sck: Option<AnyIOPin<'static>>,
    pub inmp441_ws: Option<AnyIOPin<'static>>,
    pub inmp441_sd: Option<AnyIOPin<'static>>,
    pub max98357a_bclk: Option<AnyIOPin<'static>>,
    pub max98357a_lrc: Option<AnyIOPin<'static>>,
    pub max98357a_din: Option<AnyIOPin<'static>>,
}

pub fn claim(pins: Pins) -> Claimed {
    let live = snapshot();
    let cfg = live.pins;
    let devices = live.devices;
    // Pins 没有 Drop。保留类型化句柄到函数结束，再按已校验且互不相同的编号领取。
    let _pins = pins;
    unsafe {
        Claimed {
            led: devices.ws2812.then(|| AnyIOPin::steal(cfg.led)),
            boot: devices.boot.then(|| AnyIOPin::steal(cfg.boot)),
            i2c_sda: devices.i2c_needed().then(|| AnyIOPin::steal(cfg.i2c_sda)),
            i2c_scl: devices.i2c_needed().then(|| AnyIOPin::steal(cfg.i2c_scl)),
            pca9685_oe: devices.pca9685.then(|| AnyIOPin::steal(cfg.pca9685_oe)),
            mpr121_irq: devices.mpr121.then(|| AnyIOPin::steal(cfg.mpr121_irq)),
            mpu6050_int: devices.mpu6050.then(|| AnyIOPin::steal(cfg.mpu6050_int)),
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
        }
    }
}
