# 配置页与接口

`mod.rs` 提供 `/config`、`/api/config` 和重置接口。`page.rs` 按 hints、servo、adv、page 的顺序拼接脚本。`context.rs` 查看和清空当前对话。页面字段、提示、重置说明和重启提示都要对应。密钥由 cloud 单独管理，GET 不应返回密码。

从 `firmware/` 可用 `cat src/config/web/{hints,servo,adv,page}.js | node --check` 检查合并脚本语法。
