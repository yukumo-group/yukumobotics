# 采集、录音与播放

`capture.rs` 产生 PCM 帧，`frame.rs` 管理 PSRAM 样本所有权，`record.rs` 和 `vad.rs` 处理缓冲与分句。改帧长或采样率时检查预录、唤醒窗口、ASR 分包和字节数换算。

`playback.rs` 管理输出。INMP441 驱动在 [yukumobotics-input](../../crates/yukumobotics-input/AGENTS.md)，MAX98357A 驱动在 [yukumobotics-output](../../crates/yukumobotics-output/AGENTS.md)。区分样本数、声道数、字节数和 DMA 尾音。验证静音启动、非零首帧、队列耗尽、取消、停止和驱动错误。涉及裸指针时检查分配失败、复制长度、释放与跨线程寿命。
