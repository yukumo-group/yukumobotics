# 板级装配

驱动在 [yukumobotics-board](../../crates/yukumobotics-board/AGENTS.md)。`bringup.rs` 装配可选模块，失败只停用对应功能。共用 I²C 上的 PCA9685、MPR121 和雷达 A 经互斥串行访问。`sensors.rs` 把触摸和雷达变化送进触发器通道。变更 GPIO 同步配置默认值、校验、独立 demo 和接线表。主机限位测试命令见板级 crate 说明。
