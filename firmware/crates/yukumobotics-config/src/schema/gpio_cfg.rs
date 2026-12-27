//! 运行时 GPIO。出厂值来自 `config.toml` 的 `[pins]`，改完下次重启生效。

use serde::{Deserialize, Serialize};

use crate::pins as compiled;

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
    #[serde(default = "default_max98357a_sd")]
    pub max98357a_sd: u8,
    #[serde(default = "default_battery_voltage", alias = "input_voltage")]
    pub battery_voltage: u8,
    #[serde(default = "default_ld017_a_out")]
    pub ld017_a_out: u8,
    #[serde(default = "default_ld017_b_out")]
    pub ld017_b_out: u8,
    #[serde(default = "default_ld017_b_sda")]
    pub ld017_b_sda: u8,
    #[serde(default = "default_ld017_b_scl")]
    pub ld017_b_scl: u8,
}

fn default_max98357a_sd() -> u8 {
    compiled::MAX98357A_SD
}

fn default_battery_voltage() -> u8 {
    compiled::BATTERY_VOLTAGE
}

fn default_ld017_a_out() -> u8 {
    compiled::LD017_A_OUT
}

fn default_ld017_b_out() -> u8 {
    compiled::LD017_B_OUT
}

fn default_ld017_b_sda() -> u8 {
    compiled::LD017_B_SDA
}

fn default_ld017_b_scl() -> u8 {
    compiled::LD017_B_SCL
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
        max98357a_sd: compiled::MAX98357A_SD,
        battery_voltage: compiled::BATTERY_VOLTAGE,
        ld017_a_out: compiled::LD017_A_OUT,
        ld017_b_out: compiled::LD017_B_OUT,
        ld017_b_sda: compiled::LD017_B_SDA,
        ld017_b_scl: compiled::LD017_B_SCL,
    }
}

pub fn assigned(
    pins: &PinsRuntime,
    devices: &super::devices_cfg::DevicesRuntime,
) -> Vec<(&'static str, u8, bool)> {
    let mut pins_out = Vec::new();
    if devices.ws2812 {
        pins_out.push(("led", pins.led, true));
    }
    if devices.boot {
        pins_out.push(("boot", pins.boot, false));
    }
    if devices.i2c_needed() {
        pins_out.push(("i2c_sda", pins.i2c_sda, true));
        pins_out.push(("i2c_scl", pins.i2c_scl, true));
    }
    if devices.mpr121 {
        pins_out.push(("mpr121_irq", pins.mpr121_irq, false));
    }
    if devices.mpu6050 {
        pins_out.push(("mpu6050_int", pins.mpu6050_int, false));
    }
    if devices.ld017 {
        pins_out.push(("ld017_a_out", pins.ld017_a_out, false));
        pins_out.push(("ld017_b_out", pins.ld017_b_out, false));
        pins_out.push(("ld017_b_sda", pins.ld017_b_sda, true));
        pins_out.push(("ld017_b_scl", pins.ld017_b_scl, true));
    }
    pins_out.push(("pca9685_oe", pins.pca9685_oe, true));
    if devices.inmp441 {
        pins_out.push(("inmp441_sck", pins.inmp441_sck, true));
        pins_out.push(("inmp441_ws", pins.inmp441_ws, true));
        pins_out.push(("inmp441_sd", pins.inmp441_sd, false));
    }
    if devices.max98357a {
        pins_out.push(("max98357a_bclk", pins.max98357a_bclk, true));
        pins_out.push(("max98357a_lrc", pins.max98357a_lrc, true));
        pins_out.push(("max98357a_din", pins.max98357a_din, true));
    }
    pins_out.push(("max98357a_sd", pins.max98357a_sd, true));
    pins_out.push(("battery_voltage", pins.battery_voltage, false));
    pins_out
}
