use esp_hal::Async;
use esp_hal::dma::{DmaError, DmaTxStreamBuf};
use esp_hal::gpio::interconnect::PeripheralOutput;
use esp_hal::i2s::master::{
    Channels, ConfigError, DataFormat, Error, I2s, I2sMasterDmaChannel, I2sTx,
    I2sTxDmaTransfer, Instance, TdmConfig,
};
use esp_hal::time::Rate;

/// MAX98357A 配置（默认 16 kHz、16 位双声道 I²S）。
/// 功放为单声道输出；驱动将 mono PCM 复制到 L/R 两个时隙。
#[derive(Clone, Copy, Debug, Eq, PartialEq, defmt::Format)]
pub struct Max98357aConfig {
    pub sample_rate: u32,
}

impl Default for Max98357aConfig {
    fn default() -> Self {
        Self { sample_rate: 16_000 }
    }
}

impl Max98357aConfig {
    /// 采样率须为功放及 I²S 外设支持的值。
    pub const fn with_sample_rate(mut self, sample_rate: u32) -> Self {
        self.sample_rate = sample_rate;
        self
    }

    pub fn i2s_config(self) -> TdmConfig {
        TdmConfig::new_tdm_philips()
            .with_sample_rate(Rate::from_hz(self.sample_rate))
            .with_data_format(DataFormat::Data16Channel16)
            .with_channels(Channels::STEREO)
    }
}

/// 一个 mono i16 采样点 -> 4 字节的 stereo LE PCM 帧。
pub const fn encode_mono_sample(sample: i16) -> [u8; 4] {
    let b = sample.to_le_bytes();
    [b[0], b[1], b[0], b[1]]
}

/// 维护跨 DMA 块的 PCM 字节位置，确保每个采样点只生成一次。
struct MonoPcm<F> {
    source: F,
    frame: [u8; 4],
    offset: usize,
}

impl<F: FnMut() -> i16> MonoPcm<F> {
    fn new(source: F) -> Self {
        Self { source, frame: [0; 4], offset: 4 }
    }

    fn fill(&mut self, buf: &mut [u8]) -> usize {
        for byte in buf.iter_mut() {
            if self.offset == 4 {
                self.frame = encode_mono_sample((self.source)());
                self.offset = 0;
            }
            *byte = self.frame[self.offset];
            self.offset += 1;
        }
        buf.len()
    }
}

/// 基于 esp-hal I²S + DMA 的 MAX98357A 驱动。
/// SD/GAIN 由模块硬件决定，不需要 I²C 或寄存器初始化。
pub struct Max98357a<'a> {
    tx: I2sTx<'a, Async>,
    config: Max98357aConfig,
}

impl<'a> Max98357a<'a> {
    /// BCLK -> BCLK、WS -> LRC、DOUT -> DIN。引脚在调用方指定。
    pub fn new<I: Instance + 'a>(
        i2s: I,
        dma: impl I2sMasterDmaChannel<'a, I>,
        bclk: impl PeripheralOutput<'a>,
        ws: impl PeripheralOutput<'a>,
        dout: impl PeripheralOutput<'a>,
        config: Max98357aConfig,
    ) -> Result<Self, ConfigError> {
        let i2s = I2s::new(i2s, dma, config.i2s_config())?.into_async();
        let tx = i2s.i2s_tx
            .with_bclk(bclk)
            .with_ws(ws)
            .with_dout(dout)
            .build();
        Ok(Self { tx, config })
    }

    pub const fn sample_rate(&self) -> u32 {
        self.config.sample_rate
    }

    /// 预填 DMA 缓冲区并开始连续播放。
    /// source 每次返回一个 mono i16；暂时没有音频数据时返回 0。
    /// buffer 由调用方通过 dma_tx_stream_buffer! 创建，至少使用两个描述符。
    /// 若启动失败，返回 HAL 错误并释放本次驱动/缓冲区所有权。
    pub fn start_mono<F: FnMut() -> i16>(
        self,
        mut buffer: DmaTxStreamBuf,
        source: F,
    ) -> Result<Max98357aStream<'a, F>, Error> {
        let mut pcm = MonoPcm::new(source);
        buffer.push_with(|chunk| pcm.fill(chunk));
        let transfer = self.tx.write(buffer).map_err(|(err, _, _)| err)?;
        Ok(Max98357aStream { transfer, pcm, config: self.config })
    }
}

/// 持有活动 DMA 传输及音频源；调用方可在 Embassy task 内连续 refill。
pub struct Max98357aStream<'a, F> {
    transfer: I2sTxDmaTransfer<'a, Async, DmaTxStreamBuf>,
    pcm: MonoPcm<F>,
    config: Max98357aConfig,
}

impl<'a, F: FnMut() -> i16> Max98357aStream<'a, F> {
    /// 等待 DMA 可用空间并补充 PCM 数据，返回本次写入的字节数。
    /// 应持续调用，避免 DMA underrun；source 不应阻塞。
    pub async fn refill(&mut self) -> Result<usize, DmaError> {
        self.transfer.wait_for_available_async().await?;
        let pcm = &mut self.pcm;
        Ok(self.transfer.push_with(|chunk| pcm.fill(chunk)))
    }

    /// 访问音频源（例如调整闭包外部共享的控制状态）。
    pub fn source_mut(&mut self) -> &mut F {
        &mut self.pcm.source
    }

    /// 立即停止（不保证已排队音频全部播放），取回驱动、DMA 缓冲区及音频源。
    /// 需要无爆音停止时，应先输出静音或淡出。
    pub fn stop(self) -> (Max98357a<'a>, DmaTxStreamBuf, F) {
        let (tx, buffer) = self.transfer.stop();
        (Max98357a { tx, config: self.config }, buffer, self.pcm.source)
    }
}
