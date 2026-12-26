# Coordinates are in front view even for mirrored back labels.
def label(s, x, y, size=0.85, angle=0):
    txt(s, x, y, size, ang=angle, bold=True)


def rear(s, x, y, size=0.85):
    txt(s, x, y, size, layer=k.B_SilkS)


label("F U M O", 18.5, 19, 2.3)
label("YUKUMOBOTICS    /    B", 18.5, 22)
label("ESP32-S3", 18.5, 26, 1.1)
label("ANTENNA", 18.5, 7)
label("J1", 9, 3)
label("J2", 28, 3)
label("J3   TOUCH", 50, 9)
label("3V3   IRQ   SCL   SDA   G   G", 50, 17)
label("J4   IMU   3V3", 65.5, 22, angle=90)
label("J6   MIC", 42, 32)
label("SCK   WS   LR", 42, 34.4)
label("SD   3V3   G", 42, 47.6)
label("J7   AMP", 48, 52)
label("VIN   G   SD   GAIN   DIN   BCLK   LRC", 46, 60)
label("J8   B   5V", 64.6, 62.8)
label("-      +", 65.6, 64.5)
label("J13   A   5V", 64.5, 37)
label("J14", 56.3, 41.8)
label("+", 56.3, 40)
label("-", 56.3, 43.5)
label("J11", 66, 49)
label("JP1", 56, 67.5)
label("JP2", 56, 74)
label("USB    /    OPEN JP1", 18.5, 60.5, 1.05)
label("GND", 13, 70.3)
label("3V3", 18.5, 70.3)
label("5V", 24, 70.3)
label("5V ONLY    /    NO 2S", 18.5, 74, 1.1)
for i, name in enumerate("3V3 G OUT SCL SDA".split()):
    rear(name, 10.5, 9 + 2.54*i)
    rear(name, 65, 2.8 + 2.54*i)
rear("J9   RAD A", 13, 6.8)
rear("J10   RAD B", 64, 15.5)
rear("J4   IMU", 59, 17)
for i, name in enumerate("3V3 G SCL SDA NC NC G INT".split()):
    rear(name, 65, 17 + 2.54*i)
for i, name in enumerate("3V3 G IO2 21 39 40".split()):
    rear(name, 65, 49 + 2.54*i)
rear("J5   PCA9685", 45.85, 59, 1.1)
for i, name in enumerate("G OE SCL SDA VCC NC".split()):
    rear(name, 39.5 + 2.54*i, 66, 0.8)
rear("J14   PCA", 54, 38)
rear("V+", 55, 40)
rear("GND", 55, 43.5)
rear("J13  A", 64.5, 46)
rear("FUMO    /    REV B", 18.5, 31, 1.5)
rear("JP1 OPEN FOR USB", 18.5, 35)
rear("DNP   R4-R7   R13   R14", 18.5, 38)
rear("J8    B    5V", 66, 72)
