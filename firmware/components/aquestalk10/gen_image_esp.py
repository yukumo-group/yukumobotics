#!/usr/bin/env python3
"""Generate AquesTalk10 data image for ESP32-S3.

decomp.c includes the engine's own shim.h via quoted include, so aq_image must
stay a real array. The 2.36 MiB buffer is placed in PSRAM BSS.
"""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
from pathlib import Path


ARRAY_DECL = "__attribute__((aligned(64))) unsigned char aq_image[AQ_IMAGE_SIZE];"
ARRAY_DECL_ESP = (
    '__attribute__((aligned(64))) EXT_RAM_BSS_ATTR unsigned char aq_image[AQ_IMAGE_SIZE];'
)
CTOR = """
__attribute__((constructor)) static void aq_image_ctor(void)
{
    aq_load_image();
}
"""


def default_engine_dir() -> Path:
    env = os.environ.get("AQTK10_DIR")
    if env:
        return Path(env)
    # firmware/components/aquestalk10 -> Projects/aquestalk/engines/aquestalk10
    return Path(__file__).resolve().parents[4] / "aquestalk" / "engines" / "aquestalk10"


def ensure_host_image(engine: Path) -> Path:
    image_c = engine / "port" / "src" / "image.c"
    if image_c.is_file():
        return image_c
    gen = engine / "port" / "tools" / "gen_image.py"
    so = engine / "aqtk10_lnx" / "lib64" / "libAquesTalk10.so.1.1"
    if not gen.is_file() or not so.is_file():
        raise SystemExit(f"AquesTalk10 sources missing under {engine}")
    subprocess.check_call([sys.executable, str(gen)], cwd=str(engine))
    if not image_c.is_file():
        raise SystemExit(f"failed to generate {image_c}")
    return image_c


def rewrite(host_image: str) -> str:
    if ARRAY_DECL not in host_image:
        raise SystemExit("host image.c is missing aq_image array declaration")
    if CTOR not in host_image:
        raise SystemExit("host image.c constructor does not match expected template")
    text = host_image.replace(
        '#include "shim.h"\n',
        '#include "shim.h"\n#include "esp_attr.h"\n',
        1,
    )
    text = text.replace(ARRAY_DECL, ARRAY_DECL_ESP, 1)
    # 构造函数会把镜像拉进所有固件入口；改为首次合成时再加载。
    text = text.replace(CTOR, "\n", 1)
    return text


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", type=Path, default=default_engine_dir())
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()

    host = ensure_host_image(args.engine.resolve())
    rewritten = rewrite(host.read_text())
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(rewritten)
    print(f"wrote {args.out} from {host}")


if __name__ == "__main__":
    main()
