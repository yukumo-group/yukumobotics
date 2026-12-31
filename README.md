# YukumoBotics

一套可拆卸的坐姿布偶机构。ESP32-S3 负责唤醒、采音、语音合成与动作控制，语音识别和对话通过 Wi-Fi 请求云端服务。两只舵机带动手臂，另外两只通过曲柄和连杆驱动左右起伏。

当前硬件为 **Carrier A Rev.C**，处于试装阶段。载板、模块与外壳尚需实物联调。

| 任务 | 入口 |
|---|---|
| 选件和手焊 | [单机物料表](docs/hardware/BOM.md) · [模块尺寸](docs/hardware/MODULES.md) |
| 检查电路和供电 | [KiCad 工程](hardware/kicad/rev-c/README.md) · [接线](docs/hardware/WIRING.md) · [首次上电](docs/hardware/POWER.md) |
| 打印和装配 | [OpenSCAD](hardware/cad/README.md) · [零件与装配顺序](hardware/cad/print/rev-c/MOTION.md) |
| 运行程序 | [固件构建与校准](docs/software/FIRMWARE.md) · [系统架构](docs/ARCHITECTURE.md) · [台架验证](docs/hardware/TESTS.md) |
| 查阅设计依据 | [来源与许可](docs/SOURCES.md) · [设计取舍](docs/decisions/ADR.md) · [验证状态](docs/STATUS.md) |

固件构建需要单独准备 AquesTalk10 引擎和[设备网页依赖](apps/web/README.md)。机械总装可直接用 OpenSCAD 打开。首次插 USB 前断电拔掉 JP1，舵机保持断电。启用 PCA9685 后，回中和动作指令可驱动所有配置轴，旧校准标记不再生效。`pca9685_demo` 与 `combo_demo` 会同时扫动多轴，勿带机构运行。小车按 [UNO 说明](firmware/cart/HiwonderCart/README.md) 使用整行命令；树莓派可用 USB 发送同一套命令，烧录走 `python3 tools/hiwonder_pi.py flash`。
