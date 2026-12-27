# 固件内部 crate

这里是 `firmware/` workspace 的库。依赖只向下：core 不碰 ESP-IDF；platform 与 config 不互相引用；最终装配留在上级 `yukumobotics` 包。

- [yukumobotics-core](yukumobotics-core/AGENTS.md)　共享类型、声明和 Provider 契约
- [yukumobotics-platform](yukumobotics-platform/AGENTS.md)　线程启动
- [yukumobotics-config](yukumobotics-config/AGENTS.md)　编译默认值、NVS 与校验
- [yukumobotics-build](yukumobotics-build/AGENTS.md)　构建期 env 写入
- [yukumobotics-board](yukumobotics-board/AGENTS.md)　板级驱动
- [yukumobotics-deepseek](yukumobotics-deepseek/AGENTS.md)　DeepSeek 对话 Provider
- [yukumobotics-doubao-asr](yukumobotics-doubao-asr/AGENTS.md)　豆包识别 Provider
- [yukumobotics-aqtk-tts](yukumobotics-aqtk-tts/AGENTS.md)　AquesTalk10 合成 Provider
- [yukumobotics-doubao-tts](yukumobotics-doubao-tts/AGENTS.md)　豆包合成 Provider
- [yukumobotics-boot](yukumobotics-boot/AGENTS.md)　BOOT 触发器
- [yukumobotics-mpr121](yukumobotics-mpr121/AGENTS.md)　触摸触发器
- [yukumobotics-ld017](yukumobotics-ld017/AGENTS.md)　雷达触发器
- [yukumobotics-wake-mic](yukumobotics-wake-mic/AGENTS.md)　麦克风唤醒触发器
- [yukumobotics-led](yukumobotics-led/AGENTS.md)　RGB 执行器
- [yukumobotics-speech](yukumobotics-speech/AGENTS.md)　播报执行器
- [yukumobotics-servo](yukumobotics-servo/AGENTS.md)　舵机执行器
- [yukumobotics-runtime](yukumobotics-runtime/AGENTS.md)　事件管线
