//! 每台设备稳定的主机名和热点名。后缀来自 STA MAC。

use std::sync::OnceLock;

use esp_idf_svc::sys::{esp_mac_type_t_ESP_MAC_WIFI_STA, esp_read_mac};

static ID: OnceLock<DeviceId> = OnceLock::new();

#[derive(Clone, Debug)]
pub struct DeviceId {
    pub hostname: String,
    pub ap_ssid: String,
}

pub fn get() -> &'static DeviceId {
    ID.get_or_init(DeviceId::read)
}

impl DeviceId {
    fn read() -> Self {
        let mut mac = [0u8; 6];
        let err = unsafe { esp_read_mac(mac.as_mut_ptr(), esp_mac_type_t_ESP_MAC_WIFI_STA) };
        if err != 0 {
            log::warn!("Wi-Fi MAC unavailable: {err}");
        }
        let suffix = format!("{:02x}{:02x}", mac[4], mac[5]);
        Self {
            hostname: format!("yukumo-{suffix}"),
            ap_ssid: format!("Yukumo-{}", suffix.to_ascii_uppercase()),
        }
    }

    pub fn local_name(&self) -> String {
        format!("{}.local", self.hostname)
    }
}
