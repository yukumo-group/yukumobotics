//! FumoFumo 唤醒后录音，第二种 workflow：双向 WebSocket 识别，再把文本交给 DeepSeek 流式回答。
//! 运行：cargo run --release --bin yukumobotics
//!
//! INMP441 (I2S0): VDD=3V3, GND/L/R=GND, SCK=GPIO15, WS=GPIO16, SD=GPIO17。
//! MAX98357A (I2S1): VIN=AMP_VDD, GND 共地, GAIN=NC, SD 经 U3/R12 接 GPIO47, BCLK=GPIO6, LRC=GPIO7, DIN=GPIO8。
//! 板载 RGB: GPIO48。启动时蓝色呼吸，就绪后暗白光，听音绿光快呼吸。可选硬件失败改黄灯。
//! 密钥与 Wi-Fi 出厂值来自 firmware/.env，运行后可在局域网 /config 改。连上 Wi-Fi 后 / 是小车主页面。

use std::thread;
use std::time::Duration;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sys::{MALLOC_CAP_SPIRAM, heap_caps_get_total_size};
use esp_idf_svc::wifi::{BlockingWifi, EspWifi};
use log::{error, info, warn};
use yukumobotics::agent::dialog::Dialog;
use yukumobotics::agent::dispatcher;
use yukumobotics::agent::self_check;
use yukumobotics::audio::record::{MAX_SAMPLES, PsramPcmBuffer};
use yukumobotics::board::boot;
use yukumobotics::board::bringup::{self, halt_core, mark_degraded};
use yukumobotics::board::gpio_map;
use yukumobotics::board::ws2812::{LedHandle, Rgb};
use yukumobotics::cloud::secrets::{self};
use yukumobotics::cloud::wifi::connect_wifi;
use yukumobotics::config;
use yukumobotics::diag;
use yukumobotics::wake::WakeEngine;

fn rgb(channels: [u8; 3]) -> Rgb {
    Rgb::new(channels[0], channels[1], channels[2])
}

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    yukumobotics::board::gpio_map::safe_start().expect("Rev.A output interlock");

    let Ok(p) = Peripherals::take() else {
        error!("core hardware: peripherals unavailable; stop");
        halt_without_led();
    };
    let Ok(sys_loop) = EspSystemEventLoop::take() else {
        error!("core hardware: event loop unavailable; stop");
        halt_without_led();
    };
    let Ok(nvs) = EspDefaultNvsPartition::take() else {
        error!("core hardware: NVS unavailable; stop");
        halt_without_led();
    };

    config::runtime::init(Some(nvs.clone()));
    secrets::init(Some(nvs.clone()));
    config::register_modules(&[
        yukumobotics_input::wake_mic::DECL,
        yukumobotics_input::boot_trigger::DECL,
        yukumobotics_input::mpr121_trigger::DECL,
        yukumobotics_input::ld017_trigger::DECL,
        yukumobotics_output::led::DECL,
        yukumobotics_output::speech::DECL,
        yukumobotics_output::servo::DECL,
        yukumobotics_llm::DECL,
        yukumobotics_asr::DECL,
        yukumobotics_tts::aqtk::DECL,
        yukumobotics_tts::doubao::DECL,
    ]);
    // Rev.A takes regulated 5 V only. GPIO1 has no battery divider.
    let (_gpio1, mut claimed) = gpio_map::claim(p.pins);
    let led = bringup::start_led(claimed.led.take());
    let live = config::snapshot();
    let led_cfg = live.led;
    led.breathe(
        rgb(led_cfg.boot),
        led_cfg.boot_breathe_period_ms,
        led_cfg.breathe_min,
        led_cfg.breathe_max,
        led_cfg.breathe_step_ms,
    );

    let psram_total = unsafe { heap_caps_get_total_size(MALLOC_CAP_SPIRAM) };
    info!("Detected PSRAM: {} bytes", psram_total);
    if psram_total == 0 {
        halt_core(
            &led,
            "PSRAM unavailable; check board/module and sdkconfig.defaults PSRAM mode",
        );
    }
    if let Err(err) = secrets::require_runtime_secrets() {
        halt_core(&led, &err);
    }

    let (wifi_modem, bt_modem) = p.modem.split();
    let mut wifi = match EspWifi::new(wifi_modem, sys_loop.clone(), Some(nvs.clone()))
        .and_then(|wifi| BlockingWifi::wrap(wifi, sys_loop.clone()))
    {
        Ok(wifi) => wifi,
        Err(err) => halt_core(&led, &format!("Wi-Fi driver: {err}")),
    };
    if let Err(err) = connect_wifi(&mut wifi, nvs, &sys_loop) {
        halt_core(&led, &err);
    }
    let ip_info = match wifi.wifi().sta_netif().get_ip_info() {
        Ok(info) => info,
        Err(err) => halt_core(&led, &format!("Wi-Fi DHCP: {err}")),
    };
    info!("Wi-Fi ready, DHCP: {ip_info:?}");
    yukumobotics::cloud::wifi_switch::hold(wifi, sys_loop.clone());
    #[cfg(esp_idf_bt_nimble_enabled)]
    if let Err(err) = yukumobotics::cart::start(bt_modem) {
        warn!("cart ble: {err}");
    }
    #[cfg(not(esp_idf_bt_nimble_enabled))]
    drop(bt_modem);
    if let Err(err) = config::start_web() {
        warn!("config web: {err}");
    } else {
        info!("cart page: http://{}/", ip_info.ip);
        info!("config editor: http://{}/config", ip_info.ip);
    }
    diag::log_heap("after wifi");

    self_check::run();
    let hw = bringup::start_optional(claimed, p.i2s0, p.i2s1, p.i2c0, p.i2c1, led);
    let speech = hw.speech.clone();
    let dialog_busy = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut pipeline = yukumobotics_runtime::Pipeline::new();
    pipeline.register(Box::new(hw.touch));
    pipeline.register(Box::new(hw.radar));
    if let Err(err) = yukumobotics::agent::local_feedback::start(
        pipeline,
        dispatcher::SharedLed::new(hw.led.clone()),
        speech.clone(),
        dialog_busy.clone(),
    ) {
        warn!("local feedback: {err}");
        mark_degraded(&hw.led);
    }
    let dialog = Dialog::start(
        hw.speech,
        hw.servo,
        Box::new(yukumobotics::deepseek::DeepseekClient::from_runtime()),
    );
    if let Some(boot_pin) = hw.boot {
        let interrupt = dialog.interrupt_handle();
        if let Err(err) = boot::spawn_watch(boot_pin, move || interrupt.interrupt()) {
            error!("BOOT: {err}; disabling BOOT cancel");
            mark_degraded(&hw.led);
        } else {
            info!("BOOT interrupt ready");
        }
    }

    if let Some(capture) = hw.capture {
        let mut wake = match WakeEngine::new() {
            Ok(wake) => wake,
            Err(err) => {
                error!("wake word: {err}; disabling wake word, recording, and ASR");
                mark_degraded(&hw.led);
                speak_startup(&speech);
                idle_without_mic(&hw.led);
            }
        };
        info!(
            "Wake word ready: fumofumo, model {} bytes, workflow=asr-ws+deepseek",
            wake.model_len()
        );
        let mut recording = match PsramPcmBuffer::allocate(MAX_SAMPLES) {
            Some(buf) => buf,
            None => {
                error!("utterance buffer: PSRAM allocate failed; disabling recording and ASR");
                mark_degraded(&hw.led);
                speak_startup(&speech);
                idle_without_mic(&hw.led);
            }
        };
        diag::log_heap("after recording buffer");
        diag::log_stacks("after capture");
        if hw.degraded {
            mark_degraded(&hw.led);
        } else {
            hw.led.solid(rgb(config::snapshot().led.idle));
        }
        speak_startup(&speech);
        dispatcher::run(
            &capture,
            &mut wake,
            dialog,
            hw.led,
            &mut recording,
            dialog_busy,
        );
    } else {
        mark_degraded(&hw.led);
        speak_startup(&speech);
        idle_without_mic(&hw.led);
    }
}

fn speak_startup(speech: &yukumobotics::tts::speech::SpeechEngine) {
    if !speech.is_ready() {
        return;
    }
    const STARTUP_TURN: u32 = u32::MAX;
    const STARTUP_KOE: &str = "ゆっくりしていってね。";
    speech.begin_turn(STARTUP_TURN);
    match speech.submit_koe(STARTUP_KOE) {
        Ok(()) => {
            info!("startup speak: {STARTUP_KOE}");
            if let Err(err) = speech.wait_done() {
                warn!("startup speak: {err}");
            }
        }
        Err(err) => warn!("startup speak: {err}"),
    }
}

fn idle_without_mic(led: &LedHandle) -> ! {
    warn!("microphone path offline; config page stays available");
    loop {
        let _ = led;
        thread::sleep(Duration::from_secs(1));
    }
}

fn halt_without_led() -> ! {
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}
