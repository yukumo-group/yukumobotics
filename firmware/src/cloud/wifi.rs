//! STA 连接。SSID / 密码来自构建期 `.env`。
//! 成功连上后把信道写入 NVS，下次从该信道 FastScan。

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use esp_idf_svc::eventloop::{EspSystemEventLoop, Wait};
use esp_idf_svc::netif::IpEvent;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};
use esp_idf_svc::wifi::{
    AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi, PowerSaveMode,
    ScanMethod, WifiEvent,
};
use log::{info, warn};

use super::secrets::{WIFI_PASS, WIFI_SSID};
use crate::config::wifi;

const RETRY_DELAY: Duration = Duration::from_millis(wifi::RETRY_DELAY_MS as u64);
const CONNECT_TIMEOUT: Duration = Duration::from_millis(wifi::CONNECT_TIMEOUT_MS as u64);
const CACHED_TIMEOUT: Duration = Duration::from_millis(wifi::CACHED_CONNECT_TIMEOUT_MS as u64);
const DHCP_TIMEOUT: Duration = Duration::from_secs(15);
const NVS_NAMESPACE: &str = "wifi_ap";
const NVS_SSID: &str = "ssid";
const NVS_CHANNEL: &str = "channel";

pub fn connect_wifi(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    nvs: EspDefaultNvsPartition,
    sys_loop: &EspSystemEventLoop,
) {
    assert!(
        !WIFI_SSID.is_empty(),
        "WIFI_SSID missing: copy firmware/.env.example to firmware/.env and rebuild"
    );

    let mut cache = ApCache::open(nvs);
    let mut channel = cache.load_channel();
    // 先记录断开原因，再由 Wait 唤醒等待者。保留全部 u16 原因码。
    const PENDING: u32 = u32::MAX;
    let reason = Arc::new(AtomicU32::new(PENDING));
    let event_reason = reason.clone();
    let _subscription = sys_loop
        .subscribe::<WifiEvent, _>(move |event| {
            if let WifiEvent::StaDisconnected(details) = event {
                event_reason.store(details.reason().into(), Ordering::Relaxed);
            }
        })
        .unwrap();
    let wait = Wait::new::<WifiEvent>(sys_loop)
        .unwrap()
        .also::<IpEvent>(sys_loop)
        .unwrap();
    apply_config(wifi, channel);
    wifi.start().unwrap();
    if let Err(err) = wifi.wifi_mut().set_power_save(PowerSaveMode::None) {
        warn!("Wi-Fi power save disable failed: {err}");
    }
    if let Some(ch) = channel {
        info!("Wi-Fi started, connecting to {WIFI_SSID} on cached channel {ch}");
    } else {
        info!("Wi-Fi started, connecting to {WIFI_SSID}");
    }

    let mut attempt = 0u32;
    loop {
        attempt += 1;
        reason.store(PENDING, Ordering::Relaxed);
        let started = Instant::now();
        let timeout = if channel.is_some() {
            CACHED_TIMEOUT.min(CONNECT_TIMEOUT)
        } else {
            CONNECT_TIMEOUT
        };
        let disconnected = || reason.load(Ordering::Relaxed) != PENDING;
        let mut phase = "association";
        let result = wifi.wifi_mut().connect().and_then(|_| {
            wait.wait_while(
                || Ok(!disconnected() && !wifi.is_connected()?),
                Some(timeout),
            )?;
            if disconnected() {
                return Ok(());
            }
            info!("Wi-Fi connected in {:?}", started.elapsed());
            phase = "DHCP";
            wait.wait_while(|| Ok(!disconnected() && !wifi.is_up()?), Some(DHCP_TIMEOUT))
        });

        let code = reason.load(Ordering::Relaxed);
        if code != PENDING {
            warn!(
                "Wi-Fi {phase} attempt {attempt} disconnected after {:?}, reason={code}",
                started.elapsed()
            );
        } else if let Err(err) = result {
            warn!(
                "Wi-Fi {phase} attempt {attempt} failed after {:?}: {err}",
                started.elapsed()
            );
            let _ = wifi.disconnect();
        } else {
            info!(
                "Wi-Fi netif up on attempt {attempt} in {:?}",
                started.elapsed()
            );
            remember_ap(wifi, &mut cache);
            return;
        }

        thread::sleep(RETRY_DELAY);
        if channel.take().is_some() {
            info!("Wi-Fi retry without cached channel");
            apply_config(wifi, None);
        }
    }
}

fn apply_config(wifi: &mut BlockingWifi<EspWifi<'static>>, channel: Option<u8>) {
    let configuration = Configuration::Client(ClientConfiguration {
        ssid: WIFI_SSID.try_into().expect("SSID 最长 32 字节"),
        password: WIFI_PASS.try_into().expect("密码最长 64 字节"),
        auth_method: if WIFI_PASS.is_empty() {
            AuthMethod::None
        } else {
            AuthMethod::WPA2Personal
        },
        channel,
        scan_method: ScanMethod::FastScan,
        ..Default::default()
    });
    wifi.set_configuration(&configuration).unwrap();
}

fn remember_ap(wifi: &BlockingWifi<EspWifi<'static>>, cache: &mut ApCache) {
    match wifi.wifi().get_ap_info() {
        Ok(ap) => {
            if cache.load_channel() != Some(ap.channel) {
                cache.save_channel(ap.channel);
            }
            info!(
                "Wi-Fi connected to bssid {:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x} ch {}",
                ap.bssid[0],
                ap.bssid[1],
                ap.bssid[2],
                ap.bssid[3],
                ap.bssid[4],
                ap.bssid[5],
                ap.channel
            );
        }
        Err(err) => warn!("Wi-Fi AP info unavailable: {err}"),
    }
}

struct ApCache {
    nvs: Option<EspNvs<esp_idf_svc::nvs::NvsDefault>>,
}

impl ApCache {
    fn open(partition: EspDefaultNvsPartition) -> Self {
        match EspNvs::new(partition, NVS_NAMESPACE, true) {
            Ok(nvs) => Self { nvs: Some(nvs) },
            Err(err) => {
                warn!("Wi-Fi NVS cache unavailable: {err}");
                Self { nvs: None }
            }
        }
    }

    fn load_channel(&self) -> Option<u8> {
        let nvs = self.nvs.as_ref()?;
        let mut ssid_buf = [0u8; 33];
        let ssid = nvs.get_str(NVS_SSID, &mut ssid_buf).ok().flatten()?;
        if ssid != WIFI_SSID {
            return None;
        }
        let channel = nvs.get_u8(NVS_CHANNEL).ok().flatten()?;
        (1..=14).contains(&channel).then_some(channel)
    }

    fn save_channel(&mut self, channel: u8) {
        let Some(nvs) = self.nvs.as_mut() else {
            return;
        };
        if let Err(err) = nvs.set_str(NVS_SSID, WIFI_SSID) {
            warn!("Wi-Fi NVS ssid save failed: {err}");
            return;
        }
        if let Err(err) = nvs.set_u8(NVS_CHANNEL, channel) {
            warn!("Wi-Fi NVS channel save failed: {err}");
        }
    }
}
