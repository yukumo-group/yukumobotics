#!/usr/bin/env python3
"""Write simple XY/XZ occupancy previews for STL comparison."""

import struct
import sys
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt


def load(path):
    data = Path(path).read_bytes()
    verts = []
    if data[:5] == b"solid" and b"facet" in data[:200]:
        for line in data.decode("ascii", "ignore").splitlines():
            parts = line.split()
            if len(parts) == 4 and parts[0] == "vertex":
                verts.append(tuple(float(v) for v in parts[1:]))
        return verts
    count, = struct.unpack_from("<I", data, 80)
    off = 84
    for _ in range(count):
        vals = struct.unpack_from("<12fH", data, off)
        verts.extend([(vals[3], vals[4], vals[5]), (vals[6], vals[7], vals[8]), (vals[9], vals[10], vals[11])])
        off += 50
    return verts


def scatter(ax, verts, i, j, title):
    ax.scatter([v[i] for v in verts], [v[j] for v in verts], s=0.4, c="#245c8a")
    ax.set_aspect("equal")
    ax.set_title(title)
    ax.grid(True, linewidth=0.3)


def main(paths):
    out_dir = Path("hardware/cad/preview")
    out_dir.mkdir(parents=True, exist_ok=True)
    for path in paths:
        verts = load(path)
        fig, axes = plt.subplots(1, 2, figsize=(8, 4))
        scatter(axes[0], verts, 0, 1, f"{path.name} XY")
        scatter(axes[1], verts, 0, 2, f"{path.name} XZ")
        dest = out_dir / (path.stem + ".png")
        fig.tight_layout()
        fig.savefig(dest, dpi=120)
        plt.close(fig)
        print(dest)


if __name__ == "__main__":
    main([Path(p) for p in sys.argv[1:]])
