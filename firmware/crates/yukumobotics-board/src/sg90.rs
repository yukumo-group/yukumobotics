use std::borrow::Borrow;

use esp_idf_svc::hal::gpio::OutputPin;
use esp_idf_svc::hal::ledc::config::TimerConfig;
use esp_idf_svc::hal::ledc::{LedcChannel, LedcDriver, LedcTimer, LedcTimerDriver, Resolution};
use esp_idf_svc::hal::units::FromValueType;
use esp_idf_svc::sys::EspError;

/// SG90 舵机参数。初始窄范围仅供校准，机械限位须逐轴实测。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sg90Config {
    /// 最小脉宽（µs），对应 0°
    pub min_pulse_us: u32,
    /// 最大脉宽（µs），对应 `max_angle_deg`
    pub max_pulse_us: u32,
    /// 两端限位之间的逻辑刻度。物理转角要另测，不要把它当成 180° 齿程
    pub max_angle_deg: u16,
}

impl Default for Sg90Config {
    fn default() -> Self {
        Self {
            min_pulse_us: yukumobotics_config::board::sg90::MIN_PULSE_US,
            max_pulse_us: yukumobotics_config::board::sg90::MAX_PULSE_US,
            max_angle_deg: yukumobotics_config::board::sg90::MAX_ANGLE_DEG,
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

/// 配置一个 50Hz、14 位分辨率的 LEDC 定时器，可供多个 `Sg90` 共享
pub fn configure_timer<'d, T: LedcTimer + 'd>(
    timer: T,
) -> Result<LedcTimerDriver<'d, T::SpeedMode>, EspError> {
    LedcTimerDriver::new(
        timer,
        &TimerConfig::new()
            .frequency((yukumobotics_config::board::sg90::PWM_HZ).Hz())
            .resolution(Resolution::Bits14),
    )
}

/// 基于 ESP-IDF LEDC 的 SG90 舵机驱动
pub struct Sg90<'d> {
    channel: LedcDriver<'d>,
    config: Sg90Config,
}

impl<'d> Sg90<'d> {
    /// 绑定一个 LEDC 通道和信号引脚，使用共享的 50Hz 定时器
    pub fn new<C, B>(
        channel: C,
        timer: B,
        pin: impl OutputPin + 'd,
        config: Sg90Config,
    ) -> Result<Self, EspError>
    where
        C: LedcChannel + 'd,
        B: Borrow<LedcTimerDriver<'d, C::SpeedMode>>,
    {
        let mut driver = LedcDriver::new(channel, timer, pin)?;
        driver.set_duty(0)?;
        Ok(Self {
            channel: driver,
            config,
        })
    }

    /// 按脉宽（µs）设置舵机位置，自动限幅到 `[min_pulse_us, max_pulse_us]`
    pub fn set_pulse_us(&mut self, pulse_us: u32) -> Result<(), EspError> {
        let clamped = pulse_us.clamp(self.config.min_pulse_us, self.config.max_pulse_us);
        self.channel.set_duty(pulse_us_to_duty(clamped))
    }

    /// 按整数角度（`0..=max_angle_deg`）设置舵机位置
    pub fn set_angle(&mut self, angle_deg: u16) -> Result<(), EspError> {
        let angle = angle_deg.min(self.config.max_angle_deg) as u32;
        let span = self.config.max_pulse_us - self.config.min_pulse_us;
        let pulse_us = self.config.min_pulse_us + span * angle / (self.config.max_angle_deg as u32);
        self.set_pulse_us(pulse_us)
    }

    /// 按浮点角度（`0.0..=max_angle_deg`）设置舵机位置
    pub fn set_angle_f32(&mut self, angle_deg: f32) -> Result<(), EspError> {
        let max_angle = self.config.max_angle_deg as f32;
        let angle = angle_deg.clamp(0.0, max_angle);
        let span = (self.config.max_pulse_us - self.config.min_pulse_us) as f32;
        let pulse_us = self.config.min_pulse_us + (span * angle / max_angle) as u32;
        self.set_pulse_us(pulse_us)
    }

    /// 停止输出 PWM 脉冲（释放舵机力矩）
    pub fn disable(&mut self) -> Result<(), EspError> {
        self.channel.set_duty(0)
    }
}

/// 脉宽（µs）→ LEDC 14 位原始占空比（50Hz = 20000µs，14 位 = 16384 步）
pub const fn pulse_us_to_duty(pulse_us: u32) -> u32 {
    pulse_us * 16384 / 20000
}
