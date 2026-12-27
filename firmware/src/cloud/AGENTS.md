# 网络和凭据

`wifi.rs`、`wifi_switch.rs` 和 `wifi_cache.rs` 分别处理连接、切换与缓存。`secrets.rs` 和 `secrets_store.rs` 管理凭据。修改时检查首次启动、留空保留原值、切换失败回滚及日志脱敏。

语音识别在 [yukumobotics-asr](../../crates/yukumobotics-asr/AGENTS.md)。对话流拼包在 [yukumobotics-core](../../crates/yukumobotics-core/AGENTS.md)。LLM 客户端在 [yukumobotics-llm](../../crates/yukumobotics-llm/AGENTS.md)。合成在 [yukumobotics-tts](../../crates/yukumobotics-tts/AGENTS.md)，豆包识别与合成共用 `VOICE_API_KEY`。区分超时、取消、服务端错误和正常结束。评估连接安全性时核对 ESP-IDF 的 TLS 配置与实际客户端选项。
