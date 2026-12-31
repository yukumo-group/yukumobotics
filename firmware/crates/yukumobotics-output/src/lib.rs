//! 输出硬件：灯、功放、舵机，以及播放、动作线程和对应执行器。

pub mod amp;
pub mod led;
pub mod servo;

pub use amp::SpeechActuator;
pub use amp::max98357a;
pub use amp::pcm;
pub use amp::pcm::PcmChunk;
pub use amp::playback;
pub use amp::playback::PlaybackHandle;
pub use led::LedActuator;
pub use led::tool::LedSink;
pub use led::ws2812;
pub use servo::ServoActuator;
pub use servo::keyframe::Keyframe;
pub use servo::motion;
pub use servo::motion::{ServoHandle, start as start_motion};
pub use servo::pca9685;
pub use servo::pose::ServoSink;
pub use servo::sg90;

pub mod speech {
    pub use super::amp::{DECL, SpeechActuator};
}

pub mod tools {
    pub use crate::led::tool::{
        LedSink, NAME as SET_LED, execute as set_led_execute, parameters as set_led_parameters,
    };
    pub use crate::servo::animation::{
        MAX_ARG_BYTES as ANIMATION_MAX_ARG_BYTES, NAME as ANIMATION, execute as animation_execute,
        parameters as animation_parameters,
    };
    pub use crate::servo::pose::{
        MAX_ARG_BYTES as POSE_MAX_ARG_BYTES, NAME as POSE, ServoSink, execute as pose_execute,
        parameters as pose_parameters,
    };
}

#[allow(dead_code)] // Each consumer uses a subset of the generated tuning tables.
pub(crate) mod tuning {
    include!(concat!(env!("OUT_DIR"), "/tuning.rs"));
}

pub mod settings;
