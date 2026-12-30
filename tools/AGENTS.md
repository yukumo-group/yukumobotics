# 工具入口

在仓库根目录执行 `python3 tools/stl_bounds.py <文件.stl>`，可同时传入多个文件。省略参数时读取上游解压目录。脚本用标准库读取二进制和 ASCII STL，返回原坐标下各轴跨度。

`python3 tools/stl_preview.py <文件.stl>` 需要 Matplotlib，输出相对于运行目录的 hardware/cad/preview。检查 XY、XZ 比例和同名文件覆盖。预览不能代替 [实体回归](../hardware/cad/AGENTS.md)。训练工具有独立的 Python 环境。

`python3 tools/hiwonder_pi.py flash` 在本机编译 HiwonderCart，把 `firmware.hex` 拷到树莓派，再经 USB 用 avrdude 写入 Uno。地址和用户写在环境变量或 Git 忽略的 `tools/hiwonder_pi.local`，密码只来自 `PI_SSH_PASSWORD`、`--password` 或交互输入。烧录会写设备，先断开电机电源并拔下占用串口的蓝牙模块。`deploy-gui` 把 [hiwonder_cart_gui.py](hiwonder_cart_gui.py) 装到树莓派桌面；界面与 ESP32 使用同一套整行协议。`ping` 只做握手和停车。

## 子目录

- [wakeword](wakeword/AGENTS.md)　唤醒词训练
