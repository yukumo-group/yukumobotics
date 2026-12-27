# 工具入口

在仓库根目录执行 `python3 tools/stl_bounds.py <文件.stl>`，可同时传入多个文件。省略参数时读取上游解压目录。脚本用标准库读取二进制和 ASCII STL，返回原坐标下各轴跨度。

`python3 tools/stl_preview.py <文件.stl>` 需要 Matplotlib，输出相对于运行目录的 hardware/cad/preview。检查 XY、XZ 比例和同名文件覆盖。预览不能代替 [实体回归](../hardware/cad/AGENTS.md)。训练工具有独立的 Python 环境。

## 子目录

- [wakeword](wakeword/AGENTS.md)　唤醒词训练
