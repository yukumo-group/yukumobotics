# 事件管线与工具运行

`pipeline.rs` 轮询触发器。`feedback.rs` 把触摸和雷达上升沿译成灯色与短句，并做冷却。对话进行中仍给本地反馈，不取消当前轮次。

`turn/` 收取 LLM 流、合并工具增量、按模块执行工具，并在 speak 分句完整时立刻入队。`tools/` 向 tts / output 要 schema 和执行函数。`history.rs` 按完整轮次裁剪。`session/` 编排 input 录音和 asr 推流。speak 的补全提示和流式分句由 [yukumobotics-tts](../yukumobotics-tts/AGENTS.md) 提供。

语音轮次状态机和 BOOT 取消仍由应用包 dispatcher 执行。不要在 poll 路径做网络请求。回归交错工具调用、字符串转义、半截参数、已提交语音的最终刷新和中途取消。
