# 固件内部 crate

这里是 `firmware/` workspace 的库。依赖只向下：core 不碰 ESP-IDF；platform 与 config 不互相引用；最终装配留在上级 `yukumobotics` 包。

- [yukumobotics-core](yukumobotics-core/AGENTS.md)　共享类型、声明和 Provider 契约
- [yukumobotics-platform](yukumobotics-platform/AGENTS.md)　线程启动
- [yukumobotics-config](yukumobotics-config/AGENTS.md)　通用 NVS 存储与只读配置视图
- [yukumobotics-build](yukumobotics-build/AGENTS.md)　构建期 env 写入
- [yukumobotics-board](yukumobotics-board/AGENTS.md)　共用 GPIO 与 I²C
- [yukumobotics-input](yukumobotics-input/AGENTS.md)　输入硬件、采集、录音、VAD 与唤醒
- [yukumobotics-output](yukumobotics-output/AGENTS.md)　输出硬件、播放、舵机线程与灯/动作工具
- [yukumobotics-llm](yukumobotics-llm/AGENTS.md)　对话 Provider
- [yukumobotics-asr](yukumobotics-asr/AGENTS.md)　识别 Provider
- [yukumobotics-tts](yukumobotics-tts/AGENTS.md)　合成 Provider、speak 契约与合成流水线
- [yukumobotics-cloud](yukumobotics-cloud/AGENTS.md)　Wi-Fi 与运行时凭据
- [yukumobotics-runtime](yukumobotics-runtime/AGENTS.md)　对话调度、事件管线、工具回合与录音识别
