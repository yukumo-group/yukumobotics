//! 运行时密钥。出厂值来自构建期 `.env`，网页保存后写入 NVS。
//! 不要在日志里打印密钥。

use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use super::secrets_store;

const ENV_VOICE: &str = env!("VOICE_API_KEY");
const ENV_DEEPSEEK: &str = env!("DEEPSEEK_API_KEY");
const ENV_SSID: &str = env!("WIFI_SSID");
const ENV_PASS: &str = env!("WIFI_PASS");
const ENV_AQTK: &str = env!("AQTK10_DEV_KEY");

static STATE: OnceLock<Mutex<Secrets>> = OnceLock::new();

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Secrets {
    pub voice_api_key: String,
    pub deepseek_api_key: String,
    pub wifi_ssid: String,
    pub wifi_pass: String,
    pub aqtk10_dev_key: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SecretsForm {
    pub wifi_ssid: String,
    #[serde(default)]
    pub wifi_pass: String,
    #[serde(default)]
    pub voice_api_key: String,
    #[serde(default)]
    pub deepseek_api_key: String,
    #[serde(default)]
    pub aqtk10_dev_key: String,
}

impl Secrets {
    pub fn from_env() -> Self {
        Self {
            voice_api_key: ENV_VOICE.to_string(),
            deepseek_api_key: ENV_DEEPSEEK.to_string(),
            wifi_ssid: ENV_SSID.to_string(),
            wifi_pass: ENV_PASS.to_string(),
            aqtk10_dev_key: ENV_AQTK.to_string(),
        }
    }

    pub fn public_form(&self) -> SecretsForm {
        SecretsForm {
            wifi_ssid: self.wifi_ssid.clone(),
            wifi_pass: String::new(),
            voice_api_key: String::new(),
            deepseek_api_key: String::new(),
            aqtk10_dev_key: String::new(),
        }
    }

    pub fn merge_form(&self, form: &SecretsForm) -> Result<Self, String> {
        let mut next = self.clone();
        let ssid = form.wifi_ssid.trim();
        if ssid.is_empty() {
            return Err("WIFI_SSID empty".into());
        }
        if ssid.len() > 32 {
            return Err("WIFI_SSID longer than 32 bytes".into());
        }
        next.wifi_ssid = ssid.to_string();
        merge_secret(&mut next.wifi_pass, &form.wifi_pass, 64, "WIFI_PASS")?;
        merge_secret(
            &mut next.voice_api_key,
            &form.voice_api_key,
            256,
            "VOICE_API_KEY",
        )?;
        merge_secret(
            &mut next.deepseek_api_key,
            &form.deepseek_api_key,
            256,
            "DEEPSEEK_API_KEY",
        )?;
        merge_secret(
            &mut next.aqtk10_dev_key,
            &form.aqtk10_dev_key,
            256,
            "AQTK10_DEV_KEY",
        )?;
        if next.voice_api_key.is_empty() {
            return Err("VOICE_API_KEY empty".into());
        }
        if next.deepseek_api_key.is_empty() {
            return Err("DEEPSEEK_API_KEY empty".into());
        }
        Ok(next)
    }

    pub fn wifi_changed(&self, next: &Self) -> bool {
        self.wifi_ssid != next.wifi_ssid || self.wifi_pass != next.wifi_pass
    }
}

fn merge_secret(slot: &mut String, incoming: &str, max: usize, name: &str) -> Result<(), String> {
    if incoming.is_empty() {
        return Ok(());
    }
    if incoming.len() > max {
        return Err(format!("{name} too long"));
    }
    *slot = incoming.to_string();
    Ok(())
}

pub fn init(nvs: Option<esp_idf_svc::nvs::EspDefaultNvsPartition>) {
    let mut secrets = Secrets::from_env();
    if let Some(partition) = nvs {
        if let Some(saved) = secrets_store::load(&partition) {
            secrets = saved;
        }
        secrets_store::remember_partition(partition);
    }
    let _ = STATE.set(Mutex::new(secrets.clone()));
    publish_provider_keys(&secrets);
}

pub fn snapshot() -> Secrets {
    STATE
        .get()
        .and_then(|lock| lock.lock().ok().map(|cfg| cfg.clone()))
        .unwrap_or_else(Secrets::from_env)
}

pub fn replace_ram(next: Secrets) {
    if let Some(lock) = STATE.get()
        && let Ok(mut cfg) = lock.lock()
    {
        *cfg = next.clone();
    }
    publish_provider_keys(&next);
}

pub fn persist(next: Secrets) -> Result<(), String> {
    secrets_store::save(&next)?;
    replace_ram(next);
    Ok(())
}

fn publish_provider_keys(secrets: &Secrets) {
    yukumobotics_deepseek::set_api_key(secrets.deepseek_api_key.clone());
    yukumobotics_doubao_asr::set_api_key(secrets.voice_api_key.clone());
    yukumobotics_aqtk_tts::set_dev_key(secrets.aqtk10_dev_key.clone());
    yukumobotics_doubao_tts::set_api_key(secrets.voice_api_key.clone());
}

pub fn wifi_ssid() -> String {
    snapshot().wifi_ssid
}

pub fn wifi_pass() -> String {
    snapshot().wifi_pass
}

pub fn voice_api_key() -> String {
    snapshot().voice_api_key
}

pub fn deepseek_api_key() -> String {
    snapshot().deepseek_api_key
}

pub fn aqtk10_dev_key() -> String {
    snapshot().aqtk10_dev_key
}

pub fn require_runtime_secrets() -> Result<(), String> {
    let secrets = snapshot();
    if secrets.wifi_ssid.is_empty() {
        return Err("WIFI_SSID missing: set it in firmware/.env or the config page".into());
    }
    if secrets.voice_api_key.is_empty() {
        return Err("VOICE_API_KEY missing: set it in firmware/.env or the config page".into());
    }
    if secrets.deepseek_api_key.is_empty() {
        return Err("DEEPSEEK_API_KEY missing: set it in firmware/.env or the config page".into());
    }
    Ok(())
}
