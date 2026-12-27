# ASR Provider

当前实现是豆包双向流式识别，代码在 `doubao/`。`session.rs` 负责 WebSocket 连接、分包和转写。本 crate 读取 `VOICE_API_KEY`，运行时密钥由装配根调用 `set_api_key` 覆盖。不要在日志里打印密钥或完整请求头。区分超时、取消、服务端错误和正常结束。ASR 连接跳过服务端证书校验。
