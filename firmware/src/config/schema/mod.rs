//! 运行时配置的结构体、编译期缺省值和出厂提示。

mod defaults;
mod defaults_parts;
pub(crate) mod devices_cfg;
pub(crate) mod gpio_cfg;
pub(crate) mod prompts;
mod servo_defaults;

pub use defaults::{RuntimeConfig, ServoAxis};
