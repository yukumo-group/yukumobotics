import os
import xml.etree.ElementTree as ET

import pcbnew as k

os.chdir(os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.getcwd())
x = ET.parse("n.xml")
b = k.BOARD()
b.SetCopperLayerCount(2)
M = k.FromMM

BW, BH = 94.0, 90.0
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
    (1.5, 0),
    (39.0, 0),
    (43.0, 4),
    (51.0, 4),
    (55.0, 0),
    (92.5, 0),
    (94.0, 1.5),
    (94.0, 88.5),
    (92.5, 90.0),
    (1.5, 90.0),
    (0, 88.5),
    (0, 1.5),
    (1.5, 0),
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


# Next carrier. ESP32 25.40 mm, antenna up, USB down.
# PCA 25 x 61.5 plugs on the back. Amp outline is still TBD.
# loc: (x, y) | (x, y, angle) | (x, y, angle, flip)
loc = {
    "J1": (34.3, 6.2),
    "J2": (59.7, 6.2),
    "J9": (3.4, 8.0),
    "J10": (90.6, 8.0),
    "J3": (22.6, 29.65),
    "J4": (18.2, 70.11),
    "J11": (90.6, 24.0),
    "J6": (9.2, 62.54, 90),
    "J7": (27.38, 67.8, 90),
    "J5": (68.65, 63.7, 270, True),
    "J8": (78.0, 80.0),
    "JP1": (64.0, 82.0),
    "JP2": (70.4, 82.0),
    "U3": (75.6, 40.0, 180),
    "C1": (84.4, 48.0),
    "C2": (84.4, 51.0),
    "C14": (70.4, 36.4),
    "C15": (80.8, 36.4),
    "C4": (36.0, 63.4, 90),
    "C5": (40.0, 63.4, 90),
    "C6": (18.4, 27.2),
    "C7": (24.8, 64.8),
    "C8": (24.8, 55.6),
    "C9": (24.8, 58.8),
    "C10": (8.6, 20.4),
    "C11": (85.6, 20.4),
    "R3": (68.6, 59.6, 180),
    "R4": (8.6, 23.6),
    "R5": (8.6, 26.6),
    "R6": (85.6, 23.6),
    "R7": (85.6, 26.6),
    "R8": (24.8, 62.0, 180),
    "R9": (70.4, 44.4, 180),
    "R12": (70.4, 47.4, 180),
    "R13": (70.4, 50.4, 180),
    "R14": (70.4, 53.4, 180),
    "R15": (80.8, 44.4),
    "R16": (80.8, 47.4),
    "R17": (80.8, 50.4),
    "R18": (80.8, 53.4),
    "TP1": (45.6, 65.0),
    "TP2": (49.2, 65.0),
    "TP3": (52.8, 65.0),
    # PCA 25 x 61.5 at (62.5, 4.0). Hole 2.5, edge 1.5, center inset 2.75.
    "H1": (65.25, 6.75),
    "H2": (84.75, 6.75),
    "H3": (65.25, 62.75),
    "H4": (84.75, 62.75),
}

# Module bodies: side, x, y, w, h. Front/back XY overlap is allowed.
modules = {
    "ESP32": ("F", 33.03, 1.5, 27.94, 63.6),
    "MPR121": ("F", 4.0, 21.0, 20.0, 30.0),
    "GY-521": ("F", 4.0, 69.0, 15.5, 20.0),
    "PCA": ("B", 62.5, 4.0, 25.0, 61.5),
    "MIC": ("F", 6.2, 53.0, 14.0, 14.0),
    "AMP TBD": ("F", 24.0, 69.0, 22.0, 20.0),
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

# PCA sits on the back. Front through-hole pins would hit the module.
pca = modules["PCA"][1:]
tht = {"J1", "J2", "J3", "J4", "J6", "J7", "J8", "J9", "J10", "J11", "JP1", "JP2"}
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
