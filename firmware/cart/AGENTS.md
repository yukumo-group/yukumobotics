# 独立底盘固件

这里是串口接收端，ESP32 发送端在 [src/cart](../src/cart/AGENTS.md)。本目录不参与 Rust 构建。改协议时分别构建两端，记录命令编码、终止符和断线行为。

## 子目录

- [HiwonderCart](HiwonderCart/AGENTS.md)　PlatformIO 工程
