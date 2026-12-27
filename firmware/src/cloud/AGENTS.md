# 网络和凭据

`wifi.rs`、`wifi_switch.rs` 和 `wifi_cache.rs` 分别处理连接、切换与缓存。`secrets.rs` 和 `secrets_store.rs` 管理凭据。修改时检查首次启动、留空保留原值、切换失败回滚及日志脱敏。

语音 WebSocket 在 [yukumobotics-doubao-asr](../../crates/yukumobotics-doubao-asr/AGENTS.md)。对话流拼包在 [yukumobotics-core](../../crates/yukumobotics-core/AGENTS.md)。DeepSeek 客户端在 [yukumobotics-deepseek](../../crates/yukumobotics-deepseek/AGENTS.md)。豆包合成在 [yukumobotics-doubao-tts](../../crates/yukumobotics-doubao-tts/AGENTS.md)，与识别共用 `VOICE_API_KEY`。区分超时、取消、服务端错误和正常结束。评估连接安全性时核对 ESP-IDF 的 TLS 配置与实际客户端选项。
