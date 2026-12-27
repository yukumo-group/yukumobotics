//! 主循环收帧：待命估底噪、唤醒切听写。

use log::info;

use super::{SharedLed, State, idle_color};
use crate::session;
use crate::timing;
use yukumobotics_input::WakeEngine;
use yukumobotics_input::frame::CaptureFrame;
use yukumobotics_input::vad::AmbientNoise;

pub(super) struct FrameCtx<'a> {
    pub state: &'a mut State,
    pub idle_logged: &'a mut bool,
    pub led: &'a SharedLed,
    pub ambient: &'a mut AmbientNoise,
    pub wake: &'a mut WakeEngine,
    pub preroll: &'a mut Vec<i16>,
    pub follow_up: &'a mut bool,
    pub interrupt: &'a super::InterruptHandle,
    pub asr_prefetch: &'a mut Option<session::AsrPrefetch>,
    pub degraded: bool,
}

pub(super) fn process_frame(frame: &CaptureFrame, ctx: &mut FrameCtx<'_>) -> bool {
    match ctx.state {
        State::Idle => {
            observe_ambient(ctx.ambient, frame);
            if !*ctx.idle_logged {
                ctx.led.set_rgb(idle_color(ctx.degraded));
                *ctx.idle_logged = true;
                info!("Listening for fumofumo");
            }
            if ctx.asr_prefetch.is_some() {
                *ctx.asr_prefetch = None;
            }
            if ctx.wake.listen(&frame.pcm) {
                info!("wake: fumofumo noise={}", ctx.ambient.level());
                timing::mark_wake();
                *ctx.preroll = frame.pcm.to_vec();
                *ctx.follow_up = false;
                *ctx.state = State::Listening;
                *ctx.idle_logged = false;
                return true;
            }
        }
        State::Listening => {}
        State::Thinking | State::Speaking => {
            if *ctx.state == State::Thinking && ctx.interrupt.is_playing() {
                *ctx.state = State::Speaking;
            }
        }
    }
    false
}

fn observe_ambient(ambient: &mut AmbientNoise, frame: &CaptureFrame) {
    for &pcm in &frame.pcm {
        ambient.observe_pcm16(pcm);
    }
}
