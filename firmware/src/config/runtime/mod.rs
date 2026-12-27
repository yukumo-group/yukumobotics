//! 用户可读写的运行时配置。缺省值来自编译期 `config.toml`。

use std::sync::{Mutex, OnceLock};

use crate::config::validate;

pub mod live;
mod store;

pub use crate::config::schema::{RuntimeConfig, ServoAxis};

static BOOT_AXES: OnceLock<Vec<ServoAxis>> = OnceLock::new();

pub fn calibrated_axes() -> &'static [ServoAxis] {
    BOOT_AXES.get().map(Vec::as_slice).unwrap_or_default()
}

static STATE: OnceLock<Mutex<RuntimeConfig>> = OnceLock::new();

pub fn init(nvs: Option<esp_idf_svc::nvs::EspDefaultNvsPartition>) {
    let mut cfg = RuntimeConfig::defaults();
    validate::check(&cfg).expect("unsafe or invalid compiled Rev.A defaults");
    if let Some(partition) = nvs {
        if let Some(mut saved) = store::load(&partition) {
            // Old NVS records have no calibration flag and used 500..2800 us.
            saved.speech.vol = saved.speech.vol.min(crate::board::safety::MAX_VOLUME);
            for a in &mut saved.servos {
                if !a.calibrated
                    && !crate::board::safety::valid_limits(a.min_us, a.mid_us, a.max_us)
                {
                    (a.min_us, a.mid_us, a.max_us) = default_pulse(a.channel);
                } else if !a.calibrated && a.channel <= 3 && a.min_us == 1400 && a.max_us == 1600 {
                    (a.min_us, a.mid_us, a.max_us) = (500, 1500, 2800);
                }
            }
            crate::config::prompts::normalize(&mut saved.prompts, &saved.deepseek.prompt);
            match validate::check(&saved) {
                Ok(()) => cfg = saved,
                Err(err) => log::warn!("runtime config ignored: {err}"),
            }
        }
        store::remember_partition(partition);
    }
    let axes = cfg
        .servos
        .iter()
        .filter(|a| cfg.devices.pca9685 && a.calibrated)
        .cloned()
        .collect();
    let _ = BOOT_AXES.set(axes);
    let _ = STATE.set(Mutex::new(cfg));
}

pub fn snapshot() -> RuntimeConfig {
    STATE
        .get()
        .and_then(|lock| lock.lock().ok().map(|cfg| cfg.clone()))
        .unwrap_or_else(RuntimeConfig::defaults)
}

fn default_pulse(channel: u8) -> (u32, u32, u32) {
    if channel <= 3 {
        (500, 1500, 2800)
    } else {
        (1400, 1500, 1600)
    }
}

pub fn reset_defaults() -> Result<(), String> {
    store::clear()?;
    let cfg = RuntimeConfig::defaults();
    validate::check(&cfg)?;
    if let Some(lock) = STATE.get()
        && let Ok(mut live) = lock.lock()
    {
        *live = cfg;
    }
    Ok(())
}

pub fn replace(mut next: RuntimeConfig) -> Result<(), String> {
    crate::config::prompts::normalize(&mut next.prompts, &next.deepseek.prompt);
    validate::check(&next)?;
    store::save(&next)?;
    if let Some(lock) = STATE.get()
        && let Ok(mut cfg) = lock.lock()
    {
        *cfg = next;
    }
    Ok(())
}
