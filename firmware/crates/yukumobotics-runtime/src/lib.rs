//! 事件管线与 Phase A 调度策略。不创建外设，也不绑定具体云厂商。

mod pipeline;

pub use pipeline::Pipeline;
pub use yukumobotics_core::{Command, Event, Trigger};
