# ESP32 端 BLE 与控制页

`ble.rs` 发现 FFE0 服务与 FFE1 特征，`mod.rs` 校验命令，`web.rs` 提供页面和 API。修改页面后从 `firmware/` 运行 `node --check src/cart/page.js`，再编译以更新嵌入内容。

**当前整行命令与 [UNO 单字符协议](../../cart/HiwonderCart/README.md) 不兼容。** 连接时的 PING 含右转字符 G。断开电机供电再验证。修改协议需同步检查握手、消息边界、未知命令、停止与断连，不能用 BLE 连接成功代替控制验证。

本版继续提供已标记退役的 HTML/JS；下一版网页通过设备 REST API 实现遥控。
