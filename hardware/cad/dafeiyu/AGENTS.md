# dafeiyu 专用装配

先从 `assembly_rev_c.scad` 选择 view_mode。定位问题可用 carrier、base、exploded 或关闭 show_lid。修改后检查默认总装与单件导出使用同一几何。

| 改动 | 对照文件 |
|---|---|
| 原始轮廓和安装孔 | [chassis](../chassis/AGENTS.md) 下的 params.scad、geometry.scad 和各 bracket 文件 |
| 环件和座板 | frame_sizes.scad、frame_parts.scad、frame_print.scad |
| 曲柄与连杆 | motion_c.scad、body_c.scad，检查 lower_hole、bounce_delta、arm_angle |
| 侧板、背包定位、供电底板和导出 | pack_sizes.scad、pack_c.scad、power_base.scad、pack_print.scad |
| 载板与模块占位 | [backpack](../backpack/AGENTS.md) 下的 electronics_c.scad、frame_c_fit.scad 引用 [Rev.C 坐标](../../kicad/rev-c/carrier.scad) |

板坐标来自 KiCad。移动接口应先修改上游设计，检查正背面变换。保留 check_rev_c.py 使用的 test_* 视图。按[打印入口](../print/rev-c/AGENTS.md)验证关键单件。

在 pack_sizes.scad 设置上架静止时的 pack_origin。pack_c.scad 的两片侧板连接原架孔和盒体孔，改位置后核对舵机耳、螺钉和左右对称性。环件、座板及供电底板随本版本维护。共用盒体的改动放在 [背包目录](../backpack/AGENTS.md)。
