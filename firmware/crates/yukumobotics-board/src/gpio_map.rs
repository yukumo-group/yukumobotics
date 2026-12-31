//! Rev.C GPIO ownership.
use esp_idf_svc::hal::gpio::{AnyIOPin, Gpio1, Pins};

pub struct BoardPins {
    claimed: u64,
}

impl BoardPins {
    pub fn new(pins: Pins) -> (Gpio1<'static>, Self) {
        (pins.gpio1, Self { claimed: 0 })
    }

    pub fn take(&mut self, number: u8) -> AnyIOPin<'static> {
        assert!(
            matches!(number, 0 | 2 | 4..=18 | 21 | 38..=42 | 47..=48),
            "GPIO{number} unavailable"
        );
        let bit = 1u64 << number;
        assert_eq!(self.claimed & bit, 0, "GPIO{number} already claimed");
        self.claimed |= bit;
        // SAFETY: new consumes the HAL Pins singleton. GPIO1 is retained separately;
        // all other tokens are dropped, and each allowed number is issued only once.
        unsafe { AnyIOPin::steal(number) }
    }
}
