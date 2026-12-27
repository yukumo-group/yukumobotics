//! 触摸和雷达采集线程。只把事件送进触发器通道，不直接改灯或播报。

use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use esp_idf_svc::hal::gpio::{Input, PinDriver};
use log::info;

use yukumobotics_board::i2c_bus::SharedI2c;
use yukumobotics_input::RadarSample;
use yukumobotics_input::mpr121::Mpr121;
use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};

const TOUCH_STACK: usize = 4096;
const RADAR_STACK: usize = 4096;
const RADAR_POLL: Duration = Duration::from_millis(40);

pub fn spawn_touch(mut sensor: Mpr121<'static, SharedI2c>, tx: Sender<u8>) -> Result<(), String> {
    fw_thread::spawn(ThreadConfig::new("mpr121", TOUCH_STACK), move || {
        let mut last = 0u16;
        loop {
            let state = sensor.wait_touched();
            let now = state.raw();
            let pressed = now & !last;
            last = now;
            for channel in 0..12u8 {
                if pressed & (1 << channel) != 0 {
                    info!("touch: channel {channel}");
                    if tx.send(channel).is_err() {
                        return;
                    }
                }
            }
        }
    })
}

pub fn spawn_radar(
    mut radar_a: Option<PinDriver<'static, Input>>,
    mut radar_b: Option<PinDriver<'static, Input>>,
    tx: Sender<RadarSample>,
) -> Result<(), String> {
    fw_thread::spawn(ThreadConfig::new("ld017", RADAR_STACK), move || {
        let mut last_a = radar_a.as_ref().is_some_and(PinDriver::is_high);
        let mut last_b = radar_b.as_ref().is_some_and(PinDriver::is_high);
        loop {
            if let Some(pin) = radar_a.as_mut() {
                let present = pin.is_high();
                if present != last_a {
                    last_a = present;
                    info!("radar: A present={present}");
                    if tx.send(RadarSample { source: 0, present }).is_err() {
                        return;
                    }
                }
            }
            if let Some(pin) = radar_b.as_mut() {
                let present = pin.is_high();
                if present != last_b {
                    last_b = present;
                    info!("radar: B present={present}");
                    if tx.send(RadarSample { source: 1, present }).is_err() {
                        return;
                    }
                }
            }
            thread::sleep(RADAR_POLL);
        }
    })
}
