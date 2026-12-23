# 当前接线 · 2026-12-23

台架与固件按本表连接。数字为 ESP32-S3 GPIO。模块针序以实物丝印为准。Rev.A KiCad 仍保留上一版网络，投板前按本表改原理图。

I²C 为 50 kHz。GPIO27–37 给 PSRAM，不当普通 GPIO。板载 WS2812 用 GPIO48。BOOT 为 GPIO0，低电平有效。MPU6050 INT 为 GPIO10。

## 总线与电源

| 信号 | 连接 |
|---|---|
| SCL | GPIO4 |
| SDA | GPIO5 |
| 逻辑地 | 各模块 GND 与 ESP 共地 |
| MPR121 / INMP441 / PCA9685 / MPU6050 逻辑电 | 3.3 V |
| MAX98357A VIN | 稳定 5 V |
| PCA9685 V+ | 舵机电源，与逻辑 VCC 分开 |

## MPR121

| 模块脚 | 连接 |
|---|---|
| SCL | GPIO4 |
| SDA | GPIO5 |
| IRQ | GPIO3 |
| ADD | GND，地址 0x5A |
| VCC / GND | 3.3 V / GND |

## INMP441

联合音频实验使用 I2S0。独立采集实验接线相同。

| 模块脚 | 连接 |
|---|---|
| SCK | GPIO15 |
| WS | GPIO16 |
| SD | GPIO17 |
| L/R | GND，左声道 |
| VDD / GND | 3.3 V / GND |

## MAX98357A

联合音频实验使用 I2S1。独立播放实验接线相同。

| 模块脚 | 连接 |
|---|---|
| BCLK | GPIO6 |
| LRC | GPIO7 |
| DIN | GPIO8 |
| GAIN | GND |
| VIN / GND | 稳定 5 V / GND |
| SPK+ / SPK− | 只接扬声器两端，两端都不接地 |

SD 按模块默认偏置，本表不另接。

## PCA9685A

| 模块脚 | 连接 |
|---|---|
| SCL | GPIO4 |
| SDA | GPIO5 |
| OE | GPIO18 |
| VCC | 3.3 V |
| V+ | 舵机电源 |
| GND | 与 ESP 共地 |

地址跳线断开时为 0x40。VCC 与 V+ 出厂短接已挑开，见 [板级说明](MODULES.md#pca9685a)。OE 高电平关闭输出。

## GY-521 / MPU6050

| 模块脚 | 连接 |
|---|---|
| VCC | 3.3 V |
| GND | GND |
| SCL | GPIO4 |
| SDA | GPIO5 |
| XDA | 悬空 |
| XCL | 悬空 |
| AD0 | GND，地址 0x68 |
| INT | GPIO10 |

模块标称 3–5 V，板载 LDO。台架用 3.3 V。参数见 [板级说明](MODULES.md#gy-521--mpu-6050--mk024779)。

## HLK-LD017

两颗模块的 I²C 地址都是 0x28，不能挂在同一条总线上。雷达 A 复用现有 SCL GPIO4、SDA GPIO5，可与 MPU6050、MPR121、PCA9685 同线。雷达 B 使用独立 I2C1。OUT 和雷达 B 的 I²C 避开已占用针脚。供电只用 3.3 V，不要接 5 V。两颗天线保持平行，不要对射，间距大于 1 m。

### 雷达 A

| 模块脚 | 连接 |
|---|---|
| VIN / GND | 3.3 V / GND |
| OUT | GPIO11 |
| P2/SCK | GPIO4，共用 SCL |
| P3/SDA | GPIO5，共用 SDA |

### 雷达 B

| 模块脚 | 连接 |
|---|---|
| VIN / GND | 3.3 V / GND |
| OUT | GPIO14 |
| P2/SCK | GPIO12，I2C1 SCL |
| P3/SDA | GPIO13，I2C1 SDA |

## 按程序核对

| 程序 | 使用的接口 |
|---|---|
| yukumobotics | INMP441、WS2812 |
| wifi_demo | 无外设，仅板载 Wi-Fi |
| inmp441_demo | INMP441、WS2812 |
| max98357a_demo | MAX98357A |
| full_duplex | INMP441、MAX98357A、BOOT、WS2812 |
| push_to_talk | INMP441、MAX98357A、BOOT、WS2812 |
| pca9685_demo | I²C、PCA9685 OE |
| mpu6050_demo | I²C、MPU6050 INT、WS2812 |
| ld017_demo | 雷达 A 共用 I²C 与 GPIO11；雷达 B 用 I2C1 与 GPIO12/13/14；WS2812 |

固件入口说明见 [FIRMWARE.md](../software/FIRMWARE.md)。
