//! MPU6050 六轴 IMU（GY-521）。
//!
//! 与 MPR121、PCA9685 共用 I²C：SCL GPIO4、SDA GPIO5、50 kHz。
//! AD0 接地时地址 `0x68`。INT 数据就绪为高电平有效，台架接到 GPIO10。
//! 寄存器依据 TDK MPU-6000/MPU-6050 Register Map Rev 4.0。

use std::thread;
use std::time::Duration;

use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_svc::hal::i2c::I2cDriver;
use esp_idf_svc::hal::task::block_on;
use esp_idf_svc::sys::{ESP_ERR_INVALID_RESPONSE, ESP_ERR_INVALID_STATE, EspError};
use log::warn;

use yukumobotics_config::board::mpu6050;

/// 7 位 I²C 地址（AD0 接 GND）
pub const DEFAULT_ADDR: u8 = mpu6050::ADDR;
/// 正品 MPU-6050 的 WHO_AM_I
pub const WHO_AM_I_MPU6050: u8 = 0x68;

const REG_SMPLRT_DIV: u8 = 0x19;
const REG_CONFIG: u8 = 0x1A;
const REG_GYRO_CONFIG: u8 = 0x1B;
const REG_ACCEL_CONFIG: u8 = 0x1C;
const REG_FIFO_EN: u8 = 0x23;
const REG_INT_PIN_CFG: u8 = 0x37;
const REG_INT_ENABLE: u8 = 0x38;
const REG_INT_STATUS: u8 = 0x3A;
const REG_ACCEL_XOUT_H: u8 = 0x3B;
const REG_USER_CTRL: u8 = 0x6A;
const REG_PWR_MGMT_1: u8 = 0x6B;
const REG_PWR_MGMT_2: u8 = 0x6C;
const REG_WHO_AM_I: u8 = 0x75;

const PWR_DEVICE_RESET: u8 = 0x80;
const PWR_SLEEP: u8 = 0x40;
const PWR_CLKSEL_PLL_X: u8 = 0x01;
/// 锁存、高电平有效、推挽；任意读操作清中断。
const INT_PIN_LATCH_CLEAR: u8 = 0x30;
const INT_DATA_RDY: u8 = 0x01;
const SAMPLE_BYTES: usize = 14;

/// 加速度计量程
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccelRange {
    G2,
    G4,
    G8,
    G16,
}

impl AccelRange {
    pub const fn afs_sel(self) -> u8 {
        match self {
            Self::G2 => 0,
            Self::G4 => 1,
            Self::G8 => 2,
            Self::G16 => 3,
        }
    }

    pub const fn lsb_per_g(self) -> f32 {
        match self {
            Self::G2 => 16384.0,
            Self::G4 => 8192.0,
            Self::G8 => 4096.0,
            Self::G16 => 2048.0,
        }
    }
}

/// 陀螺仪量程
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GyroRange {
    Dps250,
    Dps500,
    Dps1000,
    Dps2000,
}

impl GyroRange {
    pub const fn fs_sel(self) -> u8 {
        match self {
            Self::Dps250 => 0,
            Self::Dps500 => 1,
            Self::Dps1000 => 2,
            Self::Dps2000 => 3,
        }
    }

    pub const fn lsb_per_dps(self) -> f32 {
        match self {
            Self::Dps250 => 131.0,
            Self::Dps500 => 65.5,
            Self::Dps1000 => 32.8,
            Self::Dps2000 => 16.4,
        }
    }
}

/// 片内数字低通。打开后陀螺输出 1 kHz，关闭则为 8 kHz。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dlpf {
    Hz260,
    Hz184,
    Hz94,
    Hz44,
    Hz21,
    Hz10,
    Hz5,
}

impl Dlpf {
    pub const fn cfg(self) -> u8 {
        match self {
            Self::Hz260 => 0,
            Self::Hz184 => 1,
            Self::Hz94 => 2,
            Self::Hz44 => 3,
            Self::Hz21 => 4,
            Self::Hz10 => 5,
            Self::Hz5 => 6,
        }
    }

    pub const fn gyro_output_hz(self) -> u16 {
        match self {
            Self::Hz260 => 8000,
            _ => 1000,
        }
    }
}

/// MPU6050 初始化配置
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mpu6050Config {
    /// 7 位 I²C 地址（默认 `0x68`）
    pub addr: u8,
    pub accel_range: AccelRange,
    pub gyro_range: GyroRange,
    pub dlpf: Dlpf,
    /// 采样率（Hz）。DLPF 打开时最高 1000。
    pub sample_rate_hz: u16,
}

impl Default for Mpu6050Config {
    fn default() -> Self {
        Self {
            addr: DEFAULT_ADDR,
            accel_range: AccelRange::G4,
            gyro_range: GyroRange::Dps500,
            dlpf: Dlpf::Hz44,
            sample_rate_hz: mpu6050::SAMPLE_RATE_HZ,
        }
    }
}

impl Mpu6050Config {
    pub const fn with_addr(mut self, addr: u8) -> Self {
        self.addr = addr;
        self
    }

    pub const fn with_accel_range(mut self, accel_range: AccelRange) -> Self {
        self.accel_range = accel_range;
        self
    }

    pub const fn with_gyro_range(mut self, gyro_range: GyroRange) -> Self {
        self.gyro_range = gyro_range;
        self
    }

    pub const fn with_dlpf(mut self, dlpf: Dlpf) -> Self {
        self.dlpf = dlpf;
        self
    }

    pub const fn with_sample_rate_hz(mut self, sample_rate_hz: u16) -> Self {
        self.sample_rate_hz = sample_rate_hz;
        self
    }
}

/// `SMPLRT_DIV = gyro_output_hz / sample_hz - 1`
pub const fn sample_rate_div(sample_hz: u16, dlpf: Dlpf) -> u8 {
    let gyro_hz = dlpf.gyro_output_hz();
    let hz = if sample_hz < 4 {
        4
    } else if sample_hz > gyro_hz {
        gyro_hz
    } else {
        sample_hz
    };
    let div = gyro_hz / hz;
    div.saturating_sub(1) as u8
}

/// 一次加速度、温度、角速度采样
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImuSample {
    pub accel_raw: [i16; 3],
    pub gyro_raw: [i16; 3],
    pub temp_raw: i16,
    /// 加速度，单位 g
    pub accel_g: [f32; 3],
    /// 角速度，单位 °/s
    pub gyro_dps: [f32; 3],
    /// 芯片温度，单位 °C
    pub temp_c: f32,
}

impl ImuSample {
    pub fn accel_mag_g(self) -> f32 {
        vec3_norm(self.accel_g)
    }

    pub fn gyro_mag_dps(self) -> f32 {
        vec3_norm(self.gyro_dps)
    }
}

/// 芯片坐标系下的三维向量
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub const fn from_array(v: [f32; 3]) -> Self {
        Self {
            x: v[0],
            y: v[1],
            z: v[2],
        }
    }

    pub const fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    pub fn norm(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn scale(self, k: f32) -> Self {
        Self {
            x: self.x * k,
            y: self.y * k,
            z: self.z * k,
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }

    pub fn normalize(self) -> Option<Self> {
        let n = self.norm();
        if n < 1.0e-4 {
            None
        } else {
            Some(self.scale(1.0 / n))
        }
    }
}

fn vec3_norm(v: [f32; 3]) -> f32 {
    Vec3::from_array(v).norm()
}

/// 坐姿静止标定：重力方向为竖直，芯片 +X 尽量当作本体前方。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RestPose {
    pub up: Vec3,
    pub forward: Vec3,
    pub right: Vec3,
    pub accel_g: f32,
    pub gyro_bias_dps: Vec3,
    pub mean_accel_g: Vec3,
}

impl RestPose {
    /// 由静止均值建立本体坐标。`+X` 几乎平行重力时改用 `+Y` 当前方。
    pub fn from_means(mean_accel_g: Vec3, gyro_bias_dps: Vec3) -> Option<Self> {
        let up = mean_accel_g.normalize()?;
        let mut hint = Vec3::new(1.0, 0.0, 0.0);
        if hint.dot(up).abs() > 0.90 {
            hint = Vec3::new(0.0, 1.0, 0.0);
        }
        let forward = hint.sub(up.scale(hint.dot(up))).normalize()?;
        let right = up.cross(forward).normalize()?;
        Some(Self {
            up,
            forward,
            right,
            accel_g: mean_accel_g.norm(),
            gyro_bias_dps,
            mean_accel_g,
        })
    }

    /// 加速度投到本体轴：前方、右侧、竖直
    pub fn project_accel(self, accel_g: Vec3) -> Vec3 {
        Vec3::new(
            accel_g.dot(self.forward),
            accel_g.dot(self.right),
            accel_g.dot(self.up),
        )
    }

    /// 去掉静止零偏后的角速度
    pub fn unbiased_gyro(self, gyro_dps: Vec3) -> Vec3 {
        gyro_dps.sub(self.gyro_bias_dps)
    }

    /// 俯仰、横滚（度）。前倾时 pitch 增大，右侧向下时 roll 增大。
    pub fn tilt_deg(self, accel_g: Vec3) -> (f32, f32) {
        let body = self.project_accel(accel_g);
        let pitch = body.x.atan2(body.z).to_degrees();
        let roll = body.y.atan2(body.z).to_degrees();
        (pitch, roll)
    }
}

/// 基于 ESP-IDF I²C 主机的 MPU6050 驱动
pub struct Mpu6050<'d> {
    i2c: I2cDriver<'d>,
    int: Option<PinDriver<'d, Input>>,
    config: Mpu6050Config,
    who_am_i: u8,
}

impl<'d> Mpu6050<'d> {
    pub fn new(i2c: I2cDriver<'d>, config: Mpu6050Config) -> Self {
        Self {
            i2c,
            int: None,
            config,
            who_am_i: 0,
        }
    }

    /// 绑定 INT。数据就绪为高电平，内部下拉。
    pub fn with_int(mut self, pin: impl InputPin + 'd) -> Result<Self, EspError> {
        self.int = Some(PinDriver::input(pin, Pull::Down)?);
        Ok(self)
    }

    pub fn who_am_i(&self) -> u8 {
        self.who_am_i
    }

    pub fn config(&self) -> Mpu6050Config {
        self.config
    }

    /// 复位、唤醒，写入量程 / DLPF / 采样率，并打开数据就绪中断。
    pub fn init(&mut self) -> Result<(), EspError> {
        let who = self.read_reg(REG_WHO_AM_I)?;
        self.who_am_i = who;
        if who == 0x00 || who == 0xFF {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_RESPONSE>());
        }
        if who != WHO_AM_I_MPU6050 {
            warn!("MPU6050 WHO_AM_I=0x{who:02X}, expected 0x68; continuing as clone");
        }

        self.write_reg(REG_PWR_MGMT_1, PWR_DEVICE_RESET)?;
        thread::sleep(Duration::from_millis(100));
        self.write_reg(REG_PWR_MGMT_1, PWR_CLKSEL_PLL_X)?;
        thread::sleep(Duration::from_millis(10));
        self.write_reg(REG_PWR_MGMT_2, 0x00)?;
        self.write_reg(REG_USER_CTRL, 0x00)?;
        self.write_reg(REG_FIFO_EN, 0x00)?;
        self.write_reg(
            REG_SMPLRT_DIV,
            sample_rate_div(self.config.sample_rate_hz, self.config.dlpf),
        )?;
        self.write_reg(REG_CONFIG, self.config.dlpf.cfg())?;
        self.write_reg(REG_GYRO_CONFIG, self.config.gyro_range.fs_sel() << 3)?;
        self.write_reg(REG_ACCEL_CONFIG, self.config.accel_range.afs_sel() << 3)?;
        self.write_reg(REG_INT_PIN_CFG, INT_PIN_LATCH_CLEAR)?;
        self.write_reg(REG_INT_ENABLE, INT_DATA_RDY)?;
        thread::sleep(Duration::from_millis(20));

        let pwr = self.read_reg(REG_PWR_MGMT_1)?;
        if pwr & PWR_SLEEP != 0 {
            return Err(EspError::from_infallible::<ESP_ERR_INVALID_STATE>());
        }

        let _ = self.read_reg(REG_INT_STATUS)?;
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

    /// 读取一组换算后的采样
    pub fn read_sample(&mut self) -> Result<ImuSample, EspError> {
        let mut buf = [0u8; SAMPLE_BYTES];
        self.i2c
            .write_read(self.config.addr, &[REG_ACCEL_XOUT_H], &mut buf, BLOCK)?;

        let accel_raw = [
            i16::from_be_bytes([buf[0], buf[1]]),
            i16::from_be_bytes([buf[2], buf[3]]),
            i16::from_be_bytes([buf[4], buf[5]]),
        ];
        let temp_raw = i16::from_be_bytes([buf[6], buf[7]]);
        let gyro_raw = [
            i16::from_be_bytes([buf[8], buf[9]]),
            i16::from_be_bytes([buf[10], buf[11]]),
            i16::from_be_bytes([buf[12], buf[13]]),
        ];

        let accel_lsb = self.config.accel_range.lsb_per_g();
        let gyro_lsb = self.config.gyro_range.lsb_per_dps();
        Ok(ImuSample {
            accel_raw,
            gyro_raw,
            temp_raw,
            accel_g: [
                accel_raw[0] as f32 / accel_lsb,
                accel_raw[1] as f32 / accel_lsb,
                accel_raw[2] as f32 / accel_lsb,
            ],
            gyro_dps: [
                gyro_raw[0] as f32 / gyro_lsb,
                gyro_raw[1] as f32 / gyro_lsb,
                gyro_raw[2] as f32 / gyro_lsb,
            ],
            temp_c: temp_raw as f32 / 340.0 + 36.53,
        })
    }

    /// 等到下一组数据。已绑定 INT 时挂起等待上升沿，否则按采样周期延时。
    pub fn wait_sample(&mut self) -> Result<ImuSample, EspError> {
        if let Some(int) = self.int.as_mut() {
            if !int.is_high() {
                block_on(int.wait_for_high())?;
            }
        } else {
            let hz = self.config.sample_rate_hz.max(1) as u64;
            thread::sleep(Duration::from_micros(1_000_000 / hz));
        }
        self.read_sample()
    }

    /// 静止采集 `samples` 组，得到重力和陀螺零偏。调用期间模块必须保持不动。
    pub fn calibrate_rest(&mut self, samples: u16) -> Result<RestPose, EspError> {
        let n = samples.max(8);
        let mut accel_sum = Vec3::ZERO;
        let mut gyro_sum = Vec3::ZERO;
        for _ in 0..n {
            let sample = self.wait_sample()?;
            accel_sum = accel_sum.add(Vec3::from_array(sample.accel_g));
            gyro_sum = gyro_sum.add(Vec3::from_array(sample.gyro_dps));
        }
        let inv = 1.0 / f32::from(n);
        RestPose::from_means(accel_sum.scale(inv), gyro_sum.scale(inv))
            .ok_or_else(EspError::from_infallible::<ESP_ERR_INVALID_RESPONSE>)
    }

    /// 释放驱动并归还底层 I²C 实例
    pub fn into_inner(self) -> I2cDriver<'d> {
        self.i2c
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
