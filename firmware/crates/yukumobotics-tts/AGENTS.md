# TTS Provider

`aqtk/` 对接本地 AquesTalk10，读取 `AQTK10_DEV_KEY`，声明 speak 出厂 prompt，并整理 `koe*`。汉字查音、词组覆盖与声调拟音在 `aqtk/mandarin/`，数据来源和重建步骤见该目录 README。`doubao/` 调用 V3 HTTP 单向流式合成，读取 `VOICE_API_KEY`，并声明原文规则的 speak 出厂 prompt。`speak/` 按 `tts.backend` 校验 `koe` 或 `text`、分块、解码流式参数，并提供缺原文或未调用 speak 时的补全提示。`pipeline/` 用 output 的播放句柄驱动合成线程。运行时密钥由装配根覆盖。`tts.backend=aqtk` 时 `koe` 可传中文原文或假名；`doubao` 时对话输入是原文，启动句和触摸/雷达短句仍走本地假名。不要把引擎、生成镜像或授权密钥提交到仓库，也不要在日志里打印密钥或完整请求头。
