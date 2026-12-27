# 编译默认值、NVS 与网页

新增配置时按数据流逐项核对。

1. `config.toml` 与 `build.rs` 生成 OUT_DIR 下的 `config_gen.rs`。改生成源，检查默认结构与 Serde 缺字段兼容性。
2. [runtime](runtime/AGENTS.md) 加载并保存 NVS。[validate](validate/AGENTS.md) 限制输入。区分即时设置与启动快照。旧轴缺少校准标记时保持未校准。
3. [web](web/AGENTS.md) 提供配置接口和页面。字段读写、提示、重置和重启提示都要对应。密钥由 cloud 单独管理，GET 不应返回密码。
4. 验证无 NVS、旧 NVS、非法值、保存后重启、恢复默认五种情形。

## 子目录

- [schema](schema/AGENTS.md)　结构体、缺省值与出厂提示
- [runtime](runtime/AGENTS.md)　运行时快照与 NVS
- [validate](validate/AGENTS.md)　输入范围与针脚
- [web](web/AGENTS.md)　配置页与接口
