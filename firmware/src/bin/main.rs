//! FumoFumo 唤醒后录音，第二种 workflow：双向 WebSocket 识别，再把文本交给 DeepSeek 流式回答。
//! 运行：cargo run --release --bin yukumobotics
//!
//! INMP441 (I2S0): VDD=3V3, GND/L/R=GND, SCK=GPIO15, WS=GPIO16, SD=GPIO17。
//! MAX98357A (I2S1): VIN=稳定 5V, GND 共地, GAIN=GND, BCLK=GPIO6, LRC=GPIO7, DIN=GPIO8。
//! 板载 RGB: GPIO48。启动时橙色呼吸，就绪后暗白光，听音绿光快呼吸。舵机可断开。
//! 密钥与 Wi-Fi 出厂值来自 firmware/.env，运行后可在局域网配置页改。

use std::thread;
use std::time::Duration;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::gpio::{AnyIOPin, PinDriver, Pull};
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::i2s::I2sDriver;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::FromValueType;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sys::{MALLOC_CAP_SPIRAM, heap_caps_get_total_size};
use esp_idf_svc::wifi::{BlockingWifi, EspWifi};
use log::{info, warn};
use yukumobotics::agent::dialog::Dialog;
use yukumobotics::agent::dispatcher;
use yukumobotics::agent::self_check;
use yukumobotics::audio::capture::CaptureHandle;
use yukumobotics::audio::inmp441::{Inmp441, Inmp441Config};
use yukumobotics::audio::max98357a::{Max98357a, Max98357aConfig};
use yukumobotics::audio::record::{MAX_SAMPLES, PsramPcmBuffer, SAMPLE_RATE};
use yukumobotics::board::boot;
use yukumobotics::board::gpio_map;
use yukumobotics::board::ws2812::{LedHandle, Rgb, Ws2812};
use yukumobotics::cloud::secrets::{self};
use yukumobotics::cloud::wifi::connect_wifi;
use yukumobotics::config;
use yukumobotics::diag;
use yukumobotics::motion;
use yukumobotics::pca9685::{Pca9685, Pca9685Config};
use yukumobotics::tts::speech::SpeechEngine;
use yukumobotics::wake::WakeEngine;

fn rgb(channels: [u8; 3]) -> Rgb {
    Rgb::new(channels[0], channels[1], channels[2])
}

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    let p = Peripherals::take().unwrap();

    let psram_total = unsafe { heap_caps_get_total_size(MALLOC_CAP_SPIRAM) };
    info!("Detected PSRAM: {} bytes", psram_total);
    if psram_total == 0 {
        warn!("PSRAM unavailable; check board/module and sdkconfig.defaults PSRAM mode");
        loop {
            thread::sleep(Duration::from_secs(1));
        }
    }

    let sys_loop = EspSystemEventLoop::take().unwrap();
    let nvs = EspDefaultNvsPartition::take().unwrap();
    config::runtime::init(Some(nvs.clone()));
    secrets::init(Some(nvs.clone()));
    secrets::require_runtime_secrets();
    let claimed = gpio_map::claim(p.pins);
    let mut led_hw = Ws2812::new(claimed.led).unwrap();
    led_hw.reset().unwrap();
    let led = LedHandle::start(led_hw).expect("ws2812 thread");
    let live = config::snapshot();
    let led_cfg = live.led;
    led.breathe(
        rgb(led_cfg.boot),
        led_cfg.boot_breathe_period_ms,
        led_cfg.breathe_min,
        led_cfg.breathe_max,
        led_cfg.breathe_step_ms,
    );
    let mut wifi = BlockingWifi::wrap(
        EspWifi::new(p.modem, sys_loop.clone(), Some(nvs.clone())).unwrap(),
        sys_loop.clone(),
    )
    .unwrap();
    connect_wifi(&mut wifi, nvs, &sys_loop);
    let ip_info = wifi.wifi().sta_netif().get_ip_info().unwrap();
    info!("Wi-Fi ready, DHCP: {ip_info:?}");
    yukumobotics::cloud::wifi_switch::hold(wifi, sys_loop.clone());
    if let Err(err) = config::start_web() {
        warn!("config web: {err}");
    } else {
        info!("config editor: http://{}/", ip_info.ip);
    }
    diag::log_heap("after wifi");

    self_check::run();
    let amp = Max98357a::new(
        p.i2s1,
        claimed.max98357a_bclk,
        claimed.max98357a_lrc,
        claimed.max98357a_din,
        Max98357aConfig::default().with_sample_rate(SAMPLE_RATE),
    )
    .unwrap();
    let speech = SpeechEngine::start(amp).expect("speech pipeline");
    let servo = start_servos(
        p.i2c0,
        claimed.i2c_sda,
        claimed.i2c_scl,
        claimed.pca9685_oe,
        live.pins.i2c_baud_khz,
    );
    let dialog = Dialog::start(speech, servo);
    let boot_pin = PinDriver::input(claimed.boot, Pull::Up).unwrap();
    let interrupt = dialog.interrupt_handle();
    boot::spawn_watch(boot_pin, move || interrupt.interrupt()).expect("boot interrupt thread");
    info!("BOOT interrupt ready");

    let mut wake = WakeEngine::new().expect("wake word init");
    info!(
        "Wake word ready: fumofumo, model {} bytes, workflow=asr-ws+deepseek",
        wake.model_len()
    );

    let mut recording = PsramPcmBuffer::allocate(MAX_SAMPLES)
        .expect("Failed to allocate utterance buffer in PSRAM");
    diag::log_heap("after recording buffer");

    let mic_config = Inmp441Config::default().with_sample_rate(SAMPLE_RATE);
    let rx = I2sDriver::new_std_rx(
        p.i2s0,
        &mic_config.i2s_config(),
        claimed.inmp441_sck,
        claimed.inmp441_sd,
        AnyIOPin::none(),
        claimed.inmp441_ws,
    )
    .unwrap();
    let mic = Inmp441::new(rx, mic_config);
    diag::log_heap("before capture");
    let capture = CaptureHandle::start(mic).expect("capture pipeline");
    diag::log_heap("after capture");
    diag::log_stacks("after capture");
    led.solid(rgb(config::snapshot().led.idle));
    dispatcher::run(&capture, &mut wake, dialog, led, &mut recording);
}

fn start_servos(
    i2c: esp_idf_svc::hal::i2c::I2C0<'static>,
    sda: AnyIOPin<'static>,
    scl: AnyIOPin<'static>,
    oe: AnyIOPin<'static>,
    baud_khz: u16,
) -> motion::ServoHandle {
    let driver = I2cDriver::new(
        i2c,
        sda,
        scl,
        &I2cConfig::new().baudrate((u32::from(baud_khz)).kHz().into()),
    );
    let pca = match driver {
        Ok(i2c) => {
            let pca = Pca9685::new(i2c, Pca9685Config::default());
            match pca.with_oe(oe) {
                Ok(mut pca) => match pca.init_with_retry(5) {
                    Ok(()) => Some(pca),
                    Err(err) => {
                        warn!("PCA9685 init: {err}");
                        None
                    }
                },
                Err(err) => {
                    warn!("PCA9685 OE: {err}");
                    None
                }
            }
        }
        Err(err) => {
            warn!("I2C: {err}");
            None
        }
    };
    motion::start(pca).expect("servo thread")
}
