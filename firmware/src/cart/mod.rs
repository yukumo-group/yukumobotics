//! 履带车 BLE 链路和局域网主页面。

mod ble;
mod page;
mod web;

use std::sync::{Mutex, OnceLock};

use serde::Serialize;

pub use page::PAGE as CART_PAGE;
pub use web::attach;

static STATUS: OnceLock<Mutex<CartStatus>> = OnceLock::new();

#[derive(Clone, Serialize)]
pub struct CartStatus {
    pub ble: String,
    pub name: String,
    pub last_reply: String,
    pub error: String,
}

impl CartStatus {
    fn new() -> Self {
        Self {
            ble: "idle".into(),
            name: String::new(),
            last_reply: String::new(),
            error: String::new(),
        }
    }
}

fn status_lock() -> &'static Mutex<CartStatus> {
    STATUS.get_or_init(|| Mutex::new(CartStatus::new()))
}

pub fn snapshot() -> CartStatus {
    status_lock()
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_else(|_| CartStatus::new())
}

pub(crate) fn set_ble(ble: &str, name: &str, error: &str) {
    if let Ok(mut guard) = status_lock().lock() {
        guard.ble = ble.into();
        if !name.is_empty() {
            guard.name = name.into();
        }
        guard.error = error.into();
    }
}

pub(crate) fn set_reply(reply: &str) {
    if let Ok(mut guard) = status_lock().lock() {
        guard.last_reply = reply.into();
    }
}

pub fn start(modem: esp_idf_svc::hal::modem::BluetoothModem<'static>) -> Result<(), String> {
    ble::start(modem)
}

pub fn request_connect() -> Result<(), String> {
    ble::request_connect()
}

pub fn send_line(line: &str) -> Result<(), String> {
    ble::send_line(line)
}

pub fn format_command(value: &serde_json::Value) -> Result<String, String> {
    let cmd = value
        .get("cmd")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "missing cmd".to_string())?
        .trim()
        .to_ascii_uppercase();
    match cmd.as_str() {
        "PING" | "STOP" | "S" | "HALT" | "F" | "B" | "L" | "R" | "SCAN" | "PINS" => Ok(cmd),
        "MOTOR" => {
            let left = json_i64(value, "left")?;
            let right = json_i64(value, "right")?;
            if !(-100..=100).contains(&left) || !(-100..=100).contains(&right) {
                return Err("motor range".into());
            }
            Ok(format!("MOTOR {left} {right}"))
        }
        "RGB" => {
            let r = json_u8(value, "r")?;
            let g = json_u8(value, "g")?;
            let b = json_u8(value, "b")?;
            Ok(format!("RGB {r} {g} {b}"))
        }
        "BEEP" => {
            let freq = json_i64(value, "freq")?;
            let ms = json_i64(value, "ms")?;
            if !(0..=8000).contains(&freq) || !(0..=5000).contains(&ms) {
                return Err("beep range".into());
            }
            Ok(format!("BEEP {freq} {ms}"))
        }
        "SPEED" => {
            let speed = json_i64(value, "speed")?;
            if !(0..=100).contains(&speed) {
                return Err("speed range".into());
            }
            Ok(format!("SPEED {speed}"))
        }
        "I2CR" => {
            let addr = json_i64(value, "addr")?;
            let reg = json_i64(value, "reg")?;
            let len = json_i64(value, "len")?;
            if !(1..=126).contains(&addr) || !(0..=255).contains(&reg) || !(1..=8).contains(&len) {
                return Err("i2cr range".into());
            }
            Ok(format!("I2CR {addr} {reg} {len}"))
        }
        "I2CW" => {
            let addr = json_i64(value, "addr")?;
            let reg = json_i64(value, "reg")?;
            if !(1..=126).contains(&addr) || !(0..=255).contains(&reg) {
                return Err("i2cw range".into());
            }
            let data = value
                .get("data")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "missing data".to_string())?;
            if data.is_empty() || data.len() > 8 {
                return Err("i2cw range".into());
            }
            let mut line = format!("I2CW {addr} {reg}");
            for item in data {
                let n = item.as_i64().ok_or_else(|| "i2cw range".to_string())?;
                if !(-128..=255).contains(&n) {
                    return Err("i2cw range".into());
                }
                line.push(' ');
                line.push_str(&n.to_string());
            }
            Ok(line)
        }
        _ => Err("unknown cmd".into()),
    }
}

fn json_i64(value: &serde_json::Value, key: &str) -> Result<i64, String> {
    value
        .get(key)
        .and_then(|v| v.as_i64())
        .ok_or_else(|| format!("missing {key}"))
}

fn json_u8(value: &serde_json::Value, key: &str) -> Result<u8, String> {
    let n = json_i64(value, key)?;
    if !(0..=255).contains(&n) {
        return Err(format!("{key} range"));
    }
    Ok(n as u8)
}
