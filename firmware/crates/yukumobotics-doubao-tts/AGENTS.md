# 豆包 TTS Provider

`client.rs` 调用 V3 HTTP 单向流式合成，请求 PCM。本 crate 读取 `VOICE_API_KEY`，运行时密钥由装配根调用 `set_api_key` 覆盖。输入是汉字或原文，不是假名。不要在日志里打印密钥或完整请求头。
