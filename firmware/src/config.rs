//! 编译期配置，来源是 [`firmware/config.toml`](../config.toml)。

include!(concat!(env!("OUT_DIR"), "/config_gen.rs"));
