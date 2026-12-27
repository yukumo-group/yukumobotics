# Rust 运行路径

从 [主入口](bin/main.rs) 跟踪初始化、可选外设降级与对话派发。`lib.rs` 管理模块导出、条件编译和板端测试入口。新增二进制时同步 Cargo 清单。

- 应用包留下入口、板级装配、agent 调度、session 编排、cloud、配置网页、cart 和诊断。采集与唤醒在 [yukumobotics-input](../crates/yukumobotics-input/AGENTS.md)，播放与舵机线程在 [yukumobotics-output](../crates/yukumobotics-output/AGENTS.md)，假名处理和合成流水线在 [yukumobotics-tts](../crates/yukumobotics-tts/AGENTS.md)。session 同时碰 input 和 asr，所以留在本包。
- 线程配置先看 [yukumobotics-platform](../crates/yukumobotics-platform/AGENTS.md)，资源诊断看 `diag.rs`。新增大缓冲先确认内部 RAM、PSRAM、DMA 和任务栈用途，板上记录高水位及最小剩余堆。
- 使用 `log` 和入口调用的 `esp_idf_svc::log::EspLogger::initialize_default()`。日志中不要输出凭据、原始音频或完整请求头。网页资源随 Rust 编译嵌入。

## 子目录

- [agent](agent/AGENTS.md)　对话调度与历史
- [audio](audio/AGENTS.md)　采集与播放的应用侧再导出
- [bin](bin/AGENTS.md)　主程序入口。实验入口在 [bin/demo](bin/demo/AGENTS.md)
- [board](board/AGENTS.md)　板级装配；共用总线在 [yukumobotics-board](../crates/yukumobotics-board/AGENTS.md)，输入输出驱动分别在 input / output crate
- [cart](cart/AGENTS.md)　ESP32 端 BLE 与控制页
- [cloud](cloud/AGENTS.md)　网络和凭据
- [config](config/AGENTS.md)　配置入口与网页；结构、NVS 和校验在 [yukumobotics-config](../crates/yukumobotics-config/AGENTS.md)
- [motion](motion/AGENTS.md)　动作线程再导出
- [session](session/AGENTS.md)　录音会话
- [tts](tts/AGENTS.md)　合成流水线再导出
- [wake](wake/AGENTS.md)　唤醒模型嵌入
