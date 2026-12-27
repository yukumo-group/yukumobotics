//! 事件管线、工具回合、录音识别和触摸/雷达反馈。不创建外设，也不绑定具体云厂商。

mod feedback;
pub mod history;
mod pipeline;
mod serial;
pub mod session;
pub mod timing;
pub mod tools;
pub mod turn;

pub use feedback::{Feedback, FeedbackKind, FeedbackPolicy};
pub use history::History;
pub use pipeline::Pipeline;
pub use session::{AsrPrefetch, UtteranceResult, capture_utterance, prefetch_asr};
pub use tools::ToolRegistry;
pub use turn::{StreamCollect, run_turn};
pub use yukumobotics_core::{Command, Event, Trigger};
