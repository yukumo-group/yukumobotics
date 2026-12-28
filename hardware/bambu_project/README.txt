

P2S Combo 在 Bambu Studio 中选 P2S、实际打印板与 PLA，标配 0.4 mm 喷嘴，0.20 mm 层高，3 墙，15% 填充，单色，100% 原尺寸。按 STL 导出方向摆放。下表按件分别试切，时间相加，不含开机准备。大底板约 123.1 × 185.6 mm，能放入 [P2S 的 256 × 256 mm 热床](https://bambulab.cn/zh-cn/p2s/specs)。

Linux 上已有 PrusaSlicer 可先预览。使用已配置 Flathub 的 Flatpak 环境时，可运行 `flatpak install flathub com.bambulab.BambuStudio`，再运行 `flatpak run com.bambulab.BambuStudio`。[Bambu Studio 软件页](https://flathub.org/apps/com.bambulab.BambuStudio) 供核对版本。若由朋友操作，直接交付分批 STL，在打印机一侧选实机配置切片。多个 STL 分别作为独立对象，已有成对零件的单个 STL 保持原相对位置。

先备好普通 M2 六角螺母（对边 4、厚 1.6）、M2×6、M2×16、9 mm 隔柱、1.6 mm 板、SG90 原配单臂舵盘及中心螺钉。试片冷却后再试装。某项不合时先改对应尺寸、重打小件，避免整盘缩放。

| 顺序 | 文件与用量 | 通过条件 |
|---|---|---|
| 01 试配 | fish-gauges + fish-nut-fit，约 4.3 g、14 分 | 薄规从侧面试颈，29 袖、31 腿无明显压痕。两块螺母座加 4 mm 外沿（Brim），槽内禁支撑。去边后螺母能推入、防转，叠上对应厚度后能手拧锁紧并退出 |
| 02 试舵盘 | fish-arm 一只 + fish-cranks 一对，约 9.3 g、49 分 | 曲柄槽口朝上。断电干装，袖环和曲柄的槽都能容纳实物舵盘，中心螺钉可拆，先不粘接。通过后保留作成品 |
| 03 试字及盖板 | fish-lid 或 fish-flat 一件，约 9.4–9.6 g、33 分 | 有板载 IMU 选 lid。外侧朝上，预览最后两层的 URL 和线稿。检查四孔、盖板翘曲和图案可读性 |

上述估算取 PrusaSlicer 2.9.8，PLA 密度 1.24 g/cm³、流量上限 21 mm³/s、外墙 150 mm/s，无支撑，螺母座含外沿。印完再进入主架、另一只袖环、颈环及稳杆，最后核实扬声器孔距和线束高度再打盒体。已经通过的曲柄、袖环和盖板计入总数。


机构派生自 JaviLacking / Fumobotics Chassis V2.0，CC BY-NC-SA。
