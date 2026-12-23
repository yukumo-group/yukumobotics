//! 编译期默认值来自 [`firmware/config.toml`](../config.toml)。
//! 超时、角色提示、舵机、GPIO 和工具 prompt 由 [`runtime`] 在运行时读写。

include!(concat!(env!("OUT_DIR"), "/config_gen.rs"));

mod defaults;
mod defaults_parts;
pub(crate) mod devices_cfg;
pub(crate) mod gpio_cfg;
pub mod live;
pub(crate) mod prompts;
pub mod runtime;
mod servo_defaults;
mod store;
pub(crate) mod validate;
mod validate_pins;
mod web;
mod web_context;
mod web_page;

pub use runtime::{RuntimeConfig, ServoAxis, snapshot};
pub use web::start as start_web;
