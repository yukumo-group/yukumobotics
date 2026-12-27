# 直装背包

以 [MOTION](MOTION.md) 的零件表为准。下列命令从 `hardware/cad/` 执行，生成一件底板和一件袖环。

```sh
openscad --hardwarnings -o /tmp/base.stl -D 'part="base"' dafeiyu/pack_print.scad
openscad --hardwarnings -o /tmp/arm.stl -D 'part="arm"' dafeiyu/frame_print.scad
python3 ../../tools/stl_bounds.py /tmp/base.stl /tmp/arm.stl
```

cranks 一次出镜像一对，flat 与 lid 二选一。核对侧板、上半环、袖环和稳杆的打印次数。先试舵盘槽和螺孔，再核对 9 mm 载板隔柱、PCA 出线高度和软带槽。装配变化同步 [BOM](../../../../docs/hardware/BOM.md)。
