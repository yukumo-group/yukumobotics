# 配置入口与网页

应用通过本模块使用 [yukumobotics-config](../../crates/yukumobotics-config/AGENTS.md)。本模块拥有 AppConfig、出厂值和整机校验；存储 crate 负责版本化 NVS 读写。硬件选型、开关和接线只在 [hardware-components.toml](../../hardware-components.toml) 声明。`register_factory_modules` 先收集各模块声明，再交给 `runtime::init`。

[web](web/AGENTS.md) 提供配置接口和页面。字段读写、提示、重置和重启提示都要对应。密钥由 [yukumobotics-cloud](../../crates/yukumobotics-cloud/AGENTS.md) 单独管理，GET 不应返回密码。`init`、保存和回滚后由本模块把密钥交给 llm / asr / tts。

验证无 NVS、旧 NVS、非法值、保存后重启、恢复默认五种情形。

## 子目录

- [web](web/AGENTS.md)　配置页与接口
