"""Render the seven OpenSCAD reconstructions and compare solids in file coordinates."""
import argparse
from pathlib import Path
import subprocess
import tempfile

import manifold3d as m
import numpy as np

ROOT = Path(__file__).resolve().parent
SOURCE = ROOT.parent / "upstream/fumobotics/files"
PARTS = ("main_servo_bracket", "back_cover", "lower_plate", "arm_bracket",
         "neck_bracket", "bounce_bracket", "side_stabilizer")


# (bore axis, points inside cylindrical sections). Compare the first wall
# reached in each radial direction, including both steps of counterbores.
PROBES = {
    "main_servo_bracket": [
        (2, [(x, 27, 5) for x in (2.25, 29.75, 53.25, 80.75)]),
        (2, [(x, 37.5, 4) for x in (19.5, 63.5)]),
        (2, [(x, y, 34) for x in (24.5, 58.5) for y in (5, 39)]),
        (0, [(x, 7.5, z) for x in (24, 59) for z in (2.25, 29.75)]),
        (0, [(x, y, z) for x in (4, 79) for y, z in
             ((17.7, 4.3), (37.7, 4.3), (37.7, 32.3))]),
        (1, [(7.6, 40, z) for z in (18.1, 26.5)]),
    ],
    "back_cover": [(0, [(x, y, z) for x in (1.2, 87.2) for y, z in
                        ((29.7, 4.3), (49.7, 4.3), (49.7, 32.3))])],
    "lower_plate": [(0, [(x, y, z) for x in (29, 73) for y, z in
                         ((7.4, 5), (6.4, 16.2))])],
    "arm_bracket": [(0, [(22, 13.6, 19.6)]), (2, [(4.6, 13.6, 5)])],
    "neck_bracket": [(2, [(4.2, 4, 2), (48.2, 4, 2)])],
    "bounce_bracket": [(2, [(4.6, 4.5, 5), (25.5, 4.5, 5), (25.5, 13.5, 5)])],
    "side_stabilizer": [(1, [(4.8, 1, 4.8), (4.8, 15, 4.8)])],
}


def bore_error(name, ref, model):
    worst = 0
    worst_center = None
    for axis, centers in PROBES[name]:
        for center in centers:
            for direction in np.delete(np.eye(3), axis, axis=0):
                for sign in (-1, 1):
                    end = center + direction * sign * 16
                    hits = [part.ray_cast(center, end) for part in (ref, model)]
                    if not all(hits):
                        print(f"{name}: missing bore wall near {center}")
                        return float("inf")
                    error = np.linalg.norm(np.subtract(hits[0][0].position, hits[1][0].position))
                    if error > worst:
                        worst, worst_center = error, center
    if worst > 0.1:
        print(f"{name}: bore near {worst_center} differs by {worst:.3f} mm")
    return worst


def read_solid(path, upstream=False):
    # Binary STL has one normal, three vertices and two attribute bytes per face.
    with path.open("rb") as stream:
        stream.seek(80)
        count = int.from_bytes(stream.read(4), "little")
        faces = np.fromfile(stream, dtype="<3f4,(3,3)<f4,<u2")
    if not count or len(faces) != count or path.stat().st_size != 84 + count * 50:
        raise ValueError(f"Invalid binary STL: {path}")
    points = faces["f1"].reshape(-1, 3)
    # Weld near-duplicate seam vertices in the upstream export only.
    if upstream:
        points = points.astype(float).round(4).astype("f")
    vertices, index = np.unique(points, axis=0, return_inverse=True)
    solid = m.Manifold(m.Mesh(vertices, index.astype(np.uint32).reshape(-1, 3)))
    if solid.status() != m.Error.NoError or solid.volume() <= 0:
        raise ValueError(f"{path}: invalid solid ({solid.status()})")
    return solid


def compare(name, directory, models):
    original = "lower_plate_V1.1" if name == "lower_plate" else name
    ref = read_solid(SOURCE / f"{original}.STL", upstream=True)
    output = directory / f"{name}.stl"
    render = subprocess.run(
        ["openscad", "--hardwarnings", "--export-format", "binstl",
         "-o", output, models / f"{name}.scad"],
        capture_output=True, text=True,
    )
    # OpenSCAD 2021 can exit successfully after dropping an invalid operand.
    if render.returncode or "ERROR:" in render.stderr or "WARNING:" in render.stderr:
        raise RuntimeError(f"{name}: {render.stderr}")
    model = read_solid(output)
    common = ref ^ model
    if common.status() != m.Error.NoError:
        raise ValueError(f"{name}: intersection failed ({common.status()})")
    shared = common.volume()
    extra = model.volume() - shared
    missing = ref.volume() - shared
    iou = shared / (ref.volume() + extra)
    delta = max(abs(a-b) for a, b in zip(ref.bounding_box(), model.bounding_box()))
    bodies = len(model.decompose())
    bore = bore_error(name, ref, model)
    passed = iou >= 0.99 and max(delta, bore) <= 0.1 and bodies == 1 and model.genus() == ref.genus()
    print(f"{name:21} {iou:8.3%} {missing:10.2f} {extra:10.2f} {delta:9.3f} "
          f"{bore:9.3f} {bodies:6} {model.genus():4}/{ref.genus()}", "PASS" if passed else "FAIL")
    return passed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--models", type=Path, default=ROOT / "chassis")
    parser.add_argument("parts", nargs="*", help="part names without .scad")
    args = parser.parse_args()
    if set(args.parts) - set(PARTS):
        parser.error(f"choose from {PARTS}")
    if not SOURCE.is_dir():
        parser.error(f"Unpack the original STL files into {SOURCE} first (see README.md)")
    print("part                       IoU   miss_mm3  extra_mm3   box_mm   bore_mm bodies genus/ref")
    with tempfile.TemporaryDirectory() as tmp:
        results = [compare(name, Path(tmp), args.models) for name in args.parts or PARTS]
    return 0 if all(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
