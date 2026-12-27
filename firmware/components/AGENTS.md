# ESP-IDF 原生组件

每个组件的 CMakeLists.txt 定义源文件、导出头和依赖。新增源码或生成输入时检查 [build.rs](../build.rs) 的重建触发条件、Cargo 的 extra_components 和目标组件锁。

跨 Rust、C 和 C++ 改接口时一起核对 ABI、整数宽度、缓冲区所有权和错误返回。回到 `firmware/` 做目标链接验证。组件带入的第三方实现保留来源和许可，构建目录中的临时副本不作为修改源。

## 子目录

- [aquestalk10](aquestalk10/AGENTS.md)　语音引擎适配
- [micro_wake_word](micro_wake_word/AGENTS.md)　唤醒词原生实现
