# 输入范围与针脚

`mod.rs` 检查网页端口、音量、电池微调、提示长度和舵机列表。`pins.rs` 检查 GPIO 是否存在、是否被 Flash / Octal PSRAM 占用，以及是否重复。ESP32-S3 上 GPIO11–14 留给雷达。Rev.C 的 VBAT_ADC、PCA_OE 和 AMP_SD 保持固定脚。

非法值应拒绝保存。校验通过不等于机械限位或实机接线正确。
