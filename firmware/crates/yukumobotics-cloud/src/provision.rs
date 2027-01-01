//! SoftAP 离线模式与配网状态。无 STA 时保持热点；连上家庭网后短暂保留再关闭。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use log::{info, warn};
use serde::Serialize;

use super::dns;
use super::identity;
use super::mdns;
use super::secrets;
use super::wifi_switch;

const AP_HOLD: Duration = Duration::from_secs(15);
const AP_HOLD_ONLINE: Duration = Duration::from_secs(600);
const AP_CLOSE_MIN: Duration = Duration::from_secs(8);

static PORTAL: AtomicBool = AtomicBool::new(false);
static REQUEST: AtomicBool = AtomicBool::new(false);
static CLOSE: AtomicBool = AtomicBool::new(false);
static STARTED_ONLINE: AtomicBool = AtomicBool::new(false);
static PROVISIONED: AtomicBool = AtomicBool::new(false);
static STATE: OnceLock<Mutex<Status>> = OnceLock::new();

#[derive(Clone, Debug, Serialize)]
pub struct Status {
    pub portal: bool,
    pub phase: String,
    pub ap_ssid: String,
    pub hostname: String,
    pub local_name: String,
    pub sta_ssid: String,
    pub ip: String,
    pub error: String,
    pub provisioned: bool,
}

fn state() -> &'static Mutex<Status> {
    STATE.get_or_init(|| Mutex::new(blank_status()))
}

fn blank_status() -> Status {
    let id = identity::get();
    Status {
        portal: false,
        phase: "idle".into(),
        ap_ssid: id.ap_ssid.clone(),
        hostname: id.hostname.clone(),
        local_name: id.local_name(),
        sta_ssid: secrets::wifi_ssid(),
        ip: String::new(),
        error: String::new(),
        provisioned: false,
    }
}

pub fn snapshot() -> Status {
    let mut status = state()
        .lock()
        .ok()
        .map(|slot| slot.clone())
        .unwrap_or_else(blank_status);
    status.portal = PORTAL.load(Ordering::SeqCst);
    status.provisioned = PROVISIONED.load(Ordering::SeqCst);
    status.sta_ssid = secrets::wifi_ssid();
    if let Some(ip) = wifi_switch::sta_ip() {
        status.ip = ip;
        if status.phase != "connecting" && status.phase != "failed" {
            status.phase = if status.portal && !status.provisioned {
                "portal".into()
            } else {
                "ready".into()
            };
        }
    } else if status.portal && status.phase != "connecting" && status.phase != "failed" {
        status.phase = "portal".into();
        status.ip.clear();
    }
    status
}

pub fn portal_active() -> bool {
    PORTAL.load(Ordering::SeqCst)
}

pub fn request_portal() {
    REQUEST.store(true, Ordering::SeqCst);
}

pub fn request_close() {
    CLOSE.store(true, Ordering::SeqCst);
}

pub fn start_portal() -> Result<(), String> {
    wifi_switch::start_softap()?;
    let ip = wifi_switch::ap_ip().unwrap_or_else(|| "192.168.4.1".into());
    let octets = parse_ip(&ip).unwrap_or([192, 168, 4, 1]);
    dns::start(octets)?;
    PORTAL.store(true, Ordering::SeqCst);
    CLOSE.store(false, Ordering::SeqCst);
    PROVISIONED.store(false, Ordering::SeqCst);
    STARTED_ONLINE.store(wifi_switch::sta_ip().is_some(), Ordering::SeqCst);
    if let Ok(mut slot) = state().lock() {
        slot.portal = true;
        slot.provisioned = false;
        slot.phase = "portal".into();
        slot.error.clear();
        slot.ip = wifi_switch::sta_ip().unwrap_or_default();
    }
    let id = identity::get();
    info!("SoftAP SSID: {} (open)", id.ap_ssid);
    info!("Offline UI: http://{ip}/");
    info!("Provisioning page: http://{ip}/setup");
    Ok(())
}

pub fn stop_portal() {
    dns::stop();
    if let Err(err) = wifi_switch::stop_softap() {
        warn!("SoftAP stop: {err}");
    }
    PORTAL.store(false, Ordering::SeqCst);
    PROVISIONED.store(false, Ordering::SeqCst);
    if let Ok(mut slot) = state().lock() {
        slot.portal = false;
        slot.provisioned = false;
        if wifi_switch::sta_ip().is_some() {
            slot.phase = "ready".into();
        }
    }
    info!("SoftAP closed");
}

pub fn scan() -> Result<Vec<wifi_switch::ScanAp>, String> {
    wifi_switch::scan_aps()
}

pub fn submit(ssid: &str, pass: &str) -> Result<(), String> {
    let ssid = ssid.trim();
    if ssid.is_empty() {
        return Err("SSID empty".into());
    }
    if ssid.len() > 32 {
        return Err("SSID longer than 32 bytes".into());
    }
    if pass.len() > 64 {
        return Err("WIFI_PASS longer than 64 bytes".into());
    }
    if let Ok(mut slot) = state().lock() {
        slot.phase = "connecting".into();
        slot.error.clear();
        slot.sta_ssid = ssid.to_string();
    }
    let ssid = ssid.to_string();
    let pass = pass.to_string();
    thread::Builder::new()
        .name("wifi-provision".into())
        .stack_size(8192)
        .spawn(move || match wifi_switch::connect_sta(&ssid, &pass) {
            Ok(ip) => {
                if let Err(err) = secrets::persist_wifi(&ssid, &pass) {
                    warn!("Wi-Fi NVS save: {err}");
                }
                if let Ok(parsed) = ip.parse() {
                    let _ = mdns::start(parsed);
                }
                if let Ok(mut slot) = state().lock() {
                    slot.phase = "ready".into();
                    slot.ip = ip;
                    slot.error.clear();
                    slot.sta_ssid = ssid;
                    slot.provisioned = true;
                }
                PROVISIONED.store(true, Ordering::SeqCst);
                info!("Provisioning joined LAN");
            }
            Err(err) => {
                warn!("Provisioning failed: {err}");
                if let Ok(mut slot) = state().lock() {
                    slot.phase = "failed".into();
                    slot.error = err;
                }
            }
        })
        .map_err(|err| format!("provision thread: {err}"))?;
    Ok(())
}

pub fn wait_until_online() {
    let mut ready_at: Option<Instant> = None;
    let mut saw_provisioned = false;
    let mut last_sta_ip = String::new();
    loop {
        let sta_ip = wifi_switch::sta_ip();
        if let Some(ip) = sta_ip.as_deref() {
            if ip != last_sta_ip {
                if let Ok(parsed) = ip.parse() {
                    let _ = mdns::start(parsed);
                }
                last_sta_ip = ip.to_string();
            }
        } else {
            last_sta_ip.clear();
            if !portal_active() {
                if let Err(err) = start_portal() {
                    warn!("SoftAP start: {err}");
                }
            }
        }
        if REQUEST.swap(false, Ordering::SeqCst) && !portal_active() {
            if let Err(err) = start_portal() {
                warn!("SoftAP start: {err}");
            }
        }
        if portal_active() {
            let online = sta_ip.is_some();
            let provisioned = PROVISIONED.load(Ordering::SeqCst);
            if provisioned && !saw_provisioned {
                ready_at = Some(Instant::now());
                saw_provisioned = true;
            }
            if online {
                let since = *ready_at.get_or_insert_with(Instant::now);
                let provisioned = PROVISIONED.load(Ordering::SeqCst);
                let started_online = STARTED_ONLINE.load(Ordering::SeqCst);
                let close_requested =
                    CLOSE.load(Ordering::SeqCst) && provisioned && since.elapsed() >= AP_CLOSE_MIN;
                // 离线热点在 STA 恢复后关闭；已联网时手动打开的热点走更长超时。
                let hold = if started_online && !provisioned {
                    AP_HOLD_ONLINE
                } else {
                    AP_HOLD
                };
                if close_requested || since.elapsed() >= hold {
                    stop_portal();
                    ready_at = None;
                    saw_provisioned = false;
                }
            } else {
                ready_at = None;
            }
        } else {
            saw_provisioned = false;
            ready_at = None;
        }
        thread::sleep(Duration::from_millis(250));
    }
}

pub fn spawn_supervisor() -> Result<(), String> {
    thread::Builder::new()
        .name("wifi-portal".into())
        .stack_size(8192)
        .spawn(wait_until_online)
        .map(|_| ())
        .map_err(|err| format!("portal supervisor: {err}"))
}

fn parse_ip(ip: &str) -> Option<[u8; 4]> {
    let mut parts = [0u8; 4];
    for (slot, piece) in parts.iter_mut().zip(ip.split('.')) {
        *slot = piece.parse().ok()?;
    }
    Some(parts)
}
