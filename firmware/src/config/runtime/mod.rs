//! 用户可读写的运行时配置。缺省值来自编译期 `config.toml`。

use std::sync::{Mutex, OnceLock};

use crate::config::validate;

use yukumobotics_config::store::{Load, Store};

static STORE: OnceLock<Store> = OnceLock::new();

// v3 的旧轴多一个布尔字段，Serde 忽略它即可保留已有中位、限位与其他配置。
const SCHEMA: u32 = 3;

pub use crate::config::schema::{AppConfig, ServoAxis};

static BOOT_AXES: OnceLock<Vec<ServoAxis>> = OnceLock::new();

pub fn servo_axes() -> &'static [ServoAxis] {
    BOOT_AXES.get().map(Vec::as_slice).unwrap_or_default()
}

static STATE: OnceLock<Mutex<AppConfig>> = OnceLock::new();

pub fn init(nvs: Option<esp_idf_svc::nvs::EspDefaultNvsPartition>) {
    let mut cfg = AppConfig::defaults();
    validate::check(&cfg).expect("unsafe or invalid compiled Rev.C defaults");
    if let Some(partition) = nvs {
        let store = Store::new(partition, "runtime", "cfg", SCHEMA);
        match store.load() {
            Ok(Load::Current(saved)) => match validate::check(&saved) {
                Ok(()) => cfg = saved,
                Err(err) => log::warn!("invalid runtime config: {err}"),
            },
            Ok(Load::OtherVersion(old)) => {
                log::info!("replacing config schema {old} with {SCHEMA} defaults");
                if let Err(err) = store.save(&cfg) {
                    log::warn!("could not replace old config: {err}");
                }
            }
            Ok(Load::Missing) => {}
            Err(err) => log::warn!("runtime config unavailable: {err}"),
        }
        let _ = STORE.set(store);
    }
    let axes = if cfg.devices.enabled("pca9685") {
        cfg.servos.clone()
    } else {
        Vec::new()
    };
    let _ = BOOT_AXES.set(axes);
    let _ = STATE.set(Mutex::new(cfg));
}

pub fn snapshot() -> AppConfig {
    read(Clone::clone)
}

fn read<T>(project: impl FnOnce(&AppConfig) -> T) -> T {
    if let Some(state) = STATE.get() {
        return project(&state.lock().expect("configuration lock"));
    }
    project(&AppConfig::defaults())
}

pub(crate) fn bind_views() {
    yukumobotics_asr::settings::ASR.bind(|| read(|cfg| cfg.asr.clone()));
    yukumobotics_cloud::settings::WIFI.bind(|| read(|cfg| cfg.wifi.clone()));
    yukumobotics_llm::settings::DEEPSEEK.bind(|| read(|cfg| cfg.deepseek.clone()));
    yukumobotics_tts::settings::TTS.bind(|| read(|cfg| cfg.tts.clone()));
    yukumobotics_tts::settings::SPEECH.bind(|| read(|cfg| cfg.speech.clone()));
    yukumobotics_tts::settings::PROMPTS.bind(|| read(|cfg| cfg.prompts.clone()));
    yukumobotics_input::settings::UTTERANCE.bind(|| read(|cfg| cfg.utterance.clone()));
    yukumobotics_input::settings::WAKE.bind(|| read(|cfg| cfg.wake.clone()));
    yukumobotics_input::settings::AGENT.bind(|| read(|cfg| cfg.agent.clone()));
    yukumobotics_output::settings::SPEECH.bind(|| read(|cfg| cfg.speech.clone()));
    yukumobotics_output::settings::AGENT.bind(|| read(|cfg| cfg.agent.clone()));
    yukumobotics_output::settings::LED.bind(|| read(|cfg| cfg.led.clone()));
    yukumobotics_runtime::settings::PROMPTS.bind(|| read(|cfg| cfg.prompts.clone()));
    yukumobotics_runtime::settings::FEEDBACK.bind(|| read(|cfg| cfg.feedback.clone()));
    yukumobotics_runtime::settings::AGENT.bind(|| read(|cfg| cfg.agent.clone()));
    yukumobotics_runtime::settings::DEEPSEEK.bind(|| read(|cfg| cfg.deepseek.clone()));
    yukumobotics_runtime::settings::LED.bind(|| read(|cfg| cfg.led.clone()));
    yukumobotics_runtime::settings::SPEECH.bind(|| read(|cfg| cfg.speech.clone()));
    yukumobotics_runtime::settings::SERVO_AXES.bind(servo_axes);
}

fn update(
    next: AppConfig,
    persist: impl FnOnce(&Store, &AppConfig) -> Result<(), String>,
) -> Result<(), String> {
    validate::check(&next)?;
    let store = STORE.get().ok_or("NVS unavailable")?;
    let mut live = STATE
        .get()
        .ok_or("config not initialized")?
        .lock()
        .map_err(|_| "config lock")?;
    persist(store, &next)?;
    *live = next;
    Ok(())
}

pub fn reset_defaults() -> Result<(), String> {
    update(AppConfig::defaults(), |store, _| store.clear())
}

pub fn replace(mut next: AppConfig) -> Result<(), String> {
    crate::config::prompts::fill_empty(&mut next.prompts);
    update(next, Store::save)
}
