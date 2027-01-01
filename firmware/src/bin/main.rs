//! FumoFumo 唤醒后录音，第二种 workflow：双向 WebSocket 识别，再把文本交给 DeepSeek 流式回答。
//! 运行：cargo run --release --bin yukumobotics
//!
//! INMP441 (I2S0): VDD=3V3, GND/L/R=GND, SCK=GPIO15, WS=GPIO16, SD=GPIO17。
//! MAX98357A (I2S1): VIN=AMP_VDD, GND 共地, GAIN=NC, SD 经 U3/R12 接 GPIO47, BCLK=GPIO6, LRC=GPIO7, DIN=GPIO8。
//! 板载 RGB: GPIO48。启动时蓝色呼吸，离线热点蓝灯闪烁，就绪后白光，听音绿光快呼吸。可选硬件失败改橙灯。灯珠亮度受最高亮度限制。
//! 密钥与 Wi-Fi 出厂值来自 firmware/.env，运行后分别在 /config 和 /setup 修改。

use std::thread;
use std::time::Duration;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sys::{MALLOC_CAP_SPIRAM, heap_caps_get_total_size};
use log::{error, info, warn};
use yukumobotics::board::bringup::{self, halt_core, mark_degraded};
use yukumobotics::board::pins;
use yukumobotics::config;
use yukumobotics_cloud::secrets::{self};
use yukumobotics_cloud::wifi::{self, connect_wifi};
use yukumobotics_input::WakeEngine;
use yukumobotics_input::boot;
use yukumobotics_input::record::{MAX_SAMPLES, PsramPcmBuffer};
use yukumobotics_llm::DeepseekClient;
use yukumobotics_output::ws2812::{LedHandle, Rgb};
use yukumobotics_runtime::diag;
use yukumobotics_runtime::{Dialog, SharedLed, dispatcher, local_feedback, self_check};

const MODEL: &[u8] = include_bytes!("../../models/fumofumo.tflite");

fn rgb(channels: [u8; 3]) -> Rgb {
    Rgb::new(channels[0], channels[1], channels[2])
}

fn main() {
    yukumobotics::startup();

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

    config::register_factory_modules();
    yukumobotics_output::playback::set_first_audio_hook(
        yukumobotics_runtime::timing::log_first_audio,
    );
    config::runtime::init(Some(nvs.clone()));
    secrets::init(Some(nvs.clone()));
    config::publish_provider_keys();
    // Rev.C takes regulated 5 V only. GPIO1 has no battery divider.
    let live = config::snapshot();
    let (_gpio1, mut claimed) = pins::claim(p.pins, &live.pins, &live.devices);
    let led = bringup::start_led(claimed.take("led"));
    let led_cfg = live.led;
    led.breathe(
        rgb(led_cfg.boot),
        led_cfg.boot_breathe_period_ms,
        led_cfg.breathe_min,
        led_cfg.breathe_max,
        led_cfg.breathe_step_ms,
    );
    spawn_portal_led(led.clone());

    let psram_total = unsafe { heap_caps_get_total_size(MALLOC_CAP_SPIRAM) };
    info!("Detected PSRAM: {} bytes", psram_total);
    if psram_total == 0 {
        halt_core(
            &led,
            "PSRAM unavailable; check board/module and sdkconfig.defaults PSRAM mode",
        );
    }
    if let Some(err) = secrets::missing_voice_secrets() {
        warn!("{err}; dialog stays offline until keys are saved");
    }

    let (wifi_modem, bt_modem) = p.modem.split();
    let mut wifi = match wifi::create(wifi_modem, sys_loop.clone(), nvs.clone()) {
        Ok(wifi) => wifi,
        Err(err) => halt_core(&led, &format!("Wi-Fi driver: {err}")),
    };
    let mut sta_ready = false;
    if secrets::wifi_ready() {
        match connect_wifi(&mut wifi, nvs, &sys_loop) {
            Ok(()) => sta_ready = true,
            Err(err) => warn!("Wi-Fi STA: {err}; starting offline SoftAP"),
        }
    } else {
        info!("Wi-Fi credentials missing; starting offline SoftAP");
    }
    yukumobotics_cloud::wifi_switch::hold(wifi, sys_loop.clone());
    if !sta_ready {
        if let Err(err) = yukumobotics_cloud::provision::start_portal() {
            halt_core(&led, &format!("SoftAP: {err}"));
        }
    }
    // 离线热点上也要先开网页，舵机在可选外设初始化后才可用。
    static SERVO: std::sync::OnceLock<yukumobotics_output::ServoHandle> =
        std::sync::OnceLock::new();
    if let Err(err) = config::start_web(&SERVO) {
        warn!("config web: {err}");
    }
    if let Some(ip) = yukumobotics_cloud::wifi_switch::sta_ip() {
        if let Ok(parsed) = ip.parse() {
            if let Err(err) = yukumobotics_cloud::start_mdns(parsed) {
                warn!("mDNS: {err}");
            }
        }
        let id = yukumobotics_cloud::identity::get();
        info!("Wi-Fi ready, http://{ip}/");
        info!("mDNS http://{}/", id.local_name());
        info!("config editor: http://{ip}/config");
    } else {
        let ap = yukumobotics_cloud::wifi_switch::ap_ip().unwrap_or_else(|| "192.168.4.1".into());
        info!("Offline mode, join the SoftAP then open http://{ap}/");
        info!("Provisioning page: http://{ap}/setup");
    }
    if let Err(err) = yukumobotics_cloud::provision::spawn_supervisor() {
        warn!("portal supervisor: {err}");
    }
    info!("Hold BOOT 3s to start SoftAP provisioning");
    #[cfg(esp_idf_bt_nimble_enabled)]
    if let Err(err) = yukumobotics::cart::start(bt_modem) {
        warn!("cart ble: {err}");
    }
    #[cfg(not(esp_idf_bt_nimble_enabled))]
    drop(bt_modem);
    diag::log_heap("after wifi");

    self_check();
    let hw = bringup::start_optional(claimed, p.i2s0, p.i2s1, p.i2c0, p.i2c1, led);
    let _ = SERVO.set(hw.servo.clone());
    let speech = hw.speech.clone();
    let dialog_busy = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut pipeline = yukumobotics_runtime::Pipeline::new();
    pipeline.register(Box::new(hw.touch));
    pipeline.register(Box::new(hw.radar));
    if let Err(err) = local_feedback::start(
        pipeline,
        SharedLed::new(hw.led.clone()),
        speech.clone(),
        dialog_busy.clone(),
    ) {
        warn!("local feedback: {err}");
        mark_degraded(&hw.led);
    }
    let dialog = Dialog::start(
        hw.speech,
        hw.servo,
        Box::new(DeepseekClient::from_runtime()),
    );
    if let Some(boot_pin) = hw.boot {
        let interrupt = dialog.interrupt_handle();
        if let Err(err) = boot::spawn_watch_with_long(
            boot_pin,
            move || interrupt.interrupt(),
            || yukumobotics_cloud::provision::request_portal(),
        ) {
            error!("BOOT: {err}; disabling BOOT cancel");
            mark_degraded(&hw.led);
        } else {
            info!("BOOT interrupt ready");
        }
    }

    if let Some(capture) = hw.capture {
        let mut wake = match WakeEngine::new(MODEL) {
            Ok(wake) => wake,
            Err(err) => {
                error!("wake word: {err}; disabling wake word, recording, and ASR");
                mark_degraded(&hw.led);
                speak_startup(&speech);
                dispatcher::run(None, dialog, hw.led, dialog_busy, true);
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
                dispatcher::run(None, dialog, hw.led, dialog_busy, true);
            }
        };
        diag::log_heap("after recording buffer");
        diag::log_stacks("after capture");
        if hw.degraded {
            mark_degraded(&hw.led);
        } else if !yukumobotics_cloud::provision::portal_active() {
            hw.led.solid(rgb(config::snapshot().led.idle));
        }
        speak_startup(&speech);
        dispatcher::run(
            Some(dispatcher::VoiceInput {
                capture: &capture,
                wake: &mut wake,
                recording: &mut recording,
            }),
            dialog,
            hw.led,
            dialog_busy,
            bringup::is_degraded() || hw.degraded,
        );
    } else {
        mark_degraded(&hw.led);
        speak_startup(&speech);
        dispatcher::run(None, dialog, hw.led, dialog_busy, true);
    }
}

fn spawn_portal_led(led: LedHandle) {
    thread::Builder::new()
        .name("portal-led".into())
        .stack_size(4096)
        .spawn(move || {
            let mut portal_lit = false;
            let mut ticks = 0u8;
            loop {
                let portal = yukumobotics_cloud::provision::portal_active();
                if portal {
                    if !portal_lit || ticks % 5 == 0 {
                        let boot = rgb(config::snapshot().led.boot);
                        led.blink(boot, 250, 250);
                    }
                    portal_lit = true;
                    ticks = ticks.wrapping_add(1);
                } else if portal_lit {
                    let live = config::snapshot();
                    if bringup::is_degraded() {
                        led.solid(rgb(live.led.warn));
                    } else {
                        led.solid(rgb(live.led.idle));
                    }
                    portal_lit = false;
                    ticks = 0;
                }
                thread::sleep(Duration::from_millis(200));
            }
        })
        .ok();
}

fn speak_startup(speech: &yukumobotics_tts::SpeechEngine) {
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

fn halt_without_led() -> ! {
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}
