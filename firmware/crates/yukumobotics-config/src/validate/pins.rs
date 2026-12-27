//! GPIO 编号校验。避开不存在的脚，以及本板 Flash / Octal PSRAM 占用的脚。
//! ESP32-S3 的 GPIO11–14 可供雷达使用。

use crate::devices_cfg::DevicesRuntime;
use crate::gpio_cfg::{PinsRuntime, assigned};

pub fn check(pins: &PinsRuntime, devices: &DevicesRuntime) -> Result<(), String> {
    if devices.i2c_needed() && !(10..=400).contains(&pins.i2c_baud_khz) {
        return Err("i2c_baud_khz must be 10-400".into());
    }
    if (pins.battery_voltage, pins.pca9685_oe, pins.max98357a_sd) != (1, 18, 47) {
        return Err("Rev.A requires VBAT_ADC=1, PCA_OE=18 and AMP_SD=47".into());
    }
    let mut seen = std::collections::BTreeSet::new();
    for (name, pin, _) in assigned(pins, devices) {
        if !exists(pin)
            || matches!(pin, 3 | 19 | 20 | 26..=37 | 43..=46)
            || (pin == 0 && name != "boot")
        {
            return Err(format!("{name} GPIO{pin} unavailable"));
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
