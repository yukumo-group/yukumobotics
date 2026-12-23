//! 运行时 GPIO。出厂值来自 `config.toml` 的 `[pins]`，改完下次重启生效。

use serde::{Deserialize, Serialize};

use super::pins as compiled;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinsRuntime {
    pub led: u8,
    pub boot: u8,
    pub i2c_sda: u8,
    pub i2c_scl: u8,
    pub i2c_baud_khz: u16,
    pub mpr121_irq: u8,
    pub mpu6050_int: u8,
    pub pca9685_oe: u8,
    pub inmp441_sck: u8,
    pub inmp441_ws: u8,
    pub inmp441_sd: u8,
    pub max98357a_bclk: u8,
    pub max98357a_lrc: u8,
    pub max98357a_din: u8,
}

pub fn defaults() -> PinsRuntime {
    PinsRuntime {
        led: compiled::LED,
        boot: compiled::BOOT,
        i2c_sda: compiled::I2C_SDA,
        i2c_scl: compiled::I2C_SCL,
        i2c_baud_khz: u16::from(compiled::I2C_BAUD_KHZ),
        mpr121_irq: compiled::MPR121_IRQ,
        mpu6050_int: compiled::MPU6050_INT,
        pca9685_oe: compiled::PCA9685_OE,
        inmp441_sck: compiled::INMP441_SCK,
        inmp441_ws: compiled::INMP441_WS,
        inmp441_sd: compiled::INMP441_SD,
        max98357a_bclk: compiled::MAX98357A_BCLK,
        max98357a_lrc: compiled::MAX98357A_LRC,
        max98357a_din: compiled::MAX98357A_DIN,
    }
}

pub fn assigned(pins: &PinsRuntime) -> [(&'static str, u8, bool); 13] {
    [
        ("led", pins.led, true),
        ("boot", pins.boot, false),
        ("i2c_sda", pins.i2c_sda, true),
        ("i2c_scl", pins.i2c_scl, true),
        ("mpr121_irq", pins.mpr121_irq, false),
        ("mpu6050_int", pins.mpu6050_int, false),
        ("pca9685_oe", pins.pca9685_oe, true),
        ("inmp441_sck", pins.inmp441_sck, true),
        ("inmp441_ws", pins.inmp441_ws, true),
        ("inmp441_sd", pins.inmp441_sd, false),
        ("max98357a_bclk", pins.max98357a_bclk, true),
        ("max98357a_lrc", pins.max98357a_lrc, true),
        ("max98357a_din", pins.max98357a_din, true),
    ]
}
