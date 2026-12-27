# 固件内部 crate

这里是 `firmware/` workspace 的库。依赖只向下：core 不碰 ESP-IDF；platform 不引用 config。最终装配留在上级 `yukumobotics` 包。

- [yukumobotics-core](yukumobotics-core/AGENTS.md)　共享类型、声明和 Provider 契约
- [yukumobotics-platform](yukumobotics-platform/AGENTS.md)　线程启动
