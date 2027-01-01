# 网络和凭据

`wifi.rs`、`wifi_switch.rs` 和 `wifi_cache.rs` 分别处理连接、切换与缓存。SoftAP 地址是 `192.168.4.1`，DHCP 把 DNS 指到本机。`provision.rs` 在无凭据、STA 失败、STA 丢失或长按 BOOT 时开 SoftAP。无 STA 时保持热点，作为离线模式入口；连上家庭网后短暂保留热点，再自动关闭。已联网时手动打开的热点仍按超时关闭。`dns.rs` 劫持热点上的 A 查询，`mdns.rs` 发布 `yukumo-xxxx.local`，`identity.rs` 用 STA MAC 生成主机名和开放热点名。`secrets.rs` 和 `secrets_store.rs` 只存凭据。保存后由装配根把密钥交给 llm / asr / tts。修改时检查首次启动、留空保留原值、切换失败回滚及日志脱敏。家庭 Wi-Fi 密码不能打到日志。

语音识别在 [yukumobotics-asr](../yukumobotics-asr/AGENTS.md)。LLM 客户端在 [yukumobotics-llm](../yukumobotics-llm/AGENTS.md)。合成在 [yukumobotics-tts](../yukumobotics-tts/AGENTS.md)，豆包识别与合成共用 `VOICE_API_KEY`。区分超时、取消、服务端错误和正常结束。评估连接安全性时核对 ESP-IDF 的 TLS 配置与实际客户端选项。配置网页留在应用包。
