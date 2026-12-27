# Carrier A Rev.B（归档）

74 × 78 mm 过渡版，PCA 电源由 J14 引出。复现当前装配请使用 [Rev.C](../rev-c/README.md)，各版电源接口和固定孔不同。

## 复查

用 KiCad 10 打开 [工程](YB_Carrier_A.kicad_pro)，核对[原理图](YB_Carrier_A.kicad_sch)和[板图](YB_Carrier_A.kicad_pcb)。在本目录运行下列命令。脚本需要 KiCad 的 Python pcbnew 模块。

```sh
kicad-cli sch export netlist --format kicadxml -o layout/n.xml YB_Carrier_A.kicad_sch
python3 check_power.py layout/n.xml
python3 layout/routes.py
```

`bash layout/go` 会重新生成并覆盖板图，先保留手工改动。
