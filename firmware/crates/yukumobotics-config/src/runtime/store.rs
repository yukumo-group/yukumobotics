//! 把运行时配置写成 NVS blob。分区在启动时记下，网页保存时复用。

use std::sync::Mutex;

use crate::schema::RuntimeConfig;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};

const NAMESPACE: &str = "runtime";
const KEY: &str = "cfg";
const MAX_BLOB: usize = 16384;
const SCHEMA: u32 = 2;

#[derive(serde::Serialize, serde::Deserialize)]
struct StoredConfig {
    schema: u32,
    cfg: RuntimeConfig,
}

static PARTITION: Mutex<Option<EspDefaultNvsPartition>> = Mutex::new(None);

pub fn remember_partition(partition: EspDefaultNvsPartition) {
    if let Ok(mut slot) = PARTITION.lock() {
        *slot = Some(partition);
    }
}

pub fn load(partition: &EspDefaultNvsPartition) -> Option<RuntimeConfig> {
    let nvs = EspNvs::new(partition.clone(), NAMESPACE, true).ok()?;
    let mut buf = vec![0u8; MAX_BLOB];
    let bytes = nvs.get_blob(KEY, &mut buf).ok().flatten()?;
    let stored: StoredConfig = serde_json::from_slice(bytes).ok()?;
    if stored.schema != SCHEMA {
        log::warn!(
            "runtime config schema {} ignored; save from the config page",
            stored.schema
        );
        return None;
    }
    Some(stored.cfg)
}

pub fn save(cfg: &RuntimeConfig) -> Result<(), String> {
    let stored = StoredConfig {
        schema: SCHEMA,
        cfg: cfg.clone(),
    };
    let bytes = serde_json::to_vec(&stored).map_err(|err| format!("encode config: {err}"))?;
    if bytes.len() > MAX_BLOB {
        return Err("config too large".into());
    }
    let partition = PARTITION
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
        .ok_or_else(|| "nvs unavailable".to_string())?;
    let nvs = EspNvs::new(partition, NAMESPACE, true).map_err(|err| format!("nvs: {err}"))?;
    nvs.set_blob(KEY, &bytes)
        .map_err(|err| format!("nvs save: {err}"))?;
    Ok(())
}

pub fn clear() -> Result<(), String> {
    let partition = PARTITION
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
        .ok_or_else(|| "nvs unavailable".to_string())?;
    let nvs = EspNvs::new(partition, NAMESPACE, true).map_err(|err| format!("nvs: {err}"))?;
    nvs.remove(KEY).map_err(|err| format!("nvs clear: {err}"))?;
    Ok(())
}
