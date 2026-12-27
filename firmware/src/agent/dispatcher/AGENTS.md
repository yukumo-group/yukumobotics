# 轮次状态机

`mod.rs` 负责 Idle、Listening、Thinking、Speaking 的调度，`frame.rs` 消费采集帧。录音和识别由 [yukumobotics-runtime](../../../crates/yukumobotics-runtime/AGENTS.md) 的 session 执行。[本地反馈线程](../local_feedback.rs) 独立收取触摸和雷达事件。切换状态时检查预录帧、环境噪声、唤醒冷却和跟听的归属。对话忙碌时反馈线程只闪灯。

覆盖思考中按 BOOT、播放中按 BOOT、空识别回到待机、播放结束进入跟听。不要在帧处理路径增加阻塞网络请求。
