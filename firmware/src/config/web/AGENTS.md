# 配置页与接口

`mod.rs` 提供 `/`、`/config`、`/context`、`/setup` 及 REST API。离线热点上 `/` 返回完整界面，未知路径回到 `/` 以便手机弹出页面。局域网可 `POST /api/wifi/portal` 再次打开热点。配网成功后页面给出局域网链接并尝试跳转。`context.rs` 查看和清空当前对话；云端未就绪时由 runtime 返回尚未就绪。密钥由 [yukumobotics-cloud](../../../crates/yukumobotics-cloud/AGENTS.md) 单独管理，GET 不应返回密码。Wi-Fi 凭据只走配网接口。

`GET /api/config/schema` 返回 [schema.json](schema.json) 和硬件清单生成的控件描述，字段、提示、重置和重启提示都要对应。回中只读取已保存的每轴中位。前端测试与 pnpm 构建见 [apps/web](../../../../apps/web/README.md)。
