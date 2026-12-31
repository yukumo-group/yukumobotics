//! 网页改 Wi-Fi 后试连。失败时由调用方回滚密钥并再连回旧网络。
//! 配网期间保持 SoftAP，扫描和切 STA 都走同一把锁。

use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use esp_idf_svc::eventloop::{EspSystemEventLoop, Wait};
use esp_idf_svc::netif::IpEvent;
use esp_idf_svc::wifi::{AuthMethod, BlockingWifi, EspWifi, WifiEvent};
use log::{info, warn};

use super::secrets;
use super::wifi::{apply_config, apply_mode};

static SOFTAP: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, serde::Serialize)]
pub struct ScanAp {
    pub ssid: String,
    pub rssi: i8,
    pub open: bool,
}

static WIFI: OnceLock<Mutex<BlockingWifi<EspWifi<'static>>>> = OnceLock::new();
static SYS_LOOP: OnceLock<EspSystemEventLoop> = OnceLock::new();

const DHCP_TIMEOUT: Duration = Duration::from_secs(15);
const ATTEMPTS: u32 = 3;

pub fn hold(wifi: BlockingWifi<EspWifi<'static>>, sys_loop: EspSystemEventLoop) {
    let _ = WIFI.set(Mutex::new(wifi));
    let _ = SYS_LOOP.set(sys_loop);
}

pub fn reconnect() -> Result<(), String> {
    connect_sta(&secrets::wifi_ssid(), &secrets::wifi_pass()).map(|_| ())
}

pub fn connect_sta(ssid: &str, pass: &str) -> Result<String, String> {
    let sys_loop = sys_loop()?;
    let mut slot = wifi_lock()?;
    info!("Wi-Fi switching to {ssid}");
    let old = secrets::snapshot();
    let mut next = old.clone();
    next.wifi_ssid = ssid.to_string();
    next.wifi_pass = pass.to_string();
    secrets::replace_ram(next);
    let mut last = "wifi connect failed".to_string();
    for attempt in 1..=ATTEMPTS {
        let _ = slot.disconnect();
        apply_mode(&mut slot, None, SOFTAP.load(Ordering::SeqCst))?;
        let _ = slot.start();
        match try_connect(&mut slot, sys_loop) {
            Ok(()) => {
                info!("Wi-Fi switch ok on attempt {attempt}");
                return sta_ip_locked(&slot).ok_or_else(|| "STA IP missing".to_string());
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
    secrets::replace_ram(old);
    let _ = apply_mode(&mut slot, None, SOFTAP.load(Ordering::SeqCst));
    let _ = slot.start();
    if !secrets::wifi_ssid().is_empty() {
        let _ = try_connect(&mut slot, sys_loop);
    }
    Err(last)
}

pub fn start_softap() -> Result<(), String> {
    let mut slot = wifi_lock()?;
    let channel = slot
        .wifi()
        .get_ap_info()
        .ok()
        .map(|ap| ap.channel)
        .filter(|ch| (1..=14).contains(ch));
    apply_mode(&mut slot, channel, true)?;
    slot.start().map_err(|err| format!("wifi start: {err}"))?;
    SOFTAP.store(true, Ordering::SeqCst);
    let deadline = Instant::now() + Duration::from_secs(5);
    while ap_ip_locked(&slot).is_none() {
        if Instant::now() >= deadline {
            return Err("SoftAP IP missing".into());
        }
        thread::sleep(Duration::from_millis(50));
    }
    if let Some(ip) = ap_ip_locked(&slot) {
        info!("SoftAP IP {ip}");
    }
    Ok(())
}

pub fn stop_softap() -> Result<(), String> {
    let mut slot = wifi_lock()?;
    SOFTAP.store(false, Ordering::SeqCst);
    if secrets::wifi_ssid().is_empty() {
        return Ok(());
    }
    apply_config(&mut slot, None)?;
    slot.start().map_err(|err| format!("wifi start: {err}"))?;
    if !slot.is_connected().unwrap_or(false) {
        let sys_loop = sys_loop()?;
        try_connect(&mut slot, sys_loop)?;
    }
    Ok(())
}

pub fn scan_aps() -> Result<Vec<ScanAp>, String> {
    let mut slot = wifi_lock()?;
    let found = slot.scan().map_err(|err| format!("wifi scan: {err}"))?;
    let mut out = Vec::new();
    for ap in found {
        let ssid = ap.ssid.to_string();
        if ssid.is_empty() {
            continue;
        }
        if out.iter().any(|seen: &ScanAp| seen.ssid == ssid) {
            continue;
        }
        out.push(ScanAp {
            ssid,
            rssi: ap.signal_strength,
            open: matches!(ap.auth_method, None | Some(AuthMethod::None)),
        });
    }
    out.sort_by(|a, b| b.rssi.cmp(&a.rssi));
    Ok(out)
}

pub fn sta_ip() -> Option<String> {
    let slot = WIFI.get()?.lock().ok()?;
    sta_ip_locked(&slot)
}

pub fn ap_ip() -> Option<String> {
    let slot = WIFI.get()?.lock().ok()?;
    ap_ip_locked(&slot)
}

fn ap_ip_locked(wifi: &BlockingWifi<EspWifi<'static>>) -> Option<String> {
    let info = wifi.wifi().ap_netif().get_ip_info().ok()?;
    let ip = info.ip;
    if ip == Ipv4Addr::UNSPECIFIED {
        None
    } else {
        Some(ip.to_string())
    }
}

fn sta_ip_locked(wifi: &BlockingWifi<EspWifi<'static>>) -> Option<String> {
    if !wifi.is_connected().unwrap_or(false) {
        return None;
    }
    let info = wifi.wifi().sta_netif().get_ip_info().ok()?;
    if info.ip == Ipv4Addr::UNSPECIFIED {
        None
    } else {
        Some(info.ip.to_string())
    }
}

fn wifi_lock() -> Result<std::sync::MutexGuard<'static, BlockingWifi<EspWifi<'static>>>, String> {
    WIFI.get()
        .ok_or_else(|| "wifi missing".to_string())?
        .lock()
        .map_err(|_| "wifi lock".to_string())
}

fn sys_loop() -> Result<&'static EspSystemEventLoop, String> {
    SYS_LOOP
        .get()
        .ok_or_else(|| "wifi loop missing".to_string())
}

fn retry_delay() -> Duration {
    Duration::from_millis(crate::settings::WIFI.get().retry_delay_ms as u64)
}

fn try_connect(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    sys_loop: &EspSystemEventLoop,
) -> Result<(), String> {
    let timeout = Duration::from_millis(crate::settings::WIFI.get().connect_timeout_ms as u64);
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
    wait.wait_while(
        || Ok(!disconnected() && sta_ip_locked(wifi).is_none()),
        Some(DHCP_TIMEOUT),
    )
    .map_err(|err| format!("wifi dhcp: {err}"))?;
    if disconnected() || sta_ip_locked(wifi).is_none() {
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
