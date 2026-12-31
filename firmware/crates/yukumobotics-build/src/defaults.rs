use std::{fs, path::Path};

/// Emit the selected tables of application tuning constants for a consumer.
pub fn consumer(sections: &[&str]) {
    let dest = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    generate(
        Path::new("../../config.toml"),
        &dest.join("tuning.rs"),
        sections,
    );
}

fn generate(source: &Path, dest: &Path, sections: &[&str]) {
    println!("cargo:rerun-if-changed={}", source.display());
    let text = fs::read_to_string(source).expect("read application tuning");
    let value: toml::Value = text.parse().expect("parse application tuning");
    let comments = parse_comments(&text);
    let mut out = String::new();
    for section in sections {
        let mut table = &value;
        for part in section.split('.') {
            table = &table[part];
        }
        let name = section.rsplit('.').next().unwrap();
        out.push_str(&format!("pub mod {name} {{\n"));
        emit_table(&mut out, table.as_table().unwrap(), section, &comments);
        out.push_str("}\n");
    }
    fs::write(dest, out).expect("write tuning constants");
}

pub fn generate_application(source: &Path, dest: &Path) {
    println!("cargo:rerun-if-changed={}", source.display());
    let text = fs::read_to_string(source).expect("read application defaults");
    let value: toml::Value = text.parse().expect("parse application defaults");
    let comments = parse_comments(&text);
    let mut out = String::new();
    emit_table(&mut out, value.as_table().unwrap(), "", &comments);
    fs::write(dest, out).expect("write application defaults");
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
    if path.ends_with(".addr")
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
