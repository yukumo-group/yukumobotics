# 固件 CI

`rust_ci.yml` 的命令以 `firmware/` 为工作目录。矩阵分别执行 release 构建、格式检查和 Clippy。按 [固件指南](../../firmware/AGENTS.md) 准备工具链和外部引擎，再复现出错的矩阵项。

检查 `push.branches` 和 `paths-ignore` 的组合。当前推送过滤器写的是 `main`，不能据此断言 `master` 推送有构建结果。改工具链时一起检查链接器、缓存路径和外部组件是否在干净环境可用。
