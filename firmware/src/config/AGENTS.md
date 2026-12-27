# 编译默认值、NVS 与网页

新增配置时按数据流逐项核对。

1. `config.toml` 与 `build.rs` 生成 OUT_DIR 下的 `config_gen.rs`。改生成源，检查默认结构与 Serde 缺字段兼容性。
2. `runtime.rs` 加载 NVS，`store.rs` 持久化，`validate.rs` 与 `validate_pins.rs` 限制输入。区分即时设置与启动快照。旧轴缺少校准标记时保持未校准。
3. `web.rs` 提供配置接口，`web_page.rs` 决定 HTML 和脚本拼接顺序。字段读写、提示、重置和重启提示都要对应。密钥由 cloud 单独管理，GET 不应返回密码。
4. 验证无 NVS、旧 NVS、非法值、保存后重启、恢复默认五种情形。从 `firmware/` 可用 `cat src/config/web_{hints,servo,adv,page}.js | node --check` 检查合并脚本语法。
