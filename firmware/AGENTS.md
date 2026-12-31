# 固件与底盘

ESP32-S3 工程使用 Rust std、ESP-IDF 和 esp-idf-svc。下文及 Rust 子目录中的 Cargo 命令均在 `firmware/` 执行。UNO 另走 [PlatformIO](cart/HiwonderCart/AGENTS.md)。树莓派经 USB 给 Uno 烧录见 [hiwonder_pi.py](../tools/hiwonder_pi.py)。

## 构建与验证

准备 espup 的 `esp` 工具链、ldproxy、CMake、Ninja。按 [构建说明](../docs/software/FIRMWARE.md) 准备外部 AquesTalk10 引擎，配置阶段就需要它。Wi-Fi 和云端服务凭据按实验需求配置。用 `.env.example` 建立本地 `.env`，保留已有值。固件镜像可能包含凭据。

```sh
source ~/export-esp.sh
cargo check --locked --bins
cargo fmt --all -- --check
```

改链接、组件或内存布局时再做 `cargo build --locked --release --bins`。记录实际跑过的检查和环境限制。CI 命令见 [工作流](../.github/workflows/rust_ci.yml)。

## 配置入口

- [Cargo 目标](.cargo/AGENTS.md)、`sdkconfig.defaults` 和 `rust-toolchain.toml` 决定平台。当前默认 240 MHz CPU、1000 Hz FreeRTOS tick、16 MB Flash、Octal PSRAM。调整栈大小时对照主任务、pthread 与各工作线程的独立配置。
- 应用从 [硬件清单](hardware-components.toml) 生成本板引脚、设备开关、模块注册和配置字段。[运行参数](config.toml) 提供其他出厂值。
- 改依赖时区分 Cargo.lock 与 ESP-IDF 组件锁。当前通过 Cargo 补丁使用本地 esp-idf-svc 以适配 NimBLE。更新前核对 GATT 客户端配置、上游版本和许可证。
- `cargo run --release --bin <名称>` 调用 espflash 烧录并监视串口。只编主程序，不要 `--bins`。release 已开 incremental。仅在任务需要实机时执行，先看 [入口风险](src/bin/AGENTS.md)、[实验入口](src/bin/demo/AGENTS.md) 和 [供电顺序](../docs/hardware/POWER.md)。

## 参考

按 Cargo.lock 核对版本。查服务与外设接口可从 [esp-idf-svc](https://docs.rs/esp-idf-svc/0.54.2/esp_idf_svc/)、[esp-idf-hal](https://docs.rs/esp-idf-hal/0.48.0/esp_idf_hal/)、[esp-idf-sys](https://docs.rs/esp-idf-sys/0.39.0/esp_idf_sys/) 和 [ESP32-S3 IDF 手册](https://docs.espressif.com/projects/esp-idf/en/v5.3.3/esp32s3/index.html) 入手。本地补丁以仓库源码为准。

## 子目录

- [.cargo](.cargo/AGENTS.md)　Xtensa 目标
- [cart](cart/AGENTS.md)　独立底盘固件
- [components](components/AGENTS.md)　ESP-IDF 原生组件
- [crates](crates/AGENTS.md)　workspace 内部库
- [models](models/AGENTS.md)　板载模型
- [src](src/AGENTS.md)　Rust 运行路径
