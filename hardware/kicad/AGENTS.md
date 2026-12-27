# KiCad 工程

先确认修订号。各版都叫 YB_Carrier_A，须在目标版本目录打开工程、解析库表和执行命令。KiCad 10 的 Python 脚本需要能导入 pcbnew 的解释器。

## 检查现有设计

在对应的 rev-* 目录执行。报告和网表写入临时目录，以下命令不保存板图。

```sh
out=$(mktemp -d)
kicad-cli sch erc --exit-code-violations -o "$out/erc.txt" YB_Carrier_A.kicad_sch
kicad-cli sch export netlist --format kicadxml -o "$out/net.xml" YB_Carrier_A.kicad_sch
python3 check_power.py "$out/net.xml"
kicad-cli pcb drc --refill-zones --schematic-parity --exit-code-violations -o "$out/drc.txt" YB_Carrier_A.kicad_pcb
```

## 重新生成

`bash layout/go` 和 `bash layout/test` 都会改写板图。先检查手工修改，必要时在副本重建。对比网络、板框、过孔、封装、丝印和差异报告，不能只看脚本退出码。临时网表、路由二进制、交互图、生产包和编辑器状态不提交。

## 子目录

- [rev-a](rev-a/AGENTS.md)　Rev.A 历史载板
- [rev-b](rev-b/AGENTS.md)　Rev.B 双面载板
- [rev-c](rev-c/AGENTS.md)　Rev.C 直装载板
