# 底盘重建

这里保留 JaviLacking 的 Fumobotics Chassis V2.0 七个原件的参数化重建，沿用 CC BY-NC-SA。按[来源](../../../docs/SOURCES.md)准备上游 STL，保持文件名、单位和原始坐标。

尺寸见 [params.scad](params.scad)，共用几何见 [geometry.scad](geometry.scad)。在上一级运行 `python3 compare.py` 检查七件，或用 `python3 compare.py back_cover` 单测。主架可用 [overlay_main.scad](overlay_main.scad) 叠图检查。更改共用几何后也运行 `python3 check_rev_c.py`。

专用开孔、座板和安装偏移放在对应装配目录，便于继续按上游原件做回归。
