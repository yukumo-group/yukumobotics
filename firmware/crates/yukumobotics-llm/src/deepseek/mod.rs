//! DeepSeek Chat Completions 客户端、HTTP 和请求体。

pub mod client;
pub mod http;
pub mod request;

pub use client::{DeepseekClient, DeepseekConfig, stream_chat};
