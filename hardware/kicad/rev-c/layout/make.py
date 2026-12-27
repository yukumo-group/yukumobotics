import json
import math
import os
import xml.etree.ElementTree as ET

import pcbnew as k

os.chdir(os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.getcwd())
x = ET.parse("n.xml")
b = k.BOARD()
b.SetCopperLayerCount(2)
M = k.FromMM

BW, BH = 74.0, 65.0
OX, OY = 100.0, 70.0


def P(a, c):
    return k.VECTOR2I(M(OX + a), M(OY + c))


front = k.F_Cu
back = k.B_Cu
nets = {}
pp = {}
fps = {}
for n in x.findall("nets/net"):
    name = n.get("name")
    for t in n:
        if t.get("ref") in ["SW1", "U2", "J12", "J15", "J19"]:
            continue
        if name not in nets:
            nn = k.NETINFO_ITEM(b, name)
            b.Add(nn)
            nets[name] = nn
        pp[t.get("ref"), t.get("pin")] = (nets[name], t)


def line(x, y, X, Y, w=0.12, layer=k.F_SilkS):
    l = k.PCB_SHAPE(b)
    l.SetShape(k.SHAPE_T_SEGMENT)
    l.SetStart(P(x, y))
    l.SetEnd(P(X, Y))
    l.SetWidth(M(w))
    l.SetLayer(layer)
    b.Add(l)


def poly(a, layer=k.F_SilkS, w=0.12):
    for p, q in zip(a, a[1:]):
        line(*p, *q, w, layer)


def rect(x, y, w, h, layer=k.F_SilkS, lw=0.12):
    poly([(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)], layer, lw)


outline = [
    (1.5, 0), (BW-1.5, 0), (BW, 1.5), (BW, BH-1.5), (BW-1.5, BH),
    (1.5, BH), (0, BH-1.5), (0, 1.5), (1.5, 0),
]
poly(outline, k.Edge_Cuts, 0.05)


def txt(s, x, y, h=0.86, ang=0, layer=k.F_SilkS, bold=False):
    t = k.PCB_TEXT(b)
    t.SetLayer(layer)
    t.SetText(s)
    t.SetPosition(P(x, y))
    t.SetTextSize(k.VECTOR2I(M(h * 0.88), M(h)))
    t.SetTextThickness(M(h * (0.17 if bold else 0.135)))
    t.SetTextAngleDegrees(ang)
    t.SetMirrored(layer == k.B_SilkS)
    b.Add(t)


# Coordinates from front top left. True mirrors about the vertical axis.
# PCA metal pin edge 1.50 mm, assumed square pin width 0.64 mm.
pca_inset = 1.50 + 0.64 / 2
loc = {
    "J1": (8.3, 10.16),
    "J2": (33.7, 10.16),
    "J3": (52, 14.2, 180),
    "J4": (66.5, 37.5),
    "J5": (14.65, round(2.0 + 61.5 - pca_inset, 2), 270, True),
    "J6": (41.46, 28.5),
    "J7": (38.38, 44.5, 90),
    "J8": (59, 54.5),
    "J9": (3.5, 27, 0, True),
    "J10": (3.5, 44, 0, True),
    "J11": (3.5, 8, 0, True),
    "J13": (64.2, 32.0, 90),
    "J17": (64.6, 1.9, 270),
    "J18": (49.4, 1.9, 270),
    "J20": (47, 57.5, 0, True),
    "JP1": (58, 42.5),
    "JP2": (62, 42.5),
    "TP1": (15, 2.2),
    "TP2": (21, 2.2),
    "TP3": (27, 2.2),
    "U3": (23.5, 36),
    "C1": (39, 41.3),
    "C2": (39, 47.6),
    "C14": (18.3, 32.4, 180),
    "C15": (28.7, 32.4),
    "C4": (14, 50.8),
    "C5": (14, 48.3),
    "C6": (54, 26.2),
    "C7": (62.5, 36.8),
    "C8": (25.76, 57.5),
    "C9": (44, 41.3),
    "C10": (12.7, 27),
    "C11": (12.5, 45.5),
    "R3": (16.28, 57.5),
    "R8": (55, 37.5),
    "R9": (18.3, 40.4),
    "R12": (18.3, 43.4),
    "R15": (28.7, 40.4),
    "R16": (28.7, 43.4),
    "R17": (28.7, 46.4),
    "R18": (28.7, 49.4),
    "H1": (39.5, 58.1),
    "H2": (52.5, 58.1),
    "H3": (3.5, 3.5),
    "H4": (70.5, 3.5),
    "H5": (3.5, 61.5),
    "H6": (70.5, 61.5),
    "H7": (11.25, 4.75),
    "H8": (30.75, 4.75),
}

# ESP32 headers: J1/J2 pin 1 at y=10.16, pin 22 at y=63.5, midline x=21.
# Antenna extends 6 mm above pin 1. USB ends at the last pin, near the bottom edge.
# PCA is turned 180 deg: J5 at the lower short edge, support holes at the top.
# MPR121 footprint is turned 180 deg: electrodes toward the top edge.
modules = {
    "ESP32": ("F", 7.03, 4.16, 27.94, 59.34),
    "MPR121": ("F", 37, 4.2, 30, 20),
    "GY-521": ("F", 64, 36.5, 5, 20),
    "MIC": ("F", 37, 25.8, 14, 14),
    "AMP": ("F", 37, 42.6, 18, 18),
    "PCA": ("B", 8.5, 2.0, 25, 61.5),
}

def load_fp(full):
    lib, fp = full.split(":")
    pretty = os.path.join(ROOT, "YB_Carrier_A.pretty") if lib == "YB_Carrier_A" else f"/usr/share/kicad/footprints/{lib}.pretty"
    return k.FootprintLoad(pretty, fp)


pd = open("pads", "w")
for c in x.findall("components/comp"):
    r = c.get("ref")
    if c.find("property[@name='exclude_from_board']") is not None:
        continue
    full = c.findtext("footprint")
    f = load_fp(full)
    if f is None:
        raise SystemExit(f"missing footprint {full}")
    f.SetFPIDAsString(full)
    f.SetReference(r)
    f.SetValue(c.findtext("value"))
    f.SetPath(k.KIID_PATH("/" + c.findtext("tstamps")))
    f.SetSheetfile("YB_Carrier_A.kicad_sch")
    f.SetSheetname("YB_Carrier_A")
    f.SetDNP(c.find("property[@name='dnp']") is not None)
    for fld in c.findall("fields/field"):
        name = fld.get("name")
        if name in ("Footprint", "Reference", "Value") or not fld.text:
            continue
        if name in ("Datasheet", "Description"):
            f.GetField(k.FIELD_T_DATASHEET if name == "Datasheet" else k.FIELD_T_DESCRIPTION).SetText(fld.text)
        else:
            field = k.PCB_FIELD(f, k.FIELD_T_USER, name)
            field.SetText(fld.text)
            field.SetVisible(False)
            f.Add(field)
    f.SetExcludedFromBOM(c.find("property[@name='exclude_from_bom']") is not None)
    f.SetExcludedFromPosFiles(c.find("property[@name='exclude_from_pos_files']") is not None)
    f.Reference().SetVisible(False)
    f.Value().SetVisible(False)
    a, d, *rest = loc[r]
    angle = rest[0] if rest else 0
    flip = bool(rest[1]) if len(rest) > 1 else False
    f.SetPosition(P(a, d))
    f.SetOrientationDegrees(angle)
    b.Add(f)
    if flip:
        f.Flip(f.GetPosition(), k.FLIP_DIRECTION_LEFT_RIGHT)
    fps[r] = f
    for pad in f.Pads():
        pin = pad.GetNumber()
        px, py = k.ToMM(pad.ShapePos(k.F_Cu))
        w, h = k.ToMM(pad.GetSize())
        th = pad.GetDrillSize().x > 0
        if round(pad.GetOrientationDegrees()) % 180:
            w, h = h, w
        if (r, pin) not in pp:
            print("/NPTH", r, round(px - OX, 4), round(py - OY, 4), w, h, int(th), 1, file=pd)
            continue
        n, t = pp[r, pin]
        pad.SetNet(n)
        pad.SetPinFunction(t.get("pinfunction", ""))
        pad.SetPinType(t.get("pintype", ""))
        print(n.GetNetname(), r + "." + pin, round(px - OX, 4), round(py - OY, 4), w, h, int(th), int(pad.GetShape() == k.PAD_SHAPE_CIRCLE), file=pd)
pd.close()


def overlaps(a, b):
    ax, ay, aw, ah = a
    bx, by, bw, bh = b
    return ax < bx + bw and ax + aw > bx and ay < by + bh and ay + ah > by


names = list(modules)
for i, na in enumerate(names):
    sa, *aa = modules[na]
    for nb in names[i + 1 :]:
        sb, *bb = modules[nb]
        if sa == sb and overlaps(aa, bb):
            raise SystemExit(f"module overlap {na} {nb}")
    x0, y0, w, h = aa
    if x0 < 1 or y0 < 1 or x0 + w > BW - 1 or y0 + h > BH - 1:
        if na != "ESP32":
            raise SystemExit(f"module outside board {na}")
    rect(x0, y0, w, h, k.Dwgs_User, 0.1)

# Keep a 6 mm diameter screwdriver path clear of module overhangs on both faces.
for i in range(3, 7):
    x0,y0 = loc[f"H{i}"]
    for name,(_,x1,y1,w,h) in modules.items():
        dx,dy = max(x1-x0,0,x0-x1-w),max(y1-y0,0,y0-y1-h)
        if dx*dx+dy*dy < 9:
            raise SystemExit(f"H{i} obstructed by {name}")

def track(net, x, y, X, Y, z, w):
    a = k.PCB_TRACK(b)
    a.SetStart(P(x, y))
    a.SetEnd(P(X, Y))
    a.SetWidth(M(w))
    a.SetLayer([front, back][int(z)])
    a.SetNet(nets[net])
    b.Add(a)


def via(net, x, y):
    a = k.PCB_VIA(b)
    a.SetPosition(P(x, y))
    a.SetLayerPair(front, back)
    a.SetWidth(M(0.65))
    a.SetDrill(M(0.3))
    a.SetNet(nets[net])
    b.Add(a)


if os.path.exists("tracks"):
    allpts = {}
    for l in open("tracks"):
        n, *v = l.split()
        v = list(map(float, v))
        if len(v) > 2:
            allpts.setdefault((n, v[4]), set()).update([tuple(v[:2]), tuple(v[2:4])])
        else:
            for z in (0, 1):
                allpts.setdefault((n, z), set()).add(tuple(v))

    def splittrack(net, x, y, X, Y, z, w):
        v = sorted(
            (
                (a, c)
                for a, c in allpts[net, z]
                if abs((a - x) * (Y - y) - (c - y) * (X - x)) < 1e-7
                and min(x, X) <= a <= max(x, X)
                and min(y, Y) <= c <= max(y, Y)
            ),
            key=lambda p: (p[0] - x) ** 2 + (p[1] - y) ** 2,
        )
        for p, q in zip(v, v[1:]):
            track(net, *p, *q, z, w)

    for l in open("tracks"):
        n, *v = l.split()
        (splittrack if len(v) > 2 else via)(n, *map(float, v))
    for ref, pin in (("J1", "22"), ("J2", "21"), ("J2", "22")):
        for pad in fps[ref].Pads():
            if pad.GetNumber() == pin:
                pad.SetLocalZoneConnection(k.ZONE_CONNECTION_FULL)
    for pad in fps["J5"].Pads():
        if pad.GetNumber() == "1":
            pad.SetLocalZoneConnection(k.ZONE_CONNECTION_FULL)

    def via_clear(x, y, r=0.85):
        pt = P(x, y)
        for fp in fps.values():
            for pad in fp.Pads():
                if pad.HitTest(pt, k.FromMM(r)):
                    return False
        for tr in b.GetTracks():
            if tr.HitTest(pt, k.FromMM(r)):
                return False
        return True

    # Stitch the bottom ESP32 interior after J1/J2 moved to the USB edge.
    for x, y in ((14.0, 29.2), (20.0, 32.8), (16.5, 61.0), (21.0, 61.0), (25.5, 61.0), (21.0, 58.8)):
        if via_clear(x, y, 0.72):
            via("/GND", x, y)

for ref in ("J9", "J10", "J13", "J7", "J11", "J6"):
    for pad in fps[ref].Pads():
        pad.SetLocalZoneConnection(k.ZONE_CONNECTION_FULL)

for layer in (front, back):
    z = k.ZONE(b)
    z.SetLayer(layer)
    z.SetNet(nets["/GND"])
    z.SetLocalClearance(M(0.23))
    z.SetMinThickness(M(0.22))
    z.SetPadConnection(k.ZONE_CONNECTION_THT_THERMAL)
    z.SetThermalReliefGap(M(0.25))
    z.SetThermalReliefSpokeWidth(M(0.4))
    z.SetIslandRemovalMode(k.ISLAND_REMOVAL_MODE_ALWAYS)
    o = z.Outline()
    o.NewOutline()
    for a, d in outline[:-1]:
        o.Append(P(a, d))
    for i in range(3,7):
        x0, y0 = loc[f"H{i}"]
        o.NewHole()
        for step in range(48):
            angle = -math.tau * step / 48
            o.Append(P(x0+3.05*math.cos(angle), y0+3.05*math.sin(angle)), -1, i-3)
    # Keep ground copper off the antenna strip above pin 1.
    o.NewHole()
    for pt in ((7.2, 4.2), (34.8, 4.2), (34.8, 9.2), (7.2, 9.2)):
        o.Append(P(*pt), -1, 4)
    b.Add(z)

if os.path.exists("silk.py"):
    exec(open("silk.py").read())
k.SaveBoard(os.path.join(ROOT, "YB_Carrier_A.kicad_pcb"), b)
print(f"placed {BW} x {BH} mm")

# Shared plan view for the OpenSCAD backpack fit study.
with open(os.path.join(ROOT, "carrier.scad"), "w") as out:
    print("// Generated by layout/make.py. Front view, millimetres, Y down.", file=out)
    for key, value in {
        "pca_pin_inset": pca_inset,
        "pcb_outline": outline, **{"body_" + name.split()[0].replace("-", "_"): box[1:] for name, box in modules.items()},
        "pcb_holes": [loc[f"H{i}"] for i in range(1, 9)],
        **{r: loc[r][:2] for r in loc if r.startswith("J")},
        "J3": [
            round(k.ToMM(next(p.GetPosition() for p in fps["J3"].Pads() if p.GetNumber() == "1"))[0] - OX, 3),
            round(k.ToMM(next(p.GetPosition() for p in fps["J3"].Pads() if p.GetNumber() == "1"))[1] - OY, 3),
        ],
        "J16": [
            round(k.ToMM(next(p.GetPosition() for p in fps["J3"].Pads() if p.GetNumber() == "7"))[0] - OX, 3),
            round(k.ToMM(next(p.GetPosition() for p in fps["J3"].Pads() if p.GetNumber() == "7"))[1] - OY, 3),
        ],
    }.items():
        print(f"{key} = {json.dumps(value)};", file=out)
