# ESP32-S3 固件实验

在 `firmware` 目录使用 `esp` 工具链。目标 `xtensa-esp32s3-espidf`，基于 `esp-idf-svc` / `esp-idf-hal`（ESP-IDF `std` 环境）。构建参数见 [.cargo/config.toml](../../firmware/.cargo/config.toml)，ESP-IDF Kconfig 默认值见 [sdkconfig.defaults](../../firmware/sdkconfig.defaults)。模块缺省值集中在 [`config.toml`](../../firmware/config.toml)，每项都有注释。栈和 DMA 仍编译期写入固件。超时、角色提示、音量、舵机列表、GPIO、硬件开关、工具 prompt 和 `.env` 密钥启动后从 NVS 读取，局域网浏览器可改。GPIO 和硬件开关保存完需重启。

```sh
source ~/export-esp.sh
# 首次配置，保留已有凭据
cp -n .env.example .env
# 填入 VOICE_API_KEY、DEEPSEEK_API_KEY、WIFI_SSID、WIFI_PASS 后重新编译
# 这些值是出厂默认；连上 Wi-Fi 后也可在配置页改，写入 NVS
# AQTK10_DEV_KEY 可留空；有开发许可密钥时写入后再编译，之后也可在配置页改
cargo build --bins
cargo run --release --bin yukumobotics
```

首次构建会由 `embuild` 自动下载对应版本的 ESP-IDF 到 `firmware/.embuild/`。运行前需确保已安装 `ldproxy`（链接代理）与 `espflash`（烧录与串口日志监控）。按下表替换程序名，每次仅运行一个入口。`aqtk10_demo` 和 `aqtk10_bench` 需要仓库旁的 `../aquestalk`。

| 程序 | 观察项 |
|---|---|
| yukumobotics | 说 `fumofumo` 后录音并识别，经多轮历史和工具循环调用 DeepSeek；可 `set_led`、分块 `speak`、`pose` 和 `animation`。连上 Wi-Fi 后局域网可打开配置页。说完后可按配置自动再听下一句。播放或思考期间可按 BOOT 取消本轮。串口打印转写和确认后的纯文本，喇叭按对应语言音译后的假名块朗读 |
| wifi_demo | 连接 2.4 GHz Wi-Fi 并 GET https://www.baidu.com |
| aqtk10_demo | 本地 AquesTalk10 合成 `こんにちは` 并用 MAX98357A 播放，串口打印 WAV 大小、采样率、合成耗时和线程栈余量 |
| aqtk10_bench | 本地 AquesTalk10 合成测速和栈压测，串口打印 init、逐句耗时、RTF、堆和栈余量。2026-12-22 上板结果见 [AQTK10-BENCH.md](AQTK10-BENCH.md) |
| inmp441_demo | 麦克风采集 |
| max98357a_demo | 功放播放 |
| full_duplex | 500 Hz 播放同时采集，BOOT 切换静音 |
| push_to_talk | 按住 BOOT 录音，松开回放（PSRAM 缓冲） |
| pca9685_demo | PCA9685 舵机通道 |
| mpu6050_demo | 静止校零后打印加速度、角速度和俯仰/横滚；前倾绿灯、侧倒红灯、抱起黄灯 |
| ld017_demo | 双 LD017：雷达 A 走共用 I²C，雷达 B 走 I2C1。A 感应绿灯，B 感应蓝灯，同时感应青灯 |

当前 GPIO 与模块接线见 [WIRING.md](../hardware/WIRING.md)。I²C 为 SCL GPIO4、SDA GPIO5（50 kHz）。MPR121 IRQ 为 GPIO3， ADD 接地。MPU6050 AD0 接地，地址 0x68，INT 为 GPIO10。INMP441 的 SCK/WS/SD 为 15/16/17，L/R 接地。MAX98357A 的 BCLK/LRC/DIN 为 6/7/8，GAIN 接地。PCA9685 OE 为 GPIO18。GPIO48 驱动 WS2812。按当前代码保留 GPIO27–37（PSRAM 占用）。MPR121 与 MPU6050 用 3.3 V，检查上拉电压。LD017 雷达 A 的 OUT 为 GPIO11，P2/P3 共用现有 I²C。雷达 B 的 OUT/SCL/SDA 为 GPIO14/12/13。两颗地址都是 0x28，不能共用同一条 I²C。

固件模块按文件夹划分：`audio/` 采集、录音缓冲、VAD 与播放，`tts/` AquesTalk10 合成与 koe 整理，`wake/` 唤醒，`cloud/` 网络与云端接口，`board/` 板载器件，`agent/` 历史、工具循环和轮次调度。AquesTalk10 源码默认取自仓库旁的 `../aquestalk/engines/aquestalk10`，也可用 `AQTK10_DIR` 覆盖。板上合成速度与资源占用见 [AQTK10-BENCH.md](AQTK10-BENCH.md)。`yukumobotics` 用 INMP441 做 16 kHz 采集，经 [`wake`](../../firmware/src/wake/mod.rs) 检测 `fumofumo`。模型文件是 [`firmware/models/fumofumo.tflite`](../../firmware/models/fumofumo.tflite)，判定阈值 204、滑动窗口 5。唤醒后一边录音一边连接 `wss://openspeech.bytedance.com/api/v3/sauc/bigmodel_async`，连上后立刻按 200 ms 把 PCM 送去识别，作为第二种 workflow 的第一步，经 [`cloud/asr.rs`](../../firmware/src/cloud/asr.rs) 把识别文本按行打到串口。识别结束后把最终文本交给 [`agent/dialog.rs`](../../firmware/src/agent/dialog.rs)：写入 RAM 历史，经 [`cloud/deepseek`](../../firmware/src/cloud/deepseek/mod.rs) 的 `stream_chat` 读取 `TextDelta` / `ToolDelta` / `Finished`。模型先在助手正文写出要播报的原文，`speak` 假名按完整句子立刻送入唯一合成 worker，不必等整段参数 JSON 收齐；播放线程同时 `refill`。成功播报后结束本轮，不再为工具结果二次请求模型。进入思考后预连下一轮 ASR。播放线程优先级高于合成和 ASR，避免 DMA 欠载后重播开头。第一句出声时打印 `timing: speech_end_to_first_audio_ms`；唤醒后的第一轮再打印 `timing: wake_to_first_audio_ms`。说话结束按 VAD 截句时刻计算。原文在工具参数收齐前由 [`cloud/serial.rs`](../../firmware/src/cloud/serial.rs) 打印，并写入历史，供下一轮接着说。本地工具目前是 `set_led`、`speak`、`pose` 和 `animation`。用户听不到纯文本，要传达的信息必须经 `speak` 说出。`pose` 按轴名和脉宽立刻摆姿势。`animation` 提交关键帧列表，由独立动画线程按时间插值播放。默认四轴是 CH0–CH3 的 `armL`、`bounceL`、`armR`、`bounceR`，脉宽 500 / 1600 / 2800 µs。不必一句一次调用。中文和英语的假名也要标重音。每句合成后追加约 0.2 秒静音。单块 `koe` 上限见 `config.toml` 的 `[speech]`。假名按语句连续书写。模型一次交来的超长 `koe` 由本地拆块后再合成。待命时每隔约 0.5 秒采样环境底噪，唤醒后直接用这份基础音量做 VAD，录音过程中底噪不会降到这份基准以下。播放和思考期间不改这份底噪。句尾静音只看能量 VAD。唤醒后无人说话约 8 秒结束本轮。跟听时若一直没有识别文本，约 4 秒结束；已经开口且还在说话时继续录，直到静音或转写稳定。说话后连续静音约 1.4 秒才结束；若 ASR 文本已稳定约 2.2 秒也会结束，最长约 60 秒。这些超时的出厂值在 `config.toml`，运行中可在配置页改，保存后下一轮生效。播放队列排空后还会按 `[speech] dma_drain_ms` 等功放 DMA 播完，再进入跟听。ASR 握手跳过服务端证书校验。`VOICE_API_KEY`、`DEEPSEEK_API_KEY`、`WIFI_SSID`、`WIFI_PASS`、`AQTK10_DEV_KEY` 的出厂值放在 `firmware/.env`，`build.rs` 在编译期写入 flash。首次启动后以 NVS 中的运行时密钥为准；配置页 GET 不回传密钥明文，除 `WIFI_SSID` 外用密码框，留空表示保持原值。改 Wi-Fi 时先试连，失败则回滚到原来的网络和密钥。首次连上 Wi-Fi 后会把 AP 信道写入 NVS，下次启动从该信道 FastScan。启动后先复位 WS2812，启动过程用蓝色呼吸灯。可选硬件失败或未接上时串口打印原因和将停用的功能，并改黄灯，系统继续运行。Wi-Fi、PSRAM 这类启动路径上的核心硬件失败改红灯并停住。WS2812 失败时无法打灯，只写串口。启动完毕且硬件齐全时改暗白光，听音时用绿光快呼吸。采集线程常驻运行，只读麦并送出 PCM 帧。唤醒和识别都吃这份麦克风音频。启动和每轮对话后会打印内部 RAM / PSRAM 的 free、min、largest，以及各常驻线程的栈高水位。`[agent] follow_up` 打开时，说完后自动进入下一次语音捕获和对话；无人说话或识别为空则回到唤醒待命。播放或思考期间按 BOOT 取消：先停播，再取消本轮。训练在 [`tools/wakeword`](../../tools/wakeword/)：先 `uv run python generate_samples.py` 与 `uv run python generate_features.py`，再 `uv run python train.py`。大体量样本留在 `firmware/.wakeword-train/`。

联合音频实验中，INMP441 使用 3.3 V，MAX98357A 使用稳定 5 V。扬声器跨接 SPK+ 和 SPK−，两端均不接地。断开舵机，复位前松开 GPIO0 的 BOOT。

主程序通过 PCA9685 驱动配置里的舵机列表，最多 16 轴。连上 Wi-Fi 后，串口会打印配置页地址，同一局域网用浏览器打开即可按 tab 读写各组超时、舵机和密钥。角色提示在 Agent 页，只写性格和特征。针脚按设备编组，第一组 General 是共用 I2C。各外围设备可单独启用或关闭，保存后重启生效。各工具 prompt 和对话历史也在高级设置里。网页端口、针脚和硬件开关保存完需重启。改 SSID 或 Wi-Fi 密码后，浏览器要连到新网络才能再打开配置页。麦克风、功放、PCA9685 等可选硬件未接上时，其余功能仍可运行，对应工具会返回失败。[SG90 驱动](../../firmware/src/board/sg90.rs)仍只用于独立示例。

## 从串口回复迁移到运行时

保留唤醒后录音与 ASR 建连并行的做法。当前已把解析与打印分离，并接上结构化历史、本地 `set_led`、分块语音流水线和 BOOT 取消。对话在工作线程执行，主循环继续收采集帧。说完后的跟听由 `[agent] follow_up` 控制。

| 模块 | 现状 |
|---|---|
| `cloud/http.rs`、`cloud/sse.rs`、`cloud/deepseek/` | `stream_chat(messages, tools, cancel, emit)` 发送结构化事件。启动自检重放拆包 SSE |
| `agent/history.rs`、`agent/tools/`、`agent/turn/` | 四种角色、按轮次裁剪、工具优先循环。模型先写要播报的原文，`speak` 假名按完整句子立刻入队。串口打印这段原文，用户侧信息必须经 `speak` 说出。超长 `koe` 由本地拆块。`pose` 和 `animation` 交给舵机线程。假执行器用于自检，真机走 WS2812、合成队列和 PCA9685 |
| `tts/synth.rs`、`tts/speech.rs`、`audio/playback.rs` | 一个合成 worker，播放与合成并行。PCM 带轮次编号，取消后丢弃旧块。模型按句切块，固件在入队前整理标点并拒绝超长、汉字和非法记号 |
| `audio/capture.rs`、`audio/record.rs`、`audio/vad.rs` | 采集线程只读麦。PSRAM 缓冲单独发布录音长度。VAD 只负责底噪和截句 |
| `agent/dispatcher.rs`、`agent/worker.rs` | Idle / Listening / Thinking / Speaking。对话在工作线程跑，主循环继续收采集帧。播放或思考期间用 BOOT 取消本轮 |
| `behavior/` | 仍待做：增量摘要和缓存 |

接口语义和资源预算见[运行时设计](AGENT-RUNTIME.md)。每步在固件目录运行 `cargo check --locked --bins`，新增依赖时先同步锁文件。上板另测线程栈最低余量和多轮后的堆变化。
