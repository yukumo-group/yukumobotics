# 唤醒 ABI

`mww.h` 的 C 接口与 [word.rs](../../../crates/yukumobotics-input/src/wake/word.rs) 保持一致。模型长度以字节计，音频长度以单声道 int16 样本计。阈值和概率使用 0–255，区分瞬时值与滑窗均值。初始化成功返回 0。最终应用负责链接本组件。
