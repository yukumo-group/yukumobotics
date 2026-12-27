//! 执行器只收命令。安全限位由执行器本地检查。

use super::decl::ModuleDecl;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    SetLed { r: u8, g: u8, b: u8 },
    SpeakKoe { koe: String },
    Pose { axis: String, angle_deg: f32 },
    Animate { name: String },
    Stop,
}

pub trait Actuator: Send {
    fn decl(&self) -> ModuleDecl;
    fn apply(&mut self, command: &Command) -> Result<(), String>;
}
