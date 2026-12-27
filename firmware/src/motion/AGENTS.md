# 动作线程

姿态与关键帧动画在 [yukumobotics-output](../../crates/yukumobotics-output/AGENTS.md)。本目录只做应用侧再导出。动作取消、I²C 异常及线程退出都应让驱动回到可预期状态。先跑 [板级纯逻辑测试](../board/AGENTS.md)，不要用全通道扫动程序校准机构。
