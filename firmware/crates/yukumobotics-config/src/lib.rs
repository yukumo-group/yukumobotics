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

pub mod store;

use std::sync::OnceLock;

/// The application supplies a projection from its current configuration at startup.
pub struct View<T>(OnceLock<fn() -> T>);
impl<T> View<T> {
    pub const fn new() -> Self {
        Self(OnceLock::new())
    }
    pub fn bind(&self, read: fn() -> T) {
        self.0.set(read).expect("settings already bound");
    }
    pub fn get(&self) -> T {
        self.0.get().expect("settings not bound")()
    }
}
