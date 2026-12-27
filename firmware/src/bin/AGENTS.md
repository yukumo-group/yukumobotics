# 可执行入口

以 [Cargo 清单](../../Cargo.toml) 的 bin 名为准，`main.rs` 对应 `yukumobotics`。新入口沿用补丁链接、日志初始化和 `gpio_map::safe_start()` 的启动顺序。分别检查外设所有权与未连接时的退出行为。

- 只验证构建时用 `cargo check --locked --bins`。单个入口用 `cargo check --locked --bin <名称>`。
- `pca9685_demo` 和 `combo_demo` 会同时扫动 CH0–5，强制 CH0–3 为 500–2800 µs，绕过主程序校准。断开舵机，用仪器查波形。联合 demo 还会尝试连接 BLE，断开底盘电机供电。
- 音频实验区分合成测速、单向采播、双工和按键回放。准备实机前核对 JP1、功放静音和音量，见 [固件实验](../../../docs/software/FIRMWARE.md)。
