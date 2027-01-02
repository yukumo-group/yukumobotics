# ESP32-S3 固件

在仓库的 `firmware/` 目录运行 Cargo。目标为 `xtensa-esp32s3-espidf`，ESP-IDF v5.3.3，使用 Rust std。准备 espup 安装的 esp 工具链、ldproxy、CMake、Ninja、Node.js 24 与 pnpm 12，以及烧录用的 espflash。首次构建及前端依赖变化后安装[网页依赖](../../apps/web/README.md)，Cargo 会自动构建并嵌入压缩资源。

**构建前需要外部依赖。** [AquesTalk10 组件](../../firmware/components/aquestalk10/CMakeLists.txt)在配置阶段生成镜像。将 `AQTK10_DIR` 指向兼容的引擎目录，需包含 `port/src/decomp.c`、`port/src/wasm_api.c` 和[生成脚本](../../firmware/components/aquestalk10/gen_image_esp.py)所需数据。默认目录为仓库同级的 `aquestalk/engines/aquestalk10`。引擎和服务密钥不随仓库分发。

```sh
source ~/export-esp.sh
cp -n .env.example .env
pnpm --dir ../apps/web install --frozen-lockfile
cargo check --locked --bins
rustc +stable --edition=2024 --test crates/yukumobotics-board/src/safety.rs -o /tmp/servo-tests
/tmp/servo-tests
```

联网前按 [.env.example](../../firmware/.env.example) 填写 Wi-Fi、语音识别和对话服务凭据，再编译。构建值写入固件，运行配置保存到 NVS。配置 blob 带 schema，旧 schema 的运行配置在首次启动时用本版默认值覆盖；当前 schema 的配置继续加载。不要发布包含凭据的固件或串口日志。控制与配置页只在受信网络使用。ASR 连接跳过服务端证书校验。

## 烧录与测试

断电拔 JP1，断开舵机和底盘电机电源。核对[接线](../hardware/WIRING.md)后运行 `cargo run --release --bin inmp441_demo`，按表替换入口。小车按 [UNO 协议](../../firmware/cart/HiwonderCart/README.md)发送整行命令：ESP32 经 BLE 透传，树莓派也可经 USB 串口发送同一套命令。树莓派代烧录用仓库根目录的 `python3 tools/hiwonder_pi.py flash`。带电机联调前先断开电机供电，并确认超时停车。

| 程序 | 观察项 |
|---|---|
| yukumobotics | 说 `fumofumo` 后录音并识别，经多轮历史和工具循环调用 DeepSeek，可 `set_led`、分块 `speak`、`pose` 和 `animation`。无 Wi-Fi 凭据、STA 失败或家庭网断开时进入离线模式：开放热点 `Yukumo-xxxx`，板载灯闪烁，手机加入后打开 `http://192.168.4.1/` 即可使用遥控、对话、设置和配网。云端识别与对话在未联网时保持未就绪。配网成功后页面给出局域网链接并尝试跳转，热点随后关闭，灯回到常态。连上 Wi-Fi 后局域网 `/` 是小车主页面，`/config` 是配置页，并发布 `yukumo-xxxx.local`。长按 BOOT 3 秒可再次打开热点改网。ESP32-S3 作为 BLE 主机连接车上 HiWonder BLE 模块，网页指令经透传发给 Arduino。说完后可按配置自动再听下一句。播放或思考期间短按 BOOT 取消本轮。触摸或雷达会闪灯；对话空闲时再播本地短句，不打断当前轮次。串口打印转写和确认后的纯文本。默认 `tts.backend=aqtk` 时 `speak.koe` 接受中文原文，由板上查拼音并生成油库里拟音，也可直接传假名；改成 `doubao` 后 `speak` 改交原文 |
| wifi_demo | 连接 2.4 GHz Wi-Fi 并 GET https://www.baidu.com |
| aqtk10_demo | 本地 AquesTalk10 合成 `こんにちは` 并用 MAX98357A 播放，串口打印 WAV 大小、采样率、合成耗时和线程栈余量 |
| aqtk10_bench | 本地 AquesTalk10 合成测速和栈压测，串口打印 init、逐句耗时、RTF、堆和栈余量。2026-12-22 上板结果见 [AQTK10-BENCH.md](AQTK10-BENCH.md) |
| inmp441_demo | 麦克风采集 |
| max98357a_demo | 功放播放 |
| full_duplex | 500 Hz 播放同时采集，BOOT 切换静音 |
| push_to_talk | 按住 BOOT 录音，松开回放（PSRAM 缓冲） |
| pca9685_demo | CH0–5 同时扫动，只在断开舵机的情况下用示波器核对 |
| mpu6050_demo | 静止校零后打印加速度、角速度和俯仰/横滚，前倾绿灯、侧倒红灯、抱起黄灯 |
| ld017_demo | 双 LD017：雷达 A 走共用 I²C，雷达 B 走 I2C1。A 感应绿灯，B 感应蓝灯，同时感应青灯 |
| combo_demo | 联合测试舵机、功放、Wi-Fi 和 BLE。会尝试连接小车，断开全部舵机和底盘电机 |

## 舵机校准

**不要用 `pca9685_demo` 或 `combo_demo` 做装机校准。** 两者会同时扫动 CH0–5，并强制把 CH0–3 的范围设为 500–2800 µs。

**升级注意：启用 PCA9685 后，全部配置轴都可动作。** 旧版 NVS 的校准勾选不再生效。主程序启动时关闭 PWM，首次回中或动作指令按每路 250 ms 依次启用并保持，取消本轮仍关闭 PWM。[硬件清单](../../firmware/hardware-components.toml)中 CH0–3 对应左臂、左起伏、右臂、右起伏，CH4 预留。不需要的通道请从配置删除并重启。

1. 先不接舵机，检查复位时 OE 高、PWM 关闭。拆下连杆，在限流工装上逐只确定中位与小范围行程。
2. 在局域网或离线热点打开 `/config` 的「舵机」，逐轴填写脉宽。保存后点「回中测试 · 90°」，确认后各轴按各自的 `mid_us` 回中并保持。90° 是中位标称值，不是角度测量。通道和限位变更需重启。一次只接一根舵机确认方向与机械余量。
3. [软件检查](../../firmware/crates/yukumobotics-board/src/safety.rs)只要求最小值 < 中位 < 最大值，步进上限为每 20 ms 改变 80 µs。配置中的宽范围不能用作机械限位。装连杆后再收窄，手动检查全程。OE 无法切断舵机电源。

## 运行时

[语音链路](../ARCHITECTURE.md)在板上采集、唤醒和合成。配置页可修改服务、音量、设备和轴参数。离线模式在主导航打开「配网」；已联网时在「设置 → 网络配置」开启热点，选择 Wi-Fi、填写密码并点「连接」。修改 GPIO、设备开关、端口与舵机配置后重启以使所有改动生效。启动与取消时检查 GPIO18 和 GPIO47，先在低音量下测试 Rev.C 的固定接地增益。
