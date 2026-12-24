//! 主程序硬件上电。每个模块独立初始化，失败只停用对应功能。

use std::sync::atomic::{AtomicBool, Ordering};

use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::gpio::{AnyIOPin, PinDriver, Pull};
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::i2s::I2sDriver;
use esp_idf_svc::hal::units::FromValueType;
use log::{error, info, warn};

use super::gpio_map::Claimed;
use super::mpr121;
use super::mpu6050;
use super::pca9685::{Pca9685, Pca9685Config};
use super::ws2812::{LedHandle, Ws2812};
use crate::audio::capture::CaptureHandle;
use crate::audio::inmp441::{Inmp441, Inmp441Config};
use crate::audio::max98357a::{Max98357a, Max98357aConfig};
use crate::audio::record::SAMPLE_RATE;
use crate::config::snapshot;
use crate::motion::{self, ServoHandle};
use crate::tts::speech::SpeechEngine;

static DEGRADED: AtomicBool = AtomicBool::new(false);

pub fn is_degraded() -> bool {
    DEGRADED.load(Ordering::Relaxed)
}

pub struct OptionalHw {
    pub led: LedHandle,
    pub speech: SpeechEngine,
    pub servo: ServoHandle,
    pub boot: Option<PinDriver<'static, esp_idf_svc::hal::gpio::Input>>,
    pub capture: Option<CaptureHandle>,
    pub degraded: bool,
}

pub fn start_led(pin: Option<AnyIOPin<'static>>) -> LedHandle {
    let Some(pin) = pin else {
        info!("ws2812 disabled; status lights off");
        return LedHandle::offline();
    };
    match Ws2812::new(pin).and_then(|mut led| {
        led.reset()?;
        Ok(led)
    }) {
        Ok(led) => match LedHandle::start(led) {
            Ok(handle) => handle,
            Err(err) => {
                error!("ws2812: {err}; status lights off");
                LedHandle::offline()
            }
        },
        Err(err) => {
            error!("ws2812: {err}; status lights off");
            LedHandle::offline()
        }
    }
}

pub fn start_optional(
    claimed: Claimed,
    i2s0: esp_idf_svc::hal::i2s::I2S0<'static>,
    i2s1: esp_idf_svc::hal::i2s::I2S1<'static>,
    i2c0: esp_idf_svc::hal::i2c::I2C0<'static>,
    led: LedHandle,
) -> OptionalHw {
    let live = snapshot();
    let mut degraded = false;

    let speech = if live.devices.max98357a {
        match start_amp(
            i2s1,
            claimed.max98357a_bclk,
            claimed.max98357a_lrc,
            claimed.max98357a_din,
            claimed.max98357a_sd,
        ) {
            Ok(engine) => engine,
            Err(err) => {
                fail_optional("MAX98357A", &err, "speak playback");
                degraded = true;
                SpeechEngine::offline()
            }
        }
    } else {
        skip_optional("MAX98357A", "speak playback");
        SpeechEngine::offline()
    };

    let servo = start_i2c_devices(
        i2c0,
        claimed.i2c_sda,
        claimed.i2c_scl,
        claimed.pca9685_oe,
        claimed.mpr121_irq,
        claimed.mpu6050_int,
        live.pins.i2c_baud_khz,
        &mut degraded,
    );

    let boot = if live.devices.boot {
        match claimed.boot {
            Some(pin) => match PinDriver::input(pin, Pull::Up) {
                Ok(driver) => Some(driver),
                Err(err) => {
                    fail_optional("BOOT", &err.to_string(), "BOOT cancel");
                    degraded = true;
                    None
                }
            },
            None => {
                fail_optional("BOOT", "pin missing", "BOOT cancel");
                degraded = true;
                None
            }
        }
    } else {
        skip_optional("BOOT", "BOOT cancel");
        None
    };

    let capture = if live.devices.inmp441 {
        match start_mic(
            i2s0,
            claimed.inmp441_sck,
            claimed.inmp441_sd,
            claimed.inmp441_ws,
        ) {
            Ok(handle) => Some(handle),
            Err(err) => {
                fail_optional("INMP441", &err, "wake word, recording, and ASR");
                degraded = true;
                None
            }
        }
    } else {
        skip_optional("INMP441", "wake word, recording, and ASR");
        None
    };

    OptionalHw {
        led,
        speech,
        servo,
        boot,
        capture,
        degraded,
    }
}

fn start_amp(
    i2s: esp_idf_svc::hal::i2s::I2S1<'static>,
    bclk: Option<AnyIOPin<'static>>,
    lrc: Option<AnyIOPin<'static>>,
    din: Option<AnyIOPin<'static>>,
    sd: Option<AnyIOPin<'static>>,
) -> Result<SpeechEngine, String> {
    let (Some(bclk), Some(lrc), Some(din), Some(sd)) = (bclk, lrc, din, sd) else {
        return Err("pin missing".into());
    };
    let amp = Max98357a::new(
        i2s,
        bclk,
        lrc,
        din,
        sd,
        Max98357aConfig::default().with_sample_rate(SAMPLE_RATE),
    )
    .map_err(|err| err.to_string())?;
    SpeechEngine::start(amp)
}

fn start_mic(
    i2s: esp_idf_svc::hal::i2s::I2S0<'static>,
    sck: Option<AnyIOPin<'static>>,
    sd: Option<AnyIOPin<'static>>,
    ws: Option<AnyIOPin<'static>>,
) -> Result<CaptureHandle, String> {
    let (Some(sck), Some(sd), Some(ws)) = (sck, sd, ws) else {
        return Err("pin missing".into());
    };
    let mic_config = Inmp441Config::default().with_sample_rate(SAMPLE_RATE);
    let rx = I2sDriver::new_std_rx(i2s, &mic_config.i2s_config(), sck, sd, AnyIOPin::none(), ws)
        .map_err(|err| err.to_string())?;
    CaptureHandle::start(Inmp441::new(rx, mic_config))
}

fn start_i2c_devices(
    i2c0: esp_idf_svc::hal::i2c::I2C0<'static>,
    sda: Option<AnyIOPin<'static>>,
    scl: Option<AnyIOPin<'static>>,
    oe: Option<AnyIOPin<'static>>,
    irq: Option<AnyIOPin<'static>>,
    int: Option<AnyIOPin<'static>>,
    baud_khz: u16,
    degraded: &mut bool,
) -> ServoHandle {
    let live = snapshot();
    if !live.devices.i2c_needed() {
        if live.devices.pca9685 {
            skip_optional("PCA9685", "pose and animation");
        }
        return idle_servos();
    }
    let (Some(sda), Some(scl)) = (sda, scl) else {
        fail_i2c_all("pin missing", degraded);
        return idle_servos();
    };
    let mut i2c = match I2cDriver::new(
        i2c0,
        sda,
        scl,
        &I2cConfig::new().baudrate((u32::from(baud_khz)).kHz().into()),
    ) {
        Ok(driver) => driver,
        Err(err) => {
            fail_i2c_all(&err.to_string(), degraded);
            return idle_servos();
        }
    };

    if live.devices.mpr121 {
        match probe_mpr121(&mut i2c, irq) {
            Ok(()) => info!("MPR121 ready"),
            Err(err) => {
                fail_optional("MPR121", &err, "touch input");
                *degraded = true;
            }
        }
    } else {
        skip_optional("MPR121", "touch input");
    }

    if live.devices.mpu6050 {
        match probe_mpu6050(&mut i2c, int) {
            Ok(()) => info!("MPU6050 ready"),
            Err(err) => {
                fail_optional("MPU6050", &err, "attitude sensing");
                *degraded = true;
            }
        }
    } else {
        skip_optional("MPU6050", "attitude sensing");
    }

    if !live.devices.pca9685 {
        skip_optional("PCA9685", "pose and animation");
        return idle_servos();
    }
    match start_pca(i2c, oe) {
        Ok(pca) => motion::start(Some(pca)).unwrap_or_else(|err| {
            fail_optional("PCA9685", &err, "pose and animation");
            *degraded = true;
            idle_servos()
        }),
        Err(err) => {
            fail_optional("PCA9685", &err, "pose and animation");
            *degraded = true;
            idle_servos()
        }
    }
}

fn start_pca(
    i2c: I2cDriver<'static>,
    oe: Option<AnyIOPin<'static>>,
) -> Result<Pca9685<'static>, String> {
    let pca = Pca9685::new(i2c, Pca9685Config::default());
    let mut pca = match oe {
        Some(pin) => pca.with_oe(pin).map_err(|err| err.to_string())?,
        None => pca,
    };
    pca.init_with_retry(5).map_err(|err| err.to_string())?;
    Ok(pca)
}

fn probe_mpr121(
    i2c: &mut I2cDriver<'static>,
    irq: Option<AnyIOPin<'static>>,
) -> Result<(), String> {
    let mut status = [0u8; 1];
    i2c.write_read(mpr121::DEFAULT_ADDR, &[0x00], &mut status, BLOCK)
        .map_err(|err| err.to_string())?;
    if let Some(pin) = irq {
        PinDriver::input(pin, Pull::Up).map_err(|err| err.to_string())?;
    }
    Ok(())
}

fn probe_mpu6050(
    i2c: &mut I2cDriver<'static>,
    int: Option<AnyIOPin<'static>>,
) -> Result<(), String> {
    let mut who = [0u8; 1];
    i2c.write_read(mpu6050::DEFAULT_ADDR, &[0x75], &mut who, BLOCK)
        .map_err(|err| err.to_string())?;
    if who[0] == 0x00 || who[0] == 0xFF {
        return Err(format!("WHO_AM_I=0x{:02X}", who[0]));
    }
    if let Some(pin) = int {
        PinDriver::input(pin, Pull::Down).map_err(|err| err.to_string())?;
    }
    Ok(())
}

fn idle_servos() -> ServoHandle {
    motion::start(None).unwrap_or_else(|err| {
        error!("servo thread: {err}; pose and animation disabled");
        motion::start(None).expect("servo thread")
    })
}

fn fail_i2c_all(err: &str, degraded: &mut bool) {
    let live = snapshot();
    if live.devices.mpr121 {
        fail_optional("MPR121", err, "touch input");
    }
    if live.devices.mpu6050 {
        fail_optional("MPU6050", err, "attitude sensing");
    }
    if live.devices.pca9685 {
        fail_optional("PCA9685", err, "pose and animation");
    }
    *degraded = true;
}

fn fail_optional(name: &str, err: &str, disabled: &str) {
    error!("{name}: {err}; disabling {disabled}");
}

fn skip_optional(name: &str, disabled: &str) {
    warn!("{name} disabled in config; disabling {disabled}");
}

pub fn halt_core(led: &LedHandle, reason: &str) -> ! {
    error!("core hardware: {reason}; stop");
    let cfg = snapshot().led;
    led.solid(crate::board::ws2812::Rgb::new(
        cfg.error[0],
        cfg.error[1],
        cfg.error[2],
    ));
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

pub fn mark_degraded(led: &LedHandle) {
    DEGRADED.store(true, Ordering::Relaxed);
    let cfg = snapshot().led;
    led.solid(crate::board::ws2812::Rgb::new(
        cfg.warn[0],
        cfg.warn[1],
        cfg.warn[2],
    ));
}
