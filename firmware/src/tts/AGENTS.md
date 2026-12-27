# 语音合成

从 `speech.rs` 跟踪轮次和排队，`synth.rs` 与 `synth_chunk.rs` 处理合成。本地引擎在 [yukumobotics-aqtk-tts](../../crates/yukumobotics-aqtk-tts/AGENTS.md)，远端合成在 [yukumobotics-doubao-tts](../../crates/yukumobotics-doubao-tts/AGENTS.md)。`tts.backend=aqtk` 时输入是假名；`doubao` 时对话 speak 交原文，启动句和触摸/雷达短句仍走本地假名。改假名处理时核对 `koe*.rs`、工具参数说明及 [分句自检](../agent/self_check_speak.rs)。

验证 UTF-8 边界、标点、长句、非法输入、取消和尾音。用 `aqtk10_bench` 区分合成耗时与播放耗时，用 `aqtk10_demo` 检查输出。两者都需要外部引擎。
