# 共用背包

打开 [rev_c.scad](rev_c.scad) 单独预览。装配从外部用 `use` 引用 backpack_c()，整包位姿和转接侧板由各版本定义。共用件不引用具体玩偶的装配。

- [dimensions_c.scad](dimensions_c.scad) 以盒体靠玩偶一面底边中点为原点，X 向右、Y 向后、Z 向上，单位 mm。case_board 是载板左上角，case_mount_y 和 case_mount_z 定义侧孔。
- [enclosure_c.scad](enclosure_c.scad) 提供 case_shell() 和 case_lid(imu_open)。修改支柱、开口或盖子后同时检查IMU 开孔盖和无孔平盖。
- [electronics_c.scad](electronics_c.scad) 使用 [载板模型](../../kicad/rev-c/carrier.scad)。复用 board_pose() 将板坐标转换到盒体坐标。gap 仅用于分解展示，测量时设为 0。
- [backpack_fit.scad](backpack_fit.scad) 供 Rev.B 对照。核对 Rev.C 时从本目录上一级运行 `python3 check_rev_c.py`，并检查使用该背包的总装和打印件。
