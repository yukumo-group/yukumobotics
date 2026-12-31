//! GPIO 编号校验。避开不存在的脚，以及本板 Flash / Octal PSRAM 占用的脚。
//! ESP32-S3 的 GPIO11–14 可供雷达使用。

use crate::config::devices_cfg::DevicesRuntime;
use crate::config::gpio_cfg::{PinsRuntime, validate};

pub fn check(pins: &PinsRuntime, devices: &DevicesRuntime) -> Result<(), String> {
    let mut seen = std::collections::BTreeSet::new();
    validate(pins, devices, |name, pin, allow_gpio0| {
        if !exists(pin)
            || matches!(pin, 3 | 19 | 20 | 26..=37 | 43..=46)
            || (pin == 0 && !allow_gpio0)
        {
            return Err(format!("{name} GPIO{pin} unavailable"));
        }
        if !seen.insert(pin) {
            return Err(format!("duplicate GPIO{pin}"));
        }
        Ok(())
    })
}

fn exists(pin: u8) -> bool {
    matches!(pin, 0..=21 | 38..=48)
}
