# 硬件工作入口

当前装配以 [Rev.C 载板](kicad/rev-c/AGENTS.md) 与 [直装背包](cad/print/rev-c/AGENTS.md) 为一组。查电气规格与接线先看 [electronics](electronics/AGENTS.md)。板号相同也要核对模块版本和装配面。

变更固定孔、外廓或插座时，沿原理图、封装、成板、carrier.scad、总装和 [物料表](../docs/hardware/BOM.md) 检查影响。引脚变化再核对 [固件](../firmware/src/board/AGENTS.md)。标明设计值、检查结果和待实测事项。

## 子目录

- [cad](cad/AGENTS.md)　OpenSCAD 与几何回归
- [electronics](electronics/AGENTS.md)　电气资料入口
- [kicad](kicad/AGENTS.md)　KiCad 工程
