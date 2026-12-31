//! 构建期读取 firmware/.env，按模块声明的键写入 rustc-env。

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;

pub fn emit_env(keys: &[&str]) {
    let values = load_dotenv();
    for key in keys {
        println!("cargo:rerun-if-env-changed={key}");
        let value = values.get(*key).map(String::as_str).unwrap_or("");
        println!("cargo:rustc-env={key}={value}");
        if value.is_empty() {
            println!("cargo:warning={key} missing; set it in firmware/.env and rebuild");
        }
    }
}

fn load_dotenv() -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    for path in dotenv_paths() {
        println!("cargo:rerun-if-changed={}", path.display());
        if let Ok(text) = fs::read_to_string(&path) {
            parse_dotenv(&text, &mut values);
        }
    }
    values
}

fn dotenv_paths() -> [PathBuf; 3] {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    [
        manifest.join(".env"),
        manifest.join("../../.env"),
        manifest.join("../../../.env"),
    ]
}

fn parse_dotenv(text: &str, values: &mut BTreeMap<String, String>) {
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

pub mod defaults;
