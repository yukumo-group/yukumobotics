//! INMP441 数字麦克风驱动：ESP-IDF I²S RX + DMA，输出有符号 PCM24 (i32)。

use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::i2s::config::{
    Config, DataBitWidth, SlotMode, StdClkConfig, StdConfig, StdGpioConfig, StdSlotConfig,
};
use esp_idf_svc::hal::i2s::{I2sDriver, I2sRx};
use esp_idf_svc::sys::EspError;

use yukumobotics_config::audio;

/// DMA 中有效 PCM 所在的时隙。L/R 接 GND 时，实验已使用 First。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MicSlot {
    First,
    Second,
}

/// INMP441 默认 16 kHz、32-bit stereo slots，启动后丢弃 500ms 数据。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Inmp441Config {
    pub sample_rate: u32,
    pub slot: MicSlot,
    pub warmup_frames: u32,
}

impl Default for Inmp441Config {
    fn default() -> Self {
        Self {
            sample_rate: audio::SAMPLE_RATE,
            slot: MicSlot::First,
            warmup_frames: audio::SAMPLE_RATE * audio::INMP441_WARMUP_MS / 1000,
        }
    }
}

impl Inmp441Config {
    /// 修改采样率，同时保持默认 500ms 启动预热。
    pub const fn with_sample_rate(mut self, sample_rate: u32) -> Self {
        self.sample_rate = sample_rate;
        self.warmup_frames = sample_rate * audio::INMP441_WARMUP_MS / 1000;
        self
    }

    pub const fn with_slot(mut self, slot: MicSlot) -> Self {
        self.slot = slot;
        self
    }

    pub const fn with_warmup_frames(mut self, frames: u32) -> Self {
        self.warmup_frames = frames;
        self
    }

    pub fn i2s_config(self) -> StdConfig {
        // 边录边传时 WebSocket 发送会短暂占住主循环，加大 DMA 以免丢采样。
        StdConfig::new(
            Config::default()
                .dma_buffer_count(audio::INMP441_DMA_BUFFER_COUNT)
                .frames_per_buffer(audio::INMP441_FRAMES_PER_BUFFER),
            StdClkConfig::from_sample_rate_hz(self.sample_rate),
            StdSlotConfig::philips_slot_default(DataBitWidth::Bits32, SlotMode::Stereo),
            StdGpioConfig::default(),
        )
    }
}

/// 从一个 little-endian 32-bit slot 解码顶部 24 位有符号采样值。
pub const fn decode_sample(bytes: [u8; 4]) -> i32 {
    i32::from_le_bytes(bytes) >> 8
}

/// PCM24 -> PCM16；输入必须在合法 PCM24 范围。
pub const fn pcm24_to_pcm16(sample: i32) -> i16 {
    (sample >> 8) as i16
}

/// 跨 DMA 分块保存未完成的 8 字节双声道帧。
struct FrameDecoder {
    frame: [u8; 8],
    offset: usize,
    slot: MicSlot,
}

impl FrameDecoder {
    fn new(slot: MicSlot) -> Self {
        Self {
            frame: [0; 8],
            offset: 0,
            slot,
        }
    }

    fn push(&mut self, byte: u8) -> Option<i32> {
        self.frame[self.offset] = byte;
        self.offset += 1;
        if self.offset != 8 {
            return None;
        }
        self.offset = 0;
        let i = match self.slot {
            MicSlot::First => 0,
            MicSlot::Second => 4,
        };
        Some(decode_sample([
            self.frame[i],
            self.frame[i + 1],
            self.frame[i + 2],
            self.frame[i + 3],
        ]))
    }
}

pub struct Inmp441<'d> {
    rx: I2sDriver<'d, I2sRx>,
    config: Inmp441Config,
}

impl<'d> Inmp441<'d> {
    /// 接管已配置的 I²S RX。调用方应用 `config.i2s_config()` 并绑定 SCK/WS/SD。
    /// 保留 I²S 外设/引脚选择在板级初始化，而不在芯片驱动中写死。
    pub fn new(rx: I2sDriver<'d, I2sRx>, config: Inmp441Config) -> Self {
        Self { rx, config }
    }

    pub const fn sample_rate(&self) -> u32 {
        self.config.sample_rate
    }

    /// 使能 I²S RX 通道并开始连续接收。
    pub fn start(mut self) -> Result<Inmp441Stream<'d>, EspError> {
        self.rx.rx_enable()?;
        Ok(Inmp441Stream {
            rx: self.rx,
            config: self.config,
            decoder: FrameDecoder::new(self.config.slot),
            warmup_remaining: self.config.warmup_frames,
        })
    }
}

/// 持有活动 I²S RX 通道；须及时消费数据，避免 DMA 缓冲区溢出。
pub struct Inmp441Stream<'d> {
    rx: I2sDriver<'d, I2sRx>,
    config: Inmp441Config,
    decoder: FrameDecoder,
    warmup_remaining: u32,
}

impl<'d> Inmp441Stream<'d> {
    /// 读取最多 `scratch.len()` 个 DMA 字节，对每个完整有效采样点调用一次 callback。
    /// 返回实际传递给 callback 的采样点数（预热或不足一帧时可能为零）。
    pub fn read_samples(
        &mut self,
        scratch: &mut [u8],
        mut on_sample: impl FnMut(i32),
    ) -> Result<usize, EspError> {
        if scratch.is_empty() {
            return Ok(0);
        }
        let n = self.rx.read(scratch, BLOCK)?;
        let mut delivered = 0usize;
        for &byte in &scratch[..n] {
            if let Some(sample) = self.decoder.push(byte) {
                if self.warmup_remaining != 0 {
                    self.warmup_remaining -= 1;
                } else {
                    on_sample(sample);
                    delivered += 1;
                }
            }
        }
        Ok(delivered)
    }

    pub const fn sample_rate(&self) -> u32 {
        self.config.sample_rate
    }

    /// 停止 RX 通道并取回驱动。重新启动会重新执行预热。
    pub fn stop(mut self) -> Result<Inmp441<'d>, EspError> {
        self.rx.rx_disable()?;
        Ok(Inmp441 {
            rx: self.rx,
            config: self.config,
        })
    }
}
