# 独立底盘固件

这里是串口接收端。ESP32 经 BLE 透传发送端在 [src/cart](../src/cart/AGENTS.md)；树莓派可用 USB 串口发送同一套整行命令，入口见 [hiwonder_pi.py](../../tools/hiwonder_pi.py)。本目录不参与 Rust 构建。两端使用换行结束的整行命令。改协议时分别构建各发送端，记录命令编码、终止符和断线行为。蓝牙模块是串口桥，拔掉后 USB 控制仍应可用。

## 子目录

- [HiwonderCart](HiwonderCart/AGENTS.md)　PlatformIO 工程
