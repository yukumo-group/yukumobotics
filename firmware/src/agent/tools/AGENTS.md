# 本地工具

在 `mod.rs` 注册名称、目标和执行端，核对 `schema.rs`、对应处理器、提示词与假执行器。工具名和参数影响历史消息兼容性。`speak` 在 `tts.backend=aqtk` 时要 `koe`，`doubao` 时要 `text`。

对缺字段、类型错误、超范围值、未知或未校准轴分别测试。动作通过 ServoSink 下发，语音通过 SpeakSink 排队。用 `fake.rs` 检查拒绝路径没有触发实际输出。
