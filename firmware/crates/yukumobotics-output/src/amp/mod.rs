//! 播报执行器契约。具体合成与功放句柄由应用注入回调，避免本 crate 反向依赖应用。

pub mod max98357a;
pub mod pcm;
pub mod playback;

use yukumobotics_core::{Actuator, Command, ModuleDecl, ModuleRole};

pub const DECL: ModuleDecl =
    ModuleDecl::new("speech", ModuleRole::Actuator).with_sections(&["speech"]);

pub struct SpeechActuator<F>
where
    F: FnMut(&str) -> Result<(), String> + Send,
{
    speak: F,
}

impl<F> SpeechActuator<F>
where
    F: FnMut(&str) -> Result<(), String> + Send,
{
    pub fn new(speak: F) -> Self {
        Self { speak }
    }
}

impl<F> Actuator for SpeechActuator<F>
where
    F: FnMut(&str) -> Result<(), String> + Send,
{
    fn decl(&self) -> ModuleDecl {
        DECL
    }

    fn apply(&mut self, command: &Command) -> Result<(), String> {
        match command {
            Command::SpeakKoe { koe } => (self.speak)(koe),
            Command::Stop => Ok(()),
            _ => Err("speech actuator rejected command".into()),
        }
    }
}
