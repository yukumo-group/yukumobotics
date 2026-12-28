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
        for n in ("ports","loom","remote","base","carrier","pca","limit","neck","seat","tray","regulator","sides"):
            tasks[n] = pool.submit(assembly,n)
        solids = {n:task.result() for n,task in tasks.items()}
    ok = True
    def test(a,b):
        nonlocal ok
        ok &= check(f"{a} vs {b}",solids[a],solids[b])

    for a, others in {
        "shell":"cheeks lid carrier pca limit sides main drives",
        "cheeks":"main drives neck sides",
        "sides":"carrier pca",
        "main":"drives neck",
        "lid":"carrier sides", "flat":"remote sides",
        "seat":"tray regulator",
        "base":"tray regulator",
        "tray":"regulator",
        "loom":"shell main neck drives cheeks",
        "ports":"shell lid cheeks sides",
    }.items():
        for b in others.split():
            test(a,b)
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
