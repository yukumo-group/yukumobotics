# Xtensa 目标

`config.toml` 设置 `xtensa-esp32s3-espidf`、ldproxy、espflash runner、build-std、MCU 和 ESP-IDF 版本。配置变更后从上级目录检查实际构建目标和最终链接。升级 IDF 同时检查 `build.rs` 中的 NimBLE 条件、HAL 引脚类型与组件锁。

主机测试可直接使用稳定版 rustc 编译独立模块，避免为了运行主机测试修改默认芯片目标。
