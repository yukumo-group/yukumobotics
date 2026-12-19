use esp_hal::gpio::DriveMode;
use esp_hal::gpio::interconnect::PeripheralOutput;
use esp_hal::ledc::channel::{self, Channel, ChannelHW, ChannelIFace};
use esp_hal::ledc::timer::{self, Timer, TimerIFace};
use esp_hal::ledc::{Ledc, LowSpeed};
use esp_hal::time::Rate;

/// SG90 舵机参数配置（默认标准 50Hz / 500~2500µs / 0~180° 舵机）
#[derive(Clone, Copy, Debug, Eq, PartialEq, defmt::Format)]
pub struct Sg90Config {
    /// 最小脉宽（µs），对应 0°
    pub min_pulse_us: u32,
    /// 最大脉宽（µs），对应 `max_angle_deg`
    pub max_pulse_us: u32,
    /// 最大角度（度），常见为 180 或 270
    pub max_angle_deg: u16,
}

impl Default for Sg90Config {
    fn default() -> Self {
        Self {
            min_pulse_us: 500,
            max_pulse_us: 2500,
            max_angle_deg: 180,
        }
    }
}

impl Sg90Config {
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

/// 配置一个 50Hz、14 位分辨率的 LEDC 低速定时器，可供多个 `Sg90` 共享
pub fn configure_timer<'a>(
    ledc: &Ledc<'a>,
    number: timer::Number,
) -> Result<Timer<'a, LowSpeed>, timer::Error> {
    let mut lstimer = ledc.timer::<LowSpeed>(number);
    lstimer.configure(timer::config::Config {
        duty: timer::config::Duty::Duty14Bit,
        clock_source: timer::LSClockSource::APBClk,
        frequency: Rate::from_hz(50),
    })?;
    Ok(lstimer)
}

/// 基于 `esp-hal` LEDC 的 SG90 舵机驱动
pub struct Sg90<'a> {
    channel: Channel<'a, LowSpeed>,
    config: Sg90Config,
}

impl<'a> Sg90<'a> {
    /// 绑定一个 LEDC 通道和信号引脚，使用共享的 50Hz 定时器
    pub fn new(
        ledc: &Ledc<'a>,
        timer: &'a Timer<'a, LowSpeed>,
        number: channel::Number,
        pin: impl PeripheralOutput<'a>,
        config: Sg90Config,
    ) -> Result<Self, channel::Error> {
        let mut channel = ledc.channel::<LowSpeed>(number, pin);
        channel.configure(channel::config::Config {
            timer,
            duty_pct: 0,
            drive_mode: DriveMode::PushPull,
        })?;
        Ok(Self { channel, config })
    }

    /// 按脉宽（µs）设置舵机位置，自动限幅到 `[min_pulse_us, max_pulse_us]`
    pub fn set_pulse_us(&mut self, pulse_us: u32) {
        let clamped = pulse_us.clamp(self.config.min_pulse_us, self.config.max_pulse_us);
        self.channel.set_duty_hw(pulse_us_to_duty(clamped));
    }

    /// 按整数角度（`0..=max_angle_deg`）设置舵机位置
    pub fn set_angle(&mut self, angle_deg: u16) {
        let angle = angle_deg.min(self.config.max_angle_deg) as u32;
        let span = self.config.max_pulse_us - self.config.min_pulse_us;
        let pulse_us = self.config.min_pulse_us + span * angle / (self.config.max_angle_deg as u32);
        self.set_pulse_us(pulse_us);
    }

    /// 按浮点角度（`0.0..=max_angle_deg`）设置舵机位置
    pub fn set_angle_f32(&mut self, angle_deg: f32) {
        let max_angle = self.config.max_angle_deg as f32;
        let angle = angle_deg.clamp(0.0, max_angle);
        let span = (self.config.max_pulse_us - self.config.min_pulse_us) as f32;
        let pulse_us = self.config.min_pulse_us + (span * angle / max_angle) as u32;
        self.set_pulse_us(pulse_us);
    }

    /// 停止输出 PWM 脉冲（释放舵机力矩）
    pub fn disable(&mut self) {
        self.channel.set_duty_hw(0);
    }
}

/// 脉宽（µs）→ LEDC 14 位原始占空比（50Hz = 20000µs，14 位 = 16384 步）
pub const fn pulse_us_to_duty(pulse_us: u32) -> u32 {
    pulse_us * 16384 / 20000
}
