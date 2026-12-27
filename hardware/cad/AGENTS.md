# OpenSCAD 与几何回归

在本目录打开 [总装](dafeiyu/assembly_rev_c.scad)。尺寸用 mm。JaviLacking 的 Fumobotics Chassis V2.0 派生结构保留署名和 CC BY-NC-SA，原件获取见 [来源](../../docs/SOURCES.md)。公开总装保留可打印机构与配合尺寸，私人外观代理和照片留在本地。

按 [环境说明](README.md) 准备 OpenSCAD、NumPy 与 manifold3d。用该 Python 环境运行下列检查。

- `python3 check_rev_c.py` 导出机构并检查离散姿态，不依赖原始 STL。增加配对或角度时同步更新测试范围。
- `python3 compare.py` 对比七个重建件，需要上游 STL。核对 IoU、包围盒、孔壁和拓扑。独立改版件不要混入原件一致性门槛。
- 记录干涉及最小余量。静态采样不覆盖连续扫掠、布料、强度、螺丝或真实线束。

## 子目录

- [dafeiyu](dafeiyu/AGENTS.md)　DeepSeek 专用装配与打印入口
- [backpack](backpack/AGENTS.md)　共用背包、载板和配合检查
- [chassis](chassis/AGENTS.md)　原底盘的参数化重建
- [import](import/AGENTS.md)　原件对照
- [print](print/AGENTS.md)　打印发布说明
