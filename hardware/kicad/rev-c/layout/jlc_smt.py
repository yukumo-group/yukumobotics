"""Build JLC import CSVs and cross-check placements against the actual Gerber ZIP."""
import csv
from pathlib import Path
import re
import zipfile

root = Path(__file__).resolve().parents[1]
with (root / 'smt-rfq.csv').open(encoding='utf-8-sig') as f:
    groups = list(csv.reader(f))[1:]
with (root / 'smt-pos.csv').open() as f:
    positions = list(csv.DictReader(f))
with zipfile.ZipFile(root / 'Carrier-A-RevC-DFM-review.zip') as z:
    # Archived fabrication runs may use a previous project prefix.
    layers = [n for n in z.namelist() if '/' not in n and n.endswith('-F_Cu.gtl')]
    if len(layers) != 1:
        raise ValueError(f'Expected one root-level front copper layer, found {layers}')
    copper = z.read(layers[0]).decode()
pads = {}
for ref, pin, x, y in re.findall(r'%TO\.P,([RCU]\d+),(\d+)[^\n]*\n(?:%TO\.[^\n]*\n)*X(-?\d+)Y(-?\d+)D03', copper):
    pads.setdefault(ref, {})[int(pin)] = (int(x)/1e6, int(y)/1e6)
bom = [['Comment', 'Designator', 'Footprint', 'LCSC Part #']]
cpl = [['Designator', 'Mid X', 'Mid Y', 'Layer', 'Rotation']]
refs = []
for spec, pkg, qty, names, _ in groups:
    assert len(names.split()) == int(qty)
    refs.extend(names.split())
    spec = spec.replace(' kΩ', 'kΩ').replace(' nF', 'nF').replace(' µF', 'uF').replace('X5R/X7R', 'X5R')
    code = ''
    if names == 'U3':
        assert (spec, pkg) == ('TXU0104PWR', 'TSSOP-14')
        code = 'C2938871'
    bom.append([spec, ','.join(names.split()), pkg, code])
assert len(set(refs)) == len(refs) == len(positions) == 21
assert sorted(refs) == sorted(pads) == sorted(p['Ref'] for p in positions)
for p in positions:
    ref = p['Ref']
    assert p['Side'] == 'top'
    x,y,rot = (float(p[k]) for k in ('PosX', 'PosY', 'Rot'))
    pins = pads[ref]
    assert len(pins) == (14 if ref == 'U3' else 2)
    for v,points in zip((x,y),zip(*pins.values())):
        assert abs((min(points)+max(points))/2-v) < .00001, ref
    if ref == 'U3':
        assert rot == 0 and pins[1][0] < x and pins[1][1] > y
    cpl.append([ref, f'{x:.4f}mm', f'{y:.4f}mm', 'Top', f'{rot:g}'])
for name,rows in [('BOM',bom),('CPL',cpl)]:
    with (root/f'JLC-RevC-{name}.csv').open('w', encoding='utf-8-sig', newline='') as f:
        csv.writer(f).writerows(rows)
    print(name, len(rows)-1)
