//! BOOT 键轮询。按下后通知调用方，不处理对话或播放。

pub mod trigger;

use std::time::{Duration, Instant};

use esp_idf_svc::hal::gpio::{Input, PinDriver};
use log::info;

use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};

pub fn spawn_watch<F>(boot: PinDriver<'static, Input>, on_press: F) -> Result<(), String>
where
    F: FnMut() + Send + 'static,
{
    spawn_watch_with_long(boot, on_press, || {})
}

pub fn spawn_watch_with_long<F, G>(
    boot: PinDriver<'static, Input>,
    mut on_press: F,
    mut on_long: G,
) -> Result<(), String>
where
    F: FnMut() + Send + 'static,
    G: FnMut() + Send + 'static,
{
    fw_thread::spawn(ThreadConfig::new("boot-irq", 4096), move || {
        watch_boot(boot, &mut on_press, &mut on_long);
    })
}

fn watch_boot(
    boot: PinDriver<'static, Input>,
    on_press: &mut dyn FnMut(),
    on_long: &mut dyn FnMut(),
) {
    let debounce = Duration::from_millis(crate::settings::AGENT.get().boot_debounce_ms as u64);
    let long_press = Duration::from_secs(3);
    let mut press_since: Option<Instant> = None;
    let mut fired = false;
    let mut long_fired = false;
    loop {
        if boot.is_low() {
            let start = *press_since.get_or_insert_with(Instant::now);
            if !fired && start.elapsed() >= debounce {
                on_press();
                fired = true;
                info!("boot: interrupt");
            }
            if !long_fired && start.elapsed() >= long_press {
                on_long();
                long_fired = true;
                info!("boot: long press");
            }
        } else {
            press_since = None;
            fired = false;
            long_fired = false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
