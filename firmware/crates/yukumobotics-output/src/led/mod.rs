//! 板载 RGB 执行器。

pub mod color;
pub mod tool;
pub mod ws2812;

use self::ws2812::{LedHandle, Rgb};
use yukumobotics_core::{Actuator, Command, ModuleDecl, ModuleRole, PromptTemplate};

pub const SET_LED: &str =
    "设置板载 RGB 灯颜色。仅在用户明确要求改灯时调用。参数为 r、g、b，范围 0 到 255。";

pub const PROMPT: PromptTemplate = PromptTemplate {
    id: "set_led",
    text: SET_LED,
};

pub const DECL: ModuleDecl = ModuleDecl::new("led", ModuleRole::Actuator)
    .with_sections(&["led"])
    .with_prompts(&[PROMPT]);

pub struct LedActuator {
    led: LedHandle,
}

impl LedActuator {
    pub fn new(led: LedHandle) -> Self {
        Self { led }
    }
}

impl Actuator for LedActuator {
    fn decl(&self) -> ModuleDecl {
        DECL
    }

    fn apply(&mut self, command: &Command) -> Result<(), String> {
        match command {
            Command::SetLed { r, g, b } => {
                self.led.solid(Rgb::new(*r, *g, *b));
                Ok(())
            }
            Command::Stop => Ok(()),
            _ => Err("led actuator rejected command".into()),
        }
    }
}
