//! V1246. OE is mandatory. Only calibrated channels may leave FULL_OFF.
use std::thread;
use std::time::Duration;
use yukumobotics_board::safety;
use yukumobotics_config::ServoAxis;

use esp_idf_svc::hal::delay::TickType;
use esp_idf_svc::hal::gpio::{Output, OutputPin, PinDriver};
use esp_idf_svc::sys::{ESP_ERR_INVALID_ARG, ESP_ERR_INVALID_STATE, EspError};
use yukumobotics_board::i2c_bus::I2cBus;

use yukumobotics_config::board::pca9685;

const TIMEOUT: u32 = TickType::new_millis(50).ticks();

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

pub struct Pca9685<'d, B = esp_idf_svc::hal::i2c::I2cDriver<'d>> {
    i2c: B,
    oe: PinDriver<'d, Output>,
    initialized: bool,
    active: u16,
    limits: [(u32, u32); 16],
}

impl<B> Drop for Pca9685<'_, B> {
    fn drop(&mut self) {
        // Never wait for a stuck bus before disabling PWM.
        let _ = self.oe.set_high();
    }
}

impl<'d, B: I2cBus> Pca9685<'d, B> {
    pub fn new(i2c: B, pin: impl OutputPin + 'd) -> Result<Self, EspError> {
        esp_idf_svc::sys::esp!(unsafe { esp_idf_svc::sys::gpio_set_level(pin.pin() as _, 1) })?;
        let mut oe = PinDriver::output(pin)?;
        oe.set_high()?;
        Ok(Self {
            i2c,
            oe,
            initialized: false,
            active: 0,
            limits: [(0, 0); 16],
        })
    }

    fn init(&mut self) -> Result<(), EspError> {
        self.oe.set_high()?;
        self.active = 0;
        self.initialized = false;
        self.write_reg(REG_MODE1, MODE1_AI | MODE1_SLEEP)?;
        self.write_counts(REG_ALL_LED_ON_L, 0, LED_FULL_OFF)?;
        self.write_reg(REG_PRE_SCALE, prescale_for_hz(SERVO_PWM_HZ))?;
        self.write_reg(REG_MODE2, MODE2_OUTDRV)?;
        self.write_reg(REG_MODE1, MODE1_AI)?;
        thread::sleep(Duration::from_millis(5));
        self.write_reg(REG_MODE1, MODE1_AI | MODE1_RESTART)?;
        self.check_mode()?;
        self.initialized = true;
        Ok(())
    }

    fn check_mode(&mut self) -> Result<(), EspError> {
        if self.read_reg(REG_MODE1)? & (MODE1_AI | MODE1_SLEEP) != MODE1_AI
            || self.read_reg(REG_MODE2)? != MODE2_OUTDRV
            || self.read_reg(REG_PRE_SCALE)? != prescale_for_hz(SERVO_PWM_HZ)
        {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_STATE>());
        }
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

    /// Preload every midpoint while OE is high. Only the first axis is
    /// armed. The remaining channels retain FULL_OFF until their own slot.
    pub fn start_axes(&mut self, axes: &[ServoAxis]) -> Result<(), EspError> {
        self.oe.set_high()?;
        if !self.initialized || axes.is_empty() || self.active != 0 {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_STATE>());
        }
        self.initialized = false;
        let mut mask = 0u16;
        let mut expected = [LED_FULL_OFF; CHANNELS as usize];
        for (i, a) in axes.iter().enumerate() {
            let reg = led_reg(a.channel)?;
            if !a.calibrated
                || !safety::valid_limits(a.min_us, a.mid_us, a.max_us)
                || mask & (1 << a.channel) != 0
            {
                return Err(EspError::from_infallible::<ESP_ERR_INVALID_ARG>());
            }
            mask |= 1 << a.channel;
            self.limits[a.channel as usize] = (a.min_us, a.max_us);
            let off = pulse_us_to_counts(a.mid_us, SERVO_PWM_HZ);
            let staged = if i == 0 { off } else { off | LED_FULL_OFF };
            expected[a.channel as usize] = staged;
            self.write_counts(reg, 0, staged)?;
        }
        // Confirm the entire bank, including channels that must remain off.
        // Separate reads fit the bus timeout even at the lowest supported speed.
        for (channel, off) in expected.into_iter().enumerate() {
            let mut readback = [0; 4];
            self.i2c.write_read(
                DEFAULT_ADDR,
                &[led_reg(channel as u8)?],
                &mut readback,
                TIMEOUT,
            )?;
            let [low, high] = off.to_le_bytes();
            if readback != [0, 0, low, high] {
                return Err(EspError::from_infallible::<ESP_ERR_INVALID_STATE>());
            }
        }
        self.check_mode()?;
        self.oe.set_low()?;
        self.active = mask;
        Ok(())
    }

    pub fn write_axis(&mut self, channel: u8, us: u32) -> Result<(), EspError> {
        let result = (|| {
            let reg = led_reg(channel)?;
            if self.active & (1 << channel) == 0 {
                return Err(EspError::from_infallible::<ESP_ERR_INVALID_STATE>());
            }
            let (lo, hi) = self.limits[channel as usize];
            self.write_counts(reg, 0, pulse_us_to_counts(us.clamp(lo, hi), SERVO_PWM_HZ))
        })();
        if result.is_err() {
            self.active = 0;
            self.oe.set_high()?;
        }
        result
    }

    pub fn watchdog(&mut self) -> Result<(), EspError> {
        if let Err(err) = self.check_mode() {
            self.active = 0;
            self.oe.set_high()?;
            return Err(err);
        }
        Ok(())
    }

    /// Arm every listed channel together. Demo uses configured min/max even
    /// when the axis is not yet marked calibrated.
    fn start_axes_together(&mut self, axes: &[ServoAxis]) -> Result<(), EspError> {
        self.oe.set_high()?;
        if !self.initialized || axes.is_empty() || self.active != 0 {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_STATE>());
        }
        self.initialized = false;
        let mut mask = 0u16;
        let mut expected = [LED_FULL_OFF; CHANNELS as usize];
        for a in axes {
            let reg = led_reg(a.channel)?;
            if !safety::valid_limits(a.min_us, a.mid_us, a.max_us) || mask & (1 << a.channel) != 0 {
                return Err(EspError::from_infallible::<ESP_ERR_INVALID_ARG>());
            }
            mask |= 1 << a.channel;
            self.limits[a.channel as usize] = (a.min_us, a.max_us);
            let off = pulse_us_to_counts(a.mid_us, SERVO_PWM_HZ);
            expected[a.channel as usize] = off;
            self.write_counts(reg, 0, off)?;
        }
        for (channel, off) in expected.into_iter().enumerate() {
            let mut readback = [0; 4];
            self.i2c.write_read(
                DEFAULT_ADDR,
                &[led_reg(channel as u8)?],
                &mut readback,
                TIMEOUT,
            )?;
            let [low, high] = off.to_le_bytes();
            if readback != [0, 0, low, high] {
                return Err(EspError::from_infallible::<ESP_ERR_INVALID_STATE>());
            }
        }
        self.check_mode()?;
        self.oe.set_low()?;
        self.active = mask;
        Ok(())
    }

    /// Sweep every listed axis together between min and max until reset.
    pub fn demo_sweep(&mut self, axes: &[ServoAxis]) -> Result<(), EspError> {
        self.start_axes_together(axes)?;
        let mut current: Vec<u32> = axes.iter().map(|axis| axis.mid_us).collect();
        let mut toward_max = true;
        loop {
            let mut moving = false;
            for (index, axis) in axes.iter().enumerate() {
                let target = if toward_max { axis.max_us } else { axis.min_us };
                if current[index] != target {
                    current[index] = safety::slew(current[index], target);
                    self.write_axis(axis.channel, current[index])?;
                    moving = true;
                }
            }
            if !moving {
                toward_max = !toward_max;
                thread::sleep(Duration::from_millis(300));
            } else {
                thread::sleep(Duration::from_millis(safety::FRAME_MS));
            }
            self.watchdog()?;
        }
    }

    pub fn shutdown(&mut self) -> Result<(), EspError> {
        self.oe.set_high()?;
        self.active = 0;
        self.initialized = false;
        self.write_counts(REG_ALL_LED_ON_L, 0, LED_FULL_OFF)
    }

    fn write_counts(&mut self, reg: u8, on: u16, off: u16) -> Result<(), EspError> {
        self.i2c.write(
            DEFAULT_ADDR,
            &[
                reg,
                (on & 0xFF) as u8,
                ((on >> 8) & 0x1F) as u8,
                (off & 0xFF) as u8,
                ((off >> 8) & 0x1F) as u8,
            ],
            TIMEOUT,
        )
    }

    fn write_reg(&mut self, reg: u8, value: u8) -> Result<(), EspError> {
        self.i2c.write(DEFAULT_ADDR, &[reg, value], TIMEOUT)
    }

    fn read_reg(&mut self, reg: u8) -> Result<u8, EspError> {
        let mut value = [0u8; 1];
        self.i2c
            .write_read(DEFAULT_ADDR, &[reg], &mut value, TIMEOUT)?;
        Ok(value[0])
    }
}

fn led_reg(channel: u8) -> Result<u8, EspError> {
    if channel >= CHANNELS {
        return Err(EspError::from_infallible::<ESP_ERR_INVALID_ARG>());
    }
    Ok(REG_LED0_ON_L + 4 * channel)
}
