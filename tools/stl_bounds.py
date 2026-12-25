"""Print a Markdown table of binary STL bounds, in file coordinates."""
from pathlib import Path
import struct
import sys


def bounds(path):
    data = path.read_bytes()
    if data[:5] == b"solid" and b"facet" in data[:200]:
        verts = []
        for line in data.decode("ascii", "ignore").splitlines():
            parts = line.split()
            if len(parts) == 4 and parts[0] == "vertex":
                verts.append(tuple(float(v) for v in parts[1:]))
        if not verts:
            raise ValueError(f"Expected STL vertices: {path}")
        xs, ys, zs = zip(*verts)
        return [max(xs) - min(xs), max(ys) - min(ys), max(zs) - min(zs)]
    count, = struct.unpack_from("<I", data, 80)
    if not count or len(data) != 84 + 50 * count:
        raise ValueError(f"Expected binary STL: {path}")
    low, high = [float("inf")] * 3, [float("-inf")] * 3
    for triangle in struct.iter_unpack("<12x9f2x", memoryview(data)[84:]):
        for axis in range(3):
            values = triangle[axis::3]
            low[axis] = min(low[axis], *values)
            high[axis] = max(high[axis], *values)
    return [b - a for a, b in zip(low, high)]


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[1]
    paths = sys.argv[1:] or sorted((root / "hardware/upstream/fumobotics/files").glob("*.STL"))
    if not paths:
        sys.exit("Unpack the upstream ZIP first or pass binary STL paths.")
    print("| STL | X | Y | Z |\n|---|---:|---:|---:|")
    for path in map(Path, paths):
        print("|", path.name, "|", " | ".join(f"{v:.2f}" for v in bounds(path)), "|")
