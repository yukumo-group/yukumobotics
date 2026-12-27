//! 工具注册表：向模块要 schema 和执行函数，继续给 dialog / turn 用。

use serde_json::Value;

use yukumobotics_core::ToolSpec;

mod fake;

pub use fake::{FakeLed, FakeServo, FakeSpeak};
pub use yukumobotics_output::tools::{
    ANIMATION, LedSink, POSE, SET_LED, ServoSink, set_led_execute,
};
pub use yukumobotics_tts::speak::{NAME as SPEAK, SpeakSink, execute as speak_execute};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolTarget {
    LocalLed,
    Speak,
    Pose,
    Animation,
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

    pub fn local() -> Self {
        let mut registry = Self::new();
        registry.register_local_led();
        registry.register_speak();
        registry.register_pose();
        registry.register_animation();
        registry
    }

    pub fn register_local_led(&mut self) {
        self.insert(ToolEntry {
            name: SET_LED.into(),
            description: String::new(),
            parameters: yukumobotics_output::tools::set_led_parameters(),
            target: ToolTarget::LocalLed,
        });
    }

    pub fn register_speak(&mut self) {
        self.insert(ToolEntry {
            name: SPEAK.into(),
            description: String::new(),
            parameters: yukumobotics_tts::speak_parameters(),
            target: ToolTarget::Speak,
        });
    }

    pub fn register_pose(&mut self) {
        self.insert(ToolEntry {
            name: POSE.into(),
            description: String::new(),
            parameters: yukumobotics_output::tools::pose_parameters(),
            target: ToolTarget::Pose,
        });
    }

    pub fn register_animation(&mut self) {
        self.insert(ToolEntry {
            name: ANIMATION.into(),
            description: String::new(),
            parameters: yukumobotics_output::tools::animation_parameters(),
            target: ToolTarget::Animation,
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
        let prompts = yukumobotics_config::snapshot().prompts;
        self.tools
            .iter()
            .map(|tool| {
                let description = match tool.target {
                    ToolTarget::LocalLed => prompts.set_led.clone(),
                    ToolTarget::Speak => yukumobotics_tts::speak_prompt(),
                    ToolTarget::Pose => prompts.pose.clone(),
                    ToolTarget::Animation => prompts.animation.clone(),
                };
                ToolSpec::function(tool.name.clone(), description, tool_parameters(tool))
            })
            .collect()
    }

    pub fn validate(&self, name: &str, arguments: &str) -> Result<(), String> {
        let tool = self
            .get(name)
            .ok_or_else(|| format!("unknown tool {name}"))?;
        yukumobotics_core::schema::validate_limited(
            &tool_parameters(tool),
            arguments,
            arg_limit(tool),
        )?;
        Ok(())
    }

    pub fn execute(
        &self,
        name: &str,
        arguments: &str,
        led: &mut dyn LedSink,
        speak: &mut dyn SpeakSink,
        servo: &mut dyn ServoSink,
    ) -> Result<String, String> {
        let tool = self
            .get(name)
            .ok_or_else(|| format!("unknown tool {name}"))?;
        yukumobotics_core::schema::validate_limited(
            &tool_parameters(tool),
            arguments,
            arg_limit(tool),
        )?;
        match tool.target {
            ToolTarget::LocalLed => yukumobotics_output::tools::set_led_execute(arguments, led),
            ToolTarget::Speak => yukumobotics_tts::speak_execute(arguments, speak),
            ToolTarget::Pose => yukumobotics_output::tools::pose_execute(arguments, servo),
            ToolTarget::Animation => {
                yukumobotics_output::tools::animation_execute(arguments, servo)
            }
        }
    }
}

fn tool_parameters(tool: &ToolEntry) -> serde_json::Value {
    if tool.target == ToolTarget::Speak {
        yukumobotics_tts::speak_parameters()
    } else {
        tool.parameters.clone()
    }
}

fn arg_limit(tool: &ToolEntry) -> usize {
    let live = yukumobotics_config::snapshot();
    match tool.target {
        ToolTarget::Speak => live.speech.max_speak_arg_bytes,
        ToolTarget::LocalLed => live.agent.max_arg_bytes,
        ToolTarget::Pose => yukumobotics_output::tools::POSE_MAX_ARG_BYTES,
        ToolTarget::Animation => yukumobotics_output::tools::ANIMATION_MAX_ARG_BYTES,
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}
