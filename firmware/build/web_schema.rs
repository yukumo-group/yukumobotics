//! 将网页字段与本板硬件分组合并。只输出控件描述，不嵌入出厂配置。
use super::Component;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub(super) fn generate(
    root: &Path,
    dest: &Path,
    components: &[Component],
    startup_pins: &BTreeSet<String>,
) {
    let source = root.join("src/config/web/schema.json");
    println!("cargo:rerun-if-changed={}", source.display());
    let mut sections: Vec<Value> = serde_json::from_slice(&fs::read(source).unwrap()).unwrap();
    let mut blocks = Vec::new();
    for group in components {
        let mut fields = Vec::new();
        if let Some(device) = &group.device {
            fields.push(
                json!({"path": format!("devices.{device}"), "title": "启用", "type": "switch"}),
            );
        }
        for pin in &group.pins {
            let mut field = json!({
                "path": format!("pins.{}", pin.key), "title": pin.title, "type": "number",
                "hint": pin.hint, "readonly": pin.fixed.is_some() || startup_pins.contains(&pin.key)
            });
            if pin.kind.as_deref() == Some("rate") {
                field["min"] = json!(10);
                field["max"] = json!(400);
                field["unit"] = json!("kHz");
            } else {
                field["min"] = json!(if pin.allow_gpio0 { 0 } else { 1 });
                field["max"] = json!(48);
            }
            fields.push(field);
        }
        for setting in &group.settings {
            let field = if let Some(range) = &setting.integer {
                json!({
                    "path": setting.path, "title": setting.title, "type": "number",
                    "hint": setting.hint, "min": range.min, "max": range.max
                })
            } else {
                let mut field = take_shared_field(&mut sections, &setting.path);
                field["title"] = json!(setting.title.trim_end_matches("（ms）"));
                field["hint"] = json!(setting.hint);
                field
            };
            fields.push(field);
        }
        let mut block = json!({"title": group.title, "fields": fields});
        if let Some(disabled) = &group.disabled {
            block["hint"] = json!(format!("关闭后将禁用：{disabled}。"));
        }
        blocks.push(block);
    }
    let pins = sections.iter_mut().find(|s| s["id"] == "pins").unwrap();
    pins["blocks"] = Value::Array(blocks);
    fs::write(
        dest.join("web_schema.json"),
        serde_json::to_vec(&sections).unwrap(),
    )
    .unwrap();
}

// 共享字段只展示一次。未选用对应硬件时仍留在原分组。
fn take_shared_field(sections: &mut [Value], path: &str) -> Value {
    for section in sections {
        let fields = section["fields"].as_array_mut().unwrap();
        if let Some(index) = fields.iter().position(|f| f["path"] == path) {
            return fields.remove(index);
        }
    }
    panic!("missing web field for hardware setting {path}");
}
