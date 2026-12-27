# 资料与复现条件

- [Fumobotics Chassis V2.0](https://www.thingiverse.com/thing:6645855) 由 JaviLacking 发布。[原版物料表](https://docs.google.com/spreadsheets/d/1BtlOOZuD45BTBJuIpvdpSLgtPQGGNq3blbB3SLPcrtg/edit)供原结构对照。原包 LICENSE.txt 标明 CC BY-NC-SA，未列版本。派生结构沿用该许可。
- [SG90 Analog](https://towerpro.com.tw/product/sg90-analog/) 是舵机外形参考。不同批次需按[装配说明](../hardware/cad/print/rev-c/MOTION.md)复量输出轴和安装耳。
- [载板说明](../hardware/kicad/rev-c/README.md)列出器件手册和复查步骤。连接器与手焊用量见[物料表](hardware/BOM.md)。
- [固件构建](software/FIRMWARE.md)需要另备引擎文件和网络服务凭据。固件中引入的 esp-idf-svc 保留上游 [MIT](../firmware/vendor/esp-idf-svc/LICENSE-MIT) 和 [Apache-2.0](../firmware/vendor/esp-idf-svc/LICENSE-APACHE) 许可。

复测原件时，将原包解压到仓库的 `hardware/upstream/fumobotics/`，保留 `files/`、`images/`、README.txt 和 LICENSE.txt。运行 `python3 tools/stl_bounds.py`，按[重建说明](../hardware/cad/README.md)做实体对比。
