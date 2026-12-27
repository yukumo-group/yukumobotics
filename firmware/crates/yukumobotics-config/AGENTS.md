# 编译默认值、NVS 与校验

新增配置时按数据流逐项核对。

1. `firmware/config.toml` 与本 crate 的 `build.rs` 生成 OUT_DIR 下的 `config_gen.rs`。改生成源，检查默认结构与 Serde 缺字段兼容性。
2. [runtime](src/runtime/AGENTS.md) 加载并保存 NVS。[validate](src/validate/AGENTS.md) 限制输入。区分即时设置与启动快照。旧轴缺少校准标记时保持未校准。NVS blob 带 schema；不匹配的旧记录忽略，需重新保存。
3. 网页仍在应用包 `src/config/web`。字段读写、提示、重置和重启提示都要对应。
4. 验证无 NVS、旧 NVS、非法值、保存后重启、恢复默认五种情形。

## 子目录

- [schema](src/schema/AGENTS.md)　结构体、缺省值与出厂提示
- [runtime](src/runtime/AGENTS.md)　运行时快照与 NVS
- [validate](src/validate/AGENTS.md)　输入范围与针脚
