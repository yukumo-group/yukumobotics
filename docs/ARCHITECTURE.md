# 语音与动作

[主程序](../firmware/src/bin/main.rs)在 ESP32-S3 上串联以下步骤。固件是单一 Cargo workspace，内部 crate 单向依赖，装配留在 `yukumobotics` 包。

1. INMP441 持续采音，板上唤醒后录音，VAD 判断话音边界。唤醒、BOOT、MPR121 和 LD017 以触发器注册。触摸和雷达上升沿由独立线程送入 runtime，默认给灯效；对话空闲时再播本地短句。
2. 音频经 Wi-Fi 送到语音识别 Provider。对话线程把转写、历史和工具定义提交给 LLM Provider。
3. 工具调用交给本地执行器。语音分句按 `tts.backend` 交给 AquesTalk10 或豆包 TTS，再通过 I²S 和 MAX98357A 播放。动作只能使用已校准轴。
4. 播放或思考中可用 BOOT 取消。触摸和雷达不打断当前轮次。启用跟听时，播放结束后进入下一轮采集。

共享类型、`ModuleDecl` 和 Provider / Trigger / Actuator 契约在 `yukumobotics-core`。配置默认值、NVS 和校验在 `yukumobotics-config`。共用 GPIO 与 I²C 在 `yukumobotics-board`。输入硬件在 `yukumobotics-input`，输出硬件在 `yukumobotics-output`。LLM、ASR、TTS 分别在 `yukumobotics-llm`、`yukumobotics-asr`、`yukumobotics-tts`。事件轮询和触摸/雷达反馈策略在 `yukumobotics-runtime`。当前语音轮次状态机仍由应用包 dispatcher 执行。

[运行时设计](software/AGENT-RUNTIME.md)和[离线行为](software/BEHAVIOR.md)包含规划项。当前硬件无需手机常驻。小车 BLE 是独立实验，见[协议限制](../firmware/cart/HiwonderCart/README.md)。
