# 硬件复现

- 以对应版本的原理图、PCB 和 OpenSCAD 为依据。接线查 [WIRING](WIRING.md)，电源切换查 [POWER](POWER.md)，测试条件查 [TESTS](TESTS.md)。
- [BOM](BOM.md) 写单机净用量，按位号、面别、针距和对插件核数。区分代贴、手焊、模块自带和板外线束。备损和购买状态留在本地。
- [MODULES](MODULES.md) 写模块差异，[DIMENSIONS](DIMENSIONS.md) 索引尺寸来源，[MECHANICAL](MECHANICAL.md) 说明受力与活动空间。区分设计值、实测值和试配建议，尺寸统一用 mm。
- 改接口时与 [KiCad](../../hardware/kicad/AGENTS.md)、[固件引脚](../../firmware/src/board/AGENTS.md) 互查，特别注意从板背观察时左右反转。
