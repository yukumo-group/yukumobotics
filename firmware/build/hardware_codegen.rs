//! Expand the application's hardware manifest into the wire schema, pin bindings and UI metadata.
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::Path;

#[path = "web_schema.rs"]
mod web_schema;

#[derive(Deserialize)]
struct Manifest {
    component: Vec<Selection>,
    #[serde(default)]
    servo: Vec<Axis>,
    startup_pins: BTreeSet<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Axis {
    channel: u8,
    min_us: u32,
    mid_us: u32,
    max_us: u32,
    name: String,
    description: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    declaration: String,
    enabled: Option<bool>,
    module: Option<String>,
    pins: BTreeMap<String, u16>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Component {
    title: String,
    device: Option<String>,
    disabled: Option<String>,
    #[serde(default)]
    uses_i2c: bool,
    #[serde(default)]
    shared_i2c: bool,
    pins: Vec<Field>,
    #[serde(default)]
    settings: Vec<Setting>,
}

#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Setting {
    #[serde(skip_serializing)]
    integer: Option<IntegerSetting>,
    path: String,
    title: String,
    hint: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IntegerSetting {
    default: u32,
    min: u32,
    max: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    key: String,
    title: String,
    hint: String,
    kind: Option<String>,
    fixed: Option<u8>,
    #[serde(default)]
    typed: bool,
    #[serde(default)]
    allow_gpio0: bool,
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> T {
    println!("cargo:rerun-if-changed={}", path.display());
    let source = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    toml::from_str(&source).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

pub fn generate(root: &Path, dest: &Path) {
    let manifest: Manifest = read(&root.join("hardware-components.toml"));
    let mut axes = String::from("vec![");
    for Axis {
        channel,
        min_us,
        mid_us,
        max_us,
        name,
        description,
    } in manifest.servo
    {
        writeln!(axes, "ServoAxis {{ channel: {channel}, min_us: {min_us}, mid_us: {mid_us}, max_us: {max_us}, name: {name:?}.into(), description: {description:?}.into() }},").unwrap();
    }
    axes.push(']');
    fs::write(dest.join("servo_defaults.rs"), axes).unwrap();
    let mut pin_numbers = BTreeMap::new();
    let mut pin_constants = String::new();
    let mut modules = Vec::new();
    let mut device_lookup = String::new();
    let mut pin_lookup = String::new();
    let mut devices = String::new();
    let mut device_defaults = String::new();
    let mut i2c_users = vec![];
    let mut fields = String::new();
    let mut pin_defaults = String::new();
    let mut validation = String::new();
    let mut roles = String::new();
    let mut bindings = String::new();
    let mut groups = vec![];
    let mut components = vec![];
    let mut setting_paths = BTreeSet::new();
    let mut accessors = String::new();
    let mut owned_settings = vec![];
    let mut gpio_defaults = BTreeSet::new();
    let mut keys = BTreeSet::new();
    let mut device_keys = BTreeSet::new();

    for selection in manifest.component {
        let component: Component = read(&root.join(&selection.declaration));
        assert_eq!(
            selection.pins.len(),
            component.pins.len(),
            "pin assignments for {}",
            component.title
        );
        assert_eq!(
            selection.enabled.is_some(),
            component.device.is_some(),
            "enable switch for {}",
            component.title
        );
        if let Some(module) = selection.module {
            modules.push(module);
        }
        let active = if let Some(device) = &component.device {
            assert!(
                device_keys.insert(device.clone()),
                "duplicate device {device}"
            );
            writeln!(devices, "pub {device}: bool,").unwrap();
            writeln!(device_lookup, "{device:?} => self.{device},").unwrap();
            writeln!(device_defaults, "{device}: {},", selection.enabled.unwrap()).unwrap();
            if component.uses_i2c {
                i2c_users.push(format!("self.{device}"));
            }
            format!("devices.{device}")
        } else if component.shared_i2c {
            "devices.i2c_needed()".into()
        } else {
            "true".into()
        };
        let mut descriptors = vec![];
        for field in &component.pins {
            let key = &field.key;
            assert!(keys.insert(key.clone()), "duplicate pin field {key}");
            let (ty, rate) = match field.kind.as_deref() {
                None => ("u8", false),
                Some("rate") => ("u16", true),
                Some(kind) => panic!("unknown field kind {kind}"),
            };
            let number = selection.pins[key];
            if !rate {
                assert!(u8::try_from(number).is_ok(), "invalid GPIO {key}");
            }
            pin_numbers.insert(key.clone(), number);
            writeln!(
                pin_constants,
                "pub const {}: {ty} = {number};",
                key.to_ascii_uppercase()
            )
            .unwrap();
            let value = format!("crate::config::pins::{}", key.to_ascii_uppercase());
            writeln!(fields, "pub {key}: {ty},").unwrap();
            writeln!(pin_defaults, "{key}: {value},").unwrap();
            let fixed = if manifest.startup_pins.contains(key) {
                let pin = number;
                assert!(
                    matches!(pin, 2 | 4..=18 | 21 | 38..=42 | 47..=48),
                    "unavailable startup GPIO{pin} for {key}"
                );
                Some(pin as u8)
            } else {
                field.fixed
            };
            if rate {
                writeln!(validation, "if {active} && !(10..=400).contains(&pins.{key}) {{ return Err(\"{key} must be 10-400\".into()); }}").unwrap();
            } else {
                gpio_defaults.insert(key.clone());
                let allow_zero = field.allow_gpio0;
                if let Some(fixed) = fixed {
                    assert_eq!(number, u16::from(fixed), "fixed pin {key}");
                    writeln!(validation, "if pins.{key} != {fixed} {{ return Err(\"{key} requires GPIO{fixed}\".into()); }}").unwrap();
                    writeln!(validation, "check({key:?}, pins.{key}, {allow_zero})?;").unwrap();
                } else {
                    writeln!(
                        validation,
                        "if {active} {{ check({key:?}, pins.{key}, {allow_zero})?; }}"
                    )
                    .unwrap();
                }
                if !field.typed {
                    writeln!(roles, "{key}: Option<T>,").unwrap();
                    writeln!(pin_lookup, "{key:?} => self.{key}.take(),").unwrap();
                    writeln!(bindings, "{key}: ({active}).then(|| take(pins.{key})),").unwrap();
                }
            }
            descriptors.push(
                serde_json::json!({"key":key,"title":field.title,"hint":field.hint,"fixed":fixed}),
            );
        }
        for setting in &component.settings {
            let path = &setting.path;
            assert!(
                setting_paths.insert(path.clone()),
                "duplicate setting {path}"
            );
            if let Some(spec) = &setting.integer {
                let IntegerSetting { default, min, max } = *spec;
                assert!((min..=max).contains(&default), "invalid default for {path}");
                owned_settings.push(format!("{path}: {default}, {min}..={max}"));
            } else {
                // A component can also expose a field of an existing shared config section.
                writeln!(accessors, "let _ = &cfg.{path};").unwrap();
            }
        }
        groups.push(serde_json::json!({"device":component.device,"title":component.title,"disabled":component.disabled,"pins":descriptors,"settings":component.settings}));
        components.push(component);
    }
    assert!(
        manifest.startup_pins.is_subset(&keys),
        "unknown startup pin"
    );
    for key in &manifest.startup_pins {
        let pin = pin_numbers[key];
        for other in &gpio_defaults {
            assert!(
                other == key || pin_numbers[other] != pin,
                "startup pin {key} conflicts with {other}"
            );
        }
    }
    fs::write(dest.join("board_pins.rs"), pin_constants).unwrap();
    fs::write(
        dest.join("hardware_modules.rs"),
        format!("[{}]", modules.join(", ")),
    )
    .unwrap();
    let i2c = i2c_users
        .into_iter()
        .reduce(|a, b| format!("{a} || {b}"))
        .unwrap_or_else(|| "false".into());
    fs::write(
        dest.join("devices.rs"),
        format!(
            r#"
        #[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
        pub struct DevicesRuntime {{ {devices} }}
        impl DevicesRuntime {{
            pub fn enabled(&self, device: &str) -> bool {{ match device {{ {device_lookup} _ => false }} }}
            pub fn i2c_needed(&self) -> bool {{ {i2c} }} }}
        pub fn defaults() -> DevicesRuntime {{ DevicesRuntime {{ {device_defaults} }} }}
    "#
        ),
    )
    .unwrap();
    fs::write(dest.join("pins.rs"), format!(r#"
        #[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
        pub struct PinsRuntime {{ {fields} }}
        const _: fn(&crate::config::AppConfig) = |cfg| {{ {accessors} }};
        pub fn defaults() -> PinsRuntime {{ PinsRuntime {{ {pin_defaults} }} }}
        pub struct Claimed<T> {{ {roles} }}
        impl<T> Claimed<T> {{ pub fn take(&mut self, role: &str) -> Option<T> {{ match role {{ {pin_lookup} _ => None }} }} }}
        pub fn bind<T>(pins: &PinsRuntime, devices: &DevicesRuntime, mut take: impl FnMut(u8) -> T) -> Claimed<T> {{
            Claimed {{ {bindings} }}
        }}
        pub(crate) fn validate(pins: &PinsRuntime, devices: &DevicesRuntime, mut check: impl FnMut(&str, u8, bool) -> Result<(), String>) -> Result<(), String> {{
            {validation}
            Ok(())
        }}
    "#)).unwrap();
    fs::write(
        dest.join("hardware_settings.rs"),
        format!("hardware_settings! {{ {} }}", owned_settings.join("; ")),
    )
    .unwrap();
    fs::write(
        dest.join("hardware.json"),
        serde_json::to_vec(&groups).unwrap(),
    )
    .unwrap();
    web_schema::generate(root, dest, &components, &manifest.startup_pins);
}
