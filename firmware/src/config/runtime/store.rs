//! 把运行时配置写成 NVS blob。分区在启动时记下，网页保存时复用。

use std::sync::Mutex;

use crate::config::schema::RuntimeConfig;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};

const NAMESPACE: &str = "runtime";
const KEY: &str = "cfg";
const MAX_BLOB: usize = 16384;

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
    serde_json::from_slice(bytes).ok()
}

pub fn save(cfg: &RuntimeConfig) -> Result<(), String> {
    let bytes = serde_json::to_vec(cfg).map_err(|err| format!("encode config: {err}"))?;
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
