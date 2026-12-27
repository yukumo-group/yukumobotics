"""Verify the finished PCB, including filled copper and J13's offset lands."""
from pathlib import Path
import pcbnew as k

board = k.LoadBoard(str(Path(__file__).resolve().parents[1] / 'YB_Carrier_A.kicad_pcb'))
fps = {fp.GetReference(): fp for fp in board.GetFootprints()}

for ref, x, y in [('H3',3.5,3.5), ('H4',70.5,3.5), ('H5',3.5,61.5), ('H6',70.5,61.5)]:
    hole = next(iter(fps[ref].Pads()))
    center = hole.GetPosition()
    assert k.ToMM(center) == (100+x,70+y)
    assert hole.GetAttribute() == k.PAD_ATTRIB_NPTH and hole.GetDrillSize().x == k.FromMM(2.5)
    for fp in fps.values():
        if fp == fps[ref]:
            continue
        for pad in fp.Pads():
            assert not pad.HitTest(center,k.FromMM(3)), (ref,fp.GetReference())
    for track in board.GetTracks():
        assert not track.HitTest(center,k.FromMM(3)), (ref,track.GetNetname())
    for zone in board.Zones():
        filled = zone.GetFilledPolysList(zone.GetLayer())
        assert filled.OutlineCount() and not filled.Contains(center,-1,k.FromMM(3)), ref

assert 'J14' not in fps and fps['J5'].IsFlipped()
assert 'R4' not in fps and 'R5' not in fps and 'R6' not in fps and 'R7' not in fps
def at(ref, x, y):
    px, py = k.ToMM(fps[ref].GetPosition())
    assert abs(px - (100+x)) < 1e-4 and abs(py - (70+y)) < 1e-4, (ref, px, py)

at('J5', 14.65, 61.68)
at('H7', 11.25, 4.75)
at('H8', 30.75, 4.75)
at('J1', 8.3, 10.16)
at('J2', 33.7, 10.16)
at('J3', 52, 14.2)
at('J17', 64.6, 1.9)
at('J18', 49.4, 1.9)
assert 'J16' not in fps
assert fps['J3'].GetOrientationDegrees() == 180
assert fps['J3'].GetFPIDAsString() == 'YB_Carrier_A:MPR121_20x30'
for pad in fps['J13'].Pads():
    assert pad.GetDrillSize().x == k.FromMM(1)
    assert k.ToMM(pad.GetSize()) == (1.7,4)
    assert k.ToMM(pad.ShapePos(k.B_Cu)-pad.GetPosition()) == (-1,0)
    assert pad.GetNetname() == {'1':'/GND','2':'/SERVO_5V'}[pad.GetNumber()]
print('Four Ø6 mm clearances, rear J5 and extended J13 lands OK')
assert "J19" not in fps and fps["J20"].IsFlipped()
for pad in fps["J20"].Pads():
    assert k.ToMM(pad.GetSize()) == (1.2, 3.75)
    assert k.ToMM(pad.ShapePos(k.F_Cu) - pad.GetPosition()) == (0,-1)
    assert pad.GetNetname() == {"1":"/SPK_P", "2":"/SPK_N"}[pad.GetNumber()]
print("J20 shared lands and floating speaker polarity OK")

# Check the final pad positions, not just the library name or J3 origin.
j3 = {int(p.GetNumber()): p for p in fps["J3"].Pads()}
assert set(j3) == set(range(1, 19))
for i, pad in j3.items():
    x, y = ((45.65 + (i-1)*2.54, 23.09) if i <= 6 else
            (65.97 - (i-7)*2.54, 5.31))
    assert k.ToMM(pad.GetPosition()) == (round(100+x, 2), round(70+y, 2)), i
    assert pad.GetDrillSize().x == k.FromMM(1)
    if i >= 7:
        assert pad.GetNetname() == f"/ELE{i-7}"
assert j3[1].GetPosition().y - j3[7].GetPosition().y == k.FromMM(17.78)
assert j3[1].GetPosition().x == j3[15].GetPosition().x
assert j3[6].GetPosition().x == j3[10].GetPosition().x
print("J3: centered 6P + 12P, 17.78 mm spacing, E0 to E11 OK")

# JLC needs a solid square clear of all drills, including tented stitching vias.
qr = [s for s in board.GetDrawings() if isinstance(s, k.PCB_SHAPE)
      and s.GetLayer() == k.B_SilkS and s.GetShape() == k.SHAPE_T_RECT
      and k.ToMM(s.GetStart()) == (110.45, 105.9)]
assert len(qr) == 1 and qr[0].IsSolidFill() and qr[0].GetWidth() == 0
assert k.ToMM(qr[0].GetEnd()) == (115.45, 110.9)
for obj in list(board.GetTracks()) + list(board.GetPads()):
    if isinstance(obj, (k.PCB_VIA, k.PAD)):
        assert not obj.HitTest(qr[0].GetBoundingBox(), False), 'QR overlaps via or pad'
print("5 mm B.SilkS QR square clear of pads and vias")
