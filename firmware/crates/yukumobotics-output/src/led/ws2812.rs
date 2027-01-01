use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use esp_idf_svc::hal::gpio::OutputPin;
use esp_idf_svc::hal::rmt::config::{TransmitConfig, TxChannelConfig};
use esp_idf_svc::hal::rmt::encoder::{BytesEncoder, BytesEncoderConfig};
use esp_idf_svc::hal::rmt::{PinState, Pulse, PulseTicks, Symbol, TxChannelDriver};
use esp_idf_svc::hal::units::FromValueType;
use esp_idf_svc::sys::EspError;

/// 24 位 RGB 颜色
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const OFF: Self = Self { r: 0, g: 0, b: 0 };

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// HSV 颜色（`h`: `0..360` 色相角度，`s`: `0..=255` 饱和度，`v`: `0..=255` 亮度）
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Hsv {
    pub h: u16,
    pub s: u8,
    pub v: u8,
}

impl Hsv {
    pub const fn new(h: u16, s: u8, v: u8) -> Self {
        Self { h, s, v }
    }

    pub const fn to_rgb(self) -> Rgb {
        let (r, g, b) = hsv_to_rgb(self.h, self.s, self.v);
        Rgb { r, g, b }
    }
}

impl From<Hsv> for Rgb {
    fn from(hsv: Hsv) -> Self {
        hsv.to_rgb()
    }
}

/// 基于 ESP-IDF RMT v2 的单颗 WS2812 驱动
pub struct Ws2812<'d> {
    channel: TxChannelDriver<'d>,
    encoder: BytesEncoder,
}

// RMT encoder 里有裸指针。启动后只由灯效线程独占使用，因此可以移到该线程。
unsafe impl Send for Ws2812<'_> {}

impl<'d> Ws2812<'d> {
    /// 使用 20 MHz RMT 时钟（1 tick = 50 ns）初始化 WS2812 驱动：
    /// - 0 码：高 400 ns (8 ticks) + 低 850 ns (17 ticks)
    /// - 1 码：高 800 ns (16 ticks) + 低 450 ns (9 ticks)
    pub fn new(pin: impl OutputPin + 'd) -> Result<Self, EspError> {
        let tx_config = TxChannelConfig {
            resolution: 20.MHz().into(),
            ..Default::default()
        };
        let channel = TxChannelDriver::new(pin, &tx_config)?;

        let bit0 = Symbol::new(
            Pulse::new(PinState::High, PulseTicks::new(8)?),
            Pulse::new(PinState::Low, PulseTicks::new(17)?),
        );
        let bit1 = Symbol::new(
            Pulse::new(PinState::High, PulseTicks::new(16)?),
            Pulse::new(PinState::Low, PulseTicks::new(9)?),
        );
        let encoder = BytesEncoder::with_config(&BytesEncoderConfig {
            bit0,
            bit1,
            msb_first: true,
            ..Default::default()
        })?;

        Ok(Self { channel, encoder })
    }

    /// 以 RGB 或 HSV 任意一种类型设置颜色
    pub fn set_color(&mut self, color: impl Into<Rgb>) -> Result<(), EspError> {
        self.set_rgb(color.into())
    }

    /// 以 RGB 设置颜色（WS2812 使用 GRB 字节序）
    pub fn set_rgb(&mut self, color: Rgb) -> Result<(), EspError> {
        let grb = [color.g, color.r, color.b];
        self.channel
            .send_and_wait(&mut self.encoder, &grb, &TransmitConfig::default())
    }

    /// 以 HSV 设置颜色
    pub fn set_hsv(&mut self, color: Hsv) -> Result<(), EspError> {
        self.set_rgb(color.to_rgb())
    }

    /// 关闭灯珠
    pub fn off(&mut self) -> Result<(), EspError> {
        self.set_rgb(Rgb::OFF)
    }

    /// 写出全黑并留出复位锁存时间，清掉上电前残留颜色。
    pub fn reset(&mut self) -> Result<(), EspError> {
        self.off()?;
        std::thread::sleep(std::time::Duration::from_millis(1));
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum LedCmd {
    Solid(Rgb),
    Breathe {
        color: Rgb,
        period_ms: u32,
        min: u8,
        max: u8,
        step_ms: u32,
    },
    Blink {
        color: Rgb,
        on_ms: u32,
        off_ms: u32,
    },
}

/// 后台刷新 WS2812。启动呼吸和听音快呼吸不依赖主循环。
/// 灯珠不可用时用 [`LedHandle::offline`]，所有灯效变成空操作。
#[derive(Clone)]
pub struct LedHandle {
    tx: Option<Sender<LedCmd>>,
}

impl LedHandle {
    pub fn start(mut led: Ws2812<'static>) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        thread::Builder::new()
            .name("ws2812".into())
            .stack_size(4096)
            .spawn(move || led_loop(&mut led, rx))
            .map_err(|err| format!("ws2812 thread: {err}"))?;
        Ok(Self { tx: Some(tx) })
    }

    pub fn offline() -> Self {
        Self { tx: None }
    }

    pub fn solid(&self, color: Rgb) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(LedCmd::Solid(color));
        }
    }

    pub fn breathe(&self, color: Rgb, period_ms: u32, min: u8, max: u8, step_ms: u32) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(LedCmd::Breathe {
                color,
                period_ms,
                min,
                max,
                step_ms,
            });
        }
    }

    pub fn blink(&self, color: Rgb, on_ms: u32, off_ms: u32) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(LedCmd::Blink {
                color,
                on_ms,
                off_ms,
            });
        }
    }
}

fn led_loop(led: &mut Ws2812<'static>, rx: Receiver<LedCmd>) {
    let mut cmd = LedCmd::Solid(Rgb::OFF);
    let mut started = Instant::now();
    apply_led(led, cmd, started);
    loop {
        let wait = match cmd {
            LedCmd::Solid(_) => Duration::from_millis(200),
            LedCmd::Breathe { step_ms, .. } => Duration::from_millis(step_ms.max(1) as u64),
            LedCmd::Blink { on_ms, off_ms, .. } => {
                Duration::from_millis(on_ms.min(off_ms).max(1) as u64)
            }
        };
        match rx.recv_timeout(wait) {
            Ok(next) => {
                cmd = next;
                started = Instant::now();
                apply_led(led, cmd, started);
            }
            Err(RecvTimeoutError::Timeout) => apply_led(led, cmd, started),
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn apply_led(led: &mut Ws2812<'static>, cmd: LedCmd, started: Instant) {
    let limit = crate::settings::LED.get().breathe_max;
    let color = match cmd {
        LedCmd::Solid(color) => clamp(color, limit),
        LedCmd::Breathe {
            color,
            period_ms,
            min,
            max,
            ..
        } => {
            let color = clamp(color, limit);
            let max = max.min(limit);
            let min = min.min(max);
            let level = breathe_level(started.elapsed().as_millis() as u32, period_ms, min, max);
            scale_rgb(color, level, max)
        }
        LedCmd::Blink {
            color,
            on_ms,
            off_ms,
        } => {
            let on = on_ms.max(1);
            let period = on.saturating_add(off_ms.max(1));
            if (started.elapsed().as_millis() as u32) % period < on {
                clamp(color, limit)
            } else {
                Rgb::OFF
            }
        }
    };
    let _ = led.set_rgb(color);
}

fn clamp(color: Rgb, max: u8) -> Rgb {
    let (r, g, b) = super::color::clamp_brightness(color.r, color.g, color.b, max);
    Rgb::new(r, g, b)
}

fn scale_rgb(color: Rgb, level: u8, max: u8) -> Rgb {
    let max = u16::from(max.max(1));
    let level = u16::from(level);
    Rgb::new(
        ((u16::from(color.r) * level) / max) as u8,
        ((u16::from(color.g) * level) / max) as u8,
        ((u16::from(color.b) * level) / max) as u8,
    )
}

/// 三角波呼吸亮度。`elapsed_ms` 为启动后经过的毫秒。
pub fn breathe_level(elapsed_ms: u32, period_ms: u32, min: u8, max: u8) -> u8 {
    let period = period_ms.max(2);
    let half = period / 2;
    let phase = elapsed_ms % period;
    let rise = if phase < half { phase } else { period - phase };
    let span = u32::from(max.saturating_sub(min));
    min.saturating_add(((span * rise) / half.max(1)) as u8)
}

/// 纯整数 HSV -> RGB（`h`: `0..360`, `s`: `0..=255`, `v`: `0..=255`）
pub const fn hsv_to_rgb(h: u16, s: u8, v: u8) -> (u8, u8, u8) {
    let h = (h % 360) as u32;
    let s = s as u32;
    let v = v as u32;

    let sector = h / 60;
    let frac = h % 60;

    let p = (v * (255 - s)) / 255;
    let q = (v * (255 * 60 - s * frac)) / (255 * 60);
    let t = (v * (255 * 60 - s * (60 - frac))) / (255 * 60);

    let (r, g, b) = match sector {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    (r as u8, g as u8, b as u8)
}
