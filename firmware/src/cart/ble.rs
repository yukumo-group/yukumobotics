//! NimBLE 主机：扫描车上 HiWonder BLE 模块，经 FFE1 透传文本指令。

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use ::log::{info, warn};
use esp_idf_svc::ble::gap::{GapEvent, conn_find};
use esp_idf_svc::ble::gatt::client::GattcEvent;
use esp_idf_svc::ble::gatt::{self, AttrHandle};
use esp_idf_svc::ble::{BleAddr, BleDriver, BleUuid, ConnHandle, HostEvent};
use esp_idf_svc::hal::modem::BluetoothModem;
use esp_idf_svc::sys::*;

use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};

const SVC_UUID: BleUuid = BleUuid::uuid16(0xFFE0);
const CHR_UUID: BleUuid = BleUuid::uuid16(0xFFE1);
const CCCD_UUID: u16 = 0x2902;
const SCAN_MS: i32 = 4000;
const CONNECT_WAIT: Duration = Duration::from_secs(8);

static CMD_TX: OnceLock<Mutex<Sender<String>>> = OnceLock::new();
static DRIVER: OnceLock<&'static BleDriver<'static, ()>> = OnceLock::new();
static SYNCED: AtomicBool = AtomicBool::new(false);
static WANT_CONNECT: AtomicBool = AtomicBool::new(false);
static CONNECTING: AtomicBool = AtomicBool::new(false);
static CONNECTED: AtomicBool = AtomicBool::new(false);
static CONN: AtomicU16 = AtomicU16::new(0);
static WRITE_HANDLE: AtomicU16 = AtomicU16::new(0);
static FOUND: Mutex<Option<FoundPeer>> = Mutex::new(None);
static DISC: Mutex<DiscState> = Mutex::new(DiscState::new());
static RX_BUF: Mutex<Vec<u8>> = Mutex::new(Vec::new());

#[derive(Clone, Copy)]
struct FoundPeer {
    addr: BleAddr,
    named: bool,
}

struct DiscState {
    svc_start: AttrHandle,
    svc_end: AttrHandle,
    chr_val: AttrHandle,
    chr_end: AttrHandle,
    cccd: AttrHandle,
    svc_done: bool,
    chr_done: bool,
    dsc_done: bool,
    write_done: bool,
    write_ok: bool,
}

impl DiscState {
    const fn new() -> Self {
        Self {
            svc_start: 0,
            svc_end: 0,
            chr_val: 0,
            chr_end: 0,
            cccd: 0,
            svc_done: false,
            chr_done: false,
            dsc_done: false,
            write_done: false,
            write_ok: false,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }
}

pub fn start(modem: BluetoothModem<'static>) -> Result<(), String> {
    super::set_ble("starting", "", "");
    let driver = BleDriver::new(modem).map_err(|err| format!("ble driver: {err}"))?;
    driver
        .set_device_name("fumo")
        .map_err(|err| format!("ble name: {err}"))?;
    driver.host_subscribe(|event| match event {
        HostEvent::Sync => {
            SYNCED.store(true, Ordering::SeqCst);
            info!("cart ble: host synced");
        }
        HostEvent::Reset { reason } => {
            SYNCED.store(false, Ordering::SeqCst);
            CONNECTED.store(false, Ordering::SeqCst);
            CONNECTING.store(false, Ordering::SeqCst);
            WANT_CONNECT.store(false, Ordering::SeqCst);
            warn!("cart ble: host reset {reason}");
            super::set_ble("idle", "", "host reset");
        }
    });
    driver.gap_subscribe(|event| {
        match event {
            GapEvent::Connect {
                conn_handle,
                status,
            } => {
                if status.is_ok() {
                    CONN.store(conn_handle, Ordering::SeqCst);
                    CONNECTED.store(true, Ordering::SeqCst);
                    info!("cart ble: connected handle={conn_handle}");
                } else {
                    CONNECTED.store(false, Ordering::SeqCst);
                    warn!("cart ble: connect failed");
                    super::set_ble("disconnected", "", "connect failed");
                }
            }
            GapEvent::Disconnect { reason, .. } => {
                CONNECTED.store(false, Ordering::SeqCst);
                WRITE_HANDLE.store(0, Ordering::SeqCst);
                CONNECTING.store(false, Ordering::SeqCst);
                warn!("cart ble: disconnected {reason:?}");
                super::set_ble("idle", "", "ble disconnected");
            }
            _ => {}
        }
        0
    });
    driver.gattc_subscribe(|event| match event {
        GattcEvent::Service {
            service, status, ..
        } => {
            if let Ok(mut disc) = DISC.lock() {
                if let Some(service) = service {
                    if service.uuid == SVC_UUID {
                        disc.svc_start = service.start_handle;
                        disc.svc_end = service.end_handle;
                    }
                } else {
                    disc.svc_done = status == 0 || disc.svc_start != 0;
                }
            }
        }
        GattcEvent::Characteristic { chr, status, .. } => {
            if let Ok(mut disc) = DISC.lock() {
                if let Some(chr) = chr {
                    if chr.uuid == CHR_UUID {
                        disc.chr_val = chr.val_handle;
                    } else if disc.chr_val != 0 && disc.chr_end == 0 {
                        disc.chr_end = chr.def_handle.saturating_sub(1);
                    }
                } else {
                    if disc.chr_val != 0 && disc.chr_end == 0 {
                        disc.chr_end = disc.svc_end;
                    }
                    disc.chr_done = status == 0 || disc.chr_val != 0;
                }
            }
        }
        GattcEvent::Notify { data, .. } => {
            let mut buf = [0u8; 64];
            if let Ok(n) = data.read(&mut buf) {
                push_rx(&buf[..n]);
            }
        }
        GattcEvent::WriteComplete { status, .. } => {
            if let Ok(mut disc) = DISC.lock() {
                disc.write_done = true;
                disc.write_ok = status == 0;
            }
        }
        _ => {}
    });
    driver.start().map_err(|err| format!("ble start: {err}"))?;
    let driver = Box::leak(Box::new(driver));
    let _ = DRIVER.set(driver);

    let (tx, rx) = mpsc::channel::<String>();
    let _ = CMD_TX.set(Mutex::new(tx));
    fw_thread::spawn(ThreadConfig::new("cart-ble", 8192), move || {
        worker(rx);
    })?;
    Ok(())
}

pub fn request_connect() -> Result<(), String> {
    if CMD_TX.get().is_none() {
        return Err("ble offline".into());
    }
    if WRITE_HANDLE.load(Ordering::SeqCst) != 0 && CONNECTED.load(Ordering::SeqCst) {
        return Ok(());
    }
    if CONNECTING.load(Ordering::SeqCst) {
        return Ok(());
    }
    CONNECTING.store(true, Ordering::SeqCst);
    WANT_CONNECT.store(true, Ordering::SeqCst);
    super::set_ble("connecting", "", "");
    Ok(())
}

pub fn send_line(line: &str) -> Result<(), String> {
    if WRITE_HANDLE.load(Ordering::SeqCst) == 0 || !CONNECTED.load(Ordering::SeqCst) {
        return Err("cart ble disconnected".into());
    }
    let tx = CMD_TX
        .get()
        .ok_or_else(|| "ble offline".to_string())?
        .lock()
        .map_err(|_| "ble queue".to_string())?;
    tx.send(line.to_string())
        .map_err(|_| "ble queue closed".to_string())
}

fn worker(rx: mpsc::Receiver<String>) {
    super::set_ble("idle", "", "");
    loop {
        if !SYNCED.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(100));
            continue;
        }
        if WRITE_HANDLE.load(Ordering::SeqCst) != 0 && CONNECTED.load(Ordering::SeqCst) {
            match rx.recv_timeout(Duration::from_millis(200)) {
                Ok(line) => {
                    if let Err(err) = write_line(&line) {
                        super::set_ble("idle", "", &err);
                        WRITE_HANDLE.store(0, Ordering::SeqCst);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    if !CONNECTED.load(Ordering::SeqCst) {
                        WRITE_HANDLE.store(0, Ordering::SeqCst);
                        super::set_ble("idle", "", "ble disconnected");
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
            continue;
        }
        WRITE_HANDLE.store(0, Ordering::SeqCst);
        if WANT_CONNECT.swap(false, Ordering::SeqCst) {
            if let Err(err) = connect_cart() {
                super::set_ble("idle", "", &err);
                warn!("cart ble: {err}");
            }
            WANT_CONNECT.store(false, Ordering::SeqCst);
            CONNECTING.store(false, Ordering::SeqCst);
            drain_stop(&rx);
            continue;
        }
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(_) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn drain_stop(rx: &mpsc::Receiver<String>) {
    while rx.try_recv().is_ok() {}
}

fn connect_cart() -> Result<(), String> {
    let driver = DRIVER
        .get()
        .copied()
        .ok_or_else(|| "ble driver missing".to_string())?;
    super::set_ble("scanning", "", "");
    let peer = scan_peer()?;
    super::set_ble("connecting", "", "");
    let mut own_addr_type: u8 = 0;
    ble_error(unsafe { ble_hs_id_infer_auto(0, &mut own_addr_type) })?;
    CONNECTED.store(false, Ordering::SeqCst);
    driver
        .connect(own_addr_type, &peer.addr)
        .map_err(|err| format!("connect: {err:?}"))?;
    wait_flag(&CONNECTED, CONNECT_WAIT, "connect timeout")?;
    let conn = CONN.load(Ordering::SeqCst);
    if let Ok(desc) = conn_find(conn) {
        info!("cart ble: peer {}", desc.peer_addr());
    }
    discover(driver, conn)?;
    write_line("PING")?;
    super::set_ble("connected", "Hiwonder", "");
    info!("cart ble: uart ready");
    Ok(())
}

fn scan_peer() -> Result<FoundPeer, String> {
    if let Ok(mut found) = FOUND.lock() {
        *found = None;
    }
    let mut own_addr_type: u8 = 0;
    ble_error(unsafe { ble_hs_id_infer_auto(0, &mut own_addr_type) })?;
    let mut params: ble_gap_disc_params = unsafe { core::mem::zeroed() };
    params.set_passive(0);
    params.set_filter_duplicates(1);
    ble_error(unsafe {
        ble_gap_disc(
            own_addr_type,
            SCAN_MS,
            &params,
            Some(disc_cb),
            core::ptr::null_mut(),
        )
    })?;
    let deadline = Instant::now() + Duration::from_millis(SCAN_MS as u64 + 500);
    loop {
        if let Ok(found) = FOUND.lock() {
            if let Some(peer) = *found {
                if peer.named {
                    let _ = unsafe { ble_gap_disc_cancel() };
                    return Ok(peer);
                }
            }
        }
        if Instant::now() >= deadline {
            break;
        }
        if unsafe { ble_gap_disc_active() } == 0 {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    let _ = unsafe { ble_gap_disc_cancel() };
    FOUND
        .lock()
        .ok()
        .and_then(|found| *found)
        .ok_or_else(|| "cart ble not found".to_string())
}

unsafe extern "C" fn disc_cb(event: *mut ble_gap_event, _arg: *mut c_void) -> i32 {
    let event = unsafe { &*event };
    if event.type_ as u32 != BLE_GAP_EVENT_DISC {
        return 0;
    }
    let disc = unsafe { &event.__bindgen_anon_1.disc };
    let mut fields: ble_hs_adv_fields = unsafe { core::mem::zeroed() };
    let parsed = unsafe { ble_hs_adv_parse_fields(&mut fields, disc.data, disc.length_data) } == 0;
    let mut name = String::new();
    let mut has_ffe0 = false;
    if parsed {
        if !fields.name.is_null() && fields.name_len > 0 {
            let bytes =
                unsafe { std::slice::from_raw_parts(fields.name, fields.name_len as usize) };
            name = String::from_utf8_lossy(bytes).into_owned();
        }
        has_ffe0 = adv_has_ffe0(&fields);
    }
    let named = name_matches(&name);
    if !named && !has_ffe0 {
        return 0;
    }
    if let Ok(mut found) = FOUND.lock() {
        let replace = match *found {
            None => true,
            Some(prev) => named && !prev.named,
        };
        if replace {
            *found = Some(FoundPeer {
                addr: BleAddr::from(disc.addr),
                named,
            });
            info!("cart ble: saw {name} ffe0={has_ffe0}");
        }
    }
    0
}

fn adv_has_ffe0(fields: &ble_hs_adv_fields) -> bool {
    if fields.uuids16.is_null() || fields.num_uuids16 == 0 {
        return false;
    }
    let uuids = unsafe { std::slice::from_raw_parts(fields.uuids16, fields.num_uuids16 as usize) };
    uuids.iter().any(|uuid| uuid.value == 0xFFE0)
}

fn name_matches(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("hiwonder") || lower.contains("bt24") || lower == "hiwonder"
}

fn discover(driver: &BleDriver<'static, ()>, conn: ConnHandle) -> Result<(), String> {
    if let Ok(mut disc) = DISC.lock() {
        disc.reset();
    }
    driver
        .discover_services(conn)
        .map_err(|err| format!("disc svc: {err:?}"))?;
    wait_disc(|d| d.svc_done, "service timeout")?;
    let (start, end) = {
        let disc = DISC.lock().map_err(|_| "disc lock".to_string())?;
        if disc.svc_start == 0 {
            return Err("FFE0 missing".into());
        }
        (disc.svc_start, disc.svc_end)
    };
    driver
        .discover_characteristics(conn, start, end)
        .map_err(|err| format!("disc chr: {err:?}"))?;
    wait_disc(|d| d.chr_done, "characteristic timeout")?;
    let (val, chr_end) = {
        let disc = DISC.lock().map_err(|_| "disc lock".to_string())?;
        if disc.chr_val == 0 {
            return Err("FFE1 missing".into());
        }
        (disc.chr_val, disc.chr_end.max(disc.chr_val + 1))
    };
    discover_cccd(conn, val, chr_end)?;
    let cccd = DISC
        .lock()
        .ok()
        .map(|d| if d.cccd != 0 { d.cccd } else { val + 1 })
        .unwrap_or(val + 1);
    driver
        .write(conn, cccd, &[0x01, 0x00])
        .map_err(|err| format!("cccd: {err:?}"))?;
    wait_disc(|d| d.write_done, "cccd timeout")?;
    WRITE_HANDLE.store(val, Ordering::SeqCst);
    let _ = gatt::set_preferred_mtu(64);
    Ok(())
}

fn discover_cccd(conn: ConnHandle, start: AttrHandle, end: AttrHandle) -> Result<(), String> {
    if start >= end {
        return Ok(());
    }
    if let Ok(mut disc) = DISC.lock() {
        disc.dsc_done = false;
        disc.cccd = 0;
    }
    ble_error(unsafe {
        ble_gattc_disc_all_dscs(conn, start, end, Some(dsc_cb), core::ptr::null_mut())
    })?;
    wait_disc(|d| d.dsc_done, "descriptor timeout")
}

unsafe extern "C" fn dsc_cb(
    _conn_handle: u16,
    error: *const ble_gatt_error,
    _chr_val_handle: u16,
    dsc: *const ble_gatt_dsc,
    _arg: *mut c_void,
) -> i32 {
    let status = if error.is_null() {
        0
    } else {
        unsafe { (*error).status }
    };
    if let Ok(mut state) = DISC.lock() {
        if dsc.is_null() {
            state.dsc_done = true;
        } else {
            let dsc = unsafe { &*dsc };
            if dsc_uuid16(&dsc.uuid) == Some(CCCD_UUID) {
                state.cccd = dsc.handle;
            }
        }
        if status != 0 && dsc.is_null() {
            state.dsc_done = true;
        }
    }
    0
}

fn write_line(line: &str) -> Result<(), String> {
    let driver = DRIVER
        .get()
        .copied()
        .ok_or_else(|| "ble driver missing".to_string())?;
    let conn = CONN.load(Ordering::SeqCst);
    let handle = WRITE_HANDLE.load(Ordering::SeqCst);
    if handle == 0 || !CONNECTED.load(Ordering::SeqCst) {
        return Err("cart ble disconnected".into());
    }
    let mut payload = line.as_bytes().to_vec();
    if !payload.ends_with(b"\n") {
        payload.push(b'\n');
    }
    driver
        .write_cmd(conn, handle, &payload)
        .map_err(|err| format!("write: {err:?}"))
}

fn push_rx(bytes: &[u8]) {
    let mut done = Vec::new();
    if let Ok(mut buf) = RX_BUF.lock() {
        buf.extend_from_slice(bytes);
        while let Some(pos) = buf.iter().position(|b| *b == b'\n' || *b == b'\r') {
            let line: Vec<u8> = buf.drain(..=pos).collect();
            let text = String::from_utf8_lossy(&line).trim().to_string();
            if !text.is_empty() {
                done.push(text);
            }
        }
        if buf.len() > 128 {
            buf.clear();
        }
    }
    for line in done {
        info!("cart ble rx: {line}");
        super::set_reply(&line);
    }
}

fn wait_flag(flag: &AtomicBool, timeout: Duration, err: &str) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if flag.load(Ordering::SeqCst) {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(20));
    }
    Err(err.into())
}

fn wait_disc(pred: fn(&DiscState) -> bool, err: &str) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(disc) = DISC.lock() {
            if pred(&disc) {
                return Ok(());
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    Err(err.into())
}

fn dsc_uuid16(uuid: &ble_uuid_any_t) -> Option<u16> {
    unsafe {
        if uuid.u.type_ as u32 == BLE_UUID_TYPE_16 {
            Some(uuid.u16_.value)
        } else {
            None
        }
    }
}

fn ble_error(rc: i32) -> Result<(), String> {
    if rc == 0 {
        Ok(())
    } else {
        Err(format!("ble rc={rc}"))
    }
}
