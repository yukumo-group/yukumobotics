# 装配尺寸索引

- [模块尺寸与针距](MODULES.md)和[载板安装孔](../../hardware/kicad/rev-c/README.md)以 mm 为单位。
- [结构参数](../../hardware/cad/dafeiyu/frame_sizes.scad)控制环件、关节与腿托。先打印[量规](../../hardware/cad/dafeiyu/frame_gauges.scad)试宽度，按[装配说明](../../hardware/cad/print/rev-c/MOTION.md)检查舵盘高度。
- [原版 STL 测量](../../hardware/cad/MEASUREMENTS.md)只适用于原结构。

## XH 弯座与盒壁

[Rev.C 载板](../../hardware/kicad/rev-c/YB_Carrier_A.kicad_pcb)的 J8、J13 均按 [JST XH](https://www.jst-mfg.com/product/pdf/eng/eXH.pdf) 2.50 mm 设计，通孔 Ø1.00 mm。候选兼容件标称 XH2.54、2P、90°，焊针中心线到插口前脸约 7 mm，待到货复测。两针总跨距差 0.04 mm，仍须确认方针截面、锁扣和极性。

按[盒体定位](../../hardware/cad/backpack/dimensions_c.scad)和 7 mm 前伸量估算，单位 mm。

| 位号 | 焊针中心至板边 | 插口退入板边 | 插口退入盒外表面 |
|---|---:|---:|---:|
| J8 下侧 | 10.5 | 3.5 | 6.5 |
| J13 右侧 | 9.8 | 2.8 | 7.3 |

断电干装，检查两针自然落孔、座底贴板、线端穿过盒壁后能扣紧和拔出。按板上 1 脚 GND、2 脚 +5 V 核对两路。先试插再焊，勿强掰针脚。

下一版若沿用此兼容件，按复测的 2.54 mm 节距和约 7 mm 前伸量另建封装，同步更新盒体模型。以插口靠近板边为目标，复核 J13 延长焊盘、插头外廓和拔插空间，保留原厂封装供区分。

## 触摸电极引出

Rev.C 的 J17、J18 是两组 2.00 mm 单排 6P，首末针中心距 10 mm。2.54 mm 的 6P 插壳跨距 12.70 mm，不能直接插接。相邻的独立 1P 塑壳也可能互相挤压。复用 2.54 mm 线束时，可在断电状态下将短转接线逐根焊到空焊孔，另一端接绝缘固定的 2.54 mm 公排针，标明 E0–E5 和 E6–E11，固定线根并检查相邻焊点。

下一版优先把 J17、J18 都改为 2.54 mm 单排 6P，保留电极顺序。两组首末针跨距合计增加 5.40 mm，重新检查两排塑壳间距、MPR121 排母、角孔和盒顶出线窗。
