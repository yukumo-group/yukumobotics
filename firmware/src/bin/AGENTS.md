# 可执行入口

以 [Cargo 清单](../../Cargo.toml) 的 bin 名为准，`main.rs` 对应 `yukumobotics`。新入口调用应用共用的 `yukumobotics::startup()` 完成补丁链接、日志初始化、输出联锁与 panic hook 安装。分别检查外设所有权与未连接时的退出行为。

- 只验证构建时用 `cargo check --locked --bins`。单个入口用 `cargo check --locked --bin <名称>`。
- 实验入口放在 [demo](demo/AGENTS.md)。主程序走启动时配置的轴、运行时配置和对话派发。

## 子目录

- [demo](demo/AGENTS.md)　外设与联合实验入口
