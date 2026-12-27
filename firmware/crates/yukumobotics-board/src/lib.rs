//! 板级共用层：GPIO 领取、共享 I²C 和纯逻辑限位。输入、输出驱动分别在对应 crate。

pub mod gpio_map;
pub mod i2c_bus;
pub mod safety;
