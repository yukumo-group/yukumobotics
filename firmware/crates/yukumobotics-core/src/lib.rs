//! 跨模块共享的类型、声明和 Provider 契约。不依赖 ESP-IDF，也不读取全局配置。

pub mod actuator;
pub mod cancel;
pub mod chat;
pub mod decl;
pub mod event;
pub mod message;
pub mod provider;
pub mod schema;
pub mod settings;
pub mod sse;
pub mod trigger;

pub use actuator::{Actuator, Command};
pub use cancel::CancelToken;
pub use chat::{ChatDecoder, ChatEvent, ToolSpec};
pub use decl::{ConfigField, EnvKey, ModuleDecl, ModuleRole, PromptTemplate};
pub use event::Event;
pub use message::{Message, ToolCall};
pub use provider::{AsrProvider, LlmProvider, TtsProvider};
pub use sse::SseAssembler;
pub use trigger::Trigger;
