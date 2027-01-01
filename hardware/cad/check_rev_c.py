"""Check static Rev.C solids and sampled poses against rigid parts."""
from pathlib import Path
import subprocess
import tempfile

from compare import ROOT, m, read_solid


def export(tmp, name, source, *args):
    scad = tmp / f"{name}.scad"
    stl = scad.with_suffix(".stl")
    scad.write_text(source)
    result = subprocess.run(["openscad", *args, "--hardwarnings", "--export-format", "binstl",
                             "-o", stl, scad], capture_output=True, text=True)
    if result.returncode or "WARNING:" in result.stderr or "ERROR:" in result.stderr:
        raise RuntimeError(result.stderr)
    return read_solid(stl)


def check(label, a, b):
    common = a ^ b
    if common.status() != m.Error.NoError:
        raise RuntimeError(common.status())
    print(f"{label}: {common.volume():.4f} mm^3")
    return common.volume() < 1e-4


def main(tmp):
    cad = ROOT / "dafeiyu"
    def assembly(name):
        return export(tmp, name, f"include <{cad}/assembly_rev_c.scad>",
                      "--camera=0,26,72,69,0,149,945", "-D", f'view_mode="test_{name}"')

    lib = "".join(f"use <{cad}/{file}.scad>\n" for file in ("motion_c","pack_c"))
    def part(name, expr):
        return export(tmp, name, lib + expr)

    from concurrent.futures import ThreadPoolExecutor
    jobs = dict(main="translate([-41.5,-6,54]) rotate([-90,0,0]) mirror([0,1,0]) frame_main();",
                drives="drives();", shell="shell();", cheeks="cheeks();", lid="lid();", flat="lid(false);")
    for angle in (-30, 0, 18):
        jobs[f"ring{angle}"] = f"arm_pair(0,{angle});"
    for delta in (-8, 0, 8):
        jobs[f"links{delta}"] = f"rod_pair(1,10,{delta});"
        jobs[f"levers{delta}"] = f"crank_pair(1,10,{delta});"
        jobs[f"rise{delta}"] = f"translate([0,0,lift(1,10,{delta})]) cube(1);"
    with ThreadPoolExecutor(4) as pool:
        tasks = {n: pool.submit(part,n,expr) for n,expr in jobs.items()}
        for sheet in ("lid", "backing"):
            tasks["print_" + sheet] = pool.submit(
                export, tmp, "print_" + sheet, f"include <{cad}/pack_print.scad>",
                "-D", f'part="{sheet}"')
        for n in ("keys","ports","loom","remote","base","carrier","pca","limit","neck","seat","tray","regulator","sides"):
            tasks[n] = pool.submit(assembly,n)
        solids = {n:task.result() for n,task in tasks.items()}
    # Test print orientation separately: the assembled solid also fits upside
    # down on the bed, but the lettering then starts as loose islands.
    face, backing = solids["print_lid"], solids["print_backing"]
    footprint = backing.rotate((180, 0, 0)).slice(-0.1)
    assert len(footprint.decompose()) == 1, "backing must start flat"
    for height in (0.1, 0.3, 0.5, 0.7):
        base = face.slice(height)
        assert len(base.decompose()) == 1, "isolated features under the engraving"
        assert (base - footprint).area() + (footprint - base).area() < 0.01, "lid cutouts differ"
    assert 0 < face.slice(1.1).area() < footprint.area(), "missing top engraving"
    # Independent of board_pose: looking at the back (+Y), USB is on
    # the viewer's left (+X), and the side-facing J13 exits towards -X.
    ports = solids["ports"].decompose()
    assert any(p.bounding_box()[0] > 0 and p.bounding_box()[2] < 60 for p in ports), "USB reversed"
    assert any(p.bounding_box()[0] < -50 for p in ports), "J13 reversed"
    assert solids["keys"].bounding_box()[0] > 0, "ESP keys reversed"
    ok = True
    def test(a,b):
        nonlocal ok
        ok &= check(f"{a} vs {b}",solids[a],solids[b])

    for a, others in {
        "shell":"cheeks lid carrier pca limit sides main drives",
        "cheeks":"main drives neck sides",
        "sides":"carrier pca",
        "main":"drives neck",
        "lid":"carrier remote sides pca", "flat":"remote sides",
        "keys":"lid shell",
        "seat":"tray regulator",
        "base":"tray regulator",
        "tray":"regulator",
        "loom":"shell main neck drives cheeks",
        "ports":"shell lid cheeks sides",
    }.items():
        for b in others.split():
            test(a,b)
    # Slide the assembled PCB through the lid nut bosses, straight along Y.
    for offset in (1, 5, 12, 18, 24, 28, 31, 36, 44, 52, 58):
        for part_name in ("carrier", "pca"):
            ok &= check(f"insert {part_name} +{offset}", solids["shell"],
                        solids[part_name].translate((0,offset,0)))
    for angle in (-30,0,18):
        for b in ("main","neck","drives","cheeks","shell","sides"):
            test(f"ring{angle}", b)
    for delta in (-8,0,8):
        z = solids[f"rise{delta}"].bounding_box()[2]
        print(f"Bounce {delta:+} deg, lift {z:.2f} mm")
        for n in ("levers"+str(delta),"main","drives","shell","cheeks"):
            moving = solids[n].translate((0,0,z))
            for fixed in ("seat","tray","base","regulator","links"+str(delta)):
                ok &= check(f"{n} vs {fixed}", moving, solids[fixed])
        for n in ("main","drives","shell","cheeks"):
            test(f"levers{delta}",n)
        for n in ("seat","tray","base","regulator"):
            test(f"links{delta}",n)
    return 0 if ok else 1


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        raise SystemExit(main(Path(folder)))
