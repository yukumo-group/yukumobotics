# 仓库维护

固件的工具链和 Cargo 配置位于 [firmware](../../firmware/)。在该目录运行 Cargo，其他项目独立构建。跨端改动先核对[协议](../../packages/protocol/)。

原始 STL 包按[资料来源](../SOURCES.md)另行准备。提交前检查暂存文件，排除凭据、设备序列号、个人记录和订单导出文件。
