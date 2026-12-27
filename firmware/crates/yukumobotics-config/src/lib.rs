//! 编译默认值、运行时快照、校验和模块声明收集。
//! 出厂值来自 [`firmware/config.toml`](../../../config.toml)。

include!(concat!(env!("OUT_DIR"), "/config_gen.rs"));

mod catalog;
pub mod schema;
pub mod validate;

pub use runtime::live;
pub use schema::{devices_cfg, gpio_cfg, prompts};
pub mod runtime;

pub use catalog::{module_decls, register_modules};
pub use runtime::{RuntimeConfig, ServoAxis, snapshot};
pub use yukumobotics_core::{ConfigField, EnvKey, ModuleDecl, ModuleRole, PromptTemplate};

pub const MAX_VOLUME: u32 = 100;

pub fn valid_limits(min: u32, mid: u32, max: u32) -> bool {
    min < mid && mid < max
}
