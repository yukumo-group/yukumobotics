# 流式唤醒

`mod.rs` 嵌入 [模型](../../models/AGENTS.md)，处理阈值、滑窗和冷却。`word.rs` 是 [C 接口](../../components/micro_wake_word/include/mww.h) 的 Rust 对应层。

输入按 16 kHz PCM16 解释，传给原生层的长度是样本数。检查空帧、跨帧命中、连续命中和冷却恢复。改阈值时记录噪声条件和误触发、漏检结果。
