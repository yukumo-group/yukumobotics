# 验证状态

| 范围 | 已检查 | 仍需验证 |
|---|---|---|
| 载板 | Rev.C ERC、DRC、原理图一致性、电源网络、孔位和贴片坐标 | 模块实插、接头温升、复位电平 |
| 结构 | 7 件原件对比，133 组静态求交 | 打印公差、线束、织物、连续行程和重心 |
| 固件 | `firmware/` 下 `cargo check --locked --bins`、`cargo fmt --all -- --check`，以及 `yukumobotics-board` 主机限位测试；UNO 独立编译 | 实机语音路径、触摸/雷达反馈、豆包 TTS、首板联调、分轴校准、底盘通信兼容性。本次未做台架确认 |

复查方法见[载板](../hardware/kicad/rev-c/README.md)、[结构](../hardware/cad/README.md)和[固件](software/FIRMWARE.md)。[下一阶段验收](planning/ROADMAP.md)
