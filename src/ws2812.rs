use esp_hal::Blocking;
use esp_hal::gpio::Level;
use esp_hal::gpio::interconnect::PeripheralOutput;
use esp_hal::rmt::{ConfigError, PulseCode, Rmt, TxChannel, TxConfig, TxError, TxInstance};
use esp_hal::time::Rate;

/// 24 位 RGB 颜色
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, defmt::Format)]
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
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, defmt::Format)]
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

/// 基于 `esp-hal` RMT 的单颗 WS2812 驱动
pub struct Ws2812<'a> {
    channel: TxChannel<'a, Blocking>,
}

impl<'a> Ws2812<'a> {
    /// 使用 20 MHz RMT 时钟（1 tick = 50 ns）初始化 WS2812 驱动
    pub fn new(
        rmt: &'a Rmt<'_, Blocking>,
        channel: impl TxInstance + 'a,
        pin: impl PeripheralOutput<'a>,
    ) -> Result<Self, ConfigError> {
        let tx_config = TxConfig::default().with_tick_rate(Rate::from_mhz(20));
        let channel = rmt.tx_channel(channel, tx_config)?.with_pin(pin);
        Ok(Self { channel })
    }

    /// 以 RGB 或 HSV 任意一种类型设置颜色
    pub fn set_color(&mut self, color: impl Into<Rgb>) -> Result<(), TxError> {
        self.set_rgb(color.into())
    }

    /// 以 RGB 设置颜色
    pub fn set_rgb(&mut self, color: Rgb) -> Result<(), TxError> {
        let pulses = encode_grb(color);
        self.channel.transmit(&pulses)
    }

    /// 以 HSV 设置颜色
    pub fn set_hsv(&mut self, color: Hsv) -> Result<(), TxError> {
        self.set_rgb(color.to_rgb())
    }

    /// 关闭灯珠
    pub fn off(&mut self) -> Result<(), TxError> {
        self.set_rgb(Rgb::OFF)
    }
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

/// 将 RGB 编码为 WS2812 的 24 位 GRB RMT 脉冲（20 MHz，每 tick 50 ns）：
/// - 0 码：高 400 ns (8 ticks) + 低 850 ns (17 ticks)
/// - 1 码：高 800 ns (16 ticks) + 低 450 ns (9 ticks)
pub fn encode_grb(color: Rgb) -> [PulseCode; 24] {
    const BIT0: PulseCode = PulseCode::new(Level::High, 8, Level::Low, 17);
    const BIT1: PulseCode = PulseCode::new(Level::High, 16, Level::Low, 9);

    let mut pulses = [BIT0; 24];
    for (byte_idx, byte) in [color.g, color.r, color.b].into_iter().enumerate() {
        for bit in 0..8 {
            if (byte & (1 << (7 - bit))) != 0 {
                pulses[byte_idx * 8 + bit] = BIT1;
            }
        }
    }
    pulses
}
