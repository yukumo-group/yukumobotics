//! Pure limits shared by the firmware and the host regression tests.
pub const MAX_VOLUME: u32 = 100;
pub const STEP_US: u32 = 80;
pub const FRAME_MS: u64 = 20;

pub fn valid_limits(min: u32, mid: u32, max: u32) -> bool {
    min < mid && mid < max
}

pub fn slew(current: u32, target: u32) -> u32 {
    target.clamp(
        current.saturating_sub(STEP_US),
        current.saturating_add(STEP_US),
    )
}

/// HAL-calibrated millivolts. Reject near-zero and implausible 2S readings, or invalid gain.
/// No state-of-charge or discharge threshold is inferred here.
pub fn battery_mv(mut samples: [u16; 16], trim: u32) -> Option<u32> {
    samples.sort_unstable();
    let central = &samples[2..14];
    if central[0] < 100 || central[11] >= 1250 || !(900..=1100).contains(&trim) {
        return None;
    }
    let sum: u32 = central.iter().copied().map(u32::from).sum();
    let denom = 12 * 15 * 1000;
    Some((sum * 115 * trim + denom / 2) / denom)
}

/// Leave headroom even for demos and full-scale synthesized samples.
pub const fn speaker_sample(sample: i16) -> i16 {
    sample / 4
}

#[cfg(any(test, target_os = "espidf"))]
pub mod tests {
    use super::*;

    // ESP-IDF uses harness=false. Reuse exactly the host assertions on device.
    #[cfg(target_os = "espidf")]
    pub fn run() {
        battery_is_not_usb_voltage();
        discard_both_tails();
        reject_legacy_or_reversed_limits();
        ramp_both_directions_without_overshoot();
        cap_both_pcm_polarities();
    }

    #[cfg_attr(not(target_os = "espidf"), test)]
    fn battery_is_not_usb_voltage() {
        assert_eq!(battery_mv([0; 16], 1000), None);
        assert_eq!(battery_mv([1250; 16], 1000), None);
        assert_eq!(battery_mv([1096; 16], 1000), Some(8403));
        assert_eq!(battery_mv([900; 16], 1010), Some(6969));
        assert_eq!(battery_mv([900; 16], u32::MAX), None);
    }

    #[cfg_attr(not(target_os = "espidf"), test)]
    fn discard_both_tails() {
        let mut s = [900; 16];
        s[0..4].copy_from_slice(&[0, 4095, 0, 4095]);
        assert_eq!(battery_mv(s, 1000), Some(6900));
    }

    #[cfg_attr(not(target_os = "espidf"), test)]
    fn reject_legacy_or_reversed_limits() {
        assert!(valid_limits(500, 1500, 2800));
        assert!(valid_limits(100, 1500, 3000));
        assert!(!valid_limits(1400, 1600, 1500));
        assert!(valid_limits(1400, 1500, 1600));
    }

    #[cfg_attr(not(target_os = "espidf"), test)]
    fn ramp_both_directions_without_overshoot() {
        assert_eq!(slew(1500, 900), 1420);
        assert_eq!(slew(1500, 2100), 1580);
        assert_eq!(slew(1500, 1503), 1503);
    }

    #[cfg_attr(not(target_os = "espidf"), test)]
    fn cap_both_pcm_polarities() {
        assert_eq!(speaker_sample(i16::MIN), -8192);
        assert_eq!(speaker_sample(i16::MAX), 8191);
        assert_eq!(speaker_sample(0), 0);
    }
}
