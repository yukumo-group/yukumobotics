//! 主程序硬件上电。每个模块独立初始化，失败只停用对应功能。

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use esp_idf_svc::hal::delay::BLOCK;
use esp_idf_svc::hal::gpio::{AnyIOPin, PinDriver, Pull};
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::i2s::I2sDriver;
use esp_idf_svc::hal::units::FromValueType;
use log::{error, info, warn};

use super::pins::Claimed;
use super::sensors;
use crate::config::snapshot;
use yukumobotics_board::i2c_bus::SharedI2c;
use yukumobotics_input::inmp441::{Inmp441, Inmp441Config};
use yukumobotics_input::ld017::{Ld017, Ld017Config};
use yukumobotics_input::mpr121::{Mpr121, Mpr121Config};
use yukumobotics_input::mpu6050;
use yukumobotics_input::record::SAMPLE_RATE;
use yukumobotics_input::{CaptureHandle, Ld017Trigger, Mpr121Trigger};
use yukumobotics_output::max98357a::{Max98357a, Max98357aConfig};
use yukumobotics_output::motion::{self, ServoHandle};
use yukumobotics_output::pca9685::Pca9685;
use yukumobotics_output::ws2812::{LedHandle, Ws2812};
use yukumobotics_tts::SpeechEngine;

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
    pub touch: Mpr121Trigger,
    pub radar: Ld017Trigger,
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
    mut claimed: Claimed,
    i2s0: esp_idf_svc::hal::i2s::I2S0<'static>,
    i2s1: esp_idf_svc::hal::i2s::I2S1<'static>,
    i2c0: esp_idf_svc::hal::i2c::I2C0<'static>,
    i2c1: esp_idf_svc::hal::i2c::I2C1<'static>,
    led: LedHandle,
) -> OptionalHw {
    let live = snapshot();
    let mut degraded = false;

    let speech = if live.devices.enabled("max98357a") {
        match start_amp(
            i2s1,
            claimed.take("max98357a_bclk"),
            claimed.take("max98357a_lrc"),
            claimed.take("max98357a_din"),
            claimed.take("max98357a_sd"),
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

    let (servo, touch, radar) = start_i2c_devices(i2c0, i2c1, &mut claimed, &mut degraded);

    let boot = if live.devices.enabled("boot") {
        match claimed.take("boot") {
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

    let capture = if live.devices.enabled("inmp441") {
        match start_mic(
            i2s0,
            claimed.take("inmp441_sck"),
            claimed.take("inmp441_sd"),
            claimed.take("inmp441_ws"),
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
        touch,
        radar,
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
    i2c1: esp_idf_svc::hal::i2c::I2C1<'static>,
    claimed: &mut Claimed,
    degraded: &mut bool,
) -> (ServoHandle, Mpr121Trigger, Ld017Trigger) {
    let live = snapshot();
    let mut touch = Mpr121Trigger::idle();
    let mut radar = Ld017Trigger::idle();
    if !live.devices.i2c_needed() {
        if live.devices.enabled("pca9685") {
            skip_optional("PCA9685", "pose and animation");
        }
        if live.devices.enabled("mpr121") {
            skip_optional("MPR121", "touch feedback");
        }
        if live.devices.enabled("ld017") {
            skip_optional("LD017", "radar feedback");
        }
        return (idle_servos(), touch, radar);
    }
    let (Some(sda), Some(scl)) = (claimed.take("i2c_sda"), claimed.take("i2c_scl")) else {
        fail_i2c_all("pin missing", degraded);
        return (idle_servos(), touch, radar);
    };
    let i2c = match I2cDriver::new(
        i2c0,
        sda,
        scl,
        &I2cConfig::new().baudrate((u32::from(live.pins.i2c_baud_khz)).kHz().into()),
    ) {
        Ok(driver) => SharedI2c::new(driver),
        Err(err) => {
            fail_i2c_all(&err.to_string(), degraded);
            return (idle_servos(), touch, radar);
        }
    };

    if live.devices.enabled("mpr121") {
        match start_mpr121(i2c.clone(), claimed.take("mpr121_irq")) {
            Ok(trigger) => {
                info!("MPR121 ready");
                touch = trigger;
            }
            Err(err) => {
                fail_optional("MPR121", &err, "touch feedback");
                *degraded = true;
            }
        }
    } else {
        skip_optional("MPR121", "touch feedback");
    }

    if live.devices.enabled("mpu6050") {
        match probe_mpu6050(&mut i2c.clone(), claimed.take("mpu6050_int")) {
            Ok(()) => info!("MPU6050 ready"),
            Err(err) => {
                fail_optional("MPU6050", &err, "attitude sensing");
                *degraded = true;
            }
        }
    } else {
        skip_optional("MPU6050", "attitude sensing");
    }

    let mut radar_a = None;
    let mut radar_b = None;
    if live.devices.enabled("ld017") {
        match start_radar_a(i2c.clone(), claimed.take("ld017_a_out")) {
            Ok(pin) => {
                info!("LD017 A ready");
                radar_a = Some(pin);
            }
            Err(err) => {
                fail_optional("LD017 A", &err, "radar A feedback");
                *degraded = true;
            }
        }
        match start_radar_b(
            i2c1,
            claimed.take("ld017_b_sda"),
            claimed.take("ld017_b_scl"),
            claimed.take("ld017_b_out"),
        ) {
            Ok(pin) => {
                info!("LD017 B ready");
                radar_b = Some(pin);
            }
            Err(err) => {
                fail_optional("LD017 B", &err, "radar B feedback");
                *degraded = true;
            }
        }
        if radar_a.is_some() || radar_b.is_some() {
            let (tx, trigger) = Ld017Trigger::channel();
            match sensors::spawn_radar(radar_a, radar_b, tx) {
                Ok(()) => radar = trigger,
                Err(err) => {
                    fail_optional("LD017", &err, "radar feedback");
                    *degraded = true;
                }
            }
        }
    } else {
        skip_optional("LD017", "radar feedback");
        drop(i2c1);
    }

    let servo = if !live.devices.enabled("pca9685") {
        skip_optional("PCA9685", "pose and animation");
        idle_servos()
    } else {
        match start_pca(i2c, claimed.take("pca9685_oe")) {
            Ok(pca) => motion::start(Some(pca), crate::config::runtime::calibrated_axes())
                .unwrap_or_else(|err| {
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
    };
    (servo, touch, radar)
}

fn start_pca(
    i2c: SharedI2c,
    oe: Option<AnyIOPin<'static>>,
) -> Result<Pca9685<'static, SharedI2c>, String> {
    let oe = oe.ok_or("missing mandatory OE")?;
    let mut pca = Pca9685::new(i2c, oe).map_err(|err| err.to_string())?;
    pca.init_with_retry(5).map_err(|err| err.to_string())?;
    Ok(pca)
}

fn start_mpr121(i2c: SharedI2c, irq: Option<AnyIOPin<'static>>) -> Result<Mpr121Trigger, String> {
    let mut sensor = Mpr121::new(i2c, Mpr121Config::default());
    if let Some(pin) = irq {
        sensor = sensor.with_irq(pin).map_err(|err| err.to_string())?;
    }
    sensor.init_with_retry(5).map_err(|err| err.to_string())?;
    let (tx, trigger) = Mpr121Trigger::channel();
    sensors::spawn_touch(sensor, tx)?;
    Ok(trigger)
}

fn start_radar_a(
    i2c: SharedI2c,
    out: Option<AnyIOPin<'static>>,
) -> Result<PinDriver<'static, esp_idf_svc::hal::gpio::Input>, String> {
    let out = out.ok_or("OUT pin missing")?;
    let mut radar = Ld017::new(i2c, out, Ld017Config::default()).map_err(|err| err.to_string())?;
    radar.init_with_retry(5).map_err(|err| err.to_string())?;
    radar
        .wait_idle(Duration::from_millis(
            crate::config::board::ld017::SELF_CHECK_MS as u64 + 1000,
        ))
        .map_err(|err| err.to_string())?;
    Ok(radar.into_out())
}

fn start_radar_b(
    i2c1: esp_idf_svc::hal::i2c::I2C1<'static>,
    sda: Option<AnyIOPin<'static>>,
    scl: Option<AnyIOPin<'static>>,
    out: Option<AnyIOPin<'static>>,
) -> Result<PinDriver<'static, esp_idf_svc::hal::gpio::Input>, String> {
    let (Some(sda), Some(scl), Some(out)) = (sda, scl, out) else {
        return Err("pin missing".into());
    };
    let i2c = I2cDriver::new(
        i2c1,
        sda,
        scl,
        &I2cConfig::new().baudrate(
            (crate::config::board::ld017::I2C_BAUD_KHZ as u32)
                .kHz()
                .into(),
        ),
    )
    .map_err(|err| err.to_string())?;
    let mut radar = Ld017::new(i2c, out, Ld017Config::default()).map_err(|err| err.to_string())?;
    radar.init_with_retry(5).map_err(|err| err.to_string())?;
    radar
        .wait_idle(Duration::from_millis(
            crate::config::board::ld017::SELF_CHECK_MS as u64 + 1000,
        ))
        .map_err(|err| err.to_string())?;
    Ok(radar.into_out())
}

fn probe_mpu6050(i2c: &mut SharedI2c, int: Option<AnyIOPin<'static>>) -> Result<(), String> {
    use yukumobotics_board::i2c_bus::I2cBus;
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
    motion::start(None, &[]).unwrap_or_else(|err| {
        error!("servo thread: {err}; pose and animation disabled");
        motion::start(None, &[]).expect("servo thread")
    })
}

fn fail_i2c_all(err: &str, degraded: &mut bool) {
    let live = snapshot();
    if live.devices.enabled("mpr121") {
        fail_optional("MPR121", err, "touch input");
    }
    if live.devices.enabled("mpu6050") {
        fail_optional("MPU6050", err, "attitude sensing");
    }
    if live.devices.enabled("pca9685") {
        fail_optional("PCA9685", err, "pose and animation");
    }
    if live.devices.enabled("ld017") {
        fail_optional("LD017", err, "radar feedback");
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
    led.solid(yukumobotics_output::ws2812::Rgb::new(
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
    led.solid(yukumobotics_output::ws2812::Rgb::new(
        cfg.warn[0],
        cfg.warn[1],
        cfg.warn[2],
    ));
}
