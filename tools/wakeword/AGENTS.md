# 唤醒词训练

本目录使用 uv、Python 3.10 和 uv.lock。先核对 generate_samples.py 中的 Piper 语音文件、特征生成所需数据和训练环境。vendor/microWakeWord 为本地依赖，保留上游来源。只检查语法时运行 `python3 -m py_compile generate_samples.py generate_features.py train.py`。

完整训练从本目录按下列顺序运行。训练会消耗大量资源，最后一步会覆盖已跟踪模型。

```sh
uv run --locked python generate_samples.py
uv run --locked python generate_features.py
uv run --locked python train.py
```

修改本目录的 training_parameters.yaml。脚本会把它复制到 firmware/.wakeword-train，样本、特征和检查点留在那里。发布 [模型](../../firmware/models/AGENTS.md) 前核对量化方式、特征参数和板端滑窗。
