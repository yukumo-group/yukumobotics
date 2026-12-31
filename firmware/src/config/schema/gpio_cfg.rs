//! Typed pin settings and bindings generated from the application's selected components.
use super::devices_cfg::DevicesRuntime;

include!(concat!(env!("OUT_DIR"), "/pins.rs"));
pub const HARDWARE_JSON: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/hardware.json"));
