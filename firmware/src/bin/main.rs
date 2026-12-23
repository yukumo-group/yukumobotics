//! FumoFumo 唤醒后录音，第二种 workflow：双向 WebSocket 识别，再把文本交给 DeepSeek 流式回答。
//! 运行：cargo run --release --bin yukumobotics
//!
//! INMP441 (I2S0): VDD=3V3, GND/L/R=GND, SCK=GPIO15, WS=GPIO16, SD=GPIO17。
//! MAX98357A (I2S1): VIN=稳定 5V, GND 共地, GAIN=GND, BCLK=GPIO6, LRC=GPIO7, DIN=GPIO8。
//! 板载 RGB: GPIO48。启动时橙色呼吸，就绪后暗白光，听音绿光快呼吸。舵机可断开。
//! 密钥与 Wi-Fi 写在 firmware/.env，构建时编进 flash。

use std::thread;
use std::time::Duration;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::gpio::{AnyIOPin, PinDriver, Pull};
use esp_idf_svc::hal::i2s::I2sDriver;
use esp_idf_svc::hal::peripherals::Peripherals;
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
use yukumobotics::board::ws2812::{LedHandle, Rgb, Ws2812};
use yukumobotics::cloud::secrets::{self};
use yukumobotics::cloud::wifi::connect_wifi;
use yukumobotics::config::led;
use yukumobotics::diag;
use yukumobotics::tts::speech::SpeechEngine;
use yukumobotics::wake::WakeEngine;

const BOOT_COLOR: Rgb = Rgb::new(led::BOOT[0], led::BOOT[1], led::BOOT[2]);
const IDLE_COLOR: Rgb = Rgb::new(led::IDLE[0], led::IDLE[1], led::IDLE[2]);

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    secrets::require_runtime_secrets();

    let p = Peripherals::take().unwrap();

    let psram_total = unsafe { heap_caps_get_total_size(MALLOC_CAP_SPIRAM) };
    info!("Detected PSRAM: {} bytes", psram_total);
    if psram_total == 0 {
        warn!("PSRAM unavailable; check board/module and sdkconfig.defaults PSRAM mode");
        loop {
            thread::sleep(Duration::from_secs(1));
        }
    }

    let mut led_hw = Ws2812::new(p.pins.gpio48).unwrap();
    led_hw.reset().unwrap();
    let led = LedHandle::start(led_hw).expect("ws2812 thread");
    led.breathe(
        BOOT_COLOR,
        led::BOOT_BREATHE_PERIOD_MS,
        led::BREATHE_MIN,
        led::BREATHE_MAX,
        led::BREATHE_STEP_MS,
    );

    let sys_loop = EspSystemEventLoop::take().unwrap();
    let nvs = EspDefaultNvsPartition::take().unwrap();
    let mut wifi = BlockingWifi::wrap(
        EspWifi::new(p.modem, sys_loop.clone(), Some(nvs.clone())).unwrap(),
        sys_loop.clone(),
    )
    .unwrap();
    connect_wifi(&mut wifi, nvs, &sys_loop);
    let ip_info = wifi.wifi().sta_netif().get_ip_info().unwrap();
    info!("Wi-Fi ready, DHCP: {ip_info:?}");
    diag::log_heap("after wifi");

    self_check::run();
    let amp = Max98357a::new(
        p.i2s1,
        p.pins.gpio6,
        p.pins.gpio7,
        p.pins.gpio8,
        Max98357aConfig::default().with_sample_rate(SAMPLE_RATE),
    )
    .unwrap();
    let speech = SpeechEngine::start(amp).expect("speech pipeline");
    let dialog = Dialog::start(speech);
    let boot_pin = PinDriver::input(p.pins.gpio0, Pull::Up).unwrap();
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
        p.pins.gpio15,
        p.pins.gpio17,
        AnyIOPin::none(),
        p.pins.gpio16,
    )
    .unwrap();
    let mic = Inmp441::new(rx, mic_config);
    diag::log_heap("before capture");
    let capture = CaptureHandle::start(mic).expect("capture pipeline");
    diag::log_heap("after capture");
    diag::log_stacks("after capture");
    led.solid(IDLE_COLOR);
    dispatcher::run(&capture, &mut wake, dialog, led, &mut recording);
}
