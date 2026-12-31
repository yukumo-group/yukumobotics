//! 舵机执行器契约。姿态和动画通过注入回调执行，限位仍由运动线程检查。

pub mod animation;
pub mod keyframe;
pub mod motion;
pub mod pca9685;
pub mod pose;
pub mod sg90;

use yukumobotics_core::{Actuator, Command, ModuleDecl, ModuleRole, PromptTemplate};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServoAxis {
    #[serde(default)]
    pub calibrated: bool,
    pub channel: u8,
    pub min_us: u32,
    pub max_us: u32,
    pub mid_us: u32,
    pub name: String,
    pub description: String,
}

pub const POSE: &str = "设置一个或多个舵机的当前姿态。需要摆姿势时调用。axes 里每项是轴名称和脉宽 µs。轴名必须是配置里的 unique 名称。";
pub const ANIMATION: &str = "播放一段姿势动画。需要连续动作时调用。keyframes 每项包含时间 t_ms、轴名称 axis 和脉宽 us。t_ms 从动画开始计，单位毫秒。";

pub const POSE_PROMPT: PromptTemplate = PromptTemplate {
    id: "pose",
    text: POSE,
};
pub const ANIMATION_PROMPT: PromptTemplate = PromptTemplate {
    id: "animation",
    text: ANIMATION,
};

pub const DECL: ModuleDecl = ModuleDecl::new("servo", ModuleRole::Actuator)
    .with_sections(&["servos"])
    .with_prompts(&[POSE_PROMPT, ANIMATION_PROMPT]);

pub struct ServoActuator<P, A, S>
where
    P: FnMut(&str, f32) -> Result<(), String> + Send,
    A: FnMut(&str) -> Result<(), String> + Send,
    S: FnMut() -> Result<(), String> + Send,
{
    pose: P,
    animate: A,
    stop: S,
}

impl<P, A, S> ServoActuator<P, A, S>
where
    P: FnMut(&str, f32) -> Result<(), String> + Send,
    A: FnMut(&str) -> Result<(), String> + Send,
    S: FnMut() -> Result<(), String> + Send,
{
    pub fn new(pose: P, animate: A, stop: S) -> Self {
        Self {
            pose,
            animate,
            stop,
        }
    }
}

impl<P, A, S> Actuator for ServoActuator<P, A, S>
where
    P: FnMut(&str, f32) -> Result<(), String> + Send,
    A: FnMut(&str) -> Result<(), String> + Send,
    S: FnMut() -> Result<(), String> + Send,
{
    fn decl(&self) -> ModuleDecl {
        DECL
    }

    fn apply(&mut self, command: &Command) -> Result<(), String> {
        match command {
            Command::Pose { axis, angle_deg } => (self.pose)(axis, *angle_deg),
            Command::Animate { name } => (self.animate)(name),
            Command::Stop => (self.stop)(),
            _ => Err("servo actuator rejected command".into()),
        }
    }
}
