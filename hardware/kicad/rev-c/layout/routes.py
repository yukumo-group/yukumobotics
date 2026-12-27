#!/usr/bin/env python3
"""Build a clickable front/back routing map from YB_Carrier_A.kicad_pcb."""

import json
from pathlib import Path

import pcbnew as k

ROOT = Path(__file__).resolve().parent
BOARD = ROOT.parent / "YB_Carrier_A.kicad_pcb"
OUT = ROOT.parent / "routes.html"
OX, OY = 100.0, 70.0


def mm(v):
    return round(k.ToMM(v) - 0, 3)


def xy(pt):
    return round(k.ToMM(pt.x) - OX, 3), round(k.ToMM(pt.y) - OY, 3)


def collect():
    b = k.LoadBoard(str(BOARD))
    outline = []
    xs, ys = [], []
    for d in b.GetDrawings():
        if d.GetLayer() == k.Edge_Cuts and d.GetShape() == k.SHAPE_T_SEGMENT:
            x1, y1 = xy(d.GetStart())
            x2, y2 = xy(d.GetEnd())
            outline.append([x1, y1, x2, y2])
            xs.extend([x1, x2])
            ys.extend([y1, y2])
    width = max(xs) - min(xs) if xs else 80
    height = max(ys) - min(ys) if ys else 58.5

    tracks, vias = [], []
    for t in b.GetTracks():
        net = t.GetNetname().lstrip("/")
        if t.GetClass() == "PCB_VIA":
            x, y = xy(t.GetPosition())
            vias.append({"n": net, "x": x, "y": y})
        else:
            x1, y1 = xy(t.GetStart())
            x2, y2 = xy(t.GetEnd())
            tracks.append(
                {
                    "n": net,
                    "z": 0 if t.GetLayer() == k.F_Cu else 1,
                    "x1": x1,
                    "y1": y1,
                    "x2": x2,
                    "y2": y2,
                    "w": mm(t.GetWidth()),
                }
            )

    pads, refs = [], []
    for fp in b.GetFootprints():
        x, y = xy(fp.GetPosition())
        refs.append({"r": fp.GetReference(), "x": x, "y": y})
        for pad in fp.Pads():
            net = pad.GetNetname()
            net = "NC" if net.startswith("unconnected-") else net.lstrip("/")
            size = pad.GetSize()
            w, h = mm(size.x), mm(size.y)
            if round(pad.GetOrientationDegrees()) % 180:
                w, h = h, w
            px, py = xy(pad.ShapePos(k.F_Cu))
            pads.append(
                {
                    "n": net,
                    "r": f"{fp.GetReference()}.{pad.GetNumber()}",
                    "x": px,
                    "y": py,
                    "w": w,
                    "h": h,
                    "c": int(pad.GetShape() == k.PAD_SHAPE_CIRCLE),
                    "f": int(pad.IsOnLayer(k.F_Cu)),
                    "b": int(pad.IsOnLayer(k.B_Cu)),
                }
            )

    nets = {}
    for p in pads:
        nets.setdefault(p["n"], []).append(p["r"])
    for n in nets:
        nets[n] = sorted(set(nets[n]))

    groups = {
        "触摸": [f"ELE{i}" for i in range(12)],
        "电源": ["SERVO_5V","UBEC_5V", "ESP_VIN", "AMP_VDD", "3V3"],
        "I²C": ["SCL", "SDA", "RADAR_B_SCL", "RADAR_B_SDA"],
        "音频": [
            "AMP_LRC",
            "AMP_BCLK",
            "AMP_DIN",
            "AMP_SD_IO",
            "AMP_LRC_5",
            "AMP_BCLK_5",
            "AMP_DIN_5",
            "AMP_SD",
            "SPK_P", "SPK_N",
            "SD_BUF",
            "MIC_SCK",
            "MIC_WS",
            "MIC_SD",
        ],
        "GPIO": [
            "PCA_OE",
            "IMU_INT",
            "TOUCH_IRQ",
            "RADAR_A_OUT",
            "RADAR_B_OUT",
            "EXP_GPIO2",
            "EXP_GPIO21",
            "EXP_GPIO39",
            "EXP_GPIO40",
        ],
        "地": ["GND"],
    }
    return {
        "w": width,
        "h": height,
        "outline": outline,
        "tracks": tracks,
        "vias": vias,
        "pads": pads,
        "refs": refs,
        "nets": nets,
        "groups": groups,
    }


HTML = r"""<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>YukumoBotics Carrier A · Rev.C 线路</title>
<style>
:root { color-scheme: dark; }
* { box-sizing: border-box; }
body { margin: 0; font: 14px/1.4 "Noto Sans CJK SC", "Source Han Sans SC", sans-serif; background: #1b1d21; color: #e8eaed; }
header { padding: 16px 20px 8px; }
h1 { margin: 0 0 6px; font-size: 20px; font-weight: 600; }
.sub { color: #9aa0a6; margin: 0; }
main { display: grid; grid-template-columns: minmax(0, 1fr) 280px; gap: 16px; padding: 12px 20px 24px; }
.board { background: #121417; border: 1px solid #2c3138; border-radius: 8px; padding: 8px; }
svg { width: 100%; height: auto; display: block; background: #16351f; border-radius: 4px; }
aside { display: flex; flex-direction: column; gap: 12px; }
section { background: #121417; border: 1px solid #2c3138; border-radius: 8px; padding: 12px; }
h2 { margin: 0 0 8px; font-size: 13px; font-weight: 600; color: #c5c9ce; }
.row { display: flex; flex-wrap: wrap; gap: 6px; }
button { border: 1px solid #3a414a; background: #22262c; color: #e8eaed; border-radius: 6px; padding: 5px 9px; cursor: pointer; }
button[aria-pressed="true"] { background: #3d4f3a; border-color: #7d9a72; }
label { display: flex; align-items: center; gap: 6px; margin: 4px 0; }
#nets { display: flex; flex-direction: column; gap: 4px; max-height: 280px; overflow: auto; }
#nets button { text-align: left; }
#detail { white-space: pre-wrap; color: #d5d8dc; min-height: 6em; }
.legend span { display: inline-flex; align-items: center; gap: 6px; margin-right: 10px; }
.sw { width: 12px; height: 12px; border-radius: 2px; display: inline-block; }
@media (max-width: 860px) { main { grid-template-columns: 1fr; } }
</style>
</head>
<body>
<header>
  <h1>YukumoBotics Carrier A · Rev.C 线路</h1>
  <p class="sub">按模块外廓重排的双层板。点选网络，或按电源、I²C、音频、GPIO 查看正反面走线。PCA 背面直插 J5。H1/H2 固定功放，H3–H6 固定载板四角，H7/H8 支撑 PCA。</p>
</header>
<main>
  <div class="board">
    <svg id="view" viewBox="0 0 74 70" role="img" aria-label="载板正反面走线"></svg>
  </div>
  <aside>
    <section>
      <h2>层</h2>
      <label><input id="front" type="checkbox" checked> 正面铜</label>
      <label><input id="back" type="checkbox" checked> 背面铜</label>
      <label><input id="labels" type="checkbox" checked> 元件编号</label>
    </section>
    <section>
      <h2>分组</h2>
      <div class="row" id="groups"></div>
    </section>
    <section>
      <h2>网络</h2>
      <div id="nets"></div>
    </section>
    <section>
      <h2>当前选择</h2>
      <div id="detail">点一条走线或一个焊盘。</div>
    </section>
    <section class="legend">
      <h2>颜色</h2>
      <span><i class="sw" style="background:#e24b4b"></i>正面</span>
      <span><i class="sw" style="background:#4c8dff"></i>背面</span>
      <span><i class="sw" style="background:#f0c14a"></i>选中</span>
    </section>
  </aside>
</main>
<script>
const DATA = __DATA__;
const svg = document.getElementById("view");
const NS = "http://www.w3.org/2000/svg";
let group = "电源";
let selected = null;

function el(name, attrs) {
  const n = document.createElementNS(NS, name);
  for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, v);
  return n;
}
function y(v) { return v; }
function inGroup(net) {
  if (group === "全部") return net !== "NC";
  return (DATA.groups[group] || []).includes(net);
}
function visible(net) {
  if (selected) return net === selected;
  return inGroup(net);
}
function draw() {
  svg.setAttribute("viewBox", "0 0 " + DATA.w + " " + DATA.h);
  svg.replaceChildren();
  const g = el("g", {});
  svg.appendChild(g);
  const showF = document.getElementById("front").checked;
  const showB = document.getElementById("back").checked;
  for (const [x1,y1,x2,y2] of DATA.outline) {
    g.appendChild(el("line", {x1, y1:y(y1), x2, y2:y(y2), stroke:"#d7e3c8", "stroke-width":0.18}));
  }
  for (const p of DATA.pads) {
    if (!visible(p.n) && p.n !== "NC") continue;
    if (p.n === "NC" && selected) continue;
    const on = (p.f && showF) || (p.b && showB);
    if (!on && p.n !== "NC") continue;
    const fill = selected && p.n === selected ? "#f0c14a" : (p.n === "GND" ? "#6f8f62" : "#c9b27a");
    const node = p.c
      ? el("circle", {cx:p.x, cy:y(p.y), r:Math.max(p.w,p.h)/2, fill, stroke:"#1b1d21", "stroke-width":0.04, "data-net":p.n})
      : el("rect", {x:p.x-p.w/2, y:y(p.y)-p.h/2, width:p.w, height:p.h, fill, stroke:"#1b1d21", "stroke-width":0.04, "data-net":p.n});
    node.style.cursor = "pointer";
    g.appendChild(node);
  }
  for (const t of DATA.tracks) {
    if (t.z === 0 && !showF) continue;
    if (t.z === 1 && !showB) continue;
    if (!visible(t.n)) continue;
    const color = selected ? "#f0c14a" : (t.z === 0 ? "#e24b4b" : "#4c8dff");
    const line = el("line", {
      x1:t.x1, y1:y(t.y1), x2:t.x2, y2:y(t.y2),
      stroke:color, "stroke-width": Math.max(t.w, 0.18),
      "stroke-linecap":"round", "data-net":t.n, opacity: t.z === 1 && showF ? 0.85 : 1
    });
    line.style.cursor = "pointer";
    g.appendChild(line);
  }
  for (const v of DATA.vias) {
    if (!visible(v.n)) continue;
    const c = el("circle", {cx:v.x, cy:y(v.y), r:0.32, fill: selected ? "#f0c14a" : "#d9dde3", stroke:"#111", "stroke-width":0.05, "data-net":v.n});
    c.style.cursor = "pointer";
    g.appendChild(c);
  }
  if (document.getElementById("labels").checked) {
    for (const r of DATA.refs) {
      const t = el("text", {x:r.x, y:y(r.y)-1.1, fill:"#eef3e6", "font-size":1.15, "text-anchor":"middle"});
      t.textContent = r.r;
      g.appendChild(t);
    }
  }
}
function setDetail(net) {
  const box = document.getElementById("detail");
  if (!net) { box.textContent = "点一条走线或一个焊盘。"; return; }
  const pads = DATA.nets[net] || [];
  const segs = DATA.tracks.filter(t => t.n === net);
  const front = segs.filter(t => t.z === 0).length;
  const back = segs.filter(t => t.z === 1).length;
  const vias = DATA.vias.filter(v => v.n === net).length;
  box.textContent = net + "\n焊盘 " + pads.join(" ") + "\n正面线段 " + front + "，背面线段 " + back + "，过孔 " + vias;
}
function renderNets() {
  const box = document.getElementById("nets");
  box.replaceChildren();
  const names = group === "全部"
    ? Object.keys(DATA.nets).filter(n => n !== "NC").sort()
    : (DATA.groups[group] || []);
  for (const n of names) {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = n;
    b.setAttribute("aria-pressed", selected === n ? "true" : "false");
    b.onclick = () => { selected = selected === n ? null : n; renderNets(); draw(); setDetail(selected); };
    box.appendChild(b);
  }
}
function renderGroups() {
  const box = document.getElementById("groups");
  box.replaceChildren();
  for (const name of ["全部", ...Object.keys(DATA.groups)]) {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = name;
    b.setAttribute("aria-pressed", group === name ? "true" : "false");
    b.onclick = () => { group = name; selected = null; renderGroups(); renderNets(); draw(); setDetail(null); };
    box.appendChild(b);
  }
}
svg.addEventListener("click", (ev) => {
  const net = ev.target.getAttribute && ev.target.getAttribute("data-net");
  if (!net || net === "NC") return;
  selected = net;
  const owner = Object.entries(DATA.groups).find(([, ns]) => ns.includes(net));
  if (owner) group = owner[0];
  renderGroups(); renderNets(); draw(); setDetail(net);
});
for (const id of ["front", "back", "labels"]) document.getElementById(id).onchange = draw;
renderGroups(); renderNets(); draw();
</script>
</body>
</html>
"""


def main():
    data = collect()
    OUT.write_text(HTML.replace("__DATA__", json.dumps(data, ensure_ascii=False, separators=(",", ":"))), encoding="utf-8")
    print(f"wrote {OUT} ({OUT.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
