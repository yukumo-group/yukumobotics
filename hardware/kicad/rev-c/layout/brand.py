"""Back silkscreen, positioned in the gap between the ESP32 socket rows."""
import json
from pathlib import Path
import pcbnew as k


def add_qr_land(board, point):
    # JLC adds the code at order time. Keep the whole square free of drills.
    square = k.PCB_SHAPE(board)
    square.SetLayer(k.B_SilkS)
    square.SetShape(k.SHAPE_T_RECT)
    square.SetStart(point(10.45, 35.90))
    square.SetEnd(point(15.45, 40.90))
    square.SetWidth(0)
    square.SetFilled(True)
    board.Add(square)


def add_brand(board, point, txt):
    add_qr_land(board, point)

    def artwork(file, x, y, scale):
        for path in json.loads(Path(__file__).with_name(file).read_text()):
            shape = k.PCB_SHAPE(board)
            shape.SetLayer(k.B_SilkS)
            shape.SetShape(k.SHAPE_T_POLY)
            shape.SetPolyPoints([point(x + v*scale, y - u*scale) for u, v in path])
            shape.SetFilled(True)
            shape.SetWidth(0)
            board.Add(shape)

    # J1 and J2 center (21, 36.83) mm. Raise the figure 0.55 mm for optical balance.
    # Chen_W.png alpha, 4 px expansion, full silhouette including hands.
    # Coordinates in tenths of a pixel, Y up. Negative scale inverts the figure.
    artwork("chen.json", 21.55, 51.94, -10.85 / 9940)
    # 发自我的龙娘 in Noto Serif CJK SC Bold, outlined for font-independent plotting.
    artwork("credit.json", 18.03, 44.66, 1.04 / 2000)

    def back(s, x, y, size, bold=False):
        txt(s, x, y, size, -90, k.B_SilkS, bold)

    # Align URL and credit with the vertical stem of the title’s Y.
    back("YukumoBotics", 23.27, 34.21, 2.51, True)
    back("REV C", 22.47, 19.71, 1.04, True)
    back("https://github.com/yukumo-group", 20.03, 32.44, 1.04)
    txt("JP1 OPEN FOR USB", 57, 47, .8, layer=k.B_SilkS)
    title = k.TITLE_BLOCK()
    title.SetTitle("YukumoBotics Carrier A")
    title.SetRevision("C")
    title.SetCompany("YukumoBotics")
    board.SetTitleBlock(title)
