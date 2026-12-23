//! GPIO 编号校验。避开不存在的脚，以及本板 Flash / PSRAM 占用的脚。

use super::devices_cfg::DevicesRuntime;
use super::gpio_cfg::{PinsRuntime, assigned};

pub fn check(pins: &PinsRuntime, devices: &DevicesRuntime) -> Result<(), String> {
    if devices.i2c_needed() && !(10..=400).contains(&pins.i2c_baud_khz) {
        return Err("i2c_baud_khz must be 10-400".into());
    }
    let mut seen = std::collections::BTreeSet::new();
    for (name, pin, output) in assigned(pins, devices) {
        if !exists(pin) {
            return Err(format!("{name} GPIO{pin} unavailable"));
        }
        if output && pin == 46 {
            return Err(format!("{name} GPIO46 is input only"));
        }
        if !seen.insert(pin) {
            return Err(format!("duplicate GPIO{pin}"));
        }
    }
    Ok(())
}

fn exists(pin: u8) -> bool {
    matches!(pin, 0..=21 | 38..=48)
}
