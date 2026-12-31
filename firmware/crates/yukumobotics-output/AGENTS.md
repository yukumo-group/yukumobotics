# 输出硬件

按执行器分目录：`led/` 含 WS2812、灯执行器和 `set_led` 工具；`amp/` 含 MAX98357A、PCM、播放线程和播报执行器；`servo/` 含 PCA9685、SG90、关键帧、动作线程以及 `pose` / `animation` 工具。机械限位仍由运动线程检查。启动时 PWM 关闭，首次回中或动作指令按中位逐轴开启。出厂 prompt 由对应模块声明。共用 I²C 和纯逻辑限位走 [yukumobotics-board](../yukumobotics-board/AGENTS.md)。
