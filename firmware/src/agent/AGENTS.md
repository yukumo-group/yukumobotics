# 对话调度与历史

`dialog.rs`、`worker.rs` 与 dispatcher 连接主循环和对话线程。取消令牌贯穿网络、工具与播放。调整生命周期时检查历史裁剪、取消后未完成的工具链和迟到回调。`prompt.rs` 只拼接角色、当前 speak prompt、各工具 prompt 和已校准轴说明。工具回合、历史裁剪和工具注册在 [yukumobotics-runtime](../../crates/yukumobotics-runtime/AGENTS.md)。`local_feedback.rs` 同时用 runtime 策略、output 灯和 tts 短句，所以留在本包。

`self_check.rs` 与 `self_check_speak.rs` 是板端自检，受运行配置控制。优先用假执行器扩展回归样例。编译通过不能证明自检实际执行，实机查看 `self-check` 日志。

## 子目录

- [dispatcher](dispatcher/AGENTS.md)　轮次状态机
