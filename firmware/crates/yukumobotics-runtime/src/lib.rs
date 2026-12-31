//! 对话调度、事件管线、工具回合、录音识别和触摸/雷达反馈。不创建外设，也不绑定具体云厂商。

pub mod context;
pub mod diag;
pub mod dialog;
pub mod dispatcher;
mod feedback;
pub mod history;
pub mod local_feedback;
mod pipeline;
pub mod prompt;
mod self_check;
mod self_check_speak;
mod serial;
pub mod session;
pub mod timing;
pub mod tools;
pub mod turn;
mod worker;

pub use dialog::{Dialog, InterruptHandle};
pub use dispatcher::SharedLed;
pub use feedback::{Feedback, FeedbackKind, FeedbackPolicy};
pub use history::History;
pub use pipeline::Pipeline;
pub use self_check::run as self_check;
pub use session::{AsrPrefetch, UtteranceResult, capture_utterance, prefetch_asr};
pub use tools::ToolRegistry;
pub use turn::{StreamCollect, run_turn};
pub use yukumobotics_core::{Command, Event, Trigger};

#[allow(dead_code)] // Each consumer uses a subset of the generated tuning tables.
pub(crate) mod tuning {
    include!(concat!(env!("OUT_DIR"), "/tuning.rs"));
}

pub mod settings;
