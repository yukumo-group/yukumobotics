//! 密钥的 NVS 存储。和运行时配置分开，避免网页 GET 把明文密钥带出去。

use std::sync::Mutex;

use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};

use super::secrets::Secrets;

const NAMESPACE: &str = "secrets";
const KEY: &str = "env";
const MAX_BLOB: usize = 2048;

static PARTITION: Mutex<Option<EspDefaultNvsPartition>> = Mutex::new(None);

pub fn remember_partition(partition: EspDefaultNvsPartition) {
    if let Ok(mut slot) = PARTITION.lock() {
        *slot = Some(partition);
    }
}

pub fn load(partition: &EspDefaultNvsPartition) -> Option<Secrets> {
    let nvs = EspNvs::new(partition.clone(), NAMESPACE, true).ok()?;
    let mut buf = vec![0u8; MAX_BLOB];
    let bytes = nvs.get_blob(KEY, &mut buf).ok().flatten()?;
    serde_json::from_slice(bytes).ok()
}

pub fn save(secrets: &Secrets) -> Result<(), String> {
    let bytes = serde_json::to_vec(secrets).map_err(|err| format!("encode secrets: {err}"))?;
    if bytes.len() > MAX_BLOB {
        return Err("secrets too large".into());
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
