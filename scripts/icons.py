"""Writes assets/icons.png and assets/icons.sprites: a picture of every good.

Run it from the game's folder: `python scripts/icons.py`. It needs Pillow. Each
icon is a few flat shapes drawn large, on a square 128 a side, then made small
twice: 16 pixels, for a row of a list, and 32, for the good a page shows. A
frame's place is its good's place in `Good`, so a new good's icon goes in the
same place of ICONS here, and a test counts them.
"""

import math
import os

from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "assets")
BIG = 128

INK = "#0a1620"
STEEL = ("#5c6f80", "#8fa3b3", "#cfdbe2")
DARK = ("#22303d", "#374a5a", "#566c7e")
GOLD = ("#a8681a", "#e3a32b", "#ffd97a")
RED = ("#8c2a2a", "#d8493c", "#ff8f6e")
GREEN = ("#1f6a48", "#3da36a", "#8fe0a0")
BLUE = ("#24448f", "#3f74d8", "#93bdff")
TEAL = ("#147a78", "#2fc6b8", "#b4fff0")
VIOLET = ("#4c2a78", "#8a4fc0", "#cf9cf2")
SAND = ("#8d7a55", "#c9b587", "#f3e8c4")
COPPER = ("#8a431c", "#d0733a", "#ffb27d")
GARNET = ("#6e1024", "#c3203c", "#ff7f8c")
JADE = ("#17603a", "#35a35c", "#b6f2bd")
LEMON = ("#8f9417", "#e4e23a", "#fdffb0")


class Pen:
    def __init__(self):
        self.image = Image.new("RGBA", (BIG, BIG), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.image)

    def poly(self, color, *points):
        self.d.polygon(points, fill=color)

    def box(self, color, x, y, w, h, r=0):
        self.d.rounded_rectangle((x, y, x + w, y + h), r, fill=color)

    def disc(self, color, x, y, r, ry=None):
        ry = r if ry is None else ry
        self.d.ellipse((x - r, y - ry, x + r, y + ry), fill=color)

    def ring(self, color, x, y, r, width):
        self.d.ellipse((x - r, y - r, x + r, y + r), outline=color, width=width)

    def arc(self, color, x, y, r, a, b, width):
        self.d.arc((x - r, y - r, x + r, y + r), a, b, fill=color, width=width)

    def line(self, color, width, *points):
        self.d.line(points, fill=color, width=width, joint="curve")
        for x, y in (points[0], points[-1]):
            self.disc(color, x, y, width / 2 - 0.5)


def crystal(p, tones, at, wide, high, lean=0):
    """An upright shard, lit from the left."""
    x, y = at
    top = (x + lean, y - high)
    p.poly(tones[0], (x, y), (x + wide, y - wide), (x + wide * 0.8 + lean, y - high * 0.72), top)
    p.poly(tones[1], (x, y), (x - wide, y - wide), (x - wide * 0.8 + lean, y - high * 0.72), top)
    p.poly(tones[2], (x - wide * 0.55, y - wide), (x - wide * 0.45 + lean, y - high * 0.7), (x - wide * 0.1 + lean, y - high * 0.8), (x - wide * 0.1, y - wide * 0.6))


def ore(tones):
    def draw(p):
        p.poly(DARK[1], (14, 108), (26, 84), (66, 76), (104, 84), (116, 108), (92, 118), (36, 118))
        crystal(p, tones, (38, 98), 17, 58, -8)
        crystal(p, tones, (92, 98), 16, 50, 8)
        crystal(p, tones, (64, 106), 21, 94)
    return draw


def garnet(p):
    """Two cut stones on their rock: broad and all facets, where an ore is a shard."""
    p.poly(DARK[1], (14, 108), (26, 88), (66, 82), (104, 88), (116, 108), (92, 118), (36, 118))
    for x, y, r in ((94, 78, 27), (50, 58, 45)):
        ring = [(x + r * math.cos(math.tau * k / 8 + 0.39), y + r * math.sin(math.tau * k / 8 + 0.39)) for k in range(8)]
        table = [(x + r * 0.5 * math.cos(math.tau * k / 8 + 0.39), y - r * 0.08 + r * 0.5 * math.sin(math.tau * k / 8 + 0.39)) for k in range(8)]
        for k in range(8):
            n = (k + 1) % 8
            p.poly(GARNET[0 if k in (0, 1, 2) else 1 if k in (3, 7, 6) else 2], ring[k], ring[n], table[n], table[k])
        p.poly(GARNET[1], *table)
        p.poly(GARNET[2], table[4], table[5], table[3])


def jade(p):
    """Three lumps grown together, in level bands: dark, light, dark."""
    p.poly(DARK[1], (10, 110), (24, 92), (66, 86), (106, 92), (120, 110), (94, 120), (34, 120))
    for x, foot, wide, high in ((98, 108, 24, 50), (28, 108, 22, 42), (62, 112, 33, 92)):
        rows = [(0, 0.8), (0.24, 1.0), (0.44, 0.84), (0.66, 0.96), (0.88, 0.6), (1.0, 0.24)]
        for k, ((low, a), (top, b)) in enumerate(zip(rows, rows[1:])):
            y, y2 = foot - high * low, foot - high * top
            tone = JADE[(1, 2, 1, 2, 1)[k]]
            p.poly(tone, (x - wide * a, y), (x + wide * a, y), (x + wide * b, y2), (x - wide * b, y2))
            # The side away from the light.
            shade = JADE[1] if tone == JADE[2] else JADE[0]
            p.poly(shade, (x + wide * a * 0.3, y), (x + wide * a, y), (x + wide * b, y2), (x + wide * b * 0.3, y2))


def scrap(p):
    p.poly(STEEL[0], (14, 78), (46, 34), (74, 52), (62, 100), (26, 108))
    p.poly(STEEL[1], (14, 78), (46, 34), (58, 60), (32, 84))
    p.poly(COPPER[0], (58, 44), (104, 22), (116, 70), (84, 108), (62, 88))
    p.poly(COPPER[1], (58, 44), (104, 22), (100, 56), (72, 70))
    for x, y in ((40, 62), (88, 50), (92, 86)):
        p.disc(INK, x, y, 6)


def kelp(p):
    p.line(GREEN[0], 12, (62, 120), (54, 90), (68, 60), (58, 30), (66, 10))
    for x, y, s in ((58, 96, 1), (62, 74, -1), (66, 54, 1), (60, 34, -1)):
        p.poly(GREEN[1], (x, y), (x + 20 * s, y - 24), (x + 52 * s, y - 18), (x + 30 * s, y + 2))
        p.poly(GREEN[2], (x, y), (x + 20 * s, y - 24), (x + 52 * s, y - 18))


def silica(p):
    crystal(p, SAND, (40, 104), 18, 56, -6)
    crystal(p, SAND, (90, 104), 18, 64, 6)
    crystal(p, ("#b9c3c4", "#e6ecea", "#ffffff"), (66, 114), 22, 100)


def biogel(p):
    p.poly(VIOLET[0], (64, 8), (100, 66), (64, 80), (28, 66))
    p.disc(VIOLET[0], 64, 78, 40)
    p.disc(VIOLET[1], 60, 78, 33)
    p.poly(VIOLET[1], (62, 22), (88, 62), (34, 62))
    p.disc(VIOLET[2], 48, 74, 11, 16)


def plate(p):
    for k, y in enumerate((74, 52, 30)):
        p.poly(STEEL[0], (10, y + 20), (64, y + 44), (118, y + 20), (118, y + 30), (64, y + 54), (10, y + 30))
        p.poly(STEEL[1 if k < 2 else 2], (10, y + 20), (64, y - 4), (118, y + 20), (64, y + 44))


def wire(p):
    for x in (28, 46, 64, 82):
        p.ring(COPPER[0], x + 9, 64, 42, 13)
    for x in (28, 46, 64, 82):
        p.arc(COPPER[2 if x == 28 else 1], x + 9, 64, 42, 120, 300, 9)
    p.line(COPPER[1], 10, (91, 106), (118, 112))


def glass(p):
    p.box(TEAL[0], 18, 14, 92, 100, 10)
    p.box("#8fd8e4", 26, 22, 76, 84, 5)
    p.poly("#d9fbff", (34, 92), (74, 28), (92, 28), (52, 92))


def weave(p):
    p.box(GREEN[0], 14, 24, 100, 80, 10)
    for i in range(5):
        for j in range(4):
            tone = GREEN[1] if (i + j) % 2 else GREEN[2]
            p.box(tone, 19 + i * 18.5, 29 + j * 18.2, 16, 15, 4)


def cell(p):
    p.box(STEEL[1], 48, 8, 32, 16, 4)
    p.box(DARK[1], 30, 20, 68, 98, 12)
    p.box(GOLD[1], 30, 42, 68, 54)
    p.poly(INK, (70, 46), (46, 74), (62, 74), (56, 94), (84, 64), (68, 64))
    p.box(DARK[2], 36, 26, 10, 86, 5)


def alloy(p):
    for x, y, tones in ((8, 74, BLUE), (52, 74, BLUE), (30, 32, BLUE)):
        p.poly(tones[0], (x, y + 38), (x + 12, y), (x + 56, y), (x + 68, y + 38))
        p.poly(tones[1], (x + 7, y + 34), (x + 16, y + 12), (x + 52, y + 12), (x + 61, y + 34))
        p.poly(tones[2], (x + 14, y + 3), (x + 54, y + 3), (x + 52, y + 12), (x + 16, y + 12))


def core(p):
    p.disc(TEAL[0], 64, 64, 50)
    p.disc(TEAL[1], 64, 64, 38)
    p.disc("#ffffff", 64, 64, 20)
    p.box(STEEL[1], 22, 4, 84, 16, 6)
    p.box(STEEL[1], 22, 108, 84, 16, 6)
    p.box(STEEL[0], 16, 12, 10, 104, 5)
    p.box(STEEL[0], 102, 12, 10, 104, 5)


def medgel(p):
    p.box(STEEL[1], 48, 6, 32, 18, 5)
    p.box("#f2f0e6", 28, 22, 72, 98, 16)
    p.box(RED[1], 55, 42, 18, 58, 3)
    p.box(RED[1], 35, 62, 58, 18, 3)


def flask(p):
    p.box(STEEL[0], 52, 4, 24, 20, 4)
    p.box(GOLD[1], 34, 22, 60, 98, 28)
    p.box(GOLD[2], 44, 34, 12, 66, 6)
    p.box("#f2f0e6", 34, 62, 60, 14)


def flare(p):
    p.poly(RED[0], (30, 118), (44, 124), (84, 54), (66, 44))
    p.poly(RED[1], (30, 118), (37, 121), (76, 50), (66, 44))
    for k in range(9):
        a = math.tau * k / 9
        p.poly(GOLD[1], (84 + 12 * math.cos(a + 0.4), 32 + 12 * math.sin(a + 0.4)), (84 + 32 * math.cos(a), 32 + 32 * math.sin(a)), (84 + 12 * math.cos(a - 0.4), 32 + 12 * math.sin(a - 0.4)))
    p.disc("#fff6d0", 84, 32, 15)


def patch(p):
    p.box(DARK[1], 10, 40, 108, 76, 12)
    p.arc(DARK[2], 64, 40, 24, 180, 360, 10)
    p.box(GOLD[1], 10, 62, 108, 18)
    p.box(STEEL[2], 52, 54, 24, 34, 4)


def torpedo_body(p, tones):
    p.poly(DARK[1], (8, 34), (34, 48), (34, 80), (8, 94))
    p.box(tones[1], 22, 46, 74, 36, 6)
    p.disc(tones[1], 96, 64, 24, 18)
    p.box(tones[2], 26, 50, 72, 9, 4)
    p.box(tones[0], 56, 46, 10, 36)


def torpedo(p):
    torpedo_body(p, RED)


def suit(tones, plates=0, glow=None):
    def draw(p):
        p.line(tones[0], 24, (36, 50), (18, 92))
        p.line(tones[0], 24, (92, 50), (110, 92))
        p.poly(tones[1], (30, 40), (98, 40), (92, 96), (96, 122), (68, 122), (64, 100), (60, 122), (32, 122), (36, 96))
        p.disc(DARK[1], 64, 24, 22)
        p.disc("#8fd8e4", 64, 25, 13, 10)
        p.poly(tones[2], (36, 44), (56, 44), (52, 92), (42, 92))
        for k in range(plates):
            p.box(STEEL[2], 50, 50 + k * 17, 28, 11, 4)
        if glow:
            p.line(glow, 7, (64, 48), (64, 92))
            p.disc(glow, 64, 60, 10)
    return draw


def tank(count, tones, extra=False):
    def draw(p):
        wide = {1: 44, 2: 38, 3: 30}[count]
        left = 64 - (count * (wide + 4) - 4) / 2
        for k in range(count):
            x = left + k * (wide + 4)
            p.box(DARK[2], x + wide / 2 - 7, 8, 14, 20, 4)
            p.box(tones[0], x, 22, wide, 98, wide / 2)
            p.box(tones[1], x + 3, 24, wide - 10, 92, wide / 2 - 4)
            p.box(tones[2], x + 8, 38, 6, 56, 3)
        p.box(DARK[1], left - 4, 74, count * (wide + 4) + 4, 12, 3)
        if extra:
            p.disc(DARK[1], 64, 60, 24)
            p.disc(TEAL[1], 64, 60, 15)
    return draw


def fins(tones, jet=False):
    def draw(p):
        for x, s in ((44, -1), (84, 1)):
            p.poly(tones[0], (x - 12, 40), (x + 12, 40), (x + 14 + 8 * s, 118), (x - 14 + 8 * s, 118))
            p.poly(tones[1], (x - 8, 42), (x + 2, 42), (x + 2 + 8 * s, 114), (x - 10 + 8 * s, 114))
            p.box(DARK[1], x - 15, 12, 30, 34, 9)
            if jet:
                p.box(STEEL[2], x - 9, 48, 18, 24, 6)
                p.disc(TEAL[1], x, 74, 9)
    return draw


def lamp(tones, beam):
    def draw(p):
        p.poly(beam, (62, 42), (124, 8), (124, 120), (62, 86))
        p.box(DARK[1], 8, 48, 44, 32, 10)
        p.poly(tones[1], (44, 44), (70, 30), (70, 98), (44, 84))
        p.box("#fffbe0", 66, 34, 10, 60, 5)
        p.box(tones[0], 20, 40, 14, 48, 4)
    return draw


def satchel(p):
    p.arc(SAND[0], 64, 46, 34, 180, 360, 10)
    p.box(GREEN[0], 16, 44, 96, 74, 14)
    p.box(GREEN[1], 16, 44, 96, 40, 12)
    p.box(GOLD[1], 54, 74, 20, 20, 4)


def harness(p):
    p.box(DARK[1], 18, 18, 92, 100, 12)
    p.box(GREEN[1], 26, 24, 76, 40, 8)
    p.box(GREEN[1], 26, 70, 34, 42, 8)
    p.box(GREEN[1], 68, 70, 34, 42, 8)
    p.box(GOLD[1], 34, 14, 10, 104)
    p.box(GOLD[1], 84, 14, 10, 104)


def cutter(tones, big=False):
    def draw(p):
        p.box(DARK[1], 26, 62, 22, 52, 6)
        p.box(tones[1], 12, 34, 72, 36, 8)
        p.box(tones[2], 16, 38, 60, 9, 4)
        p.box(STEEL[1], 80, 42, 22, 20, 4)
        if big:
            p.box(STEEL[0], 56, 66, 22, 34, 6)
            p.box(TEAL[1], 60, 72, 14, 22, 3)
        p.poly(TEAL[2], (100, 47), (126, 52), (100, 57))
    return draw


def bolt_gun(p):
    p.box(DARK[1], 22, 58, 22, 54, 6)
    p.box(STEEL[0], 12, 36, 84, 30, 6)
    p.box(STEEL[1], 16, 39, 76, 9, 4)
    p.box(GOLD[1], 58, 62, 18, 30, 4)
    p.box(DARK[2], 92, 42, 28, 14, 3)


def shock_lance(p):
    p.line(DARK[1], 16, (14, 114), (84, 44))
    p.line(GOLD[1], 8, (34, 94), (58, 70))
    p.line(STEEL[2], 9, (78, 38), (100, 8))
    p.line(STEEL[2], 9, (90, 50), (120, 28))
    p.line(TEAL[2], 7, (100, 10), (96, 26), (110, 22), (118, 30))


def rail_spear(p):
    p.box(DARK[1], 24, 64, 20, 50, 6)
    p.box(STEEL[0], 6, 36, 104, 11, 3)
    p.box(STEEL[0], 6, 60, 104, 11, 3)
    p.box(TEAL[1], 12, 48, 88, 11, 4)
    p.poly("#ffffff", (92, 44), (126, 53), (92, 63))
    p.box(GOLD[1], 38, 30, 14, 46, 4)


def jetski(p):
    # Side on, her nose to the right, up on the foam she throws.
    p.poly("#e0fbff", (2, 92), (18, 74), (28, 92), (44, 100), (30, 112), (10, 110))
    p.poly(DARK[1], (12, 78), (118, 60), (104, 90), (84, 102), (26, 102))
    p.poly(STEEL[2], (12, 76), (122, 58), (112, 76), (92, 86), (18, 90))
    p.poly(RED[1], (50, 72), (66, 40), (84, 38), (124, 60), (100, 72))
    p.poly(RED[2], (66, 40), (84, 38), (118, 56), (88, 52))
    p.poly(DARK[0], (14, 56), (44, 52), (62, 58), (58, 72), (18, 76))
    p.poly(DARK[2], (14, 56), (44, 52), (62, 58), (42, 62), (16, 64))
    p.line(DARK[2], 9, (74, 42), (62, 20))
    p.line(GOLD[1], 11, (50, 20), (68, 18))


def pike(p):
    p.poly(DARK[1], (6, 34), (26, 52), (26, 76), (6, 94))
    p.disc(GOLD[0], 66, 66, 52, 27)
    p.disc(GOLD[1], 66, 62, 49, 22)
    p.poly(GOLD[1], (44, 44), (56, 20), (76, 20), (80, 44))
    p.disc("#8fd8e4", 92, 60, 16, 13)
    p.disc("#e0fbff", 88, 56, 7, 5)


def grampus(p):
    p.poly(DARK[1], (2, 26), (24, 50), (24, 78), (2, 102))
    p.box(BLUE[0], 14, 44, 110, 44, 22)
    p.box(BLUE[1], 16, 46, 102, 24, 12)
    p.box(BLUE[0], 52, 20, 34, 30, 6)
    for x in (40, 58, 76):
        p.disc(GOLD[2], x, 66, 6)
    p.disc("#8fd8e4", 106, 62, 13, 13)


def fitting(symbol, tones=BLUE):
    """A fitting: its sign on a plate with four bolts."""
    def draw(p):
        p.box(DARK[0], 8, 8, 112, 112, 18)
        p.box(tones[0], 14, 14, 100, 100, 14)
        for x, y in ((24, 24), (104, 24), (24, 104), (104, 104)):
            p.disc(tones[2], x, y, 5)
        symbol(p)
    return draw


def shield(marks):
    def draw(p):
        p.poly(STEEL[2], (64, 24), (98, 36), (94, 76), (64, 104), (34, 76), (30, 36))
        for k in range(marks):
            x = 64 + (k - (marks - 1) / 2) * 16
            p.box(DARK[0], x - 5, 44, 10, 34, 2)
        if marks == 0:
            p.poly(GOLD[1], (64, 36), (86, 44), (83, 71), (64, 90), (45, 71), (42, 44))
    return draw


def crate(p):
    p.box(GOLD[0], 32, 34, 64, 62, 6)
    p.box(GOLD[1], 38, 40, 52, 50, 3)
    p.line(GOLD[0], 9, (42, 44), (86, 86))


def tubes(p):
    for x, y in ((46, 46), (82, 46), (46, 82), (82, 82)):
        p.disc(STEEL[2], x, y, 16)
        p.disc(INK, x, y, 9)


def bench(p):
    p.line(STEEL[2], 13, (40, 90), (84, 44))
    p.ring(STEEL[2], 88, 40, 17, 10)
    p.poly(BLUE[0], (86, 38), (96, 14), (114, 34))


def cross(p):
    p.box("#f2f0e6", 32, 32, 64, 64, 10)
    p.box(RED[1], 56, 40, 16, 48, 2)
    p.box(RED[1], 40, 56, 48, 16, 2)


def sonar(p):
    p.disc(INK, 64, 64, 38)
    p.ring(GREEN[1], 64, 64, 38, 6)
    p.ring(GREEN[1], 64, 64, 20, 5)
    p.poly(GREEN[2], (64, 64), (64, 28), (90, 38))
    p.disc(GREEN[2], 48, 80, 6)


def bay(p):
    p.poly(INK, (26, 96), (36, 42), (92, 42), (102, 96))
    p.disc(GOLD[1], 64, 74, 26, 13)
    p.disc("#8fd8e4", 76, 72, 8, 7)
    p.box(STEEL[2], 30, 32, 68, 11, 4)


def silent(p):
    p.poly("#f2f0e6", (28, 52), (44, 52), (64, 32), (64, 96), (44, 76), (28, 76))
    p.line(RED[2], 10, (76, 50), (102, 78))
    p.line(RED[2], 10, (102, 50), (76, 78))


def decoys(p):
    for x, y, r in ((44, 82, 15), (66, 56, 19), (90, 82, 12), (88, 34, 9)):
        p.ring(TEAL[2], x, y, r, 7)


def ribs(p):
    p.line(STEEL[2], 10, (28, 64), (100, 64))
    for x in (38, 56, 74, 92):
        p.line(STEEL[2], 9, (x, 34), (x - 6, 64), (x, 94))


def screws(p):
    for x in (42, 86):
        for k in range(3):
            a = math.tau * k / 3 - math.pi / 2
            p.disc(GOLD[2], x + 14 * math.cos(a), 64 + 14 * math.sin(a), 11)
        p.disc(DARK[0], x, 64, 7)


def bank(p):
    for x in (30, 53, 76):
        p.box(STEEL[2], x + 5, 32, 8, 9, 2)
        p.box(GOLD[1], x, 40, 19, 54, 4)
        p.box(GOLD[2], x + 3, 58, 5, 32, 2)


def reactor(p):
    p.disc(TEAL[0], 64, 64, 36)
    p.disc(TEAL[1], 64, 64, 25)
    p.disc("#ffffff", 64, 64, 12)
    for k in range(6):
        a = math.tau * k / 6
        p.disc(STEEL[2], 64 + 36 * math.cos(a), 64 + 36 * math.sin(a), 7)


def lights(p):
    for y in (44, 84):
        p.poly("#fff3b0", (52, y), (106, y - 18), (106, y + 18))
        p.disc(STEEL[2], 42, y, 14)


def arcs(p):
    p.ring(TEAL[2], 64, 64, 36, 7)
    p.poly("#ffffff", (70, 26), (44, 68), (62, 68), (54, 102), (86, 56), (66, 56))


def foundation(p):
    p.poly(STEEL[2], (8, 46), (64, 20), (120, 46), (64, 72))
    p.poly(STEEL[0], (8, 46), (64, 72), (64, 88), (8, 62))
    p.poly(STEEL[1], (120, 46), (64, 72), (64, 88), (120, 62))
    for x, y in ((22, 68), (64, 86), (106, 68)):
        p.box(DARK[1], x - 6, y, 12, 32, 3)


def room(p):
    p.box(STEEL[0], 10, 30, 108, 78, 26)
    p.box(STEEL[2], 16, 34, 96, 40, 20)
    p.disc("#8fd8e4", 44, 70, 14)
    p.disc("#8fd8e4", 84, 70, 14)
    p.box(DARK[1], 6, 104, 116, 14, 5)


def passage(p):
    p.box(STEEL[0], 4, 40, 120, 48, 8)
    p.box(STEEL[2], 4, 44, 120, 16, 6)
    for x in (16, 58, 100):
        p.box(DARK[2], x, 34, 12, 60, 4)


def shaft(p):
    p.box(STEEL[0], 34, 4, 60, 120, 10)
    p.box(STEEL[1], 40, 8, 14, 112, 5)
    p.box(DARK[0], 52, 16, 6, 100)
    p.box(DARK[0], 76, 16, 6, 100)
    for y in range(22, 116, 16):
        p.box(DARK[0], 52, y, 30, 6)


def brace(p):
    p.box(STEEL[0], 10, 10, 108, 108, 8)
    p.box(DARK[0], 24, 24, 80, 80, 4)
    p.line(STEEL[2], 13, (26, 26), (102, 102))
    p.line(STEEL[2], 13, (102, 26), (26, 102))
    p.disc(GOLD[1], 64, 64, 14)


def bunk(p):
    p.box(DARK[2], 8, 24, 10, 92, 3)
    p.box(DARK[2], 110, 24, 10, 92, 3)
    for y in (36, 78):
        p.box(DARK[1], 12, y + 18, 104, 10, 3)
        p.box(BLUE[1], 18, y, 94, 20, 6)
        p.box("#f2f0e6", 20, y - 4, 28, 17, 6)


def power_cells(p):
    p.box(DARK[1], 10, 20, 108, 100, 10)
    for x in (20, 53, 86):
        p.box(GOLD[1], x, 36, 22, 72, 5)
        p.box(GOLD[2], x + 4, 58, 6, 46, 3)
        p.box(STEEL[1], x + 5, 12, 12, 14, 3)


def dome(p):
    p.d.pieslice((12, 14, 116, 170), 180, 360, fill="#5fb7cf")
    p.poly("#d9fbff", (34, 76), (52, 34), (64, 30), (48, 78))
    p.arc(STEEL[2], 64, 92, 52, 180, 360, 7)
    p.line(STEEL[2], 6, (64, 38), (64, 90))
    p.box(STEEL[0], 6, 88, 116, 24, 8)


def hatch(p):
    p.disc(STEEL[0], 64, 64, 54)
    p.disc(STEEL[1], 64, 64, 42)
    p.ring(RED[1], 64, 64, 26, 9)
    for k in range(3):
        a = math.tau * k / 3 - math.pi / 2
        p.line(RED[1], 9, (64, 64), (64 + 24 * math.cos(a), 64 + 24 * math.sin(a)))


def window(p):
    p.disc(STEEL[0], 64, 64, 54)
    p.disc("#5fb7cf", 64, 64, 40)
    p.poly("#d9fbff", (38, 80), (72, 32), (88, 40), (54, 94))


def locker(p):
    p.box(DARK[1], 24, 8, 80, 114, 8)
    p.box(GOLD[1], 30, 14, 32, 100, 4)
    p.box(GOLD[1], 66, 14, 32, 100, 4)
    for y in (26, 36, 46):
        p.box(GOLD[0], 36, y, 20, 5)
        p.box(GOLD[0], 72, y, 20, 5)
    p.box(DARK[0], 54, 64, 5, 18)
    p.box(DARK[0], 69, 64, 5, 18)


def fabricator(p):
    p.box(DARK[1], 14, 86, 100, 34, 8)
    p.box(STEEL[1], 14, 14, 18, 80, 5)
    p.box(STEEL[1], 14, 14, 78, 18, 5)
    p.poly(GOLD[1], (72, 32), (92, 32), (86, 54), (78, 54))
    p.poly(TEAL[2], (80, 54), (84, 54), (90, 86), (74, 86))
    p.box(BLUE[1], 60, 72, 44, 16, 3)


def turbine(p):
    p.box(DARK[2], 58, 60, 12, 62, 4)
    for k in range(3):
        a = math.tau * k / 3 - math.pi / 2
        x, y = 64 + 52 * math.cos(a), 54 + 52 * math.sin(a)
        nx, ny = -math.sin(a) * 13, math.cos(a) * 13
        p.poly(TEAL[1], (64, 54), (64 + 26 * math.cos(a) + nx, 54 + 26 * math.sin(a) + ny), (x, y))
        p.poly(TEAL[2], (64, 54), (x, y), (64 + 30 * math.cos(a), 54 + 30 * math.sin(a)))
    p.disc(STEEL[2], 64, 54, 13)


def flood_lamp(p):
    p.poly("#fff3b0", (64, 40), (124, 4), (124, 86))
    p.box(DARK[2], 40, 62, 12, 58, 4)
    p.box(DARK[1], 22, 110, 48, 12, 4)
    p.box(GOLD[1], 24, 22, 42, 46, 10)
    p.box("#fffbe0", 58, 26, 11, 38, 5)


def dock_pool(p):
    p.box(STEEL[0], 6, 14, 116, 22, 8)
    p.box(DARK[1], 6, 30, 16, 88, 4)
    p.box(DARK[1], 106, 30, 16, 88, 4)
    p.box(BLUE[1], 22, 66, 84, 50)
    p.box(BLUE[2], 22, 62, 84, 9, 4)
    p.disc(GOLD[1], 64, 78, 30, 14)
    p.disc("#e0fbff", 78, 76, 8, 7)


def heat_tap(p):
    p.poly(DARK[1], (10, 122), (40, 76), (88, 76), (118, 122))
    p.poly(RED[1], (44, 84), (64, 12), (86, 84))
    p.poly(GOLD[1], (52, 84), (64, 38), (76, 84))
    p.box(STEEL[1], 30, 78, 68, 16, 6)


def sentry(p):
    p.poly(DARK[1], (24, 122), (52, 70), (76, 70), (104, 122))
    p.box(DARK[2], 56, 52, 16, 60, 4)
    p.box(STEEL[1], 62, 22, 60, 13, 4)
    p.box(STEEL[2], 62, 42, 60, 9, 4)
    p.box(GOLD[1], 18, 14, 58, 46, 9)
    p.disc(RED[1], 38, 36, 10)


def lock(p):
    p.arc(STEEL[1], 64, 48, 28, 180, 360, 13)
    p.box(STEEL[1], 36, 46, 13, 24)
    p.box(STEEL[1], 79, 46, 13, 24)
    p.box(GOLD[0], 22, 60, 84, 60, 10)
    p.box(GOLD[1], 26, 64, 76, 40, 8)
    p.disc(INK, 64, 84, 9)
    p.box(INK, 60, 84, 8, 22)


def tick(p):
    p.line(GREEN[2], 24, (20, 66), (50, 98), (108, 28))


def credit(p):
    p.disc(GOLD[0], 64, 64, 54)
    p.disc(GOLD[1], 60, 60, 46)
    p.arc(GOLD[2], 60, 60, 24, 40, 320, 12)


ICONS = [
    scrap, kelp, silica, ore(COPPER), garnet, jade, ore(BLUE), ore(LEMON), ore(TEAL), biogel,
    plate, wire, glass, weave, cell, alloy, core,
    medgel, flask, flare, patch, torpedo,
    suit(GREEN), suit(STEEL, 3), suit(RED, 1), suit(DARK, 0, TEAL[1]),
    tank(1, STEEL), tank(2, GOLD), tank(3, BLUE), tank(2, DARK, True),
    fins(BLUE), fins(RED, True),
    lamp(GOLD, "#d8c86a"), lamp(BLUE, "#e8f6ff"),
    satchel, harness,
    cutter(GOLD), cutter(RED, True),
    bolt_gun, shock_lance, rail_spear,
    jetski, pike, grampus,
    fitting(shield(0), GOLD), fitting(ribs, GOLD), fitting(crate, GOLD),
    fitting(shield(1)), fitting(shield(2)), fitting(shield(3)),
    fitting(crate), fitting(tubes), fitting(bench), fitting(cross),
    fitting(sonar), fitting(bay), fitting(silent), fitting(decoys),
    fitting(screws), fitting(bank), fitting(reactor), fitting(lights), fitting(arcs),
    foundation, room, passage, shaft, hatch, window, brace, locker, bunk,
    fabricator, power_cells, turbine, flood_lamp, dome, dock_pool, heat_tap, sentry,
    # Not goods: signs the pages use.
    lock, tick, credit,
]


def small(draw, side):
    """An icon `side` pixels wide, with a dark edge one pixel round it."""
    pen = Pen()
    draw(pen)
    inner = side - 2
    icon = pen.image.resize((inner, inner), Image.LANCZOS)
    whole = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    whole.paste(icon, (1, 1))
    edge = whole.getchannel("A").filter(ImageFilter.MaxFilter(3))
    edge = edge.point(lambda a: min(230, a))
    under = Image.new("RGBA", (side, side), INK)
    under.putalpha(edge)
    return Image.alpha_composite(under, whole)


def main():
    count = len(ICONS)
    sheet = Image.new("RGBA", (32 * count, 48), (0, 0, 0, 0))
    for place, draw in enumerate(ICONS):
        sheet.paste(small(draw, 16), (16 * place, 0))
        sheet.paste(small(draw, 32), (32 * place, 16))
    sheet.save(os.path.join(OUT, "icons.png"), optimize=True)
    lines = [
        "# The goods' icons, written by scripts/icons.py: change that, not this. A",
        "# frame is a good's place in `Good`; the last three are signs.",
        "",
        "sprite icon",
        f"png icons.png 0 0 16 16 {count}",
        "",
        "sprite icon_big",
        f"png icons.png 0 16 32 32 {count}",
        "",
    ]
    with open(os.path.join(OUT, "icons.sprites"), "w", newline="\n") as file:
        file.write("\n".join(lines))
    print(f"{count} icons")


if __name__ == "__main__":
    main()
