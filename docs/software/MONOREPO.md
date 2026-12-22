# 仓库维护

根目录统一管理 Git、CI、文档和硬件。ESP 工具链、Cargo.lock、构建脚本、测试和编辑器配置随固件移入 firmware。直接用编辑器打开该目录，CI 也从这里执行 Cargo。根目录无 Cargo workspace，主机端程序不会继承 Xtensa 目标。

- [手机](../../apps/mobile/)与[服务](../../services/runtime/)各自维护依赖，跨端变更先更新[协议](../../packages/protocol/)。
- 原始 ZIP、解压目录及商品截图仅本地保存。重新克隆后按[来源](../SOURCES.md)恢复。
- [尺寸工具](../../tools/stl_bounds.py)只依赖 Python 3 标准库，可从任意目录运行，也接受一组二进制 STL 路径。
- 迁移未改固件源码。提交时将旧路径删除和新路径新增一起审查，特别留意原本未跟踪的 full_duplex.rs 和 push_to_talk.rs。
