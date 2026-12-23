//! 按运行时 GPIO 编号领取引脚。调用前必须已经 `Peripherals::take`。

use esp_idf_svc::hal::gpio::{AnyIOPin, Pins};

use crate::config::snapshot;

pub struct Claimed {
    pub led: AnyIOPin<'static>,
    pub boot: AnyIOPin<'static>,
    pub i2c_sda: AnyIOPin<'static>,
    pub i2c_scl: AnyIOPin<'static>,
    pub pca9685_oe: AnyIOPin<'static>,
    pub inmp441_sck: AnyIOPin<'static>,
    pub inmp441_ws: AnyIOPin<'static>,
    pub inmp441_sd: AnyIOPin<'static>,
    pub max98357a_bclk: AnyIOPin<'static>,
    pub max98357a_lrc: AnyIOPin<'static>,
    pub max98357a_din: AnyIOPin<'static>,
}

pub fn claim(pins: Pins) -> Claimed {
    let cfg = snapshot().pins;
    // Pins 没有 Drop。保留类型化句柄到函数结束，再按已校验且互不相同的编号领取。
    let _pins = pins;
    unsafe {
        Claimed {
            led: AnyIOPin::steal(cfg.led),
            boot: AnyIOPin::steal(cfg.boot),
            i2c_sda: AnyIOPin::steal(cfg.i2c_sda),
            i2c_scl: AnyIOPin::steal(cfg.i2c_scl),
            pca9685_oe: AnyIOPin::steal(cfg.pca9685_oe),
            inmp441_sck: AnyIOPin::steal(cfg.inmp441_sck),
            inmp441_ws: AnyIOPin::steal(cfg.inmp441_ws),
            inmp441_sd: AnyIOPin::steal(cfg.inmp441_sd),
            max98357a_bclk: AnyIOPin::steal(cfg.max98357a_bclk),
            max98357a_lrc: AnyIOPin::steal(cfg.max98357a_lrc),
            max98357a_din: AnyIOPin::steal(cfg.max98357a_din),
        }
    }
}
