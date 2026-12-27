# 唤醒词原生实现

`mww.cpp` 接收模型与音频。CMakeLists.txt 选择微前端、定点 FFT 和 esp-tflite-micro 依赖。升级组件时复查构建脚本对托管组件日志的处理，避免改动直接落在构建缓存。

检查模型量化、输入窗口、算子支持和内存分配。改变前处理时同步检查 [训练脚本](../../../tools/wakeword/AGENTS.md)。tensorflow 和 third_party 下保留上游实现与许可。

## 子目录

- [include](include/AGENTS.md)　唤醒 ABI
