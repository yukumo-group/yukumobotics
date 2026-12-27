# 轮次状态机

`mod.rs` 负责 Idle、Listening、Thinking、Speaking 的调度，`frame.rs` 消费采集帧。每轮先让 [runtime 管线](../../../crates/yukumobotics-runtime/AGENTS.md) 收取已注册触发器事件。切换状态时检查预录帧、环境噪声、唤醒冷却和跟听的归属。

覆盖思考中按 BOOT、播放中按 BOOT、空识别回到待机、播放结束进入跟听。不要在帧处理路径增加阻塞网络请求。
