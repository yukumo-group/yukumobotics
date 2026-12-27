# Rev.C 接线

以下数字为 ESP32-S3 GPIO。板端按[原理图](../../hardware/kicad/rev-c/YB_Carrier_A.kicad_sch)的脚号核对，程序默认值见 [config.toml](../../firmware/config.toml)。模块共地，传感器和 PCA 逻辑使用 3.3 V。

| 接口 | 连接 |
|---|---|
| J3 MPR121 | 1–6 为 3V3、IRQ 9、SCL 4、SDA 5、GND、GND。7–18 为 E0–E11，依次引到 J17、J18 |
| J4 GY-521 | 3V3、GND、SCL 4、SDA 5、XDA 悬空、XCL 悬空、AD0 接地、INT 10 |
| J5 PCA9685 | GND、OE 18、SCL 4、SDA 5、3V3、NC。第六脚在模块上可能带电 |
| J6 INMP441 | 1–6 为 SCK 15、SD 17、WS 16、3V3、L/R 接地、GND。奇偶脚分两排 |
| J7 MAX98357A | VIN、GND、SD 47、GAIN 接地、DIN 8、BCLK 6、LRC 7。SD 和音频信号经 U3 转换 |
| J9 雷达 A | 3V3、GND、OUT 11、SCL 4、SDA 5 |
| J10 雷达 B | 3V3、GND、OUT 14、SCL 12、SDA 13 |
| J11 扩展 | 3V3、GND、2、21、39、40 |

两颗 LD017 地址均为 0x28，P2 接 SCL，P3 接 SDA，分两条 I²C 总线。总线上拉只接 3.3 V。板载灯为 GPIO48，BOOT 为 GPIO0。GPIO1 在载板悬空。

J8、J13、JP1、JP2 见[电源](POWER.md)。功放绿色端子经短线接 J20 正面加长焊盘，1 为 SPK+，2 为 SPK−，两端都不可接地。装配面和焊接顺序见[载板说明](../../hardware/kicad/rev-c/README.md)。
