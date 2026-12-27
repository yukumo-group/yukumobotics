use esp_idf_svc::hal::delay::TickType;
use esp_idf_svc::hal::gpio::{AnyIOPin, InputPin, Output, OutputPin, PinDriver};
use esp_idf_svc::hal::i2s::config::{
    Config, DataBitWidth, SlotMode, StdClkConfig, StdConfig, StdGpioConfig, StdSlotConfig,
};
use esp_idf_svc::hal::i2s::{I2s, I2sDriver, I2sTx};
use esp_idf_svc::sys::EspError;

use yukumobotics_config::audio;

const TX_CHUNK_BYTES: usize = audio::MAX98357A_TX_CHUNK_BYTES;

/// MAX98357A 配置（默认 16 kHz、16 位双声道 I²S）。
/// 功放为单声道输出；驱动将 mono PCM 复制到 L/R 两个时隙。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Max98357aConfig {
    pub sample_rate: u32,
}

impl Default for Max98357aConfig {
    fn default() -> Self {
        Self {
            sample_rate: audio::SAMPLE_RATE,
        }
    }
}

impl Max98357aConfig {
    /// 采样率须为功放及 I²S 外设支持的值。
    pub const fn with_sample_rate(mut self, sample_rate: u32) -> Self {
        self.sample_rate = sample_rate;
        self
    }

    pub fn i2s_config(self) -> StdConfig {
        // 默认 6×240 帧只有约 90 ms。加大 DMA，避免播放线程被短暂抢占时重播开头。
        StdConfig::new(
            Config::default()
                .dma_buffer_count(audio::MAX98357A_DMA_BUFFER_COUNT)
                .frames_per_buffer(audio::MAX98357A_FRAMES_PER_BUFFER),
            StdClkConfig::from_sample_rate_hz(self.sample_rate),
            StdSlotConfig::philips_slot_default(DataBitWidth::Bits16, SlotMode::Stereo),
            StdGpioConfig::default(),
        )
    }
}

/// 一个 mono i16 采样点 -> 4 字节的 stereo LE PCM 帧。
pub const fn encode_mono_sample(sample: i16) -> [u8; 4] {
    let b = yukumobotics_board::safety::speaker_sample(sample).to_le_bytes();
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
        Self {
            source,
            frame: [0; 4],
            offset: 4,
        }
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

const DMA_FRAMES: usize =
    audio::MAX98357A_DMA_BUFFER_COUNT as usize * audio::MAX98357A_FRAMES_PER_BUFFER as usize;

struct Shutdown<'d>(PinDriver<'d, Output>);

impl Drop for Shutdown<'_> {
    fn drop(&mut self) {
        let _ = self.0.set_low();
    }
}

/// 基于 ESP-IDF I²S + DMA 的 MAX98357A 驱动。
/// GAIN 默认 NC。GPIO47 经 U3 控制 SD，高电平打开，低电平关断。
pub struct Max98357a<'d> {
    sd: Shutdown<'d>,
    tx: I2sDriver<'d, I2sTx>,
    config: Max98357aConfig,
}

impl<'d> Max98357a<'d> {
    /// BCLK -> BCLK、WS -> LRC、DOUT -> DIN。引脚在调用方指定。
    pub fn new<I: I2s + 'd>(
        i2s: I,
        bclk: impl InputPin + OutputPin + 'd,
        ws: impl InputPin + OutputPin + 'd,
        dout: impl OutputPin + 'd,
        sd: impl OutputPin + 'd,
        config: Max98357aConfig,
    ) -> Result<Self, EspError> {
        esp_idf_svc::sys::esp!(unsafe { esp_idf_svc::sys::gpio_set_level(sd.pin() as _, 0) })?;
        let mut sd = Shutdown(PinDriver::output(sd)?);
        sd.0.set_low()?;
        let tx =
            I2sDriver::new_std_tx(i2s, &config.i2s_config(), bclk, dout, AnyIOPin::none(), ws)?;
        Ok(Self { tx, sd, config })
    }

    pub const fn sample_rate(&self) -> u32 {
        self.config.sample_rate
    }

    /// 使能 I²S TX 通道并开始连续播放。
    /// `source` 每次返回一个 mono i16；暂时没有音频数据时返回 0。
    pub fn start_mono<F: FnMut() -> i16>(
        mut self,
        source: F,
    ) -> Result<Max98357aStream<'d, F>, EspError> {
        self.sd.0.set_low()?;
        self.tx.tx_enable()?;
        Ok(Max98357aStream {
            tx: self.tx,
            sd: self.sd,
            pcm: MonoPcm::new(source),
            tail_frames: 0,
            config: self.config,
            buf: [0u8; TX_CHUNK_BYTES],
        })
    }
}

/// 持有活动 I²S TX 通道及音频源；调用方可在独立线程内连续 refill。
pub struct Max98357aStream<'d, F> {
    sd: Shutdown<'d>,
    tx: I2sDriver<'d, I2sTx>,
    pcm: MonoPcm<F>,
    tail_frames: usize,
    config: Max98357aConfig,
    buf: [u8; TX_CHUNK_BYTES],
}

impl<'d, F: FnMut() -> i16> Max98357aStream<'d, F> {
    /// 生成一块 PCM 数据并写入 I²S DMA，返回本次写入的字节数。
    pub fn refill(&mut self) -> Result<usize, EspError> {
        let n = self.pcm.fill(&mut self.buf);
        let audible = self.buf[..n].iter().any(|b| *b != 0);
        if audible && self.tail_frames == 0 {
            self.sd.0.set_high()?;
        }
        self.write_block(n)?;
        if audible {
            self.tail_frames = DMA_FRAMES;
        } else if self.tail_frames > 0 {
            self.tail_frames = self.tail_frames.saturating_sub(n / 4);
            if self.tail_frames == 0 {
                self.mute()?;
            }
        }
        Ok(n)
    }

    fn write_block(&mut self, n: usize) -> Result<(), EspError> {
        // Treat a short write as a fault too. Never loop on a zero-byte write.
        let result = self
            .tx
            .write(&self.buf[..n], TickType::new_millis(150).ticks());
        let err = match result {
            Ok(written) if written == n => return Ok(()),
            Ok(_) => EspError::from_infallible::<{ esp_idf_svc::sys::ESP_ERR_TIMEOUT }>(),
            Err(err) => err,
        };
        self.mute()?;
        Err(err)
    }

    pub fn mute(&mut self) -> Result<(), EspError> {
        self.sd.0.set_low()?;
        self.tail_frames = 0;
        Ok(())
    }

    /// Cancel queued DMA while muted before accepting sound from another turn.
    pub fn flush_muted(&mut self) -> Result<(), EspError> {
        self.mute()?;
        self.buf.fill(0);
        for _ in 0..(DMA_FRAMES * 4).div_ceil(TX_CHUNK_BYTES) + 1 {
            self.write_block(TX_CHUNK_BYTES)?;
        }
        Ok(())
    }

    /// 访问音频源（例如调整闭包外部共享的控制状态）。
    pub fn source_mut(&mut self) -> &mut F {
        &mut self.pcm.source
    }

    /// 停止 TX 通道，取回驱动及音频源。
    /// 需要无爆音停止时，应先输出静音或淡出。
    pub fn stop(mut self) -> Result<(Max98357a<'d>, F), EspError> {
        self.mute()?;
        self.tx.tx_disable()?;
        let amp = Max98357a {
            tx: self.tx,
            sd: self.sd,
            config: self.config,
        };
        Ok((amp, self.pcm.source))
    }
}
