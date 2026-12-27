use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

fn main() {
    let component_files = [
        "components/micro_wake_word/CMakeLists.txt",
        "components/micro_wake_word/mww.cpp",
        "components/micro_wake_word/include/mww.h",
        "components/aquestalk10/CMakeLists.txt",
        "components/aquestalk10/shim.h",
        "components/aquestalk10/include/aqtk10.h",
        "components/aquestalk10/gen_image_esp.py",
    ];
    for path in component_files {
        println!("cargo:rerun-if-changed={path}");
    }
    println!("cargo:rerun-if-changed=sdkconfig.defaults");
    println!("cargo:rustc-check-cfg=cfg(esp_idf_bt_nimble_enabled)");
    println!("cargo:rerun-if-changed=config.toml");
    println!("cargo:rerun-if-changed=.env");
    println!("cargo:rerun-if-changed=../.env");

    // esp-idf-sys 0.39 只跟踪 sdkconfig.defaults。本地 C/C++ 组件更新后，
    // 先抬高该文件时间戳，下一次 cargo 才会重编 ESP-IDF 组件。
    if component_newer_than_sdkconfig(&component_files) {
        let now = filetime_now();
        let _ = fs::File::open("sdkconfig.defaults").and_then(|file| file.set_modified(now));
    }

    embed_dotenv();
    emit_config();
    embuild::espidf::sysenv::output();
    emit_nimble_gatt_client_cfg();
}

/// ESP-IDF 5.3 的 NimBLE 在打开 Central 后就会编译 GATT client，但不再导出
/// `CONFIG_BT_NIMBLE_GATT_CLIENT`。`esp-idf-svc` 0.54 仍用这个 cfg 打开客户端 API。
fn emit_nimble_gatt_client_cfg() {
    let defaults = fs::read_to_string("sdkconfig.defaults").unwrap_or_default();
    if defaults
        .lines()
        .any(|line| line.trim() == "CONFIG_BT_NIMBLE_ENABLED=y")
    {
        println!("cargo:rustc-cfg=esp_idf_bt_nimble_gatt_client");
        println!("cargo:rustc-check-cfg=cfg(esp_idf_bt_nimble_gatt_client)");
    }
}

fn emit_config() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let text = fs::read_to_string(manifest.join("config.toml")).expect("read firmware/config.toml");
    let value: toml::Value = text.parse().expect("parse firmware/config.toml");
    let table = value.as_table().expect("config.toml root must be a table");
    let comments = parse_comments(&text);
    let mut out = String::from("// @generated from firmware/config.toml. Do not edit.\n");
    emit_table(&mut out, table, "", &comments);
    emit_servos(&mut out, &value, &comments);
    let dest = PathBuf::from(env::var("OUT_DIR").unwrap()).join("config_gen.rs");
    fs::write(dest, out).expect("write generated config");
}

fn emit_table(
    out: &mut String,
    table: &toml::map::Map<String, toml::Value>,
    path: &str,
    comments: &std::collections::BTreeMap<String, Vec<String>>,
) {
    for (key, value) in table {
        let child = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        match value {
            toml::Value::Table(inner) => {
                emit_comments(out, &child, comments.get(&child));
                out.push_str(&format!("pub mod {key} {{\n"));
                emit_table(out, inner, &child, comments);
                out.push_str("}\n");
            }
            toml::Value::Array(items) if items.iter().all(toml::Value::is_table) => {}
            _ => emit_const(out, key, &child, value, comments),
        }
    }
}

fn emit_comments(out: &mut String, path: &str, comments: Option<&Vec<String>>) {
    let Some(comments) = comments else {
        panic!("config.toml entry is missing a comment: {path}");
    };
    if comments.is_empty() {
        panic!("config.toml entry is missing a comment: {path}");
    }
    for comment in comments {
        out.push_str(&format!("/// {comment}\n"));
    }
}

fn parse_comments(text: &str) -> std::collections::BTreeMap<String, Vec<String>> {
    let mut comments = std::collections::BTreeMap::new();
    let mut pending = Vec::new();
    let mut table = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            pending.clear();
            continue;
        }
        if let Some(comment) = line.strip_prefix('#') {
            pending.push(comment.trim().to_string());
            continue;
        }
        if let Some(section) = parse_section(line) {
            table = section;
            comments.insert(table.clone(), std::mem::take(&mut pending));
            continue;
        }
        let Some((key, _)) = line.split_once('=') else {
            pending.clear();
            continue;
        };
        let key = key.trim();
        let path = if table.is_empty() {
            key.to_string()
        } else {
            format!("{table}.{key}")
        };
        comments.insert(path, std::mem::take(&mut pending));
    }
    comments
}

fn emit_const(
    out: &mut String,
    key: &str,
    path: &str,
    value: &toml::Value,
    comments: &std::collections::BTreeMap<String, Vec<String>>,
) {
    emit_comments(out, path, comments.get(path));
    let name = key.to_ascii_uppercase();
    match value {
        toml::Value::String(text) => {
            out.push_str(&format!(
                "pub const {name}: &str = {};\n",
                rust_string(text)
            ));
        }
        toml::Value::Boolean(flag) => {
            out.push_str(&format!("pub const {name}: bool = {flag};\n"));
        }
        toml::Value::Float(number) => {
            out.push_str(&format!("pub const {name}: f32 = {number}_f32;\n"));
        }
        toml::Value::Integer(number) => {
            let ty = int_type(path, *number);
            out.push_str(&format!("pub const {name}: {ty} = {number};\n"));
        }
        toml::Value::Array(items) => {
            let nums: Vec<i64> = items
                .iter()
                .map(|item| item.as_integer().expect("config array must be integers"))
                .collect();
            let ty = if path.ends_with("notes") { "u32" } else { "u8" };
            let body = nums
                .iter()
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!(
                "pub const {name}: [{ty}; {}] = [{body}];\n",
                nums.len()
            ));
        }
        other => panic!("unsupported config value at {path}: {other}"),
    }
}

fn int_type(path: &str, number: i64) -> &'static str {
    if number < 0 {
        return "i32";
    }
    if path.starts_with("pins.")
        || path.ends_with(".addr")
        || path.ends_with("probability_cutoff")
        || path.ends_with("touch_threshold")
        || path.ends_with("release_threshold")
        || path.ends_with("led_saturation")
        || path.ends_with("channel_count")
        || path.ends_with("breathe_min")
        || path.ends_with("breathe_max")
    {
        return "u8";
    }
    if path.ends_with("_blocks")
        || path.ends_with("_samples")
        || path.ends_with("_bytes")
        || path.ends_with("_seconds")
        || path.ends_with("sliding_window")
        || path.ends_with("buffer_size")
        || path.ends_with("task_stack")
        || path.ends_with("connect_thread_stack")
        || path.ends_with("dialog_stack")
        || path.ends_with("capture.stack")
        || path.ends_with("frame_queue")
        || path.ends_with("frame_samples")
        || path.ends_with("max_ws_chunk")
        || path.ends_with("max_ws_frame")
        || path.ends_with("body_preview_bytes")
        || path.ends_with("note_duration_ms")
        || path.ends_with("window_frames")
        || path.ends_with("log_every_windows")
        || path.ends_with("noise_floor")
        || path.ends_with("loud_level")
        || path.ends_with("max_brightness")
        || path.ends_with("drain_samples")
    {
        return "usize";
    }
    if path.ends_with("led_hue")
        || path.ends_with("sample_rate_hz")
        || path.ends_with("calib_samples")
        || path.ends_with("max_angle_deg")
        || path.ends_with("i2c_baud_khz")
    {
        return "u16";
    }
    if path.ends_with("amplitude") || path.ends_with("playback_gain") || path.ends_with("step_us") {
        return "i32";
    }
    "u32"
}

fn rust_string(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn parse_section(line: &str) -> Option<String> {
    if let Some(section) = line.strip_prefix("[[").and_then(|s| s.strip_suffix("]]")) {
        return Some(section.trim().to_string());
    }
    line.strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .map(|section| section.trim().to_string())
}

fn emit_servos(
    out: &mut String,
    value: &toml::Value,
    comments: &std::collections::BTreeMap<String, Vec<String>>,
) {
    let Some(items) = value.get("servo").and_then(toml::Value::as_array) else {
        panic!("config.toml missing [[servo]] list");
    };
    if items.is_empty() || items.len() > 16 {
        panic!("config.toml [[servo]] count must be 1..=16");
    }
    emit_comments(out, "servo", comments.get("servo"));
    out.push_str("pub mod servo {\n");
    out.push_str(&format!("pub const COUNT: usize = {};\n", items.len()));
    emit_servo_u8(out, items, "channel", comments);
    emit_servo_u32(out, items, "min_us", comments);
    emit_servo_u32(out, items, "max_us", comments);
    emit_servo_u32(out, items, "mid_us", comments);
    emit_servo_str(out, items, "name", comments);
    emit_servo_str(out, items, "description", comments);
    out.push_str("}\n");
}

fn emit_servo_u8(
    out: &mut String,
    items: &[toml::Value],
    key: &str,
    comments: &std::collections::BTreeMap<String, Vec<String>>,
) {
    emit_comments(
        out,
        &format!("servo.{key}"),
        comments.get(&format!("servo.{key}")),
    );
    let body = items
        .iter()
        .map(|item| {
            item.get(key)
                .and_then(toml::Value::as_integer)
                .unwrap_or_else(|| panic!("servo.{key} missing"))
                .to_string()
        })
        .collect::<Vec<_>>()
        .join(", ");
    out.push_str(&format!(
        "pub const {}: [u8; {}] = [{body}];\n",
        key.to_ascii_uppercase(),
        items.len()
    ));
}

fn emit_servo_u32(
    out: &mut String,
    items: &[toml::Value],
    key: &str,
    comments: &std::collections::BTreeMap<String, Vec<String>>,
) {
    emit_comments(
        out,
        &format!("servo.{key}"),
        comments.get(&format!("servo.{key}")),
    );
    let body = items
        .iter()
        .map(|item| {
            item.get(key)
                .and_then(toml::Value::as_integer)
                .unwrap_or_else(|| panic!("servo.{key} missing"))
                .to_string()
        })
        .collect::<Vec<_>>()
        .join(", ");
    out.push_str(&format!(
        "pub const {}: [u32; {}] = [{body}];\n",
        key.to_ascii_uppercase(),
        items.len()
    ));
}

fn emit_servo_str(
    out: &mut String,
    items: &[toml::Value],
    key: &str,
    comments: &std::collections::BTreeMap<String, Vec<String>>,
) {
    emit_comments(
        out,
        &format!("servo.{key}"),
        comments.get(&format!("servo.{key}")),
    );
    let body = items
        .iter()
        .map(|item| {
            let text = item
                .get(key)
                .and_then(toml::Value::as_str)
                .unwrap_or_else(|| panic!("servo.{key} missing"));
            rust_string(text)
        })
        .collect::<Vec<_>>()
        .join(", ");
    out.push_str(&format!(
        "pub const {}: [&str; {}] = [{body}];\n",
        key.to_ascii_uppercase(),
        items.len()
    ));
}

fn embed_dotenv() {
    let mut values = std::collections::BTreeMap::new();
    for path in dotenv_paths() {
        if let Ok(text) = fs::read_to_string(&path) {
            parse_dotenv(&text, &mut values);
        }
    }

    emit_secret(
        "VOICE_API_KEY",
        values
            .get("VOICE_API_KEY")
            .map(String::as_str)
            .unwrap_or(""),
    );
    emit_secret(
        "DEEPSEEK_API_KEY",
        values
            .get("DEEPSEEK_API_KEY")
            .map(String::as_str)
            .unwrap_or(""),
    );
    emit_secret(
        "WIFI_SSID",
        values.get("WIFI_SSID").map(String::as_str).unwrap_or(""),
    );
    emit_secret(
        "WIFI_PASS",
        values.get("WIFI_PASS").map(String::as_str).unwrap_or(""),
    );
    emit_secret(
        "AQTK10_DEV_KEY",
        values
            .get("AQTK10_DEV_KEY")
            .map(String::as_str)
            .unwrap_or(""),
    );
    if values
        .get("VOICE_API_KEY")
        .map(String::as_str)
        .unwrap_or("")
        .is_empty()
    {
        println!("cargo:warning=VOICE_API_KEY missing; set it in firmware/.env and rebuild");
    }
    if values
        .get("DEEPSEEK_API_KEY")
        .map(String::as_str)
        .unwrap_or("")
        .is_empty()
    {
        println!("cargo:warning=DEEPSEEK_API_KEY missing; set it in firmware/.env and rebuild");
    }
    if values
        .get("WIFI_SSID")
        .map(String::as_str)
        .unwrap_or("")
        .is_empty()
    {
        println!("cargo:warning=WIFI_SSID missing; copy firmware/.env.example to firmware/.env");
    }
}

fn dotenv_paths() -> [PathBuf; 2] {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    [manifest.join(".env"), manifest.join("../.env")]
}

fn parse_dotenv(text: &str, values: &mut std::collections::BTreeMap<String, String>) {
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        values.insert(key.to_string(), unquote(value.trim()).to_string());
    }
}

fn unquote(value: &str) -> &str {
    let bytes = value.as_bytes();
    if bytes.len() >= 2
        && ((bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[bytes.len() - 1] == b'\''))
    {
        &value[1..value.len() - 1]
    } else {
        value
    }
}

fn emit_secret(key: &str, value: &str) {
    println!("cargo:rustc-env={key}={value}");
}

fn component_newer_than_sdkconfig(component_files: &[&str]) -> bool {
    let Ok(sdk_mtime) = fs::metadata("sdkconfig.defaults").and_then(|meta| meta.modified()) else {
        return false;
    };
    component_files.iter().any(|path| {
        fs::metadata(path)
            .and_then(|meta| meta.modified())
            .map(|mtime| mtime > sdk_mtime)
            .unwrap_or(false)
    })
}

fn filetime_now() -> SystemTime {
    SystemTime::now()
}
