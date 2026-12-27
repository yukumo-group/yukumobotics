# 板载模型

`fumofumo.tflite` 由 [训练流程](../../tools/wakeword/AGENTS.md) 导出，应用包用 include_bytes 嵌入后把字节交给 `WakeEngine`。更换前确认选中内部状态的流式量化产物，比较模型字节数、初始化结果、内存和命中表现。训练语料、检查点和导出中间件留在本地。
