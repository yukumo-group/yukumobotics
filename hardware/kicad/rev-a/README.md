# Fumo 本体载板 · Rev.A

用 KiCad 10 打开 [Fumo.kicad_pro](Fumo.kicad_pro)，进入[原理图](Fumo.kicad_sch)。[查看矢量图](Fumo.svg) · [产品参数](../../../docs/hardware/MODULES.md) · [投板清单](../../electronics/PCB.md)

当前台架与固件 GPIO 以 [WIRING.md](../../../docs/hardware/WIRING.md) 为准。本页记录 Rev.A 原理图已画网络，尚未改到该表。

本版画到载板接口，模块通过线束外接。尚未布局布线。J1/J2 暂用两条 2.54 mm 排母，J3–J9 暂用排针。针号按载板定义，压线前逐针核对模块丝印，特别注意圆形麦克风为两排焊盘。

| 接口 | 从 1 脚起的顺序或功能 |
|---|---|
| J1 / J2 | 元件面朝上，天线朝上、USB 朝下。左排 J1、右排 J2，均从天线端起数。按照片与现有固件推定，核实排距和电源脚后再投板 |
| J3 触摸 | 3V3、IRQ、SCL、SDA、ADD 接地、GND |
| J4 本体姿态 | 3V3、GND、SCL、SDA、XDA 悬空、XCL 悬空、AD0 接地、INT 至 GPIO10 |
| J5 外接 PCA9685 | GND、OE 至 GPIO9、SCL、SDA、3V3、空脚。第六脚对应模块 V+，载板不接 |
| J6 麦克风 | GND、3V3、SD、L/R 接地、WS、SCK |
| J7 功放 | LRC、BCLK、DIN、GAIN 悬空、SD 悬空、GND、逻辑 5 V。扬声器跨接模块输出 |
| J8 输入 | 外置逻辑稳压器输出 5 V、GND。经 F1 限流、D1 SS34 防反接后为 LOGIC_5V |
| J9 | 已删除。J1.21 开发板 5 V 悬空，DEV_5V 网络删除 |

## 上电顺序与验证

1. 当前版本主控由 USB 单独供电，J1.21 悬空，载板 LOGIC_5V 不与开发板 5 V 相连，因此不存在这一路向 USB 回灌的通路。独立电池整机供电仍待增加有明确原理图的 USB 电源入口方案。F1 暂标 1 A 保持电流，具体料号和音频负载待核。
2. 舵机先断电。检查 3V3 与 I²C 上拉，R1/R2（4.7 kΩ）默认不装。扫描 0x40、0x5A、0x68。C1 为 100 nF，C2 为 10 µF / 10 V，均为载板局部旁路。
3. GPIO9 和 GPIO10 是新分配，固件尚未实现。R3（2.2 kΩ）上拉 OE，实测外接板自带下拉影响，确认复位时 OE 为高且输出禁用。初始化安全脉宽后再拉低 OE。OE 不能切断电源。
4. UBEC 正负线直达外部舵机配电端，控制地共地。确认模块端子和铜箔额定值，不能让舵机回流经过 J5。先单轴空载，再测试多轴和失联保护。

复查命令在本目录执行：

```sh
kicad-cli sch erc --exit-code-violations -o /tmp/Fumo.rpt Fumo.kicad_sch
kicad-cli sch export netlist --format kicadxml -o /tmp/Fumo.xml Fumo.kicad_sch
kicad-cli sch export svg -o ./ Fumo.kicad_sch
```

连接器使用无源引脚，ERC 无法检查外部模块针序、电压兼容性或电源容量。


## 引脚定义与未完成项

NC 表示本载板不连接，开发板上的该脚仍可能有功能。两条 22 针排母为候选封装，用户已确认排距 25.0 mm，布局按此值设置，同排节距仍待复核。

| 针号 | J1 左排丝印 / 载板用途 | J2 右排丝印 / 载板用途 |
|---|---|---|
| 1 | 3V3 / 电源 | GND |
| 2 | 3V3 / 电源 | TX / NC |
| 3 | RST / NC | RX / NC |
| 4 | 4 / SDA | 1 / NC |
| 5 | 5 / SCL | 2 / NC |
| 6 | 6 / TOUCH_IRQ | 42 / NC |
| 7 | 7 / AMP_BCLK | 41 / NC |
| 8 | 15 / MIC_SCK | 40 / NC |
| 9 | 16 / MIC_WS | 39 / NC |
| 10 | 17 / AMP_DIN | 38 / NC |
| 11 | 18 / MIC_SD | 37 / NC |
| 12 | 8 / AMP_LRC | 36 / NC |
| 13 | 3 / NC | 35 / NC |
| 14 | 46 / NC | 0 / NC |
| 15 | 9 / PCA_OE | 45 / NC |
| 16 | 10 / IMU_INT | 48 / NC |
| 17 | 11 / NC | 47 / NC |
| 18 | 12 / NC | 21 / NC |
| 19 | 13 / NC | 20 / NC |
| 20 | 14 / NC | 19 / NC |
| 21 | 5V / NC | GND |
| 22 | GND | GND |

## 地址、模式和上拉

| 接口脚 | 模式定义 |
|---|---|
| J3.5 ADD | 接地，MPR121 目标 0x5A |
| J4.7 AD0 | 接地，MPU6050 目标 0x68 |
| J4.5/6 XDA/XCL | 辅助总线未用，NC |
| PCA 板 A0–A5 | 需确认均为低，目标 0x40，未由载板驱动 |
| J5.2 OE | R3 上拉至 3V3，高电平禁用。板载下拉阻值待核 |
| J6.4 L/R | 接地，选择左声道 |
| J7.4 GAIN / J7.5 SD | 载板 NC，依赖模块默认偏置，实物电阻值待核 |

R1/R2 默认 DNP。HW-017、GY-521 与 PCA9685 的实际板载上拉电阻均未测得，不能将 Adafruit 参考板的 10 kΩ 当作这些实物的参数。断电测量或读取电阻丝印后记录并联等效值。

C3/C4 位于 J7 电源入口，C5–C8 分别对应触摸、姿态、PCA 与麦克风接口。外部信号 ESD 器件尚未选定，本次不具备可宣称的 ESD 防护等级。F1、USB 电池供电入口、实物封装核对均为投板前未完成项。
