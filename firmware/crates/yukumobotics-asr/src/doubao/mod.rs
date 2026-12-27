//! 豆包双向流式识别：会话、协议和回包解析。

pub mod parse;
pub mod proto;
pub mod session;

pub use session::{AsrSession, transcribe_and_print};
