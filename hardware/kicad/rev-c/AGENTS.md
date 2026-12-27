# Rev.C 直装载板

[工程说明](README.md) 定义装配方向和首装顺序，[投板复查](PRE-FAB.md) 记录制造条件。正面观察时 USB 向下，板框 74 × 65 mm。J5、J9–J11、J20 在背面。

- J8、J13 是 XH 2P，实际孔距 2.50 mm，只接稳压 5 V。J13 背面加长区接 PCA。J20 是 PH 2P，孔距 2.00 mm，正面加长区接功放，两极都不能接地。
- 完成 [通用电气检查](../AGENTS.md) 后运行 `python3 layout/check_fit.py`。另核对 H1/H2 功放、H3–H6 外壳、H7/H8 PCA，检查模块插合高度和天线净空。
- 保留背面图案、署名和二维码预留区。改焊盘或位号时同步检查贴片表、坐标、[手焊清单](../../../docs/hardware/BOM.md) 与总装。静态结果不能代替首板试插和带载测试。

## 子目录

- [YB_Carrier_A.pretty](YB_Carrier_A.pretty/AGENTS.md)　Rev.C 本地封装
- [layout](layout/AGENTS.md)　Rev.C 布局与制造脚本
