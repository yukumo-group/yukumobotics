# 平台辅助

`thread.rs` 按名称、栈、核和优先级启动 ESP-IDF pthread。栈大小仍由调用方从配置常量传入。资源诊断在 [yukumobotics-runtime](../yukumobotics-runtime/AGENTS.md) 的 `diag.rs`，因为它读取编译期栈常量。
