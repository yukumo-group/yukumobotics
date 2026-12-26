def cap(s, x, y, h=0.95):
    txt(s, x, y, h, bold=True)


def pins(x, y, dy, words):
    for i, n in enumerate(words.split()):
        txt(n, x, y + dy * i, 0.81)


cap("J9 RAD-A", 6.8, 6.2, 0.87)
cap("J10 RAD-B", 78.6, 6.2, 0.87)
cap("J3 TOUCH", 12.0, 19.2, 0.87)
cap("J4 IMU", 8.0, 67.2, 0.87)
cap("J11 GPIO", 80.4, 22.2, 0.87)
cap("J6 MIC", 13.2, 51.2, 0.87)
cap("J7 AMP TBD", 35.0, 86.2, 0.87)
pins(6.6, 8.0, 2.54, "3V3 G OUT SCL SDA")
pins(87.2, 8.0, 2.54, "3V3 G OUT SCL SDA")
pins(25.4, 29.65, 2.54, "3V3 IRQ SCL SDA G G")
pins(10.6, 70.11, 2.54, "3V3 G SCL SDA NC NC G INT")
pins(78.4, 24.0, 2.54, "3V3 G IO2 21 39 40")
txt("SCK WS LR", 13.2, 54.6, 0.81)
txt("SD 3V3 G", 13.2, 65.6, 0.81)
txt("VIN G SD GAIN DIN BCLK LRC", 35.0, 70.0, 0.81)

for name, x, y in [
    ("C1", 87.8, 46.4),
    ("C2", 87.8, 52.6),
    ("C4", 36.0, 65.8),
    ("C5", 40.0, 65.8),
    ("C6", 16.8, 25.4),
    ("C7", 27.6, 63.2),
    ("C8", 27.6, 55.6),
    ("C9", 27.6, 58.8),
    ("C10", 11.4, 20.4),
    ("C11", 83.2, 18.6),
    ("C14", 68.2, 34.6),
    ("C15", 83.4, 34.6),
    ("R3", 68.6, 57.8),
    ("R4", 11.4, 23.6),
    ("R5", 11.4, 26.6),
    ("R6", 87.8, 23.6),
    ("R7", 87.8, 26.6),
    ("R8", 27.6, 62.0),
    ("R9", 66.8, 44.4),
    ("R12", 66.8, 47.4),
    ("R13", 66.8, 50.4),
    ("R14", 66.8, 53.4),
    ("R15", 84.2, 44.4),
    ("R16", 77.6, 47.4),
    ("R17", 77.6, 50.4),
    ("R18", 84.2, 53.4),
    ("U3", 75.6, 36.8),
]:
    field = fps[name].Reference()
    field.SetVisible(True)
    field.SetPosition(P(x, y))
    field.SetTextSize(k.VECTOR2I(M(0.72), M(0.81)))
    field.SetTextThickness(M(0.115))
    field.SetTextAngleDegrees(0)

cap("J8  5V IN", 78.0, 76.4, 0.92)
txt("-    +", 78.0, 78.2, 1)
txt("JP1", 64.0, 79.6)
txt("ESP", 64.0, 87.2)
txt("JP2", 70.4, 79.6)
txt("AMP", 70.4, 87.2)
txt("GND", 45.6, 63.4, 0.81)
txt("3V3", 49.2, 63.4, 0.81)
txt("5V", 52.8, 63.4, 0.81)
cap("J1", 30.6, 4.6)
cap("J2", 62.4, 4.6)
cap("ANTENNA", 47.0, 6.2, 1)
cap("F U M O", 47.0, 26.0, 2.25)
txt("YUKUMOBOTICS", 47.0, 29.4, 1.04)
line(40, 31.6, 54, 31.6, 0.2)
txt("ESP32-S3   /   REV A", 47.0, 34.0, 1.05)
txt("25.40 mm   /   2 x 22", 47.0, 36.8, 0.84)
cap("USB", 47.0, 60.4, 1.12)
txt("AMP OUTLINE TBD", 35.0, 87.6, 0.81)


def bt(s, x, y, h=0.86):
    txt(s, x, y, h, layer=k.B_SilkS)


for i, s in enumerate("3V3 3V3 NC SCL SDA BCLK LRC SCK WS MIC OE DIN NC NC IRQ INT OUT-A SCL-B SDA-B OUT-B VIN GND".split()):
    bt(s, 30.8 if i == 0 else 38.4, 6.2 + 2.54 * i, 0.82)
for i, s in enumerate("GND NC NC NC IO2 NC NC IO40 IO39 NC NC NC NC NC NC NC SD-EN IO21 NC NC GND GND".split()):
    bt(s, 68.0 if i == 0 else 55.6, 6.2 + 2.54 * i, 0.82)
bt("FUMO", 47.0, 28.0, 1.85)
bt("REV A", 47.0, 31.4, 1.1)
bt("5V ONLY", 47.0, 38.0, 0.98)
bt("NO 2S", 47.0, 40.4, 0.98)
bt("J5 PWM BACK", 75.0, 60.6, 0.87)
bt("G OE SCL SDA 3V3 NC", 75.0, 66.4, 0.81)
bt("J8", 78.0, 87.4, 1.1)
bt("JP1 OPEN FOR USB", 64.0, 87.6)
bt("DNP R4-R7", 75.0, 30.0, 1.0)
bt("R13 / R14", 75.0, 32.4)
bt("TP1 GND", 45.6, 69.6)
bt("TP2 3V3", 49.2, 71.0)
bt("TP3 5V", 52.8, 69.6)
