//! 网页改 Wi-Fi 后试连。失败时由调用方回滚密钥并再连回旧网络。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use esp_idf_svc::eventloop::{EspSystemEventLoop, Wait};
use esp_idf_svc::netif::IpEvent;
use esp_idf_svc::wifi::{BlockingWifi, EspWifi, WifiEvent};
use log::{info, warn};

use super::secrets;
use super::wifi::apply_config;

static WIFI: OnceLock<Mutex<BlockingWifi<EspWifi<'static>>>> = OnceLock::new();
static SYS_LOOP: OnceLock<EspSystemEventLoop> = OnceLock::new();

const DHCP_TIMEOUT: Duration = Duration::from_secs(15);
const ATTEMPTS: u32 = 3;

pub fn hold(wifi: BlockingWifi<EspWifi<'static>>, sys_loop: EspSystemEventLoop) {
    let _ = WIFI.set(Mutex::new(wifi));
    let _ = SYS_LOOP.set(sys_loop);
}

pub fn reconnect() -> Result<(), String> {
    let sys_loop = SYS_LOOP
        .get()
        .ok_or_else(|| "wifi loop missing".to_string())?;
    let mut slot = WIFI
        .get()
        .ok_or_else(|| "wifi missing".to_string())?
        .lock()
        .map_err(|_| "wifi lock".to_string())?;
    let ssid = secrets::wifi_ssid();
    info!("Wi-Fi switching to {ssid}");
    let mut last = "wifi connect failed".to_string();
    for attempt in 1..=ATTEMPTS {
        let _ = slot.disconnect();
        apply_config(&mut slot, None)?;
        let _ = slot.start();
        match try_connect(&mut slot, sys_loop) {
            Ok(()) => {
                info!("Wi-Fi switch ok on attempt {attempt}");
                return Ok(());
            }
            Err(err) => {
                warn!("Wi-Fi switch attempt {attempt}: {err}");
                last = err;
                if attempt < ATTEMPTS {
                    thread::sleep(retry_delay());
                }
            }
        }
    }
    Err(last)
}

fn retry_delay() -> Duration {
    Duration::from_millis(yukumobotics_config::snapshot().wifi.retry_delay_ms as u64)
}

fn try_connect(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    sys_loop: &EspSystemEventLoop,
) -> Result<(), String> {
    let timeout =
        Duration::from_millis(yukumobotics_config::snapshot().wifi.connect_timeout_ms as u64);
    let dropped = Arc::new(AtomicBool::new(false));
    let flag = dropped.clone();
    let _subscription = sys_loop
        .subscribe::<WifiEvent, _>(move |event| {
            if matches!(event, WifiEvent::StaDisconnected(_)) {
                flag.store(true, Ordering::Relaxed);
            }
        })
        .map_err(|err| format!("wifi subscribe: {err}"))?;
    let wait = Wait::new::<WifiEvent>(sys_loop)
        .map_err(|err| format!("wifi wait: {err}"))?
        .also::<IpEvent>(sys_loop)
        .map_err(|err| format!("ip wait: {err}"))?;
    let started = Instant::now();
    let disconnected = || dropped.load(Ordering::Relaxed);
    wifi.wifi_mut()
        .connect()
        .map_err(|err| format!("wifi connect: {err}"))?;
    wait.wait_while(
        || Ok(!disconnected() && !wifi.is_connected()?),
        Some(timeout),
    )
    .map_err(|err| format!("wifi associate: {err}"))?;
    if disconnected() || !wifi.is_connected().unwrap_or(false) {
        let _ = wifi.disconnect();
        return Err("wifi associate failed".into());
    }
    wait.wait_while(|| Ok(!disconnected() && !wifi.is_up()?), Some(DHCP_TIMEOUT))
        .map_err(|err| format!("wifi dhcp: {err}"))?;
    if disconnected() || !wifi.is_up().unwrap_or(false) {
        let _ = wifi.disconnect();
        return Err("wifi dhcp timeout".into());
    }
    info!("Wi-Fi switch associated in {:?}", started.elapsed());
    Ok(())
}

pub fn reconnect_or_warn() {
    if let Err(err) = reconnect() {
        warn!("Wi-Fi rollback reconnect: {err}");
    }
}
