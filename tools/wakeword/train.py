#!/usr/bin/env python3
"""Train and export the fumofumo streaming quantized TFLite model."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PROJECT_DIR = Path(__file__).resolve().parent
TRAIN_DIR = ROOT / "firmware" / ".wakeword-train"
MODEL_OUT = ROOT / "firmware" / "models" / "fumofumo.tflite"
EXPORT = (
    TRAIN_DIR
    / "trained_models"
    / "wakeword"
    / "tflite_stream_state_internal_quant"
    / "stream_state_internal_quant.tflite"
)


def nvidia_lib_dirs() -> list[str]:
    site = Path(sys.prefix) / "lib" / f"python{sys.version_info.major}.{sys.version_info.minor}" / "site-packages" / "nvidia"
    if not site.exists():
        return []
    return [str(path) for path in sorted(site.glob("*/lib")) if path.is_dir()]


def main() -> None:
    TRAIN_DIR.mkdir(parents=True, exist_ok=True)
    config_src = PROJECT_DIR / "training_parameters.yaml"
    config_dst = TRAIN_DIR / "training_parameters.yaml"
    shutil.copy2(config_src, config_dst)

    env = os.environ.copy()
    env.setdefault("TF_FORCE_GPU_ALLOW_GROWTH", "true")
    lib_dirs = nvidia_lib_dirs()
    if lib_dirs:
        existing = env.get("LD_LIBRARY_PATH", "")
        env["LD_LIBRARY_PATH"] = ":".join(lib_dirs + ([existing] if existing else []))

    cmd = [
        sys.executable,
        "-m",
        "microwakeword.model_train_eval",
        "--training_config=training_parameters.yaml",
        "--train",
        "1",
        "--restore_checkpoint",
        "1",
        "--test_tf_nonstreaming",
        "0",
        "--test_tflite_nonstreaming",
        "0",
        "--test_tflite_nonstreaming_quantized",
        "0",
        "--test_tflite_streaming",
        "0",
        "--test_tflite_streaming_quantized",
        "1",
        "--use_weights",
        "best_weights",
        "mixednet",
        "--pointwise_filters",
        "64,64,64,64",
        "--repeat_in_block",
        "1, 1, 1, 1",
        "--mixconv_kernel_sizes",
        "[5], [7,11], [9,15], [23]",
        "--residual_connection",
        "0,0,0,0",
        "--first_conv_filters",
        "32",
        "--first_conv_kernel_size",
        "5",
        "--stride",
        "3",
    ]
    subprocess.run(cmd, cwd=TRAIN_DIR, env=env, check=True)
    if not EXPORT.exists():
        raise SystemExit(f"training finished without {EXPORT}")

    MODEL_OUT.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(EXPORT, MODEL_OUT)
    print(f"copied {EXPORT} -> {MODEL_OUT} ({MODEL_OUT.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
