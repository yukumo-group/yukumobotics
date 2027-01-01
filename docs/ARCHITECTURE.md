# 语音与动作

[主程序](../firmware/src/bin/main.rs)在 ESP32-S3 上串联以下步骤。固件是单一 Cargo workspace，内部 crate 单向依赖，装配留在 `yukumobotics` 包。

1. INMP441 持续采音，板上唤醒后录音，VAD 判断话音边界。采集、录音、VAD 和唤醒在 `yukumobotics-input`。唤醒、BOOT、MPR121 和 LD017 以触发器注册。触摸和雷达上升沿由独立线程送入 runtime，默认给灯效；对话空闲时再播本地短句。
2. 音频经 Wi-Fi 送到语音识别 Provider。Wi-Fi 与凭据在 `yukumobotics-cloud`。对话线程把转写、历史和工具定义提交给 LLM Provider。
3. 工具调用交给本地执行器。`speak` 由 `yukumobotics-tts` 校验并分块，`set_led` / `pose` / `animation` 由 `yukumobotics-output` 执行。工具回合、流式入队和历史由 `yukumobotics-runtime` 执行。语音分句按 `tts.backend` 交给 AquesTalk10 或豆包 TTS，再通过 I²S 和 MAX98357A 播放。动作与网页回中测试共用运动线程，首次指令逐轴开启 PWM。
4. 播放或思考中可用 BOOT 取消。触摸和雷达不打断当前轮次。启用跟听时，播放结束后进入下一轮采集。录音和识别由 runtime 的 session 编排。

共享类型、`ModuleDecl` 和 Provider / Trigger / Actuator 契约在 `yukumobotics-core`。应用从[硬件清单](../firmware/hardware-components.toml)装配整机配置、校验和服务视图，`yukumobotics-config` 提供通用 NVS 存储与只读视图；角色提示留在配置里，工具出厂 prompt 从已注册模块收集。共用 GPIO 与 I²C 在 `yukumobotics-board`。输入路径在 `yukumobotics-input`，播放、舵机线程和灯/动作工具在 `yukumobotics-output`。LLM、ASR 分别在 `yukumobotics-llm`、`yukumobotics-asr`。合成流水线、speak 契约、补全提示和流式分句在 `yukumobotics-tts`；假名处理只属于其中的 AquesTalk10 模块。
事件轮询、对话调度、触摸/雷达反馈、工具回合和录音识别在 `yukumobotics-runtime`。应用包负责装配、硬件选型和网页。

未连上家庭 Wi-Fi 时，设备保持开放热点并提供完整本地网页。遥控、配置、回中和本地合成可离线使用；语音识别和云端对话要等 STA 就绪。配网是离线模式的第四个页面入口。

[运行时设计](software/AGENT-RUNTIME.md)和[离线行为](software/BEHAVIOR.md)包含规划项。当前硬件无需手机常驻。小车可由 ESP32 经 BLE 透传控制，也可由树莓派经 USB 串口发送同一套整行命令，见[底盘协议](../firmware/cart/HiwonderCart/README.md)。
