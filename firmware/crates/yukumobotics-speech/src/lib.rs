//! 播报执行器契约。具体合成与功放句柄由应用注入回调，避免本 crate 反向依赖应用。

use yukumobotics_core::{Actuator, Command, ModuleDecl, ModuleRole, PromptTemplate};

pub const PROMPT: PromptTemplate = PromptTemplate {
    id: "speak",
    text: "向用户播报。koe 必须是对应语言的音译假名。",
};

pub const DECL: ModuleDecl =
    ModuleDecl::new("speech", ModuleRole::Actuator).with_prompts(&[PROMPT]);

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
