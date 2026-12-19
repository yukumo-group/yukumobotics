use defmt::warn;
use embassy_time::{Duration, Timer};
use esp_hal::Blocking;
use esp_hal::gpio::{Input, InputConfig, InputPin, Pull};
use esp_hal::i2c::master::{Error, I2c};

/// MPR121 默认 I²C 地址（ADDR 接 GND）
pub const DEFAULT_ADDR: u8 = 0x5A;

const REG_TOUCH_STATUS: u8 = 0x00;
const REG_TOUCH_THRESHOLD_BASE: u8 = 0x41;
const REG_RELEASE_THRESHOLD_BASE: u8 = 0x42;
const REG_ECR: u8 = 0x5E;
const REG_SOFT_RESET: u8 = 0x80;
const SOFT_RESET_CMD: u8 = 0x63;
const ECR_RUN_12_ELECTRODES: u8 = 0x8F;

/// MPR121 初始化配置
#[derive(Clone, Copy, Debug, Eq, PartialEq, defmt::Format)]
pub struct Mpr121Config {
    /// 7 位 I²C 地址（默认 `0x5A`）
    pub addr: u8,
    /// 触摸判定阈值（默认 `12`）
    pub touch_threshold: u8,
    /// 释放判定阈值（默认 `6`）
    pub release_threshold: u8,
}

impl Default for Mpr121Config {
    fn default() -> Self {
        Self {
            addr: DEFAULT_ADDR,
            touch_threshold: 12,
            release_threshold: 6,
        }
    }
}

impl Mpr121Config {
    pub const fn with_addr(mut self, addr: u8) -> Self {
        self.addr = addr;
        self
    }

    pub const fn with_thresholds(mut self, touch: u8, release: u8) -> Self {
        self.touch_threshold = touch;
        self.release_threshold = release;
        self
    }
}

/// 12 路电极触摸状态（bit 0..=11 对应电极 0..=11）
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, defmt::Format)]
pub struct TouchState(u16);

impl TouchState {
    pub const EMPTY: Self = Self(0);

    pub const fn from_raw(mask: u16) -> Self {
        Self(mask & 0x0FFF)
    }

    /// 原始 12 位掩码
    pub const fn raw(self) -> u16 {
        self.0
    }

    /// 指定电极（`0..12`）是否被触摸
    pub const fn is_touched(self, pad: u8) -> bool {
        pad < 12 && ((self.0 >> pad) & 1) == 1
    }

    /// 是否有任意电极被触摸
    pub const fn any(self) -> bool {
        self.0 != 0
    }

    /// 计算所有被触摸电极的平均位置，线性映射到 `0..=max`（电极 0 -> `0`，电极 11 -> `max`）。
    /// 若无电极被触摸则返回 `None`。
    pub fn position(self, max: u16) -> Option<u16> {
        let mut sum: u32 = 0;
        let mut count: u32 = 0;
        for pad in 0..12u32 {
            if ((self.0 >> pad) & 1) == 1 {
                sum += pad;
                count += 1;
            }
        }
        if count == 0 {
            None
        } else {
            Some(((sum * max as u32) / (count * 11)) as u16)
        }
    }
}

/// 基于 `esp-hal` I²C 主机的 MPR121 12 路电容触摸驱动（支持 IRQ 中断模式）
pub struct Mpr121<'a> {
    i2c: I2c<'a, Blocking>,
    irq: Option<Input<'a>>,
    config: Mpr121Config,
    err_count: u8,
}

impl<'a> Mpr121<'a> {
    pub fn new(i2c: I2c<'a, Blocking>, config: Mpr121Config) -> Self {
        Self {
            i2c,
            irq: None,
            config,
            err_count: 0,
        }
    }

    /// 绑定 IRQ 引脚（低电平有效，自动开启内部上拉）
    pub fn with_irq(mut self, pin: impl InputPin + 'a) -> Self {
        self.irq = Some(Input::new(pin, InputConfig::default().with_pull(Pull::Up)));
        self
    }

    /// 软复位并写入阈值，进入 12 电极 Run Mode
    pub async fn init(&mut self) -> Result<(), Error> {
        // 1. 软复位
        self.i2c
            .write(self.config.addr, &[REG_SOFT_RESET, SOFT_RESET_CMD])?;
        Timer::after(Duration::from_millis(20)).await;

        // 2. 触摸/释放阈值（复位后处于 Stop Mode，可写）
        for i in 0..12u8 {
            self.i2c.write(
                self.config.addr,
                &[
                    REG_TOUCH_THRESHOLD_BASE + 2 * i,
                    self.config.touch_threshold,
                ],
            )?;
            self.i2c.write(
                self.config.addr,
                &[
                    REG_RELEASE_THRESHOLD_BASE + 2 * i,
                    self.config.release_threshold,
                ],
            )?;
        }

        // 3. ECR = 0x8F：启用 12 电极，进入 Run Mode
        self.i2c
            .write(self.config.addr, &[REG_ECR, ECR_RUN_12_ELECTRODES])?;
        // 读一次状态寄存器，清掉可能残留的 IRQ 低电平
        let _ = self.read_touched();
        Ok(())
    }

    /// 带重试的初始化（适合上电或电源干扰后恢复）
    pub async fn init_with_retry(&mut self, retries: u8) -> Result<(), Error> {
        let mut last_err = None;
        for _ in 0..retries.max(1) {
            match self.init().await {
                Ok(()) => return Ok(()),
                Err(e) => {
                    last_err = Some(e);
                    Timer::after(Duration::from_millis(50)).await;
                }
            }
        }
        Err(last_err.unwrap())
    }

    /// 读取 12 路电极当前触摸状态（同时释放 MPR121 的 IRQ 拉低状态）
    pub fn read_touched(&mut self) -> Result<TouchState, Error> {
        let mut status = [0u8; 2];
        self.i2c
            .write_read(self.config.addr, &[REG_TOUCH_STATUS], &mut status)?;
        let mask = (status[0] as u16) | (((status[1] as u16) & 0x0F) << 8);
        Ok(TouchState::from_raw(mask))
    }

    /// 等待下一次触摸事件并读取状态（含 I²C 容错与自动重初始化）。
    /// - 若绑定了 IRQ：异步挂起等待 IRQ 拉低，空闲期间零 I²C 通信；
    /// - 若未绑定 IRQ：按 20ms 间隔轮询。
    pub async fn wait_touched(&mut self) -> TouchState {
        loop {
            if let Some(irq) = self.irq.as_mut() {
                irq.wait_for_low().await;
            } else {
                Timer::after(Duration::from_millis(20)).await;
            }

            match self.read_touched() {
                Ok(state) => {
                    self.err_count = 0;
                    return state;
                }
                Err(e) => {
                    self.err_count = self.err_count.saturating_add(1);
                    warn!("MPR121 I2C read error ({}): {:?}", self.err_count, e);
                    if self.err_count >= 5 {
                        warn!("Re-initializing MPR121...");
                        if self.init().await.is_ok() {
                            self.err_count = 0;
                        }
                    }
                    Timer::after(Duration::from_millis(50)).await;
                }
            }
        }
    }

    /// 释放驱动并归还底层 I²C 实例
    pub fn into_inner(self) -> I2c<'a, Blocking> {
        self.i2c
    }
}
