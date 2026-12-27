//! 编译期默认值来自 [`firmware/config.toml`](../config.toml)。
//! 超时、角色提示、舵机、GPIO 和工具 prompt 由 [`runtime`] 在运行时读写。

include!(concat!(env!("OUT_DIR"), "/config_gen.rs"));

mod schema;
pub(crate) mod validate;
mod web;

pub use runtime::live;
pub(crate) use schema::{devices_cfg, gpio_cfg, prompts};
pub mod runtime;

pub use runtime::{RuntimeConfig, ServoAxis, snapshot};
pub use web::start as start_web;
