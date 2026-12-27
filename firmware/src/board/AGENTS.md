# 板级装配

共用 GPIO 与 I²C 在 [yukumobotics-board](../../crates/yukumobotics-board/AGENTS.md)，输入驱动在 [yukumobotics-input](../../crates/yukumobotics-input/AGENTS.md)，输出驱动在 [yukumobotics-output](../../crates/yukumobotics-output/AGENTS.md)。`bringup.rs` 领取外设并启动 input / output / tts 句柄，失败只停用对应功能。共用 I²C 上的 PCA9685、MPR121 和雷达 A 经互斥串行访问。`sensors.rs` 把触摸和雷达变化送进触发器通道。变更 GPIO 同步配置默认值、校验、独立 demo 和接线表。主机限位测试命令见共用层 crate 说明。
