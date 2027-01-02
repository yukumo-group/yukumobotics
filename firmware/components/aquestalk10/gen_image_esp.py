#!/usr/bin/env python3
"""Generate AquesTalk10 data image for ESP32-S3.

Pack the two data segments together while preserving their 64-byte alignment.
"""

from __future__ import annotations

import argparse
import os
import re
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


def pack_image(image: str, decomp: str) -> tuple[str, str]:
    def number(pattern: str) -> int:
        match = re.search(pattern, image, re.MULTILINE)
        if not match:
            raise ValueError(f"unexpected engine image: {pattern}")
        return int(match[1], 0)

    ro = number(r"^#define AQ_RO_OFF (0x[0-9a-f]+)$")
    rw = number(r"^#define AQ_RW_OFF (0x[0-9a-f]+)$")
    end = number(r"^#define AQ_IMAGE_SIZE (0x[0-9a-f]+)$")
    ro_size = number(r"const unsigned char aq_rodata\[(\d+)\]")
    rw_size = number(r"const unsigned char aq_rwdata\[(\d+)\]")
    if ro % 64 or rw % 64 or not (ro + ro_size <= rw < rw + rw_size <= end):
        raise ValueError("unsupported segment layout")
    packed_rw = (ro_size + 63) & ~63

    def offset(addr: int) -> int:
        if ro <= addr < ro + ro_size:
            return addr - ro
        if rw <= addr < end:
            return packed_rw + addr - rw
        raise ValueError(f"reference outside packed segments: {addr:#x}")

    direct = r"\baq_image \+ (0x[0-9a-f]+)\b"
    if "aq_image" in re.sub(direct, "", decomp):
        raise ValueError("unsupported aq_image reference in engine")
    decomp = re.sub(direct, lambda m: f"aq_image + {offset(int(m[1], 16)):#x}", decomp)

    def relocation(match: re.Match) -> str:
        slot, target = (int(value, 16) for value in match.groups())
        if not rw <= slot <= end - 8 or slot % 8:
            raise ValueError(f"invalid relocation slot: {slot:#x}")
        return f"  {{{offset(slot):#x}, {offset(target):#x}}},"

    expected = number(r"const unsigned aq_num_relocs = (\d+);")
    image, count = re.subn(r"^  \{(0x[0-9a-f]+), (0x[0-9a-f]+)\},$", relocation, image, flags=re.M)
    if count != expected:
        raise ValueError("unsupported engine relocation table")
    for name, value in (("AQ_RO_OFF", 0), ("AQ_RW_OFF", packed_rw),
                        ("AQ_IMAGE_SIZE", packed_rw + end - rw)):
        image = re.sub(rf"^#define {name} 0x[0-9a-f]+$", f"#define {name} {value:#x}",
                       image, flags=re.M)
    return image, decomp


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

    engine = args.engine.resolve()
    host = ensure_host_image(engine)
    source = engine / "port" / "src" / "decomp.c"
    image, decomp = pack_image(host.read_text(), source.read_text())
    rewritten = rewrite(image)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    for path, contents in ((args.out, rewritten), (args.out.with_name("decomp_esp.c"), decomp)):
        if not path.exists() or path.read_text() != contents:
            path.write_text(contents)
    print(f"wrote {args.out} from {host}")


if __name__ == "__main__":
    main()
