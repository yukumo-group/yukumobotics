# LLM Provider

当前实现是 DeepSeek，代码在 `deepseek/`：`client.rs` 编排 HTTP 流，`request.rs` 构造请求体，`http.rs` 发送 POST。本 crate 读取 `DEEPSEEK_API_KEY`，运行时密钥由装配根调用 `set_api_key` 覆盖。不要在日志里打印密钥或完整请求头。

改事件形状时同步检查 [yukumobotics-runtime](../yukumobotics-runtime/AGENTS.md) 的轮次收集器。用分段文本、多个工具索引、空增量、结束事件和错误响应验证。
