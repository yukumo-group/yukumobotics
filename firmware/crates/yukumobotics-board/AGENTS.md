# 板级共用层

`gpio_map.rs` 负责引脚领取。启动电平由应用包的 `src/board/interlock.rs` 设置。`i2c_bus.rs` 让 PCA9685、MPR121 和雷达 A 共用一条 I²C。`safety.rs` 放舵机限位、步进和电池换算这类纯逻辑。输入驱动在 [yukumobotics-input](../yukumobotics-input/AGENTS.md)，输出驱动在 [yukumobotics-output](../yukumobotics-output/AGENTS.md)。变更 GPIO 同步配置默认值、校验、独立 demo 和 [接线表](../../../docs/hardware/WIRING.md)。避免重复领取引脚。主程序装配仍在应用包 `src/board/bringup.rs`。

Rev.C 中 GPIO18 高关闭 PCA 输出，GPIO47 低关闭功放，GPIO1 无电池分压。OE 不能切断舵机电源。检查复位、外设缺失、I²C 失败、取消和退出后的电平。

从仓库根在主机运行纯逻辑测试。它不覆盖外设和实际负载。

```sh
rustc +stable --edition=2024 --test firmware/crates/yukumobotics-board/src/safety.rs -o /tmp/yukumo-safety
/tmp/yukumo-safety
```

