use crate::config::pins;
use esp_idf_svc::sys::*;

const OE: gpio_num_t = pins::PCA9685_OE as gpio_num_t;
const SD: gpio_num_t = pins::MAX98357A_SD as gpio_num_t;

pub(crate) fn disable_outputs() -> Result<(), EspError> {
    // Attempt both writes even if one fails, including when called during panic.
    unsafe {
        let oe = gpio_set_level(OE, 1);
        let sd = gpio_set_level(SD, 0);
        esp!(oe)?;
        esp!(sd)
    }
}

pub(crate) fn init_output_interlock() -> Result<(), EspError> {
    // Preload the latches before enabling either pad.
    disable_outputs()?;
    unsafe {
        esp!(gpio_config(&gpio_config_t {
            pin_bit_mask: (1u64 << OE) | (1u64 << SD),
            mode: gpio_mode_t_GPIO_MODE_OUTPUT,
            ..Default::default()
        }))
    }
}
