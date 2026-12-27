# 网络和凭据

`wifi.rs`、`wifi_switch.rs` 和 `wifi_cache.rs` 分别处理连接、切换与缓存。`secrets.rs` 和 `secrets_store.rs` 管理凭据。修改时检查首次启动、留空保留原值、切换失败回滚及日志脱敏。

`asr.rs` 负责语音 WebSocket，`http.rs` 和 `sse.rs` 提供对话流基础。区分超时、取消、服务端错误和正常结束。用合成数据测试拆包和复用缓冲区，避免提交真实转写和请求。评估连接安全性时核对 ESP-IDF 的 TLS 配置与实际客户端选项。

## 子目录

- [deepseek](deepseek/AGENTS.md)　流式对话客户端
