use esp_idf_svc::hal::gpio::{AnyIOPin, Gpio1, Pins};
use yukumobotics_board::gpio_map::BoardPins;

use crate::config::{
    devices_cfg::DevicesRuntime,
    gpio_cfg::{self, PinsRuntime},
};

pub type Claimed = gpio_cfg::Claimed<AnyIOPin<'static>>;

pub fn claim(pins: Pins, cfg: &PinsRuntime, devices: &DevicesRuntime) -> (Gpio1<'static>, Claimed) {
    let (adc, mut pins) = BoardPins::new(pins);
    (
        adc,
        gpio_cfg::bind(cfg, devices, |number| pins.take(number)),
    )
}
