//! STA 连接。SSID / 密码来自运行时密钥。
//! 成功连上后把信道写入 NVS，下次从该信道 FastScan。

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use esp_idf_svc::eventloop::{EspSystemEventLoop, Wait};
use esp_idf_svc::netif::IpEvent;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{
    AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi, PowerSaveMode,
    ScanMethod, WifiEvent,
};
use log::{info, warn};

use super::secrets;
use super::wifi_cache::ApCache;

fn retry_delay() -> Duration {
    Duration::from_millis(yukumobotics_config::snapshot().wifi.retry_delay_ms as u64)
}

fn connect_timeout() -> Duration {
    Duration::from_millis(yukumobotics_config::snapshot().wifi.connect_timeout_ms as u64)
}

fn cached_timeout() -> Duration {
    Duration::from_millis(
        yukumobotics_config::snapshot()
            .wifi
            .cached_connect_timeout_ms as u64,
    )
}
const DHCP_TIMEOUT: Duration = Duration::from_secs(15);
const STARTUP_ATTEMPTS: u32 = 8;

pub fn connect_wifi(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    nvs: EspDefaultNvsPartition,
    sys_loop: &EspSystemEventLoop,
) -> Result<(), String> {
    let ssid = secrets::wifi_ssid();
    if ssid.is_empty() {
        return Err("WIFI_SSID missing: set it in firmware/.env or the config page".into());
    }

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
        .map_err(|err| format!("wifi subscribe: {err}"))?;
    let wait = Wait::new::<WifiEvent>(sys_loop)
        .map_err(|err| format!("wifi wait: {err}"))?
        .also::<IpEvent>(sys_loop)
        .map_err(|err| format!("ip wait: {err}"))?;
    apply_config(wifi, channel).map_err(|err| format!("wifi config: {err}"))?;
    wifi.start().map_err(|err| format!("wifi start: {err}"))?;
    if let Err(err) = wifi.wifi_mut().set_power_save(PowerSaveMode::None) {
        warn!("Wi-Fi power save disable failed: {err}");
    }
    if let Some(ch) = channel {
        info!("Wi-Fi started, connecting to {ssid} on cached channel {ch}");
    } else {
        info!("Wi-Fi started, connecting to {ssid}");
    }

    let mut attempt = 0u32;
    loop {
        attempt += 1;
        reason.store(PENDING, Ordering::Relaxed);
        let started = Instant::now();
        let timeout = if channel.is_some() {
            cached_timeout().min(connect_timeout())
        } else {
            connect_timeout()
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
            return Ok(());
        }

        if attempt >= STARTUP_ATTEMPTS {
            return Err(format!("Wi-Fi failed after {attempt} attempts"));
        }
        thread::sleep(retry_delay());
        if channel.take().is_some() {
            info!("Wi-Fi retry without cached channel");
            apply_config(wifi, None).map_err(|err| format!("wifi config: {err}"))?;
        }
    }
}

pub(crate) fn apply_config(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    channel: Option<u8>,
) -> Result<(), String> {
    let ssid = secrets::wifi_ssid();
    let pass = secrets::wifi_pass();
    let configuration = Configuration::Client(ClientConfiguration {
        ssid: ssid
            .as_str()
            .try_into()
            .map_err(|_| "SSID longer than 32 bytes".to_string())?,
        password: pass
            .as_str()
            .try_into()
            .map_err(|_| "WIFI_PASS longer than 64 bytes".to_string())?,
        auth_method: if pass.is_empty() {
            AuthMethod::None
        } else {
            AuthMethod::WPA2Personal
        },
        channel,
        scan_method: ScanMethod::FastScan,
        ..Default::default()
    });
    wifi.set_configuration(&configuration)
        .map_err(|err| format!("wifi set_configuration: {err}"))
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
