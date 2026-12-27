//! ADC1_CH0, BAT_PROT -> 100k -> Q2A/B -> (15k || 100nF).
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::sleep;
use std::time::Duration;

use esp_idf_svc::hal::adc::ADC1;
use esp_idf_svc::hal::adc::attenuation::DB_6;
use esp_idf_svc::hal::adc::oneshot::config::{AdcChannelConfig, Calibration};
use esp_idf_svc::hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::gpio::Gpio1;
use esp_idf_svc::sys::EspError;
use log::{info, warn};

static STARTUP_MV: AtomicU32 = AtomicU32::new(0);

pub fn startup_mv() -> Option<u32> {
    let mv = STARTUP_MV.load(Ordering::Relaxed);
    (mv != 0).then_some(mv)
}

pub fn log_startup(adc1: ADC1<'static>, pin: Gpio1<'static>, trim: u32) {
    match read(adc1, pin, trim) {
        Ok(Some(mv)) => {
            STARTUP_MV.store(mv, Ordering::Relaxed);
            info!("battery_voltage (BAT_PROT, startup): {mv} mV");
        }
        Ok(None) => warn!("battery_voltage unavailable (JP1 open, USB only or ADC out of range)"),
        Err(err) => warn!("battery_voltage ADC1 calibration/read failed: {err}"),
    }
}

fn read(adc1: ADC1<'static>, pin: Gpio1<'static>, trim: u32) -> Result<Option<u32>, EspError> {
    let adc = AdcDriver::new(adc1)?;
    let mut config = AdcChannelConfig::new();
    config.attenuation = DB_6;
    config.calibration = Calibration::Curve;
    let mut channel = AdcChannelDriver::new(&adc, pin, &config)?;
    // Rth = 13.04k, C3 = 100nF, tau = 1.30 ms. Allow > 9 tau, discard first read.
    sleep(Duration::from_millis(15));
    adc.read(&mut channel)?;
    let mut samples = [0; 16];
    for sample in &mut samples {
        sleep(Duration::from_millis(3));
        *sample = adc.read(&mut channel)?;
    }
    Ok(yukumobotics_board::safety::battery_mv(samples, trim))
}
