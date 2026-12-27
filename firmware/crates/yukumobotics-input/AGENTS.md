# 输入硬件

按器件分目录：`inmp441/`、`boot/`、`mpr121/`、`ld017/`、`mpu6050/`、`battery/`。采集、帧、录音、VAD 和电平在 `audio/`。唤醒检测和麦克风触发器在 `wake/`。触发器只产事件，不取消对话或直接改灯。唤醒模型字节由应用传入。`microWakeWord` 的 C 接口由最终应用链接。共用 I²C 走 [yukumobotics-board](../yukumobotics-board/AGENTS.md)。本 crate 不依赖 output。
