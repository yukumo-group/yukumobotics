# UNO 履带底盘整行协议

本程序对接本仓库 ESP32 网页控制和树莓派 USB 串口。串口 **9600**，命令以换行结束，大小写不敏感。连接后的 `PING` 只作握手，不再按单字符拆开。官方手机蓝牙遥控的 `A`/`E`/`C`/`G`/`I` 单字符不再执行。

USB 与 HiWonder 蓝牙模块共用 Uno 的 Serial。蓝牙模块是透传桥，固件不依赖模块在位；拔掉后树莓派仍可通过 USB 发送同一套命令。烧录时必须拔掉模块，否则会占用串口。

| 命令 | 动作 |
|---|---|
| `PING` | 回复 `OK pong` |
| `F` / `B` / `L` / `R` | 前进、后退、原地左转、原地右转 |
| `STOP` 或 `S` | 闭环零速，保持速度环，便于马上换向 |
| `HALT` | 开环 PWM 置 0，切断电机输出 |
| `SPEED n` | 方向键速度，`n` 为 0–100 |
| `MOTOR left right` | 左右轮百分比，范围 -100–100 |
| `RGB r g b` | 彩灯 |
| `BEEP freq ms` | 蜂鸣 |
| `SCAN` / `PINS` | I²C 扫描和脚位说明 |

网页或树莓派界面按住方向键时约每 150 ms 重发一次。松开方向键发送 `STOP`，仍留在闭环，下一次换向不用重新进入速度环。`HALT` 才把左右电机切到开环 PWM 0，用来消除停车啸叫。超过 400 ms 没有新的运动命令则闭环零速。未知命令、超长行和缺参数回 `ERR`。BLE 断开或 USB 停止刷新后，底盘靠超时停车。

在本目录运行 `pio run -e uno` 编译。本机上传时拔下占用串口的蓝牙模块，使用 `pio run -t upload --upload-port <端口>` 指定设备。树莓派与 Uno 用 USB 连接时，在仓库根目录运行 `python3 tools/hiwonder_pi.py flash`：本机编译，拷贝 hex，再在派上用 avrdude 写入。`python3 tools/hiwonder_pi.py deploy-gui --launch` 把桌面方向键界面装到树莓派。地址写在 `PI_HOST` 或 Git 忽略的 `tools/hiwonder_pi.local`。联调前断开电机供电，先架空履带。
