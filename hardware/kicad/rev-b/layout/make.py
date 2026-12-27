import json
import os
import xml.etree.ElementTree as ET

import pcbnew as k

os.chdir(os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.getcwd())
x = ET.parse("n.xml")
b = k.BOARD()
b.SetCopperLayerCount(2)
M = k.FromMM

BW, BH = 74.0, 78.0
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
        if t.get("ref") in ["SW1", "U2", "J12", "J15"]:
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
    (1.5, 0), (9, 0), (10.5, 5), (26.5, 5), (28, 0),
    (BW-1.5, 0), (BW, 1.5), (BW, BH-1.5), (BW-1.5, BH),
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


# Coordinates are relative to the upper left, viewed through the front.
# Back-mounted J5 is flipped. The USB cable leaves through the bottom.
loc = {
    "J1": (5.8, 3), "J2": (31.2, 3),
    "J3": (43.65, 12, 90), "J4": (70, 17),
    "J5": (39.5, 62.7, 270, True),
    "J6": (39.46, 37), "J7": (38.38, 55, 90),
    "J8": (65, 68), "J9": (2.2, 9), "J10": (70, 2.8),
    "J11": (70, 49),
    "J13": (64.2, 43, 90), "J14": (59.7, 43.5, 90),
    "JP1": (59.8, 66.4), "JP2": (59.8, 73),
    "TP1": (13, 68), "TP2": (18.5, 68), "TP3": (24, 68),
    "U3": (18.5, 41, 0),
    "C1": (38.4, 52.2), "C2": (38.4, 57.8),
    "C14": (13.3, 37.4), "C15": (23.7, 37.4),
    "C4": (9.5, 55.8), "C5": (9.5, 53.3),
    "C6": (43.6, 15.2), "C7": (66.5, 16),
    "C8": (52, 45), "C9": (42, 49.8),
    "C10": (2.2, 4.8, 90), "C11": (66.5, 2.8),
    "R3": (31.2, 60),
    "R4": (2.2, 23.5, 90), "R5": (2.2, 27.5, 90),
    "R6": (66.5, 10), "R7": (66.5, 12.5),
    "R8": (52, 42),
    "R9": (13.3, 45.4), "R12": (13.3, 48.4),
    "R13": (13.3, 51.4), "R14": (13.3, 54.4),
    "R15": (23.7, 45.4), "R16": (23.7, 48.4),
    "R17": (23.7, 51.4), "R18": (23.7, 54.4),
    "H1": (36.1, 6.75), "H2": (55.6, 6.75),
    "H3": (36.1, 62.75), "H4": (55.6, 62.75),
}

# MPR121 plugs into its long edge. IMU stands up on its bent header.
modules = {
    "ESP32": ("F", 4.53, -1.7, 27.94, 63.6),
    "MPR121": ("F", 35, 10, 30, 20),
    "GY-521": ("F", 67.5, 15.9, 5, 20),
    "PCA": ("B", 33.35, 4, 25, 61.5),
    "MIC": ("F", 35, 34, 14, 14),
    "AMP TBD": ("F", 35, 53, 22, 22),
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
        px, py = k.ToMM(pad.GetPosition())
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

# PCA sits on the back. J3/J6/J7 require trimmed tails and verified standoff clearance.
pca = modules["PCA"][1:]
tht = {"J1", "J2", "J4", "J8", "J13", "J14", "J9", "J10", "J11", "JP1", "JP2"}
for r in tht:
    f = fps[r]
    for pad in f.Pads():
        px, py = k.ToMM(pad.GetPosition())
        x, y = px - OX, py - OY
        if pca[0] - 0.4 < x < pca[0] + pca[2] + 0.4 and pca[1] - 0.4 < y < pca[1] + pca[3] + 0.4:
            raise SystemExit(f"PCA back hits {r}.{pad.GetNumber()} at {x:.2f},{y:.2f}")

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
    for ref, pin in (("J1", "22"), ("J2", "21")):
        for pad in fps[ref].Pads():
            if pad.GetNumber() == pin:
                pad.SetLocalZoneConnection(k.ZONE_CONNECTION_FULL)
    for pad in fps["J5"].Pads():
        if pad.GetNumber() == "1":
            pad.SetLocalZoneConnection(k.ZONE_CONNECTION_FULL)

for ref in ("J13", "J14", "J7", "J11", "J6"):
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
    b.Add(z)

if os.path.exists("silk.py"):
    exec(open("silk.py").read())
k.SaveBoard(os.path.join(ROOT, "YB_Carrier_A.kicad_pcb"), b)
print(f"placed {BW} x {BH} mm")

# Shared plan view for the OpenSCAD backpack fit study.
with open(os.path.join(ROOT, "carrier.scad"), "w") as out:
    print("// Generated by layout/make.py. Front view, millimetres, Y down.", file=out)
    for key, value in {
        "pcb_outline": outline, **{"body_" + name.split()[0].replace("-", "_"): box[1:] for name, box in modules.items()},
        "pcb_holes": [loc[f"H{i}"] for i in range(1, 5)],
        **{r: loc[r][:2] for r in loc if r.startswith("J")},
    }.items():
        print(f"{key} = {json.dumps(value)};", file=out)
