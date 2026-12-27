//! 事件管线与触摸/雷达反馈策略。不创建外设，也不绑定具体云厂商。

mod feedback;
mod pipeline;

pub use feedback::{Feedback, FeedbackKind, FeedbackPolicy};
pub use pipeline::Pipeline;
pub use yukumobotics_core::{Command, Event, Trigger};
