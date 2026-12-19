//! INMP441 数字麦克风驱动：I²S RX + DMA，输出有符号 PCM24 (i32)。

use esp_hal::Async;
use esp_hal::dma::{DmaError, DmaRxStreamBuf};
use esp_hal::i2s::master::{
    Channels, DataFormat, Error, I2sRx, I2sRxDmaTransfer, TdmConfig,
};
use esp_hal::time::Rate;

/// DMA 中有效 PCM 所在的时隙。L/R 接 GND 时，实验已使用 First。
#[derive(Clone, Copy, Debug, Eq, PartialEq, defmt::Format)]
pub enum MicSlot {
    First,
    Second,
}

/// INMP441 默认 16 kHz、32-bit stereo slots，启动后丢弃 500ms 数据。
#[derive(Clone, Copy, Debug, Eq, PartialEq, defmt::Format)]
pub struct Inmp441Config {
    pub sample_rate: u32,
    pub slot: MicSlot,
    pub warmup_frames: u32,
}

impl Default for Inmp441Config {
    fn default() -> Self {
        Self { sample_rate: 16_000, slot: MicSlot::First, warmup_frames: 8000 }
    }
}

impl Inmp441Config {
    /// 修改采样率，同时保持默认 500ms 启动预热。
    pub const fn with_sample_rate(mut self, sample_rate: u32) -> Self {
        self.sample_rate = sample_rate;
        self.warmup_frames = sample_rate / 2;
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

    pub fn i2s_config(self) -> TdmConfig {
        TdmConfig::new_tdm_philips()
            .with_sample_rate(Rate::from_hz(self.sample_rate))
            .with_data_format(DataFormat::Data32Channel32)
            .with_channels(Channels::STEREO)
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
        Self { frame: [0; 8], offset: 0, slot }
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
            self.frame[i], self.frame[i + 1], self.frame[i + 2], self.frame[i + 3],
        ]))
    }
}

pub struct Inmp441<'a> {
    rx: I2sRx<'a, Async>,
    config: Inmp441Config,
}

impl<'a> Inmp441<'a> {
    /// 接管已配置的 async RX。调用方应用 config.i2s_config() 并绑定 SCK/WS/SD。
    /// 保留 I²S 外设/引脚选择在板级初始化，而不在芯片驱动中写死。
    pub fn new(rx: I2sRx<'a, Async>, config: Inmp441Config) -> Self {
        Self { rx, config }
    }

    pub const fn sample_rate(&self) -> u32 {
        self.config.sample_rate
    }

    /// 启动连续接收。DMA 启动失败时返回原始 HAL 错误和资源。
    pub fn start(
        self,
        buffer: DmaRxStreamBuf,
    ) -> Result<Inmp441Stream<'a>, (Error, Self, DmaRxStreamBuf)> {
        let config = self.config;
        match self.rx.read(buffer) {
            Ok(transfer) => Ok(Inmp441Stream {
                transfer,
                config,
                decoder: FrameDecoder::new(config.slot),
                warmup_remaining: config.warmup_frames,
            }),
            Err((error, rx, buffer)) => Err((error, Self { rx, config }, buffer)),
        }
    }
}

/// 持有活动 DMA RX；须及时消费数据，避免缓冲区填满。
pub struct Inmp441Stream<'a> {
    transfer: I2sRxDmaTransfer<'a, Async, DmaRxStreamBuf>,
    config: Inmp441Config,
    decoder: FrameDecoder,
    warmup_remaining: u32,
}

impl<'a> Inmp441Stream<'a> {
    /// 读取最多 scratch.len() 个 DMA 字节，对每个完整有效采样点调用一次 callback。
    /// 返回实际传递给 callback 的采样点数（预热或不足一帧时可能为零）。
    /// callback 不应阻塞；长时间不消费可能造成 DMA overrun。
    pub async fn read_samples(
        &mut self,
        scratch: &mut [u8],
        mut on_sample: impl FnMut(i32),
    ) -> Result<usize, DmaError> {
        if scratch.is_empty() {
            return Ok(0);
        }
        if self.transfer.available_bytes() == 0 {
            self.transfer.wait_for_available_async().await?;
        }
        let n = self.transfer.pop(scratch);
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

    /// 立即停止并取回驱动和 DMA 缓冲区。重新启动会重新执行预热。
    pub fn stop(self) -> (Inmp441<'a>, DmaRxStreamBuf) {
        let (rx, buffer) = self.transfer.stop();
        (Inmp441 { rx, config: self.config }, buffer)
    }
}
