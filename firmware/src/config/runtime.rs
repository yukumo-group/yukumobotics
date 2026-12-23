//! 用户可读写的运行时配置。缺省值来自编译期 `config.toml`。

use std::sync::{Mutex, OnceLock};

use super::store;
use super::validate;

pub use super::defaults::{RuntimeConfig, ServoAxis};

static STATE: OnceLock<Mutex<RuntimeConfig>> = OnceLock::new();

pub fn init(nvs: Option<esp_idf_svc::nvs::EspDefaultNvsPartition>) {
    let mut cfg = RuntimeConfig::defaults();
    if let Some(partition) = nvs {
        if let Some(mut saved) = store::load(&partition) {
            super::prompts::normalize(&mut saved.prompts, &saved.deepseek.prompt);
            match validate::check(&saved) {
                Ok(()) => cfg = saved,
                Err(err) => log::warn!("runtime config ignored: {err}"),
            }
        }
        store::remember_partition(partition);
    }
    let _ = STATE.set(Mutex::new(cfg));
}

pub fn snapshot() -> RuntimeConfig {
    STATE
        .get()
        .and_then(|lock| lock.lock().ok().map(|cfg| cfg.clone()))
        .unwrap_or_else(RuntimeConfig::defaults)
}

pub fn replace(mut next: RuntimeConfig) -> Result<(), String> {
    super::prompts::normalize(&mut next.prompts, &next.deepseek.prompt);
    validate::check(&next)?;
    store::save(&next)?;
    if let Some(lock) = STATE.get()
        && let Ok(mut cfg) = lock.lock()
    {
        *cfg = next;
    }
    Ok(())
}
