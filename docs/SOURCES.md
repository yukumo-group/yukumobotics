# 来源与复核

- [2026-12-17 原计划](https://docs.google.com/document/d/1EiqEUnnqema5ajFJeTO5IQG4-o5A8Xd-O-Ov9THp5rs/edit)记录历史预算、库存、分工和验收目标。固件现状以[本地源码](../firmware/src/)为准。
- 2026-12-20 用户提供布偶、主板和电池盒尺寸，转述 SD90 和 PMOD-N001 参数。电调截图含两个 SKU。舵机孔距按用户后续更正为 22 mm。PMOD-N001 电气参数仍待核。
- [TowerPro SG90 Analog](https://towerpro.com.tw/product/sg90-analog/) 与 [Adafruit #815](https://www.adafruit.com/product/815) 仅供对应型号对照。
- [Fumobotics Chassis V2.0](https://www.thingiverse.com/thing:6645855) 作者 JaviLacking，另见[原版物料表](https://docs.google.com/spreadsheets/d/1BtlOOZuD45BTBJuIpvdpSLgtPQGGNq3blbB3SLPcrtg/edit)。包内 LICENSE.txt 标明 CC BY-NC-SA，未列版本。再分发前核对署名、非商业、相同方式共享条件及附带库各自许可。
- 用户附件 [DORHEA SG90 手册](https://manuals.plus/asin/B0BB6FNF97) 的尺寸图及表 5.1 用于该款舵机的尺寸和电流估算。手册由 Manuals+ 整理，尚未确认与实物同款。

2026-12-22 对照[运行时设计讨论](https://chatgpt.com/s/t_6b2a500999dc8191957cec4cc8e6c5a0)和[文档更新范围](https://chatgpt.com/s/t_6b2a4ff5fb8c819197d3f717d09c9b2c)整理软件规划。讨论中的性能估算与设计建议不作为上板记录。

## 恢复本地原件

从上游取得原包，将 ZIP 放到仓库的 hardware/upstream/fumobotics/ 并在该目录解压，保留 README.txt、LICENSE.txt、files/ 和 images/。不要覆盖自研 CAD。运行 `python3 tools/stl_bounds.py` 对照[九件外廓](hardware/MECHANICAL.md)。电调原图来自本次附件，仅本地留存。

## 用户提供的采购链接

- [ESP32-S3 京东商品](https://3.cn/3h-3IdZG)
- [PCA9685A 淘宝商品](https://e.tb.cn/h.jykZw0Pctec6eAf)
- [UBEC 淘宝商品](https://e.tb.cn/h.jykZ79N5Uo9yABL)

本轮网页工具未能解析上述短链接，尚未取得完整商品页或原理图。不能视作具体板型已核验。
