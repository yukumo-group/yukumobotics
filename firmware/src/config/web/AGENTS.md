# 配置页与接口

`mod.rs` 提供 `/`、`/config`、`/setup`、`/api/config`、`/api/modules`、`/api/wifi/*` 和重置接口。配网期间 `/` 与未知路径回到 `/setup`。配网成功后页面给出局域网链接，并尝试跳转。局域网可 `POST /api/wifi/portal` 再次打开热点。`page.rs` 按 hints、servo、adv、page 的顺序拼接脚本。页面按已注册模块分组。`context.rs` 查看和清空当前对话。页面字段、提示、重置说明和重启提示都要对应。密钥由 [yukumobotics-cloud](../../../crates/yukumobotics-cloud/AGENTS.md) 单独管理，GET 不应返回密码。现有 HTML/JS 已标记退役，本版仍由设备提供；下一版开始迁移到后端描述控件、前端渲染的 REST API。

从 `firmware/` 可用 `cat src/config/web/{hints,servo,adv,page}.js | node --check` 检查合并脚本语法。
