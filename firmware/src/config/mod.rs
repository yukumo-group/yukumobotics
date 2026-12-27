//! 应用侧配置入口。结构、NVS 和校验在 `yukumobotics-config`，网页留在本模块。

mod web;

pub use web::start as start_web;
pub use yukumobotics_config::*;
