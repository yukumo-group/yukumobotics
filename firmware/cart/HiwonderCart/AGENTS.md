# PlatformIO 工程

在本目录用 `pio run -e uno` 编译，环境为 Arduino Uno、atmelavr，串口 9600。端口通过运行参数选择，不提交设备路径、序列号或 `.pio/` 缓存。树莓派代烧录走仓库根目录的 `python3 tools/hiwonder_pi.py flash`。

上传会写设备。先断开电机电源并拔下占用串口的蓝牙模块。联调前阅读 [命令映射与已知限制](README.md)，断电检查控制器型号、轮向和停止条件。

## 子目录

- [include](include/AGENTS.md)　UNO 公共头文件
- [lib](lib/AGENTS.md)　UNO 局部库
- [src](src/AGENTS.md)　底盘执行路径
- [test](test/AGENTS.md)　底盘测试
