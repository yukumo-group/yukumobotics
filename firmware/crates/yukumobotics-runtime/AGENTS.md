# 事件管线

`pipeline.rs` 轮询触发器。第一期忽略 `Touch` 和 `Radar`，不改灯效或动作。语音轮次和 BOOT 取消仍由应用包现有 dispatcher 执行。不要在 poll 路径做网络请求。
