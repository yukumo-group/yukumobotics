# 语音引擎适配

CMake 从 AQTK10_DIR 获取外部引擎，默认目录见[构建说明](../../../docs/software/FIRMWARE.md)。`gen_image_esp.py` 生成 `generated/image_esp.c`。检查失败先核对引擎目录、镜像源和生成脚本，勿手改生成结果。

调整 shim 或编译选项时检查 Xtensa 指针布局、char 符号和镜像位置。用 release 构建链接 aqtk10_bench，实机计时与内存检查另行记录。不要把引擎、生成镜像或授权密钥提交到仓库。

## 子目录

- [include](include/AGENTS.md)　合成 ABI
