//! 触摸和雷达的本地反馈线程。对话忙碌时只闪灯，不抢播报。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use log::warn;

use super::dispatcher::SharedLed;
use crate::{FeedbackKind, FeedbackPolicy, Pipeline};
use yukumobotics_input::{RADAR_KOE, TOUCH_KOE};
use yukumobotics_output::ws2812::Rgb;
use yukumobotics_platform::thread::{self as fw_thread, ThreadConfig};
use yukumobotics_tts::SpeechEngine;

const STACK: usize = 6144;
const POLL: Duration = Duration::from_millis(20);

pub fn start(
    mut pipeline: Pipeline,
    led: SharedLed,
    speech: SpeechEngine,
    dialog_busy: Arc<AtomicBool>,
) -> Result<(), String> {
    fw_thread::spawn(ThreadConfig::new("local-fb", STACK), move || {
        let mut policy = FeedbackPolicy::new();
        loop {
            for event in pipeline.poll() {
                let Some(feedback) = policy.react(&event) else {
                    continue;
                };
                led.set_rgb(Rgb::new(
                    feedback.color[0],
                    feedback.color[1],
                    feedback.color[2],
                ));
                if !dialog_busy.load(Ordering::Relaxed) {
                    let koe = match feedback.kind {
                        FeedbackKind::Touch => TOUCH_KOE.text,
                        FeedbackKind::Radar => RADAR_KOE.text,
                    };
                    if let Err(err) = speech.speak_local(koe) {
                        warn!("local feedback speak: {err}");
                    }
                }
                thread::sleep(feedback.hold);
                led.restore();
            }
            thread::sleep(POLL);
        }
    })
}
