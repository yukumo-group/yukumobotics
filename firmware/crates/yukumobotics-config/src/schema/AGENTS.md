# 结构体、缺省值与出厂提示

`defaults.rs` 定义 `RuntimeConfig` 及各段结构。`defaults_parts.rs` 构造较长的 agent、speech、led 缺省值。`servo_defaults.rs` 把编译期 `[[servo]]` 转成运行时轴。`gpio_cfg.rs` 与 `devices_cfg.rs` 给出针脚和硬件开关的出厂值。`prompts.rs` 保存角色提示和运行时覆盖；工具出厂文本从已注册模块收集。

改字段时同步 Serde 缺省、校验、网页读写和旧 NVS 兼容。提示文本改动会影响工具描述和历史兼容。
