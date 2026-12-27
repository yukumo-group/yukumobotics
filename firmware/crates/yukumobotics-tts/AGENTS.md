# TTS Provider

`aqtk/` 对接本地 AquesTalk10，读取 `AQTK10_DEV_KEY`。`doubao/` 调用 V3 HTTP 单向流式合成，读取 `VOICE_API_KEY`。运行时密钥由装配根覆盖。`tts.backend=aqtk` 时输入是假名；`doubao` 时对话输入是原文。不要把引擎、生成镜像或授权密钥提交到仓库，也不要在日志里打印密钥或完整请求头。
