# YukumoBotics

[Rev.A KiCad 工程与接线](hardware/kicad/rev-a/README.md) · [第二批产品参数](docs/hardware/MODULES.md)
给坐姿布偶加一套可拆卸的动作与语音装置。ESP32-S3 已接入 FumoFumo 唤醒、豆包语音识别和 DeepSeek 流式对话，当前回复输出到串口。下一步接入多轮历史、本地工具和语音播放。双臂与左右起伏仍待联调，轮式底盘单独验证。

**2026-12-22 · 语音与动作台架原型**　[目前做到哪里](docs/STATUS.md) · [下一轮实验](docs/planning/OPEN-ISSUES.md) · [阶段验收](docs/planning/ROADMAP.md)

| 要做的事 | 入口 |
|---|---|
| 选件和量尺寸 | [物料](docs/hardware/BOM.md) · [实测与参考尺寸](docs/hardware/DIMENSIONS.md) |
| 改支架、背包和底盘 | [原版模型尺寸与试装](docs/hardware/MECHANICAL.md) · [本地 CAD](hardware/cad/) |
| 接电源或辨认电调 | [电源与电调](docs/hardware/POWER.md) · [电气资料](hardware/electronics/) |
| 运行板上实验 | [当前接线](docs/hardware/WIRING.md) · [固件与 GPIO](docs/software/FIRMWARE.md) · [AQ10 测速](docs/software/AQTK10-BENCH.md) · [源码](firmware/src/) |
| 设计对话与离线反馈 | [Agent Runtime](docs/software/AGENT-RUNTIME.md) · [角色与记忆](docs/software/BEHAVIOR.md) |
| 了解设备与外部服务分工 | [系统架构](docs/ARCHITECTURE.md) · [协议草案](packages/protocol/) |
| 查设计依据 | [决策记录](docs/decisions/ADR.md) · [资料来源](docs/SOURCES.md) · [仓库约定](docs/software/MONOREPO.md) |

从仓库根目录检查全部固件入口：

```sh
cd firmware
cargo check --locked --bins
```

先核对舵机安装耳和输出轴，再打印单关节。原版模型与电调截图仅保留在本地，获取方法见资料来源。
