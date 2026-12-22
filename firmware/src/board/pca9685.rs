//! PCA9685 16 路 12 位 PWM（PCA9685A 舵机板）。
//!
//! 逻辑电源接 3.3 V，舵机电源只接板子 V+。SDA/SCL 与 MPR121 共用时地址默认 `0x40`。
//! `OE` 高电平关闭全部输出；未接 OE 时，板上拉低会在初始化写完脉宽后立即出波形。

use std::thread;
use std::time::Duration;

use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::gpio::{Output, OutputPin, PinDriver};
use esp_idf_svc::hal::i2c::I2cDriver;
use esp_idf_svc::sys::{ESP_ERR_INVALID_ARG, ESP_ERR_INVALID_STATE, EspError};

use crate::config::board::pca9685;

/// 7 位 I²C 地址（A0–A5 全部断开）
pub const DEFAULT_ADDR: u8 = pca9685::ADDR;

/// 片内振荡器频率
pub const OSC_HZ: u32 = pca9685::OSC_HZ;

/// 舵机帧率
pub const SERVO_PWM_HZ: u32 = pca9685::SERVO_PWM_HZ;

const CHANNELS: u8 = 16;
const REG_MODE1: u8 = 0x00;
const REG_MODE2: u8 = 0x01;
const REG_LED0_ON_L: u8 = 0x06;
const REG_ALL_LED_ON_L: u8 = 0xFA;
const REG_PRE_SCALE: u8 = 0xFE;

const MODE1_RESTART: u8 = 0x80;
const MODE1_AI: u8 = 0x20;
const MODE1_SLEEP: u8 = 0x10;
/// 推挽输出。OE 为高时输出低，舵机看不到脉冲。
const MODE2_OUTDRV: u8 = 0x04;
const LED_FULL_OFF: u16 = 0x1000;

/// PCA9685 初始化配置
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pca9685Config {
    /// 7 位 I²C 地址（默认 `0x40`）
    pub addr: u8,
    /// 16 路共用的 PWM 频率，舵机为 50 Hz
    pub pwm_hz: u32,
    /// 最小脉宽（µs），对应 0°
    pub min_pulse_us: u32,
    /// 最大脉宽（µs），对应 `max_angle_deg`
    pub max_pulse_us: u32,
    /// 最大角度（度）
    pub max_angle_deg: u16,
}

impl Default for Pca9685Config {
    fn default() -> Self {
        Self {
            addr: DEFAULT_ADDR,
            pwm_hz: SERVO_PWM_HZ,
            min_pulse_us: 500,
            max_pulse_us: 2800,
            max_angle_deg: 180,
        }
    }
}

impl Pca9685Config {
    pub const fn with_addr(mut self, addr: u8) -> Self {
        self.addr = addr;
        self
    }

    pub const fn with_pwm_hz(mut self, pwm_hz: u32) -> Self {
        self.pwm_hz = pwm_hz;
        self
    }

    pub const fn with_pulse_range(mut self, min_us: u32, max_us: u32) -> Self {
        self.min_pulse_us = min_us;
        self.max_pulse_us = max_us;
        self
    }

    pub const fn with_max_angle(mut self, max_angle_deg: u16) -> Self {
        self.max_angle_deg = max_angle_deg;
        self
    }
}

/// `prescale = round(25 MHz / (4096 * hz)) - 1`，并限制在芯片允许的 3..=255
pub const fn prescale_for_hz(hz: u32) -> u8 {
    let hz = if hz < 24 {
        24
    } else if hz > 1526 {
        1526
    } else {
        hz
    };
    let denom = 4096 * hz;
    let rounded = (OSC_HZ + denom / 2) / denom;
    let prescale = rounded.saturating_sub(1);
    if prescale < 3 {
        3
    } else if prescale > 255 {
        255
    } else {
        prescale as u8
    }
}

/// 脉宽（µs）→ 12 位计数值。50 Hz、1500 µs 对应 307。
pub const fn pulse_us_to_counts(pulse_us: u32, pwm_hz: u32) -> u16 {
    let counts = (pulse_us as u64) * 4096 * (pwm_hz as u64) / 1_000_000;
    if counts > 4095 { 4095 } else { counts as u16 }
}

/// 基于 ESP-IDF I²C 主机的 PCA9685 驱动
pub struct Pca9685<'d> {
    i2c: I2cDriver<'d>,
    /// 低电平有效。为高时 16 路输出被硬件关闭。
    oe: Option<PinDriver<'d, Output>>,
    config: Pca9685Config,
}

impl<'d> Pca9685<'d> {
    pub fn new(i2c: I2cDriver<'d>, config: Pca9685Config) -> Self {
        Self {
            i2c,
            oe: None,
            config,
        }
    }

    /// 绑定 OE。构造后立即拉高，初始化完成前没有 PWM。
    pub fn with_oe(mut self, pin: impl OutputPin + 'd) -> Result<Self, EspError> {
        let mut oe = PinDriver::output(pin)?;
        oe.set_high()?;
        self.oe = Some(oe);
        Ok(self)
    }

    /// 进入 50 Hz（或 `pwm_hz`），16 路写成脉宽中点，OE 保持禁止
    pub fn init(&mut self) -> Result<(), EspError> {
        self.disable_outputs()?;
        self.write_reg(REG_MODE1, MODE1_AI | MODE1_SLEEP)?;
        self.write_reg(REG_PRE_SCALE, prescale_for_hz(self.config.pwm_hz))?;
        self.write_reg(REG_MODE2, MODE2_OUTDRV)?;
        self.write_reg(REG_MODE1, MODE1_AI)?;
        thread::sleep(Duration::from_millis(5));
        self.write_reg(REG_MODE1, MODE1_AI | MODE1_RESTART)?;

        let mode1 = self.read_reg(REG_MODE1)?;
        if mode1 & MODE1_SLEEP != 0 {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_STATE>());
        }

        let center = self.config.min_pulse_us
            + self
                .config
                .max_pulse_us
                .saturating_sub(self.config.min_pulse_us)
                / 2;
        self.write_pulse_at(REG_ALL_LED_ON_L, center)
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

    /// 拉低 OE，允许已经写好的脉宽出现在引脚上
    pub fn enable_outputs(&mut self) -> Result<(), EspError> {
        if let Some(oe) = self.oe.as_mut() {
            oe.set_low()?;
        }
        Ok(())
    }

    /// 拉高 OE，硬件关闭全部输出。未绑定 OE 时不改变引脚。
    pub fn disable_outputs(&mut self) -> Result<(), EspError> {
        if let Some(oe) = self.oe.as_mut() {
            oe.set_high()?;
        }
        Ok(())
    }

    /// 按脉宽（µs）设置通道 `0..16`，限幅到 `[min_pulse_us, max_pulse_us]`
    pub fn set_pulse_us(&mut self, channel: u8, pulse_us: u32) -> Result<(), EspError> {
        self.write_pulse_at(led_reg(channel)?, self.clamp_pulse(pulse_us)?)
    }

    /// 按整数角度设置通道
    pub fn set_angle(&mut self, channel: u8, angle_deg: u16) -> Result<(), EspError> {
        let pulse = self.angle_to_pulse(f32::from(angle_deg))?;
        self.set_pulse_us(channel, pulse)
    }

    /// 按浮点角度设置通道
    pub fn set_angle_f32(&mut self, channel: u8, angle_deg: f32) -> Result<(), EspError> {
        self.set_pulse_us(channel, self.angle_to_pulse(angle_deg)?)
    }

    /// 关闭这一路脉冲（释放力矩）
    pub fn disable(&mut self, channel: u8) -> Result<(), EspError> {
        self.write_counts(led_reg(channel)?, 0, LED_FULL_OFF)
    }

    /// 关闭全部 16 路脉冲
    pub fn disable_all(&mut self) -> Result<(), EspError> {
        self.write_counts(REG_ALL_LED_ON_L, 0, LED_FULL_OFF)
    }

    /// 先禁止 OE，再关掉全部脉冲
    pub fn shutdown(&mut self) -> Result<(), EspError> {
        self.disable_outputs()?;
        self.disable_all()
    }

    /// 释放驱动并归还底层 I²C 实例。OE 引脚会随之释放。
    pub fn into_inner(self) -> I2cDriver<'d> {
        self.i2c
    }

    fn angle_to_pulse(&self, angle_deg: f32) -> Result<u32, EspError> {
        let max_angle = f32::from(self.config.max_angle_deg);
        if max_angle <= 0.0 || self.config.min_pulse_us > self.config.max_pulse_us {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_ARG>());
        }
        let angle = angle_deg.clamp(0.0, max_angle);
        let span = (self.config.max_pulse_us - self.config.min_pulse_us) as f32;
        Ok(self.config.min_pulse_us + (span * angle / max_angle) as u32)
    }

    fn clamp_pulse(&self, pulse_us: u32) -> Result<u32, EspError> {
        if self.config.min_pulse_us > self.config.max_pulse_us {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_ARG>());
        }
        Ok(pulse_us.clamp(self.config.min_pulse_us, self.config.max_pulse_us))
    }

    fn write_pulse_at(&mut self, reg: u8, pulse_us: u32) -> Result<(), EspError> {
        let off = pulse_us_to_counts(pulse_us, self.config.pwm_hz);
        self.write_counts(reg, 0, off)
    }

    fn write_counts(&mut self, reg: u8, on: u16, off: u16) -> Result<(), EspError> {
        self.i2c.write(
            self.config.addr,
            &[
                reg,
                (on & 0xFF) as u8,
                ((on >> 8) & 0x1F) as u8,
                (off & 0xFF) as u8,
                ((off >> 8) & 0x1F) as u8,
            ],
            BLOCK,
        )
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

fn led_reg(channel: u8) -> Result<u8, EspError> {
    if channel >= CHANNELS {
        return Err(EspError::from_infallible::<ESP_ERR_INVALID_ARG>());
    }
    Ok(REG_LED0_ON_L + 4 * channel)
}
