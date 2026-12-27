# 事件管线

`pipeline.rs` 轮询触发器。`feedback.rs` 把触摸和雷达上升沿译成灯色与短句，并做冷却。对话进行中仍给本地反馈，不取消当前轮次。语音轮次和 BOOT 取消仍由应用包现有 dispatcher 执行。不要在 poll 路径做网络请求。
