# OpenSCAD 结构件

当前总装是 `dafeiyu`（DeepSeek 专用版）。标准 `fumo` 版本预留给后续基于 [import](import/) 的独立装配，当前尚未提供。

[Rev.C 总装](dafeiyu/assembly_rev_c.scad) · [打印与装配](print/rev-c/MOTION.md) · [载板](../kicad/rev-c/README.md) · [重建尺寸](MEASUREMENTS.md)

派生自 JaviLacking 的 Fumobotics Chassis V2.0，沿用 CC BY-NC-SA。原包获取方法见[资料来源](../../docs/SOURCES.md)。当前总装使用参数模型，无需原版 STL。仅 [import](import/) 和原件对比需要原包。

在本目录用 OpenSCAD 打开总装，默认显示机构和背包。选 `carrier` 检查插板，`base` 看下架，`exploded` 看分解。使用 `show_lid=false` 查看布线空间。

```sh
openscad -o /tmp/base.stl -D 'part="base"' dafeiyu/pack_print.scad
openscad -o /tmp/arm.stl -D 'part="arm"' dafeiyu/frame_print.scad
python3 ../../tools/stl_bounds.py /tmp/base.stl
```

## 在另一套装配里复用背包

[底盘](chassis/) 保留原件的参数化重建。[背包](backpack/rev_c.scad) 可单独预览，包含外壳、盖子、载板和 PCA 模块。[dafeiyu](dafeiyu/) 负责转接侧板、环件、供电底板和整包位置。

在与 backpack 同级的装配目录里，可用下面的写法引用整包。示例沿用 dafeiyu 的安装位置，单位为 mm。

```scad
use <../backpack/rev_c.scad>
translate([0,31,70]) backpack_c(imu=true, show_lid=true, access=false, gap=0);
```

平移向量定位的是盒体靠玩偶一面底边的中点。沿 Y 正向往后，沿 Z 正向往上。设计转接件时从 [dimensions_c.scad](backpack/dimensions_c.scad) 读取外形和侧孔位置。当前版本的定位见 [pack_sizes.scad](dafeiyu/pack_sizes.scad)。

## 与原件做回归测试

先按上面的资料来源解压原件，并确保命令行可以运行 OpenSCAD。以下命令在本目录执行，临时环境与固件项目独立。

```sh
python3 -m venv /tmp/yb-cad
/tmp/yb-cad/bin/python -m pip install numpy manifold3d==4.0.0
/tmp/yb-cad/bin/python check_rev_c.py
/tmp/yb-cad/bin/python compare.py
# 也可以按文件名选测，省略 .scad
/tmp/yb-cad/bin/python compare.py main_servo_bracket back_cover
```

[compare.py](compare.py) 在临时目录导出二进制 STL。只对读入内存的原件顶点保留四位小数以合并网格接缝，保留重建件的原始导出精度。全程采用文件坐标，不做自动对齐。可用 `--models 目录` 指向另一套同名模型进行复测。

默认要求每件满足以下条件，任一失败时进程返回非零状态。

- 三维交并比 IoU（交集体积除以并集体积）至少 99%。`miss_mm3` 和 `extra_mm3` 分别表示缺料和多料体积。
- 包围盒六个边界坐标的最大差值 `box_mm` 和抽检孔壁的最大差值 `bore_mm` 均不超过 0.1 mm。
- 导出为单个闭合实体，表面亏格与原件一致。亏格可以发现部分通孔被封堵等拓扑变化。

以上阈值用于复刻件回归。电子仓草稿有意改变原件几何，未纳入相似度测试。喇叭固定孔仍待实测。
