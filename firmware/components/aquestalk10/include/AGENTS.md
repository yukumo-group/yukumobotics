# 合成 ABI

`aqtk10.h` 与 [Rust 封装](../../../crates/yukumobotics-tts/src/aqtk/engine.rs) 配套维护。核对音色字段顺序、C int 和字符串终止符。合成结果先判空和检查大小，成功分配的 WAV 由 aqtk_free_wave 释放一次，不能交给 Rust 分配器。
