# Rev.A 载板准备清单

[KiCad Rev.A 原理图与接线](../kicad/rev-a/README.md) · [UBEC 与 GY-521 参数](../../docs/hardware/MODULES.md)
建议先复用 ESP32-S3 开发板，音频与触摸模块用线连接。电源转换外置。以下为设计提案，尚未锁定封装和板框。

## 现在可以画原理图

- 按[当前接线](../../docs/hardware/WIRING.md)画 MPR121、INMP441、MAX98357A 的接口，标出方向、电压、地和首脚。保留 3.3 V、逻辑 5 V、舵机电源和地的测试点。
- 优先预留外接 PCA9685 模块接口，四组舵机线接扩展板。LEDC 直驱留作台架备选，同一信号线不能并接两路输出。
- 逻辑与舵机分路供电、共地。标出 USB 和外部逻辑电源的供电路径，确认开发板防回灌设计前不并接。按[电流预算](../../docs/hardware/POWER.md)比较舵机外部分电和板上分电。

## 照片对应的模块接口

以下按信号名连接，表内顺序不是线束针序。模块外接时只需确定载板端连接器，避免套用不同厂家的模块外形。

| 模块 | 载板网络 | 备注 |
|---|---|---|
| HW-017 触摸板 | 3V3、GND、SDA 5、SCL 4、IRQ 3 | ADD 接地，地址 0x5A。电极 0–11 留在触摸板 |
| 圆形 I²S 麦克风 | 3V3、GND、SCK 15、WS 16、SD 17、L/R 接地 | 按现有 INMP441 实验，照片不能确认芯片料号 |
| MAX98357A | 逻辑电源 5 V、GND、BCLK 6、LRC 7、DIN 8、GAIN 接地 | SD 按模块默认配置，喇叭接模块差分端子 |
| PCA9685A | 3V3、GND、SDA 5、SCL 4、OE 18 | 地址 0x40。先挑开背面 VCC–V+ 焊锡，V+ 由舵机电源单独供电。见 [板级说明](../../docs/hardware/MODULES.md#pca9685a) |

本体 I²C 先沿用 50 kHz，核实各板上拉电压和并联阻值。CH0–3 暂配左臂、左起伏、右臂、右起伏，CH4–15 留作同频扩展。核实 OE 板载偏置，复位时保持禁用，写入安全脉宽后再使能。断联时不能只停止写 I²C，需主动执行安全策略。

第二块 ESP32-S3 用于独立遥控器。MPU6050 安装在 Fumo 本体，接 J4，AD0 接地。GPIO18 分配给 PCA_OE，GPIO10 分配给 IMU_INT。PCA9685 台架程序已使用 GPIO18；`mpu6050_demo` 用 GPIO10 等数据就绪。

参考 [NXP PCA9685](https://www.nxp.com/docs/en/data-sheet/PCA9685.pdf)、[Adafruit 模块引脚](https://learn.adafruit.com/16-channel-pwm-servo-driver/pinouts)、[TDK 寄存器说明](https://invensense.tdk.com/wp-content/uploads/2015/02/MPU-6000-Register-Map.pdf)。PCA9685A 的 VCC–V+ 出厂跳线已核对，GY-521 与 UBEC 的板载电路尚未核实。

## 定封装和摆件前

- [ ] 照片确认双 USB-C 在天线对侧，用户确认每排 22 针、排距 25.0 mm。按 2.54 mm 候选节距、25.0 mm 排距做纸样，核实同排节距、首针相对板边位置和各针丝印后再定封装。
- [ ] 背包可用内长宽高、固定孔坐标与孔径，核对排母叠高、插线空间和天线净空。旧目标 50 × 40 mm 小于开发板 63 mm 的长度，须试排外伸或扩大板框。参考[乐鑫布局指南](https://docs.espressif.com/projects/esp-hardware-design-guidelines/en/latest/esp32s3/pcb-layout-design.html)。
- [ ] 逐项确认模块插座系列、间距、线序和出线方向。直插模块另量排针和外廓。舵机 22 mm 是支架孔距，不用于 PCB 接插件。

## 投板前

- [ ] 确认稳压器与输入范围，实测多轴启动和音频同时工作时的峰值与压降。按分电方案校核连接器、线材、铜厚、走线和过孔。
- [ ] 核对上电、复位时的舵机状态，验证四路 PWM 与触摸、音频并发。检查 USB 单供、外部单供和误同时接入的保护。
- [ ] 1:1 打印板图，与实物对孔并检查插拔。按板厂规则执行 ERC、DRC 和制板文件复核。
