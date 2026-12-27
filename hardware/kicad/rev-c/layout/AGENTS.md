# Rev.C 布局与制造脚本

- 从上级目录运行 `bash layout/go` 会依次导网表、校验供电、生成布局、编译并运行 C++ 路由器、回填地网和生成走线图。test 也会重建板图和修复地网。只读复查按 [KiCad 指南](../../AGENTS.md)。
- make.py 控制封装位置与导出坐标，silk.py 调用 brand.py 放置 chen.json、credit.json。改坐标时检查板原点、背面镜像、铜箔及丝印净空，保留图案和署名。
- routes.py 可独立生成走线图。fit_sheet.py 需要 ReportLab 和 MiSans，打印选原尺寸并量标尺。
- jlc_smt.py 从上级的 smt-rfq.csv 和 smt-pos.csv 读入数据，按[制造包要求](../PRE-FAB.md)检查顶层 Gerber 后覆盖 BOM/CPL。核对同一版文件、单位、Y 轴、U3 方向和位号集合。
