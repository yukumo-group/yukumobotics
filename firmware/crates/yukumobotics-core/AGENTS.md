# 共享类型

本 crate 不依赖 ESP-IDF，也不读取全局配置。消息、取消令牌、SSE、ChatEvent、工具 schema、`ModuleDecl`、事件、Trigger / Actuator 契约和 LLM/ASR/TTS 接口放在这里。应用侧旧路径可以再导出，实现以本 crate 为准。
