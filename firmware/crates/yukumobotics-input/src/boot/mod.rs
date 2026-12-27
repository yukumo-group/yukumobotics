//! BOOT 键轮询。按下后通知调用方，不处理对话或播放。

pub mod trigger;

use std::time::{Duration, Instant};

use esp_idf_svc::hal::gpio::{Input, PinDriver};
use log::info;

use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};

pub fn spawn_watch<F>(boot: PinDriver<'static, Input>, mut on_press: F) -> Result<(), String>
where
    F: FnMut() + Send + 'static,
{
    fw_thread::spawn(ThreadConfig::new("boot-irq", 4096), move || {
        watch_boot(boot, &mut on_press);
    })
}

fn watch_boot(boot: PinDriver<'static, Input>, on_press: &mut dyn FnMut()) {
    let debounce =
        Duration::from_millis(yukumobotics_config::snapshot().agent.boot_debounce_ms as u64);
    let mut press_since: Option<Instant> = None;
    let mut fired = false;
    loop {
        if boot.is_low() {
            let start = *press_since.get_or_insert_with(Instant::now);
            if !fired && start.elapsed() >= debounce {
                on_press();
                fired = true;
                info!("boot: interrupt");
            }
        } else {
            press_since = None;
            fired = false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
