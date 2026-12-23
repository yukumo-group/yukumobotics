//! 工具注册表：名称、Schema 和执行端。

use serde_json::Value;

use crate::cloud::deepseek::ToolSpec;

mod fake;
mod schema;
mod set_led;
mod speak;

pub use fake::{FakeLed, FakeSpeak};
pub use set_led::NAME as SET_LED;
pub use set_led::execute as set_led_execute;
pub use speak::NAME as SPEAK;
pub use speak::SpeakSink;
pub use speak::execute as speak_execute;

pub trait LedSink {
    fn set_rgb(&mut self, r: u8, g: u8, b: u8) -> Result<(), String>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolTarget {
    LocalLed,
    Speak,
}

#[derive(Clone, Debug)]
pub struct ToolEntry {
    pub name: String,
    pub description: String,
    pub parameters: Value,
    pub target: ToolTarget,
}

pub struct ToolRegistry {
    tools: Vec<ToolEntry>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self { tools: Vec::new() }
    }

    pub fn register_local_led(&mut self) {
        self.insert(ToolEntry {
            name: set_led::NAME.into(),
            description: set_led::DESCRIPTION.into(),
            parameters: set_led::parameters(),
            target: ToolTarget::LocalLed,
        });
    }

    pub fn register_speak(&mut self) {
        self.insert(ToolEntry {
            name: speak::NAME.into(),
            description: speak::DESCRIPTION.into(),
            parameters: speak::parameters(),
            target: ToolTarget::Speak,
        });
    }

    fn insert(&mut self, entry: ToolEntry) {
        if self.tools.iter().any(|tool| tool.name == entry.name) {
            return;
        }
        self.tools.push(entry);
    }

    pub fn get(&self, name: &str) -> Option<&ToolEntry> {
        self.tools.iter().find(|tool| tool.name == name)
    }

    pub fn specs(&self) -> Vec<ToolSpec> {
        let prompts = crate::config::snapshot().prompts;
        self.tools
            .iter()
            .map(|tool| {
                let description = match tool.target {
                    ToolTarget::LocalLed => prompts.set_led.clone(),
                    ToolTarget::Speak => prompts.speak.clone(),
                };
                ToolSpec::function(tool.name.clone(), description, tool.parameters.clone())
            })
            .collect()
    }

    pub fn validate(&self, name: &str, arguments: &str) -> Result<(), String> {
        let tool = self
            .get(name)
            .ok_or_else(|| format!("unknown tool {name}"))?;
        schema::validate_limited(&tool.parameters, arguments, arg_limit(tool))?;
        Ok(())
    }

    pub fn execute(
        &self,
        name: &str,
        arguments: &str,
        led: &mut dyn LedSink,
        speak: &mut dyn SpeakSink,
    ) -> Result<String, String> {
        let tool = self
            .get(name)
            .ok_or_else(|| format!("unknown tool {name}"))?;
        schema::validate_limited(&tool.parameters, arguments, arg_limit(tool))?;
        match tool.target {
            ToolTarget::LocalLed => set_led::execute(arguments, led),
            ToolTarget::Speak => speak::execute(arguments, speak),
        }
    }
}

fn arg_limit(tool: &ToolEntry) -> usize {
    let live = crate::config::snapshot();
    match tool.target {
        ToolTarget::Speak => live.speech.max_speak_arg_bytes,
        ToolTarget::LocalLed => live.agent.max_arg_bytes,
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}
