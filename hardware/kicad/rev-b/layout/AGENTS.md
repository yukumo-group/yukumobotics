# Rev.B 布线脚本

从上级目录执行 go 会重建布局、路由与走线图，先按 [KiCad 指南](../../AGENTS.md) 保留手工差异。改 make.py 时核对背面模块方向、J14 供电和导出的 carrier.scad。test 会保存填铜结果，复查 DRC、未连接和封装差异。
