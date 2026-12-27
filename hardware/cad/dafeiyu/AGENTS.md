# dafeiyu 专用装配

先从 `assembly_rev_c.scad` 选择 view_mode。定位问题可用 carrier、base、exploded 或关闭 show_lid。修改后检查默认总装与单件导出使用同一几何。

| 改动 | 对照文件 |
|---|---|
| 原始轮廓和安装孔 | params.scad、geometry.scad 与各 bracket 文件 |
| 环件和座板 | frame_sizes.scad、frame_parts.scad、frame_print.scad |
| 曲柄与连杆 | motion_c.scad、body_c.scad，检查 lower_hole、bounce_delta、arm_angle |
| 盒体、供电底板和导出 | pack_sizes.scad、pack_c.scad、power_base.scad、pack_print.scad |
| 载板与模块占位 | electronics_c.scad、frame_c_fit.scad 引用 [Rev.C 坐标](../../kicad/rev-c/carrier.scad) |

板坐标来自 KiCad。移动接口应先修改上游设计，检查正背面变换。保留 check_rev_c.py 使用的 test_* 视图。按[打印入口](../print/rev-c/AGENTS.md)验证关键单件。
