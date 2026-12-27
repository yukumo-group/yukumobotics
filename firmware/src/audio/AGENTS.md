# 采集、录音与播放

采集、帧、录音和 VAD 在 [yukumobotics-input](../../crates/yukumobotics-input/AGENTS.md)。播放和 PCM 块在 [yukumobotics-output](../../crates/yukumobotics-output/AGENTS.md)。本目录只做应用侧再导出。改帧长或采样率时检查预录、唤醒窗口、ASR 分包和字节数换算。区分样本数、声道数、字节数和 DMA 尾音。
