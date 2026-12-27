# 配置页与接口

`mod.rs` 提供 `/config`、`/api/config`、`/api/modules` 和重置接口。`page.rs` 按 hints、servo、adv、page 的顺序拼接脚本。页面按已注册模块分组。`context.rs` 查看和清空当前对话。页面字段、提示、重置说明和重启提示都要对应。密钥由 [yukumobotics-cloud](../../../crates/yukumobotics-cloud/AGENTS.md) 单独管理，GET 不应返回密码。旧 NVS schema 会被忽略，需重新保存或恢复出厂默认。

从 `firmware/` 可用 `cat src/config/web/{hints,servo,adv,page}.js | node --check` 检查合并脚本语法。
