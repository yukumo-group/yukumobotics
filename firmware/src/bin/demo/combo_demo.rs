//! 同时跑舵机扫动、MAX98357A 音阶、Wi-Fi 联网，并尝试连接蓝牙小车。
//! 运行：cargo run --release --bin combo_demo
//!
//! PCA9685: SDA=GPIO5, SCL=GPIO4, OE=GPIO18。UBEC 接螺丝端子，不要接 J5.6。先卸掉连杆。
//! MAX98357A (I2S1): BCLK=GPIO6, LRC=GPIO7, DIN=GPIO8, SD=GPIO47。
//! Wi-Fi 账号来自 firmware/.env 或板上 NVS。蓝牙只发起连接，不处理小车指令。

use std::thread;
use std::time::Duration;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::FromValueType;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{BlockingWifi, EspWifi};
use log::{error, info, warn};
use yukumobotics::config::{self, ServoAxis, audio, demo, pins, runtime};
use yukumobotics_cloud::wifi::connect_wifi;
use yukumobotics_output::max98357a::{Max98357a, Max98357aConfig};
use yukumobotics_output::pca9685::Pca9685;
use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};

const DEMO_CHANNELS: [u8; 6] = [0, 1, 2, 3, 4, 5];
const SAMPLE_RATE: u32 = audio::SAMPLE_RATE;
const AMPLITUDE: i32 = demo::max98357a::AMPLITUDE;
const NOTE_DURATION_MS: usize = demo::max98357a::NOTE_DURATION_MS;
const FRAMES_PER_NOTE: usize = SAMPLE_RATE as usize * NOTE_DURATION_MS / 1000;
const NOTES: [u32; 8] = demo::max98357a::NOTES;

struct Oscillator {
    phase: u32,
    phase_step: u32,
}

impl Oscillator {
    fn new(freq: u32, sample_rate: u32) -> Self {
        let mut osc = Self {
            phase: 0,
            phase_step: 0,
        };
        osc.set_frequency(freq, sample_rate);
        osc
    }

    fn set_frequency(&mut self, freq: u32, sample_rate: u32) {
        assert!(sample_rate > 0 && (freq as u64) * 2 < sample_rate as u64);
        self.phase_step = (((freq as u64) << 32) / sample_rate as u64) as u32;
    }

    fn next_sample(&mut self) -> i16 {
        let sample = (((self.phase as u64) * (2 * AMPLITUDE as u64) / (1u64 << 32)) as i32
            - AMPLITUDE) as i16;
        self.phase = self.phase.wrapping_add(self.phase_step);
        sample
    }
}

struct Sequencer {
    osc: Oscillator,
    note_index: usize,
    remaining_frames: usize,
}

impl Sequencer {
    fn new() -> Self {
        Self {
            osc: Oscillator::new(NOTES[0], SAMPLE_RATE),
            note_index: 0,
            remaining_frames: FRAMES_PER_NOTE,
        }
    }

    fn next_sample(&mut self) -> i16 {
        if self.remaining_frames == 0 {
            self.note_index = (self.note_index + 1) % NOTES.len();
            self.osc.set_frequency(NOTES[self.note_index], SAMPLE_RATE);
            self.remaining_frames = FRAMES_PER_NOTE;
        }
        self.remaining_frames -= 1;
        self.osc.next_sample()
    }
}

fn main() {
    yukumobotics::startup();
    if let Err(err) = run() {
        error!("combo demo stopped: {err}");
    }
}

fn run() -> Result<(), String> {
    let p = Peripherals::take().map_err(|err| format!("peripherals: {err}"))?;
    let (_, mut board_pins) = yukumobotics_board::gpio_map::BoardPins::new(p.pins);
    let sys_loop = EspSystemEventLoop::take().map_err(|err| format!("event loop: {err}"))?;
    let nvs = EspDefaultNvsPartition::take().map_err(|err| format!("nvs: {err}"))?;
    config::register_factory_modules();
    runtime::init(Some(nvs.clone()));
    yukumobotics_cloud::secrets::init(Some(nvs.clone()));
    config::publish_provider_keys();

    start_wifi_and_ble(p.modem, sys_loop, nvs)?;
    start_servo_thread(
        p.i2c0,
        board_pins.take(pins::I2C_SDA),
        board_pins.take(pins::I2C_SCL),
        board_pins.take(pins::PCA9685_OE),
    )?;
    start_audio_thread(
        p.i2s1,
        board_pins.take(pins::MAX98357A_BCLK),
        board_pins.take(pins::MAX98357A_LRC),
        board_pins.take(pins::MAX98357A_DIN),
        board_pins.take(pins::MAX98357A_SD),
    )?;

    info!("combo demo: servos + speaker + Wi-Fi + cart BLE");
    loop {
        #[cfg(esp_idf_bt_nimble_enabled)]
        {
            let cart = yukumobotics::cart::snapshot();
            info!(
                "combo demo: ble={} name={} err={}",
                cart.ble, cart.name, cart.error
            );
        }
        thread::sleep(Duration::from_secs(5));
    }
}

fn start_wifi_and_ble(
    modem: esp_idf_svc::hal::modem::Modem<'static>,
    sys_loop: EspSystemEventLoop,
    nvs: EspDefaultNvsPartition,
) -> Result<(), String> {
    let (wifi_modem, bt_modem) = modem.split();
    let mut wifi = EspWifi::new(wifi_modem, sys_loop.clone(), Some(nvs.clone()))
        .and_then(|wifi| BlockingWifi::wrap(wifi, sys_loop.clone()))
        .map_err(|err| format!("Wi-Fi driver: {err}"))?;
    match connect_wifi(&mut wifi, nvs, &sys_loop) {
        Ok(()) => {
            let ip_info = wifi
                .wifi()
                .sta_netif()
                .get_ip_info()
                .map_err(|err| format!("Wi-Fi DHCP: {err}"))?;
            info!("Wi-Fi ready, DHCP: {ip_info:?}");
        }
        Err(err) => warn!("Wi-Fi: {err}"),
    }
    yukumobotics_cloud::wifi_switch::hold(wifi, sys_loop);

    #[cfg(esp_idf_bt_nimble_enabled)]
    {
        if let Err(err) = yukumobotics::cart::start(bt_modem) {
            warn!("cart ble: {err}");
        } else if let Err(err) = yukumobotics::cart::request_connect() {
            warn!("cart ble connect: {err}");
        } else {
            info!("cart ble: connect requested");
        }
    }
    #[cfg(not(esp_idf_bt_nimble_enabled))]
    drop(bt_modem);
    Ok(())
}

fn start_servo_thread(
    i2c0: esp_idf_svc::hal::i2c::I2C0<'static>,
    sda: esp_idf_svc::hal::gpio::AnyIOPin<'static>,
    scl: esp_idf_svc::hal::gpio::AnyIOPin<'static>,
    oe: esp_idf_svc::hal::gpio::AnyIOPin<'static>,
) -> Result<(), String> {
    let axes = demo_axes();
    for axis in &axes {
        info!(
            "PCA demo: ch{} {} min={} mid={} max={}",
            axis.channel, axis.name, axis.min_us, axis.mid_us, axis.max_us
        );
    }
    fw_thread::spawn(
        ThreadConfig::new("combo-servo", 8192).with_prio(4),
        move || {
            let i2c = match I2cDriver::new(
                i2c0,
                sda,
                scl,
                &I2cConfig::new().baudrate(u32::from(pins::I2C_BAUD_KHZ).kHz().into()),
            ) {
                Ok(i2c) => i2c,
                Err(err) => {
                    error!("PCA demo I2C: {err}");
                    return;
                }
            };
            let mut driver = match Pca9685::new(i2c, oe) {
                Ok(driver) => driver,
                Err(err) => {
                    error!("PCA demo: {err}");
                    return;
                }
            };
            if let Err(err) = driver.init_with_retry(3) {
                error!("PCA demo init: {err}");
                return;
            }
            info!("PCA demo: CH0-5 sweep min/max together");
            if let Err(err) = driver.demo_sweep(&axes) {
                error!("PCA demo stopped, outputs disabled: {err}");
            }
        },
    )
}

fn start_audio_thread(
    i2s1: esp_idf_svc::hal::i2s::I2S1<'static>,
    bclk: esp_idf_svc::hal::gpio::AnyIOPin<'static>,
    lrc: esp_idf_svc::hal::gpio::AnyIOPin<'static>,
    din: esp_idf_svc::hal::gpio::AnyIOPin<'static>,
    sd: esp_idf_svc::hal::gpio::AnyIOPin<'static>,
) -> Result<(), String> {
    fw_thread::spawn(
        ThreadConfig::new("combo-audio", 8192).with_prio(6),
        move || {
            let amp = match Max98357a::new(
                i2s1,
                bclk,
                lrc,
                din,
                sd,
                Max98357aConfig::default().with_sample_rate(SAMPLE_RATE),
            ) {
                Ok(amp) => amp,
                Err(err) => {
                    error!("MAX98357A: {err}");
                    return;
                }
            };
            let mut seq = Sequencer::new();
            let mut stream = match amp.start_mono(move || seq.next_sample()) {
                Ok(stream) => stream,
                Err(err) => {
                    error!("MAX98357A start: {err}");
                    return;
                }
            };
            info!("MAX98357A: C4-C5 sawtooth, 250ms/note");
            loop {
                if let Err(err) = stream.refill() {
                    error!("MAX98357A refill: {err}");
                    return;
                }
            }
        },
    )
}

fn demo_axes() -> Vec<ServoAxis> {
    let saved = config::snapshot().servos;
    DEMO_CHANNELS
        .iter()
        .copied()
        .map(|channel| {
            saved
                .iter()
                .find(|axis| axis.channel == channel)
                .cloned()
                .unwrap_or_else(|| ServoAxis {
                    calibrated: false,
                    channel,
                    min_us: if channel <= 3 { 500 } else { 1400 },
                    max_us: if channel <= 3 { 2800 } else { 1600 },
                    mid_us: 1500,
                    name: format!("ch{channel}"),
                    description: String::new(),
                })
        })
        .map(|mut axis| {
            if axis.channel <= 3 {
                axis.min_us = 500;
                axis.max_us = 2800;
                if !(axis.min_us < axis.mid_us && axis.mid_us < axis.max_us) {
                    axis.mid_us = 1500;
                }
            }
            axis
        })
        .collect()
}
