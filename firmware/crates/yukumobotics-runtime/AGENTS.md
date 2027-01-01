# 对话调度与工具运行

`dialog.rs` 和 `worker.rs` 跑一轮对话。`dispatcher/` 切换 Idle / Listening / Thinking / Speaking，BOOT 取消本轮。`prompt.rs` 拼接角色、speak prompt、工具 prompt 和启动时配置的轴。`context.rs` 给网页查看和清空历史。`local_feedback.rs` 处理触摸和雷达。`self_check.rs` 与 `self_check_speak.rs` 做启动自检。`diag.rs` 记录堆和栈余量。

`pipeline.rs` 轮询触发器。`feedback.rs` 把触摸和雷达上升沿译成灯色与短句，并做冷却。对话进行中仍给本地反馈，不取消当前轮次。

`turn/` 收取 LLM 流、合并工具增量、按模块执行工具，并在 speak 分句完整时立刻入队。`tools/` 向 tts / output 要 schema 和执行函数。`history.rs` 按完整轮次裁剪。`session/` 编排 input 录音和 asr 推流。跟听预连要等本轮 LLM HTTPS 结束后再开，避免和对话 TLS 同时占内部 RAM。speak 的补全提示和流式分句由 [yukumobotics-tts](../yukumobotics-tts/AGENTS.md) 提供。自检里的 SSE 解码用 [yukumobotics-llm](../yukumobotics-llm/AGENTS.md) 的 `ChatDecoder`。

不要在 poll 路径做网络请求。回归交错工具调用、字符串转义、半截参数、已提交语音的最终刷新和中途取消。
