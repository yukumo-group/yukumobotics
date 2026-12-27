//! HLK-LD017 5.8 GHz 多普勒雷达（片内 AT5812）。
//!
//! 供电 3.3 V。OUT 有感应为高、静默为低。P2 为 I²C SCL，P3 为 I²C SDA。
//! 7 位地址固定 `0x28`，两颗不能挂在同一条总线上。
//! 雷达 A 可与 MPU6050 / MPR121 / PCA9685 共用 SCL GPIO4、SDA GPIO5。
//! 雷达 B 使用独立 I²C。寄存器依据 AirTouch AT58LP1T1RD 读写说明 V1.2。

pub mod trigger;

use std::thread;
use std::time::Duration;

use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_svc::sys::{ESP_ERR_INVALID_ARG, ESP_ERR_INVALID_RESPONSE, EspError};
use log::warn;
use yukumobotics_board::i2c_bus::I2cBus;

use yukumobotics_config::board::ld017;

/// 7 位 I²C 地址。协议写死为 `0101000x`。
pub const DEFAULT_ADDR: u8 = ld017::ADDR;

const REG_RESET: u8 = 0x00;
const REG_SIGNAL_DET_LEN: u8 = 0x0E;
const REG_THR_LO: u8 = 0x10;
const REG_WIN_LEN: u8 = 0x31;
const REG_WIN_THR: u8 = 0x32;
const REG_SELF_CHECK_LO: u8 = 0x38;
const REG_TRIGGER_BASE: u8 = 0x3D;
const REG_TIME_OUT_CTRL: u8 = 0x41;
const REG_TRIGGER_KEEP: u8 = 0x42;
const REG_PROTECT_LO: u8 = 0x4E;
const REG_RF_CTRL: u8 = 0x51;
const REG_CHIP_ENABLE: u8 = 0x55;
const REG_GAIN: u8 = 0x5C;
const REG_RX_RF2: u8 = 0x5D;
const REG_RX_RF: u8 = 0x62;
const REG_LIGHT: u8 = 0x66;
const REG_POWER_LO: u8 = 0x67;
const REG_POWER_HI: u8 = 0x68;

const RESET_HOLD: u8 = 0x00;
const RESET_RELEASE: u8 = 0x01;
const TIME_FROM_REG: u8 = 0x01;
const CHIP_ENABLE: u8 = 0x04;
const LIGHT_OFF: u8 = 0x4A;
const GAIN_REG_EN: u8 = 0x08;
const POWER_THR_VAL_EN: u8 = 0x80;
const POWER_THR_FROM_REG: u8 = 0x40;
const RF_CTRL_ON: u8 = 0xA0;
const RF_CTRL_OFF: u8 = 0x50;
const RX_RF2_ON: u8 = 0x45;
const RX_RF2_OFF: u8 = 0x46;
const RX_RF_ON: u8 = 0x55;
const RX_RF_OFF: u8 = 0xAA;
const MAX_DELTA: u16 = 1023;
const MAX_GAIN: u8 = 12;
/// 手册禁止 0–10，过低容易自激。
const MIN_DELTA: u16 = 11;

/// LD017 初始化配置
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ld017Config {
    /// 7 位 I²C 地址（默认 `0x28`）
    pub addr: u8,
    /// 感应阈值 11–1023。数值越大，感应距离越近。
    pub delta: u16,
    /// 第一级增益档 0–12。数值越大，增益越小。
    pub gain: u8,
    /// 感应基底时间，单位 ms。默认 500。
    pub trigger_base_ms: u32,
    /// 感应保持时间，单位 ms。总高电平约等于基底加保持。
    pub trigger_keep_ms: u32,
    /// 输出回低后的保护时间，单位 ms。
    pub protect_ms: u16,
    /// 上电自检时间，单位 ms。改完需软复位。
    pub self_check_ms: u16,
}

impl Default for Ld017Config {
    fn default() -> Self {
        Self {
            addr: DEFAULT_ADDR,
            delta: ld017::DELTA as u16,
            gain: ld017::GAIN as u8,
            trigger_base_ms: ld017::TRIGGER_BASE_MS,
            trigger_keep_ms: ld017::TRIGGER_KEEP_MS,
            protect_ms: ld017::PROTECT_MS as u16,
            self_check_ms: ld017::SELF_CHECK_MS as u16,
        }
    }
}

impl Ld017Config {
    pub const fn with_addr(mut self, addr: u8) -> Self {
        self.addr = addr;
        self
    }

    pub const fn with_delta(mut self, delta: u16) -> Self {
        self.delta = delta;
        self
    }

    pub const fn with_gain(mut self, gain: u8) -> Self {
        self.gain = gain;
        self
    }
}

/// 基于 ESP-IDF I²C 主机的 LD017 驱动
pub struct Ld017<'d, B = esp_idf_svc::hal::i2c::I2cDriver<'d>> {
    i2c: B,
    out: PinDriver<'d, Input>,
    config: Ld017Config,
}

impl<'d, B: I2cBus> Ld017<'d, B> {
    /// `out` 为模块 OUT。内部下拉，未接或静默时读到低电平。
    pub fn new(i2c: B, out: impl InputPin + 'd, config: Ld017Config) -> Result<Self, EspError> {
        Ok(Self {
            i2c,
            out: PinDriver::input(out, Pull::Down)?,
            config,
        })
    }

    pub fn config(&self) -> Ld017Config {
        self.config
    }

    /// OUT 当前是否为高。上电自检期间也会为高。
    pub fn motion(&self) -> bool {
        self.out.is_high()
    }

    /// 探测地址并写入感应、时间和增益。随后软复位，模块重新自检。
    pub fn init(&mut self) -> Result<(), EspError> {
        self.check_config()?;
        self.probe()?;
        self.write_config()?;
        self.soft_reset()?;
        thread::sleep(Duration::from_millis(20));
        Ok(())
    }

    /// 带重试的初始化
    pub fn init_with_retry(&mut self, retries: u8) -> Result<(), EspError> {
        let mut last_err = None;
        for _ in 0..retries.max(1) {
            match self.init() {
                Ok(()) => return Ok(()),
                Err(e) => {
                    last_err = Some(e);
                    thread::sleep(Duration::from_millis(50));
                }
            }
        }
        Err(last_err.unwrap())
    }

    /// 等到自检结束且 OUT 回到低电平。超时仍为高则返回错误。
    pub fn wait_idle(&self, timeout: Duration) -> Result<(), EspError> {
        let step = Duration::from_millis(20);
        let mut waited = Duration::ZERO;
        while self.motion() {
            if waited >= timeout {
                return Err(EspError::from_infallible::<ESP_ERR_INVALID_RESPONSE>());
            }
            thread::sleep(step);
            waited += step;
        }
        Ok(())
    }

    /// 开关射频。关闭后不再输出感应。
    pub fn set_rf(&mut self, on: bool) -> Result<(), EspError> {
        if on {
            self.write_reg(REG_RX_RF2, RX_RF2_ON)?;
            self.write_reg(REG_RX_RF, RX_RF_ON)?;
            self.write_reg(REG_RF_CTRL, RF_CTRL_ON)
        } else {
            self.write_reg(REG_RX_RF2, RX_RF2_OFF)?;
            self.write_reg(REG_RX_RF, RX_RF_OFF)?;
            self.write_reg(REG_RF_CTRL, RF_CTRL_OFF)
        }
    }

    /// 软复位。已写入的寄存器保持不变，OUT 会重新走自检。
    pub fn soft_reset(&mut self) -> Result<(), EspError> {
        self.write_reg(REG_RESET, RESET_HOLD)?;
        self.write_reg(REG_RESET, RESET_RELEASE)
    }

    /// 释放驱动并归还底层 I²C 实例
    pub fn into_inner(self) -> B {
        self.i2c
    }

    /// 初始化完成后只保留 OUT 脚，便于共用总线上的其他设备继续访问 I²C。
    pub fn into_out(self) -> PinDriver<'d, Input> {
        self.out
    }

    fn check_config(&self) -> Result<(), EspError> {
        if !(MIN_DELTA..=MAX_DELTA).contains(&self.config.delta) || self.config.gain > MAX_GAIN {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_ARG>());
        }
        if self.config.trigger_keep_ms == 0 {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_ARG>());
        }
        Ok(())
    }

    fn probe(&mut self) -> Result<(), EspError> {
        let reset = self.read_reg(REG_RESET)?;
        if reset == 0x00 || reset == 0xFF {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_RESPONSE>());
        }
        let win_len = self.read_reg(REG_WIN_LEN)?;
        let win_thr = self.read_reg(REG_WIN_THR)?;
        if win_len == 0 || win_thr == 0 || win_thr > win_len {
            warn!(
                "LD017 window len={win_len} thr={win_thr}; continuing with factory detect window"
            );
        }
        let _ = self.read_reg(REG_SIGNAL_DET_LEN)?;
        Ok(())
    }

    fn write_config(&mut self) -> Result<(), EspError> {
        self.write_reg(REG_LIGHT, LIGHT_OFF)?;

        let power_lo = self.read_reg(REG_POWER_LO)? | POWER_THR_VAL_EN;
        let power_hi = self.read_reg(REG_POWER_HI)? | POWER_THR_FROM_REG;
        self.write_reg(REG_POWER_LO, power_lo)?;
        self.write_reg(REG_POWER_HI, power_hi)?;
        self.write_u16(REG_THR_LO, self.config.delta)?;

        self.write_reg(REG_GAIN, (self.config.gain << 4) | GAIN_REG_EN)?;

        self.write_u32(REG_TRIGGER_BASE, self.config.trigger_base_ms)?;
        self.write_reg(REG_TIME_OUT_CTRL, TIME_FROM_REG)?;
        self.write_u32(REG_TRIGGER_KEEP, self.config.trigger_keep_ms)?;
        self.write_u16(REG_PROTECT_LO, self.config.protect_ms)?;
        self.write_u16(REG_SELF_CHECK_LO, self.config.self_check_ms)?;
        self.write_reg(REG_CHIP_ENABLE, CHIP_ENABLE)?;
        Ok(())
    }

    fn write_u16(&mut self, reg: u8, value: u16) -> Result<(), EspError> {
        self.write_reg(reg, value as u8)?;
        self.write_reg(reg + 1, (value >> 8) as u8)
    }

    fn write_u32(&mut self, reg: u8, value: u32) -> Result<(), EspError> {
        self.write_reg(reg, value as u8)?;
        self.write_reg(reg + 1, (value >> 8) as u8)?;
        self.write_reg(reg + 2, (value >> 16) as u8)?;
        self.write_reg(reg + 3, (value >> 24) as u8)
    }

    fn write_reg(&mut self, reg: u8, value: u8) -> Result<(), EspError> {
        self.i2c.write(self.config.addr, &[reg, value], BLOCK)
    }

    fn read_reg(&mut self, reg: u8) -> Result<u8, EspError> {
        let mut value = [0u8; 1];
        self.i2c
            .write_read(self.config.addr, &[reg], &mut value, BLOCK)?;
        Ok(value[0])
    }
}
