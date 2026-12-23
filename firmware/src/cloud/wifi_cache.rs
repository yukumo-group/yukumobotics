//! 记住上次成功的 AP 信道，供下次 FastScan。

use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};
use log::warn;

use super::secrets;

const NVS_NAMESPACE: &str = "wifi_ap";
const NVS_SSID: &str = "ssid";
const NVS_CHANNEL: &str = "channel";

pub(crate) struct ApCache {
    nvs: Option<EspNvs<esp_idf_svc::nvs::NvsDefault>>,
}

impl ApCache {
    pub(crate) fn open(partition: EspDefaultNvsPartition) -> Self {
        match EspNvs::new(partition, NVS_NAMESPACE, true) {
            Ok(nvs) => Self { nvs: Some(nvs) },
            Err(err) => {
                warn!("Wi-Fi NVS cache unavailable: {err}");
                Self { nvs: None }
            }
        }
    }

    pub(crate) fn load_channel(&self) -> Option<u8> {
        let nvs = self.nvs.as_ref()?;
        let mut ssid_buf = [0u8; 33];
        let ssid = nvs.get_str(NVS_SSID, &mut ssid_buf).ok().flatten()?;
        if ssid != secrets::wifi_ssid() {
            return None;
        }
        let channel = nvs.get_u8(NVS_CHANNEL).ok().flatten()?;
        (1..=14).contains(&channel).then_some(channel)
    }

    pub(crate) fn save_channel(&mut self, channel: u8) {
        let Some(nvs) = self.nvs.as_mut() else {
            return;
        };
        if let Err(err) = nvs.set_str(NVS_SSID, &secrets::wifi_ssid()) {
            warn!("Wi-Fi NVS ssid save failed: {err}");
            return;
        }
        if let Err(err) = nvs.set_u8(NVS_CHANNEL, channel) {
            warn!("Wi-Fi NVS channel save failed: {err}");
        }
    }
}
