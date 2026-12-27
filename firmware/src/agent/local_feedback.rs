//! 触摸和雷达的本地反馈线程。对话忙碌时只闪灯，不抢播报。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use log::warn;

use super::dispatcher::SharedLed;
use crate::board::ws2812::Rgb;
use crate::thread::{self as fw_thread, ThreadConfig};
use crate::tts::speech::SpeechEngine;
use yukumobotics_ld017::RADAR_KOE;
use yukumobotics_mpr121::TOUCH_KOE;
use yukumobotics_runtime::{FeedbackKind, FeedbackPolicy, Pipeline};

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
