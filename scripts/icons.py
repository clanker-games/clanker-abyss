"""Writes assets/icons.png and assets/icons.sprites: a picture of every good.

Run it from the game's folder: `python scripts/icons.py`. It needs Pillow. Each
icon is a few flat shapes on a square 14 units a side, drawn once for each of its
two sizes: 16 pixels, for a row of a list, and 32, for the good a page shows. A
unit is a pixel of the small one, inside its dark edge: a shape that starts and
ends on whole units is sharp there, and one thinner than a unit is mud. What only
the large one has room for is drawn `if p.fine`.

The light is from the upper left: `lit` brightens the edges toward it and darkens
those away, so an icon need only have its broad tones the right way round.

A frame's place is its good's place in `Good`, so a new good's icon goes in the
same place of ICONS here, and a test counts them. Another holds that no two small
ones are near the same, and that none is lost on a page.
"""

import math
import os

from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "assets")
# The side of the square an icon is drawn on, and the dots a unit is drawn with.
SIDE = 14
DOTS = 16

# Each a color in shade, as it is, and in light.
INK = "#0a1620"
WHITE = "#fbfaf2"
PANE = ("#2f8fb8", "#6fd3ea", "#dcfbff")
STEEL = ("#70879a", "#a9bdca", "#e9f1f4")
SLATE = ("#3a4d60", "#5d7589", "#8da5b6")
CREAM = ("#a99c7c", "#e4dcc2", "#fffaea")
GOLD = ("#b3701a", "#efab2c", "#ffe07c")
BRIGHT = ("#c88a1c", "#ffd548", "#fff4b4")
RED = ("#94282c", "#e24e40", "#ff9a7c")
GREEN = ("#1f7048", "#42b070", "#a0ecae")
BLUE = ("#2749a0", "#4a80e8", "#a6caff")
TEAL = ("#147f7c", "#34d0c0", "#c4fff4")
VIOLET = ("#55308a", "#9a5cd2", "#dcb0fa")
COPPER = ("#94491c", "#e07c34", "#ffbc84")
GARNET = ("#7c1428", "#cc2a44", "#ff8c98")
JADE = ("#1f6c40", "#3fae62", "#bcf2b8")
LEMON = ("#9a9416", "#ece434", "#ffffb8")


class Pen:
    """What an icon is drawn with, in units of the small one's pixels."""

    def __init__(self, fine):
        self.fine = fine
        self.image = Image.new("RGBA", (SIDE * DOTS, SIDE * DOTS), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.image)

    def poly(self, color, *points):
        self.d.polygon([(x * DOTS, y * DOTS) for x, y in points], fill=color)

    def box(self, color, x, y, w, h, r=0):
        on = (x * DOTS, y * DOTS, (x + w) * DOTS - 1, (y + h) * DOTS - 1)
        self.d.rounded_rectangle(on, r * DOTS, fill=color)

    def around(self, x, y, r, ry=None):
        ry = r if ry is None else ry
        return ((x - r) * DOTS, (y - ry) * DOTS, (x + r) * DOTS - 1, (y + ry) * DOTS - 1)

    def disc(self, color, x, y, r, ry=None):
        self.d.ellipse(self.around(x, y, r, ry), fill=color)

    def ring(self, color, x, y, r, width):
        self.d.ellipse(self.around(x, y, r), outline=color, width=round(width * DOTS))

    def arc(self, color, x, y, r, a, b, width):
        self.d.arc(self.around(x, y, r), a, b, fill=color, width=round(width * DOTS))

    def pie(self, color, x, y, r, a, b, ry=None):
        self.d.pieslice(self.around(x, y, r, ry), a, b, fill=color)

    def line(self, color, width, *points):
        """A line with round ends."""
        dots = [(x * DOTS, y * DOTS) for x, y in points]
        self.d.line(dots, fill=color, width=round(width * DOTS), joint="curve")
        for x, y in points:
            self.disc(color, x, y, width / 2)


# What is gathered.

def shard(p, tones, at, wide, high, lean=0.0):
    """An upright crystal, `wide` to each side of its foot."""
    x, y = at
    top, waist, foot = (x + lean, y - high), y - high * 0.68, y - wide * 0.5
    right, left = x + wide * 0.85 + lean * 0.7, x - wide * 0.85 + lean * 0.7
    p.poly(tones[0], (x, y), (x + wide, foot), (right, waist), top)
    p.poly(tones[1], (x, y), (x - wide, foot), (left, waist), top)
    middle = (x + lean * 0.7 - wide * 0.1, waist + wide * 0.3)
    p.poly(tones[2], (left, waist), top, middle)
    if p.fine:
        p.poly(tones[2], (left, waist), middle, (x - wide * 0.55, y - wide * 0.4), (x - wide, foot))


def bed(p, top=11.0):
    """The stone an ore stands in."""
    p.poly(SLATE[0], (0, 13), (1.5, top), (12.5, top), (14, 13), (12, 14), (2, 14))
    p.poly(SLATE[1], (0, 13), (1.5, top), (7, top), (5, 13))


def scrap(p):
    # A cog on a rusty girder.
    p.poly(COPPER[0], (0, 11), (11, 6), (14, 8), (14, 10), (3, 14), (0, 13))
    p.poly(COPPER[1], (0, 9.4), (10.5, 5), (14, 7), (3, 11.8))
    p.poly(COPPER[0], (3, 11.8), (14, 7), (14, 10), (3, 14))
    if p.fine:
        for x, y in ((5, 12.1), (8.5, 10.6), (12, 9.1)):
            p.disc(INK, x, y, 0.6)
    x, y = 5.5, 5
    for k in range(8):
        a = math.tau * (k + 0.5) / 8
        p.line(STEEL[1], 2, (x, y), (x + 4 * math.cos(a), y + 4 * math.sin(a)))
    p.disc(STEEL[1], x, y, 3.8)
    p.arc(STEEL[2], x, y, 3.6, 150, 300, 1)
    p.disc(INK, x, y, 1.5)


def kelp(p):
    p.line(GREEN[1], 1.8, (7, 13), (6.2, 9.5), (7.4, 6), (6.6, 2.5))
    for x, y, s in ((6.5, 11.5, 1), (6.8, 9, -1), (7.2, 7, 1), (7, 4.6, -1)):
        p.poly(GREEN[1], (x, y), (x + 2 * s, y - 3.4), (x + 6.8 * s, y - 4), (x + 4.8 * s, y + 0.2))
        p.poly(GREEN[2], (x, y), (x + 2 * s, y - 3.4), (x + 6.8 * s, y - 4))
    p.poly(GREEN[2], (6, 3.4), (7.6, 0), (8.2, 3.4))


def silica(p):
    # Clear prisms, with no stone under them.
    clear = ("#8fa4b4", "#d5e0e4", "#ffffff")
    shard(p, clear, (10.6, 13.6), 2.6, 7.6, 0.8)
    shard(p, clear, (5.4, 14), 3.9, 14)


def copper(p):
    bed(p)
    shard(p, COPPER, (11, 12), 2.4, 6.6, 0.8)
    shard(p, COPPER, (5.4, 12.6), 3.9, 11.8, -0.6)


def cobalt(p):
    bed(p)
    shard(p, BLUE, (2.7, 12), 2, 7.6, -1.4)
    shard(p, BLUE, (11.3, 12), 2, 7.6, 1.4)
    shard(p, BLUE, (7, 12.8), 2.9, 12.8)


def sulfur(p):
    # A crust of many low spikes.
    bed(p, 10)
    for x, high, lean in ((3, 7.4, -1.6), (11, 7.4, 1.6), (5.4, 10, -0.6), (9, 9, 0.8)):
        shard(p, LEMON, (x, 12), 2.1, high, lean)


def lumen(p):
    # Two tall shards that give light.
    bed(p)
    shard(p, TEAL, (9.6, 12.4), 2.9, 8.6, 0.6)
    shard(p, ("#1fa79c", "#7af0e0", "#ffffff"), (5, 12.6), 3, 12.6, -0.4)
    p.box(TEAL[1], 12, 0, 1, 3)
    p.box(TEAL[1], 11, 1, 3, 1)
    p.box("#ffffff", 12, 1, 1, 1)


def garnet(p):
    """Two cut stones on their rock: broad and all facets, where an ore is a shard."""
    bed(p)
    for x, y, r in ((10.8, 9, 3.2), (5.6, 6, 5.6)):
        def corner(k, share, x=x, y=y, r=r):
            a = math.tau * k / 8 + 0.39
            return (x + r * share * math.cos(a), y + r * share * math.sin(a))
        for k in range(8):
            tone = 0 if k in (0, 1, 7) else 2 if k in (3, 4, 5) else 1
            p.poly(GARNET[tone], corner(k, 1), corner(k + 1, 1), corner(k + 1, 0.5), corner(k, 0.5))
        p.poly(GARNET[1], *(corner(k, 0.52) for k in range(8)))
        if p.fine:
            p.poly("#ffc4c8", corner(4, 0.5), corner(5, 0.5), corner(4.5, 0.1))


def jade(p):
    """Three lumps grown together, in level bands: dark, light, dark."""
    bed(p)
    for x, foot, wide, high in ((11.2, 12, 2.6, 6), (2.8, 12, 2.6, 5), (6.8, 13, 4.2, 13)):
        rows = [(0, 0.8), (0.22, 1.0), (0.46, 0.9), (0.7, 0.9), (0.9, 0.6), (1.0, 0.3)]
        for k, ((low, a), (top, b)) in enumerate(zip(rows, rows[1:])):
            y, y2 = foot - high * low, foot - high * top
            tone = (1, 2, 1, 2, 2)[k]
            for color, side, end in ((tone, -1, 1), (tone - 1, 0.3, 1)):
                p.poly(JADE[color], (x + wide * a * side, y), (x + wide * a * end, y), (x + wide * b * end, y2), (x + wide * b * side, y2))


def biogel(p):
    p.poly(VIOLET[0], (7, 0), (12, 7.4), (2, 7.4))
    p.disc(VIOLET[0], 7, 8.8, 5.2)
    p.poly(VIOLET[1], (6.8, 0.8), (10.4, 7), (2.6, 7))
    p.disc(VIOLET[1], 6.5, 8.4, 4.5)
    p.disc(VIOLET[2], 5, 8.4, 1.5, 2.4)


# What is made.

def plate(p):
    # Two thick sheets, one on the other.
    for y in (5, 0):
        p.poly(STEEL[0], (0, y + 3.5), (7, y + 7), (7, y + 9), (0, y + 5.5))
        p.poly(SLATE[1], (7, y + 7), (14, y + 3.5), (14, y + 5.5), (7, y + 9))
        p.poly(STEEL[1 if y else 2], (7, y), (14, y + 3.5), (7, y + 7), (0, y + 3.5))
    for x, y in ((2, 3), (11, 3), (6.5, 1), (6.5, 5)):
        p.box(STEEL[0], x, y, 1, 1, 0.5 if p.fine else 0)


def wire(p):
    # A spool of it, its end hanging out.
    p.line(COPPER[1], 1.2, (10, 10), (13.2, 13.2))
    p.box(COPPER[0], 3, 2, 8, 10)
    for x in (3, 6, 9):
        p.box(COPPER[1], x, 2, 2, 10)
        p.box(COPPER[2], x, 3, 1 if p.fine else 2, 2)
    for x in (0, 11):
        p.box(CREAM[0], x, 0, 3, 14, 1)
        p.box(CREAM[1], x, 0, 2, 13, 1)


def glass(p):
    p.box(PANE[0], 0, 0, 14, 14, 1.4)
    p.box(PANE[1], 1, 1, 12, 12, 0.8)
    p.poly(PANE[2], (2, 9), (9, 2), (12, 2), (2, 12))
    p.line(PANE[2], 1, (8, 11.5), (11.5, 8))


def weave(p):
    # Cloth off its roll, with a fringe.
    for x in range(1, 13, 2):
        p.box(GREEN[1], x, 11, 1, 3)
    p.box(GREEN[0], 1, 3, 12, 9)
    for i in range(4):
        for j in range(3):
            tone = GREEN[2 if (i + j) % 2 == 0 else 1]
            p.box(tone, 1 + i * 3, 4 + j * 3 - (1 if j else 0), 3, 3 if j else 2)
    p.box(GREEN[0], 0, 0, 14, 4, 1.4)
    p.box(GREEN[1], 0, 0, 14, 3, 1.4)
    p.box(CREAM[1], 0, 1, 2, 2, 0.6)
    p.box(CREAM[1], 12, 1, 2, 2, 0.6)


def bolt(p, color, x, y, size=1.0):
    """The sign for a charge, its middle at `x`, `y`; 5 by 9 units."""
    shape = ((1, -4.5), (-2.5, 0.7), (-0.4, 0.7), (-1.2, 4.5), (2.5, -1), (0.4, -1), (2, -4.5))
    p.poly(color, *((x + dx * size, y + dy * size) for dx, dy in shape))


def cell(p):
    p.box(STEEL[1], 5, 0, 4, 3, 0.6)
    p.box(SLATE[1], 2, 2, 10, 12, 1.4)
    p.box(GOLD[1], 2, 4, 10, 8)
    p.box(GOLD[2], 2, 4, 2, 8)
    p.box(SLATE[2], 2, 3, 2, 1)
    bolt(p, INK, 7.4, 8, 0.95)


def alloy(p):
    for x, y in ((0, 8), (7.4, 8), (3.7, 1)):
        p.poly(BLUE[0], (x, y + 6), (x + 1.4, y), (x + 5.2, y), (x + 6.6, y + 6))
        p.poly(BLUE[1], (x + 0.4, y + 5), (x + 1, y + 2), (x + 5.4, y + 2), (x + 5.8, y + 5))
        p.poly(BLUE[2], (x + 0.9, y + 2), (x + 1.4, y), (x + 5.2, y), (x + 5.7, y + 2))


def core(p):
    # Light in a cage.
    p.disc(TEAL[0], 7, 7, 5.4)
    p.disc(TEAL[1], 7, 7, 4.6)
    p.disc("#ffffff", 6.8, 6.8, 2.6)
    for x in (0, 12):
        p.box(STEEL[0], x, 1, 2, 12)
    for y in (0, 11):
        p.box(STEEL[1], 0, y, 14, 3, 1)
        p.box(STEEL[2], 1, y, 11, 1)


# What is used up.

def medgel(p):
    p.box(STEEL[1], 4, 0, 6, 3, 0.8)
    p.box(CREAM[0], 1, 2, 12, 12, 2)
    p.box(WHITE, 1, 2, 11, 11, 2)
    p.box(RED[1], 6, 4, 3, 9)
    p.box(RED[1], 3, 7, 9, 3)


def flask(p):
    # A small bottle, and the air of it.
    p.box(STEEL[1], 3, 0, 3, 4, 0.6)
    p.box(SLATE[2], 6, 1, 2, 2, 0.6)
    p.box(GOLD[0], 0, 3, 9, 11, 3)
    p.box(GOLD[1], 0, 3, 8, 11, 3)
    p.box(GOLD[2], 1, 5, 2, 7, 0.8)
    p.box(WHITE, 0, 7, 9, 3)
    for x, y, r in ((12, 12, 1.5), (11.5, 7.5, 1.5), (12, 2.4, 2)):
        p.disc(PANE[1], x, y, r)
        p.disc(PANE[2], x - r * 0.3, y - r * 0.3, r * 0.6)


def flare(p):
    p.line(RED[0], 3.4, (2, 12.2), (7.2, 6))
    p.line(RED[1], 2, (1.6, 11.8), (6.8, 5.6))
    p.line(CREAM[1], 1.2, (3, 9.6), (5, 11.4))
    x, y = 9.4, 4.6
    for k in range(8):
        a = math.tau * k / 8
        long = 4.6 if k % 2 == 0 else 3.8
        tip = (x + long * math.cos(a), y + long * math.sin(a))
        p.poly(GOLD[1], (x + 1.7 * math.cos(a + 0.8), y + 1.7 * math.sin(a + 0.8)), tip, (x + 1.7 * math.cos(a - 0.8), y + 1.7 * math.sin(a - 0.8)))
    p.disc(GOLD[2], x, y, 2.8)
    p.disc("#ffffff", x, y, 1.9)


def patch(p):
    # A box of tools.
    p.box(STEEL[1], 4, 0, 6, 5, 1.4)
    p.box(INK, 5.4, 1.6, 3.2, 4)
    p.box(COPPER[0], 0, 4, 14, 10, 1.2)
    p.box(COPPER[1], 0, 4, 13, 4, 1.2)
    p.box(COPPER[1], 0, 9, 13, 4)
    p.box(INK, 0, 8, 14, 1)
    p.box(STEEL[2], 5, 6, 4, 5, 0.6)
    p.box(STEEL[0], 6, 9, 2, 1)


def torpedo(p):
    p.poly(SLATE[2], (0, 1), (4, 5), (4, 9), (0, 13))
    p.box(SLATE[0], 0, 6, 3, 2)
    p.box(STEEL[0], 2, 4, 9, 7, 0.8)
    p.box(STEEL[1], 2, 4, 9, 5, 0.8)
    p.box(STEEL[2], 3, 5, 8, 1)
    p.box(GOLD[1], 5, 4, 2, 7)
    p.pie(RED[0], 10, 7.5, 4, 270, 450, 3.5)
    p.pie(RED[1], 10, 7, 3.6, 270, 450, 3)
    p.box(RED[2], 10, 5, 2, 1)


def bait(p):
    # A dark heart with its lights still in it, on a hook.
    p.line(STEEL[1], 1.4, (9.5, 0.8), (9.5, 4.5))
    p.arc(STEEL[2], 7.4, 4.6, 2.8, 0, 100, 1.4)
    p.disc(GARNET[0], 4.4, 7.2, 4.2)
    p.disc(GARNET[0], 9.4, 7.4, 4.2)
    p.poly(GARNET[0], (0.8, 9), (13, 9), (6.8, 14))
    p.disc(GARNET[1], 4.2, 6.8, 3.2)
    p.poly(GARNET[1], (1.6, 8.4), (8, 8.4), (6.4, 12.4))
    for x, y in ((4, 7), (9.6, 7), (7, 10.6)):
        p.disc(TEAL[1], x, y, 1.5)
        p.disc(TEAL[2], x, y, 0.8)


# What is worn.

def ribbed_suit(p):
    # Slim, a hood and a mask, and ribs across.
    p.poly(GREEN[1], (4, 5), (7, 5), (4.4, 8.6), (2, 12), (0, 11))
    p.poly(GREEN[0], (7, 5), (10, 5), (14, 11), (12, 12), (9.6, 8.6))
    p.box(GREEN[0], 4, 5, 6, 9)
    p.box(INK, 6.5, 11, 1, 3)
    for y in (5, 7, 9):
        p.box(GREEN[2], 4, y, 5, 1)
    p.box(GREEN[1], 4, 11, 2, 3)
    p.box(GREEN[1], 8, 11, 2, 3)
    p.box(GREEN[1], 4, 0, 6, 5, 2.4)
    p.box(GOLD[1], 4, 1, 6, 3, 0.8)
    p.box(PANE[2], 5, 2, 4, 1)


def plated_suit(p):
    # Broad square plates, and a slit to see by.
    p.box(STEEL[0], 0, 4, 14, 4, 1)
    p.box(STEEL[2], 0, 4, 4, 3, 1)
    p.box(STEEL[1], 10, 4, 4, 3, 1)
    p.box(SLATE[1], 1, 8, 2, 4)
    p.box(SLATE[1], 11, 8, 2, 4)
    p.box(STEEL[1], 4, 5, 6, 3)
    p.box(STEEL[2], 5, 5, 3, 2)
    p.box(SLATE[1], 4, 8, 6, 1)
    p.box(STEEL[1], 4, 9, 2.5, 5)
    p.box(STEEL[0], 7.5, 9, 2.5, 5)
    p.box(STEEL[0], 4, 0, 6, 5, 1)
    p.box(STEEL[2], 4, 0, 5, 4, 1)
    p.box(INK, 5, 2, 5, 1)


def thermal_suit(p):
    # Thick all over, a round window, white cuffs and pack.
    for x, tone in ((0, 1), (11, 0)):
        p.box(RED[tone], x, 5, 3, 7, 1.4)
        p.box(CREAM[1], x, 9, 3, 1)
    p.box(RED[0], 3, 5, 8, 6)
    p.box(RED[1], 4, 5, 5, 6)
    p.box(RED[1], 3, 10, 3.5, 4, 1)
    p.box(RED[0], 7.5, 10, 3.5, 4, 1)
    p.box(CREAM[2], 5, 7, 4, 3, 0.4)
    p.disc(RED[0], 7, 3.2, 4, 3.4)
    p.disc(RED[1], 6.6, 3, 3.6, 3.2)
    p.box(CREAM[2], 4, 1, 6, 4, 1.8)
    p.box(PANE[1], 5, 2, 4, 2, 0.8)


def abyssal_suit(p):
    # A great dome over a small heavy body.
    p.line(SLATE[1], 3.4, (2, 9), (1.8, 11.4))
    p.line(SLATE[0], 3.4, (12, 9), (12.2, 11.4))
    p.box(SLATE[1], 3, 8, 8, 4)
    p.box(SLATE[1], 3, 11, 3.5, 3, 0.6)
    p.box(SLATE[0], 7.5, 11, 3.5, 3, 0.6)
    p.disc(SLATE[2], 7, 4.8, 5.4, 4.8)
    p.disc(TEAL[1], 7, 4.8, 4.2, 3.6)
    p.disc(TEAL[2], 5.6, 3.7, 1.7, 1.3)
    p.box(GOLD[1], 6, 9, 2, 2)


def bottle(p, tones, x, y, wide, foot=14.0):
    """A bottle of air, its valve on top."""
    p.box(STEEL[1], x + wide / 2 - 1, y, 2, 3)
    p.box(tones[0], x, y + 2, wide, foot - y - 2, min(wide / 2, 2.4))
    p.box(tones[1], x, y + 2, wide - 1, foot - y - 2, min(wide / 2, 2.4))
    p.box(tones[2], x + (1 if wide > 4 else 0), y + 4, 1 if wide < 7 else 2, foot - y - 7)


def steel_tank(p):
    bottle(p, STEEL, 3, 0, 8)
    p.box(SLATE[2], 8, 0, 2, 2, 0.6)
    p.box(SLATE[0], 3, 5, 8, 1)
    p.box(SLATE[0], 3, 10, 8, 1)


def twin_tank(p):
    bottle(p, GOLD, 0, 0, 6)
    bottle(p, GOLD, 8, 0, 6)
    p.box(STEEL[2], 2, 0, 10, 1)
    p.box(SLATE[1], 0, 9, 14, 2)


def composite_tank(p):
    # Three, wound round with bands.
    for x in (0, 5, 10):
        bottle(p, BLUE, x, 0, 4)
        for y in (6, 10):
            p.box(WHITE, x, y, 4, 1)


def rebreather(p):
    # A shell with its lamps, two ribbed hoses, and the mouthpiece they meet at.
    for k in range(7):
        a = math.radians(180 + 30 * k)
        p.disc(SLATE[2 if k % 2 else 1], 7 + 5.6 * math.cos(a), 6.4 + 5 * math.sin(a), 1.4)
    p.box(GOLD[1], 4, 0, 6, 3, 1)
    p.box(INK, 6, 1, 2, 1)
    p.poly(STEEL[0], (3, 5), (11, 5), (13, 8), (13, 14), (1, 14), (1, 8))
    p.poly(STEEL[1], (3, 5), (10, 5), (11, 8), (11, 13), (1, 13), (1, 8))
    p.box(SLATE[0], 6.5 if p.fine else 6, 5, 1 if p.fine else 2, 9)
    for x in (3, 9):
        p.box(TEAL[1], x, 7, 2, 5, 0.5)
        p.box("#ffffff", x, 7, 1, 2)


def blade(p, tones, x):
    """A fin, its foot up: it spreads to a wide notched end."""
    p.poly(tones[0], (x - 1.4, 3), (x + 1.4, 3), (x + 3, 9), (x + 3, 14), (x, 12.6), (x - 3, 14), (x - 3, 9))
    p.poly(tones[1], (x - 1.4, 3), (x + 0.6, 3), (x + 2, 9), (x + 2, 13.5), (x, 12.6), (x - 3, 14), (x - 3, 9))


def fins(p):
    for x in (3, 11):
        blade(p, GOLD, x)
        p.box(GOLD[2], x - 2, 7, 1, 6)
        p.box(GOLD[0], x, 6, 1, 6)
        p.box(SLATE[1], x - 2, 0, 4, 5, 1.2)
        p.box(INK, x - 1, 1, 2, 1)


def jet_fins(p):
    # A pod on each, and what it throws out behind.
    for x in (3, 11):
        blade(p, RED, x)
        p.poly(TEAL[1], (x - 1, 8), (x + 1, 8), (x + 1.6, 12), (x, 14), (x - 1.6, 12))
        p.box("#ffffff", x - 0.5 if p.fine else x - 1, 8, 1 if p.fine else 2, 3)
        p.box(STEEL[0], x - 2, 3, 4, 5, 1)
        p.box(STEEL[2], x - 2, 3, 3, 4, 1)
        p.box(SLATE[1], x - 2, 0, 4, 3, 1.2)


def glow(p, color, x, y, wide, long, spread):
    """A beam to the right from an opening `wide` high, that fades as it goes."""
    steps = int(long * 2)
    for k in range(steps):
        half = wide / 2 + spread * (k + 0.5) / steps
        fade = round(255 - 150 * k / steps)
        p.box(color + f"{fade:02x}", x + k / 2, y - half, 0.5, half * 2)


def hand_lamp(p):
    # A torch, and its beam.
    glow(p, "#ffe88c", 8, 7, 6, 6, 4)
    p.box(SLATE[1], 0, 5, 6, 4, 1)
    p.box(SLATE[2], 0, 5, 5, 1)
    p.box(RED[1], 2, 6, 2, 1)
    p.poly(GOLD[1], (4, 5), (7, 3), (7, 11), (4, 9))
    p.poly(GOLD[0], (4, 8), (7, 8), (7, 11), (4, 9))
    p.box("#ffffff", 7, 3, 1, 8)


def arc_lamp(p):
    # A searchlight held by a grip, and a long white beam.
    glow(p, "#cfe6ff", 7, 5.5, 7, 7, 2)
    p.box("#ffffff", 7, 4, 5, 3)
    p.poly(SLATE[2], (1, 7), (4, 7), (3.4, 14), (0.4, 14))
    p.poly(BLUE[1], (0, 4), (2, 2), (5, 0), (5, 11), (2, 9), (0, 7))
    p.poly(BLUE[0], (0, 6), (5, 7), (5, 11), (2, 9), (0, 7))
    p.box(STEEL[1], 5, 0, 1, 11)
    p.box("#ffffff", 6, 0, 1, 11)


def satchel(p):
    p.arc(CREAM[0], 7, 6, 5.4, 180, 360, 1.6)
    p.box(GREEN[0], 0, 5, 14, 9, 1.6)
    p.box(GREEN[1], 0, 5, 14, 5, 1.6)
    p.box(GREEN[2], 1, 5, 11, 1)
    p.box(GOLD[1], 5, 8, 4, 4, 0.6)
    p.box(INK, 6, 10, 2, 1)


def harness(p):
    # A tall pack on straps, a roll tied on top.
    p.box(COPPER[0], 1, 3, 12, 11, 1.8)
    p.box(COPPER[1], 1, 3, 11, 10, 1.8)
    p.box(COPPER[0], 3, 9, 8, 5, 0.8)
    p.box(COPPER[2], 3, 9, 7, 1)
    p.box(GREEN[1], 0, 0, 14, 4, 1.8)
    p.box(GREEN[2], 1, 0, 11, 1)
    for x in (3, 9):
        p.box(GOLD[2], x, 0, 2, 9)


# What is in hand.

def beam(p, x, y, long):
    """What a cutter cuts with, from its muzzle to the spark at its end."""
    p.box(TEAL[1], x, y - 1, long, 2)
    p.box("#ffffff", x, y - 0.5, long, 1)


def cutter(p):
    p.poly(SLATE[1], (2, 7), (6, 7), (5, 14), (1, 14))
    p.box(GOLD[0], 0, 2, 9, 6, 1)
    p.box(GOLD[1], 0, 2, 9, 4, 1)
    p.box(GOLD[2], 1, 3, 6, 1)
    p.box(TEAL[1], 3, 0, 4, 2, 0.6)
    p.box(STEEL[1], 8, 3, 2, 4)
    beam(p, 10, 5, 4)


def heavy_cutter(p):
    # Two grips and a wide mouth.
    p.poly(SLATE[1], (1, 9), (4, 9), (3, 14), (0, 14))
    p.poly(SLATE[1], (6, 9), (9, 9), (9, 13), (6, 13))
    p.box(RED[0], 0, 2, 9, 8, 1)
    p.box(RED[1], 0, 2, 9, 6, 1)
    p.box(RED[2], 1, 3, 6, 1)
    p.box(GOLD[1], 2, 6, 5, 2)
    p.poly(STEEL[1], (8, 4), (11, 1), (11, 11), (8, 8))
    p.poly(STEEL[0], (8, 6), (11, 6), (11, 11), (8, 8))
    p.box(TEAL[1], 11, 2, 3, 8)
    p.box("#ffffff", 11, 4, 3, 4)


def bolt_gun(p):
    # A long barrel, a round drum of bolts under it.
    p.poly(SLATE[1], (1, 6), (4, 6), (3, 13), (0, 13))
    p.box(STEEL[0], 0, 3, 14, 4, 0.8)
    p.box(STEEL[1], 0, 3, 14, 3, 0.8)
    p.box(STEEL[2], 1, 3, 8, 1)
    p.box(SLATE[1], 9, 2, 2, 6)
    p.disc(GOLD[0], 7.5, 9.5, 3.5)
    p.disc(GOLD[1], 7.2, 9.2, 3)
    p.disc(INK, 7.5, 9.5, 1)


def shock_lance(p):
    # A pole, two prongs, and the spark between them.
    p.line(SLATE[1], 2.4, (1.4, 12.6), (6.6, 7.4))
    p.line(GOLD[1], 2.6, (3.2, 10.8), (4.8, 9.2))
    p.line(STEEL[1], 1.6, (6.2, 7.8), (5.4, 3.6), (8, 1))
    p.line(STEEL[1], 1.6, (6.2, 7.8), (10.4, 8.6), (13, 6))
    p.line(TEAL[1], 2, (7.4, 6.6), (9.4, 6), (9, 4.2), (13, 1))
    p.line("#ffffff", 0.9, (7.4, 6.6), (9.4, 6), (9, 4.2), (13, 1))


def rail_spear(p):
    # Two rails with coils round them, and the spear between.
    p.poly(SLATE[1], (2, 8), (5, 8), (4, 14), (1, 14))
    p.box(STEEL[1], 0, 2, 11, 2)
    p.box(STEEL[0], 0, 7, 11, 2)
    p.box("#ffffff", 0, 5, 11, 1)
    for x in (1, 4, 7):
        p.box(COPPER[0], x, 1, 2, 9, 0.6)
        p.box(COPPER[1], x, 1, 2, 6, 0.6)
        p.box(COPPER[2], x, 2, 1, 3)
    p.poly("#ffffff", (10, 2), (14, 5.5), (10, 9))


# Vessels.

def jetski(p):
    # Side on, her nose to the right, up on the foam she throws.
    p.poly(PANE[2], (0, 11), (1.6, 9), (3.4, 11), (5, 12.4), (3, 14), (0.6, 13.6))
    p.poly(SLATE[0], (1.4, 9), (13, 7), (11, 11), (9, 12), (3, 12))
    p.poly(CREAM[2], (1.4, 8), (14, 6.4), (12, 9), (10, 10), (2, 10))
    p.poly(RED[1], (5, 8), (7, 4), (9.4, 3.6), (13.6, 6.6), (11, 8))
    p.poly(RED[2], (7, 4), (9.4, 3.6), (12.6, 5.8), (9, 5.6))
    p.poly(SLATE[1], (1, 6), (5, 5.4), (6.6, 6), (6, 8), (1.6, 8))
    p.poly(SLATE[2], (1, 6), (5, 5.4), (6.6, 6), (1.2, 7))
    p.line(STEEL[1], 1, (8.4, 4.4), (7, 2))
    p.line(GOLD[1], 1.6, (5.4, 1.6), (8, 1.4))


def sub(p, x, y, size=1.0, port=True):
    """A Pike from the side, nose to the right, 14 by 11 units."""
    def at(px, py):
        return (x + px * size, y + py * size)
    p.poly(GOLD[0], at(0, 3), at(3, 5), at(3, 8), at(0, 10))
    p.disc(GOLD[0], *at(7.8, 6.8), 6.2 * size, 4.2 * size)
    p.disc(GOLD[1], *at(7.6, 6.2), 5.9 * size, 3.6 * size)
    p.poly(GOLD[1], at(4.4, 4), at(5.4, 0), at(8.4, 0), at(9.4, 4))
    if port:
        p.disc(PANE[0], *at(10.4, 6), 2.6 * size)
        p.disc(PANE[1], *at(10.4, 6), 2 * size)
        p.disc(PANE[2], *at(9.9, 5.4), 1.1 * size)


def pike(p):
    sub(p, 0, 1.4)
    p.box(GOLD[2], 5, 5, 3, 1)
    p.box(GOLD[2], 6, 1.4, 2, 1)


def grampus(p):
    # Long and pale, a stripe, a tower and a nose of glass.
    p.poly(GOLD[1], (0, 2), (3, 5), (3, 10), (0, 13))
    p.poly(GOLD[1], (4, 5), (5, 1), (9, 1), (9, 5))
    p.box(GOLD[2], 5, 1, 3, 1)
    p.box(CREAM[0], 1.4, 4, 12.6, 8, 3.8)
    p.box(CREAM[1], 1.4, 4, 12, 6, 3)
    p.box(CREAM[2], 3, 4, 7, 1)
    p.box(GOLD[1], 2, 9, 9, 1)
    p.pie(TEAL[0], 10, 8, 4, 270, 450)
    p.pie(TEAL[1], 10, 7.4, 3.6, 270, 450)
    for x in (3, 6):
        p.box(TEAL[0], x, 6, 2, 2)


def marlin(p):
    # Side on, her bow to the right with the harpoon over it, and foam under her.
    p.poly(PANE[2], (0, 12), (3, 11), (12, 11), (14, 12.6), (12, 14), (1, 14))
    p.poly(SLATE[0], (0, 8), (14, 7), (11.4, 13), (1, 13))
    p.poly(TEAL[1], (0, 7), (8, 7), (14, 5), (12.4, 10), (0.6, 10))
    p.poly(TEAL[2], (0, 7), (8, 7), (14, 5), (13.6, 6), (8, 8), (0, 8))
    p.box(CREAM[1], 3, 2, 6, 2, 0.6)
    p.box(CREAM[2], 3, 2, 5, 1)
    p.box(STEEL[0], 4, 4, 1, 3)
    p.box(STEEL[0], 7, 4, 1, 3)
    p.line(RED[1], 1.4, (9.6, 4), (13.6, 1.4))
    p.line(STEEL[1], 1, (0.6, 7), (1.6, 1))


def tender(p):
    # Bow on from her side: a round red bottom, a yellow side and a white house with a mast.
    p.poly(PANE[2], (0, 12.6), (14, 12.6), (12, 14), (2, 14))
    p.poly(RED[0], (1, 9), (13, 9), (11, 13), (2, 13))
    p.poly(GOLD[1], (0, 6), (10, 6), (14, 4), (12.6, 10), (1, 10))
    p.poly(GOLD[2], (0, 6), (10, 6), (14, 4), (13.6, 5.4), (10, 7), (0, 7))
    p.box(CREAM[1], 5, 1, 5, 5)
    p.box(CREAM[2], 5, 1, 5, 1)
    p.box(PANE[0], 6, 3, 4, 2)
    p.box(STEEL[1], 2, 0, 1, 6)
    p.box(RED[1], 3, 0, 2, 2)


def prime_catch(p):
    # A fat silver fish in a crate of ice.
    p.poly(STEEL[1], (0, 1), (3, 4), (0, 7))
    p.disc(BLUE[1], 7.6, 4.4, 5.6, 3.4)
    p.pie(STEEL[2], 7.6, 4.4, 5.6, 10, 170, 3.4)
    p.disc(INK, 11, 3.6, 0.9)
    p.box(GOLD[0], 1, 8, 12, 6, 0.6)
    p.box(GOLD[1], 1, 8, 12, 2)
    p.box(GOLD[1], 1, 11, 12, 2)
    for x in (2, 6, 10):
        p.poly(PANE[2], (x, 8), (x + 1, 6.4), (x + 2.4, 8))


# Fittings: a sign on a tile, whose color is the slot it goes in.

HULL = ("#1e3f86", "#3465c4", "#7aa8f4")
ENGINE = ("#4a2c80", "#7a4cbc", "#b892ea")
POWER = ("#14583c", "#238a5c", "#66cc98")
LIGHTS = ("#26344a", "#40587a", "#7c98b8")
SCOPE = ("#0a2c26", "#0f4438", "#3f9a78")
WEAPON = ("#7a1c24", "#b8323a", "#f07c74")
STORE = ("#46301c", "#6e4a2a", "#b48858")
ROOM = ("#0e6266", "#1c9698", "#74dcd4")
BAY = ("#39434e", "#5c6b78", "#94a6b2")


def fitting(tones, sign, pike=False):
    """A Pike's own has a gold frame, as she is gold."""
    def draw(p):
        p.box(GOLD[1] if pike else tones[2], 0, 0, 14, 14, 1.6)
        p.box(GOLD[0] if pike else tones[0], 1, 1, 13, 13, 1.6)
        p.box(tones[1], 1, 1, 12, 12, 1)
        sign(p)
    return draw


def shield(p, tones):
    p.poly(tones[0], (1, 2), (13, 2), (13, 8), (7, 13.4), (1, 8))
    p.poly(tones[1], (1, 2), (12, 2), (12, 7.6), (7, 12.4), (1, 7.6))
    p.box(tones[2], 1, 2, 11, 1)


def plating(count, tones):
    """The number of it, on a shield of copper, silver or gold."""
    def draw(p):
        shield(p, tones)
        left = {1: 6, 2: 4, 3: 3}[count]
        step = {1: 0, 2: 4, 3: 3}[count]
        for k in range(count):
            p.box(INK, left + k * step, 4, 2, 5)
    return draw


def pike_plating(p):
    shield(p, STEEL)
    sub(p, 2.4, 3, 0.65, False)
    p.box(PANE[0], 8, 6, 2, 2)


def pike_ribs(p):
    # The bones of a hull: a keel, and ribs off it to both sides.
    for y in (3, 6, 9):
        for s in (-1, 1):
            p.line(STEEL[2], 1.2, (7, y - 0.5), (7 + 3.6 * s, y - 0.3), (7 + 4.5 * s, y + 1.4))
    p.box(GOLD[2], 6, 1, 2, 12)


def pike_hold(p):
    # An open basket, heaped with ore.
    for tones, x, y in ((BLUE, 9.4, 4.6), (COPPER, 4.6, 4.8), (TEAL, 7, 3.6)):
        p.poly(tones[1], (x - 2, y + 2), (x - 1.4, y - 1), (x + 0.4, y - 2), (x + 2, y), (x + 2, y + 3))
        p.poly(tones[2], (x - 1.4, y - 1), (x + 0.4, y - 2), (x + 0.2, y + 0.4))
    p.poly(CREAM[1], (1, 6), (13, 6), (11, 13), (3, 13))
    p.box(CREAM[2], 1, 6, 12, 1)
    for x in (4, 6.5, 9):
        p.box(STORE[0], x, 8, 1, 4)


def crate(p):
    p.box(GOLD[0], 2, 2, 10, 10)
    p.box(GOLD[1], 3, 3, 8, 8)
    p.line(GOLD[0], 1.8, (3.4, 3.4), (10.6, 10.6))
    p.line(GOLD[0], 1.8, (10.6, 3.4), (3.4, 10.6))
    p.box(GOLD[2], 2, 2, 10, 1)
    p.box(GOLD[2], 2, 2, 1, 10)


def tubes(p):
    # Two bores, a torpedo coming out of each.
    for y in (2, 8):
        p.box(INK, 1, y, 4, 4)
        p.box(STEEL[1], 3, y, 6, 4)
        p.box(STEEL[2], 3, y, 6, 2)
        p.pie(GOLD[1], 9, y + 2, 4, 270, 450, 2)


def bench(p):
    # A wrench.
    p.line(STEEL[1], 3, (3, 11), (8, 6))
    p.line(WHITE, 1.6, (2.7, 10.7), (7.7, 5.7))
    p.disc(WHITE, 9.4, 4.6, 3.4)
    p.poly(ROOM[1], (9, 5), (10.6, 0.6), (13, 0.6), (13, 3.4))


def mender(p):
    # A crack in a plate, half of it a seam still hot.
    p.box(STEEL[1], 1, 2, 12, 10, 1)
    p.box(STEEL[2], 1, 2, 12, 2, 1)
    p.line(INK, 1.8, (7, 6.6), (9, 9), (11, 6.4), (13, 8.4))
    p.line(GOLD[1], 2.2, (1, 7.4), (3, 5.6), (5, 9), (7, 6.8))
    p.disc(GOLD[2], 7, 6.8, 2.6)
    p.disc("#ffffff", 7, 6.8, 1.4)


def cross(p):
    p.box(WHITE, 1, 1, 12, 12, 1)
    p.box(RED[1], 5, 2, 4, 10)
    p.box(RED[1], 2, 5, 10, 4)


def sonar(p):
    p.disc(INK, 7, 7, 6)
    p.ring(GREEN[1], 7, 7, 6, 1)
    p.pie(GREEN[2], 7, 7, 5, 270, 335)
    if p.fine:
        p.ring(GREEN[1], 7, 7, 3, 0.6)
    p.box(GOLD[2], 3, 8, 2, 2, 1 if p.fine else 0)
    p.box(WHITE, 6, 6, 2, 2, 1 if p.fine else 0)


def bay(p):
    # A Pike let down out of a dark well.
    p.box(INK, 1, 2, 12, 11)
    p.box(GOLD[2], 1, 1, 12, 1)
    p.box(STEEL[1], 4, 2, 1, 4)
    p.box(STEEL[1], 9, 2, 1, 4)
    sub(p, 1.6, 3.6, 0.78)


def silent(p):
    # No sound: what makes it, crossed out.
    p.poly(WHITE, (1.6, 5), (3.6, 5), (7, 1.8), (7, 12.2), (3.6, 9), (1.6, 9))
    if p.fine:
        p.line(GOLD[1], 1.3, (8.9, 5), (12, 9))
        p.line(GOLD[1], 1.3, (12, 5), (8.9, 9))
    else:
        for k in range(5):
            p.box(GOLD[2], 8 + k, 5 + k, 1, 1)
            p.box(GOLD[2], 8 + k, 9 - k, 1, 1)


def decoys(p):
    # A thing that calls, to both sides.
    p.disc(WHITE, 7, 7, 1.9)
    if p.fine:
        for r in (3.9, 6.2):
            p.arc(GOLD[2], 7, 7, r, -48, 48, 1.2)
            p.arc(GOLD[2], 7, 7, r, 132, 228, 1.2)
        return
    for x, y, high in ((3, 5, 4), (4, 4, 1), (4, 9, 1), (1, 3, 8), (2, 2, 1), (2, 11, 1)):
        p.box(GOLD[2], x, y, 1, high)
        p.box(GOLD[2], 13 - x, y, 1, high)


def screws(p):
    # Two, their blades swept.
    for x, y in ((4.4, 4.6), (9.6, 9.6)):
        def tip(r, a, x=x, y=y):
            return (x + r * math.cos(a), y + r * math.sin(a))
        for k in range(3):
            a = math.tau * k / 3 - math.pi / 2
            p.poly(GOLD[1], (x, y), tip(2.4, a - 0.6), tip(3.7, a - 0.25), tip(3.7, a + 0.3), tip(2.2, a + 0.6))
            p.poly(GOLD[2], (x, y), tip(2.4, a - 0.6), tip(3.7, a - 0.25), tip(3.7, a))
        p.disc(WHITE, x, y, 1.1)


def bank(p):
    for x in (2, 6, 10):
        p.box(WHITE, x, 2, 2, 1)
        p.box(GOLD[1], x - 0.5 if p.fine else x - 1, 3, 3, 9)
        p.box(GOLD[2], x - 0.5 if p.fine else x - 1, 3, 1, 9)


def reactor(p):
    # The sign that says keep away.
    p.disc(GOLD[2], 7, 7, 5.8)
    for k in range(3):
        a = 120 * k + 90
        p.pie(INK, 7, 7, 5.2, a - 32, a + 32)
    p.disc(GOLD[2], 7, 7, 1.8)
    p.disc(INK, 7, 7, 1.1)


def lights(p):
    for y in (4, 10):
        p.poly(LEMON[2], (4, y - 1), (13, y - 3), (13, y + 2.6), (4, y + 1))
        p.disc(WHITE, 3.6, y, 2)


def arcs(p):
    p.ring(TEAL[2], 7, 7, 6, 1.2)
    bolt(p, GOLD[2], 7, 7, 1.15)


# Parts of a base: pale walls, gold trim and lit glass, as they are built.

def foundation(p):
    # A thick slab on legs.
    for x, y in ((0.4, 7), (6, 9), (11.6, 7)):
        p.box(BLUE[1], x, y, 1, 5)
        p.box(BLUE[0], x + 1, y, 1, 5)
    for x, y in ((0, 11), (5, 13), (11, 11)):
        p.box(GOLD[1], x, y, 3 if x != 5 else 4, 1)
    p.poly(GOLD[1], (0, 4), (7, 7.5), (7, 10.5), (0, 7))
    p.poly(GOLD[0], (7, 7.5), (14, 4), (14, 7), (7, 10.5))
    p.poly(CREAM[1], (7, 0.5), (14, 4), (7, 7.5), (0, 4))
    if p.fine:
        p.line(CREAM[0], 0.3, (3.5, 2.25), (10.5, 5.75))
        p.line(CREAM[0], 0.3, (10.5, 2.25), (3.5, 5.75))


def room(p):
    for x in (1, 11):
        p.box(BLUE[1], x, 10, 1, 3)
        p.box(BLUE[0], x + 1, 10, 1, 3)
        p.box(GOLD[0], x - 0.6, 13, 3.2, 1)
    p.poly(CREAM[2], (1.6, 0), (12.4, 0), (14, 2), (0, 2))
    p.box(CREAM[1], 0, 2, 14, 7)
    p.box(CREAM[0], 13, 2, 1, 7)
    p.box(GOLD[1], 0, 8, 14, 2)
    for x in (1, 7.5 if p.fine else 8):
        p.box(PANE[0], x, 3, 5, 4)
        p.box(PANE[1], x, 3, 4, 3)
        p.box(PANE[2], x, 3, 2, 1)


def passage(p):
    # A length of it, its open end toward the eye.
    p.box(CREAM[0], 1, 2, 9, 10)
    p.box(CREAM[1], 1, 2, 9, 7)
    p.box(CREAM[2], 1, 3, 9, 2)
    p.disc(CREAM[1], 1.5, 7, 1.5, 5)
    p.box(GOLD[1], 3, 2, 2, 10)
    p.disc(GOLD[0], 10, 7, 4, 7)
    p.disc(GOLD[1], 9.6, 7, 3.6, 6.6)
    p.disc(INK, 10.2, 7, 2.6, 5)


def shaft(p):
    p.box(CREAM[1], 1, 0, 12, 14, 1)
    p.box(CREAM[0], 11, 0, 2, 14)
    p.box(INK, 3, 0, 8, 14)
    p.box(GOLD[1], 4, 0, 1, 14)
    p.box(GOLD[1], 9, 0, 1, 14)
    for y in (1, 4, 7, 10, 13):
        p.box(GOLD[2], 4, y, 6, 1)


def brace(p):
    p.box(CREAM[1], 0, 0, 14, 14, 1)
    p.box(CREAM[0], 12, 1, 2, 13)
    p.box(CREAM[0], 1, 12, 13, 2)
    p.box(INK, 2, 2, 10, 10)
    p.line(GOLD[1], 2.2, (2.4, 2.4), (11.6, 11.6))
    p.line(GOLD[1], 2.2, (11.6, 2.4), (2.4, 11.6))
    p.disc(RED[1], 7, 7, 2)


def bunk(p):
    for y, tones in ((3, RED), (9, BLUE)):
        p.box(tones[0], 1, y, 12, 3)
        p.box(tones[1], 1, y, 12, 2)
        p.box(WHITE, 2, y - 1, 4, 2, 0.6)
        p.box(GOLD[0], 1, y + 3, 12, 1)
    for x in (0, 12):
        p.box(CREAM[1], x, 0, 2, 14, 0.4)


def power_cells(p):
    # A gauge that is nearly full.
    p.box(CREAM[1], 12, 5, 2, 4)
    p.box(CREAM[0], 0, 2, 13, 10, 1.4)
    p.box(CREAM[1], 0, 2, 12, 9, 1.4)
    p.box(INK, 1.5 if p.fine else 1, 3.5 if p.fine else 3, 10 if p.fine else 11, 7 if p.fine else 8)
    for x in (2, 5, 8):
        p.box(GREEN[1], x, 4, 2, 6)
        p.box(GREEN[2], x, 4, 2, 2)


def dome(p):
    p.pie(PANE[0], 7, 11, 7, 180, 360, 11)
    p.pie(PANE[1], 6.4, 11, 6, 180, 360, 10)
    p.poly(PANE[2], (2.4, 9), (3.4, 4.6), (5.6, 2.4), (4.8, 9))
    p.box(WHITE, 6.5, 0.6, 1, 10)
    p.box(WHITE, 0.6, 7, 12.8, 1)
    p.box(GOLD[1], 0, 10, 14, 2)
    p.box(CREAM[1], 1, 12, 12, 2)


def hatch(p):
    # A round door, and the wheel that opens it.
    p.disc(CREAM[0], 7, 7, 7)
    p.disc(CREAM[1], 6.7, 6.7, 6.6)
    p.disc(SLATE[0], 7, 7, 5.6)
    wide = 1.4 if p.fine else 2
    p.box(GOLD[1], 7 - wide / 2, 3, wide, 8)
    p.box(GOLD[1], 3, 7 - wide / 2, 8, wide)
    p.ring(GOLD[1], 7, 7, 4.9, 1.2 if p.fine else 1)
    p.disc(RED[1], 7, 7, 1.4)


def window(p):
    # Four panes in a frame, and a sill.
    p.box(CREAM[1], 0, 1, 14, 11, 0.6)
    p.box(PANE[0], 2, 3, 10, 7)
    p.poly(PANE[1], (2, 3), (12, 3), (2, 10))
    p.poly(PANE[2], (2, 3), (6, 3), (2, 7))
    p.box(CREAM[1], 6.5 if p.fine else 6, 2, 1 if p.fine else 2, 9)
    p.box(CREAM[1], 1, 6, 12, 1)
    p.box(GOLD[1], 0, 11, 14, 2, 0.4)


def locker(p):
    p.box(GOLD[1], 1, 12, 12, 2)
    p.box(INK, 1, 0, 12, 12)
    for x in (1, 7.5 if p.fine else 8):
        wide = 5.5 if p.fine else 5
        p.box(CREAM[1], x, 0, wide, 12)
        p.box(CREAM[2], x, 0, 1, 12)
        for y in (2, 4):
            p.box(SLATE[1], x + 1.4 if p.fine else x + 1, y, 3, 1)
    p.box(COPPER[1], 5, 7, 1, 3)
    p.box(COPPER[1], 8, 7, 1, 3)


def fabricator(p):
    # A frame, the head that hangs from it, and what it is making.
    p.box(CREAM[1], 0, 0, 14, 3, 0.8)
    p.box(CREAM[1], 0, 1, 2, 12)
    p.box(CREAM[0], 12, 1, 2, 12)
    p.box(GOLD[1], 0, 12, 14, 2, 0.6)
    p.box(SLATE[2], 5, 2, 4, 2)
    p.poly(SLATE[2], (5, 4), (9, 4), (7.6, 6), (6.4, 6))
    p.box(TEAL[2], 6, 6, 2, 2)
    p.box(COPPER[0], 4, 8, 6, 4)
    p.box(COPPER[1], 4, 8, 5, 4)
    p.box(COPPER[2], 4, 8, 6, 1)


def turbine(p):
    p.poly(CREAM[0], (6, 6), (8, 6), (9, 14), (5, 14))
    p.poly(CREAM[1], (6, 6), (7, 6), (7, 14), (5, 14))
    x, y = 7, 5.6
    for k in range(3):
        a = math.tau * k / 3 - math.pi / 2 + 0.25

        def tip(r, b, a=a):
            return (x + r * math.cos(a + b), y + r * math.sin(a + b))
        p.poly(TEAL[1], (x, y), tip(3.2, 0.62), tip(7.2, 0.1), tip(7, 0))
        p.poly(TEAL[2], (x, y), tip(7, 0), tip(3, -0.5))
    p.disc(GOLD[1], x, y, 1.8)


def base_lamp(p):
    # A lantern on a post, that lights all round.
    p.box(CREAM[1], 6, 9, 2, 4)
    p.box(GOLD[1], 3, 12, 8, 2, 0.6)
    for k in range(7):
        a = math.radians(180 + 30 * k)
        p.line(GOLD[2], 1, (7 + 5.2 * math.cos(a), 5.8 + 5.2 * math.sin(a)), (7 + 6.4 * math.cos(a), 5.8 + 5.4 * math.sin(a)))
    p.disc(GOLD[1], 7, 6, 4)
    p.disc("#fff6c8", 6.8, 5.8, 3)
    p.box(SLATE[1], 4, 9, 6, 2, 0.4)


def dock_pool(p):
    # A Pike afloat in a basin.
    p.box(CREAM[1], 0, 7, 14, 7, 1)
    p.box(CREAM[0], 1, 12, 13, 2, 0.8)
    p.box(BLUE[0], 2, 7, 10, 5)
    sub(p, 1.6, 0, 0.8)
    p.box(BLUE[1], 2, 8, 10, 4)
    p.box(BLUE[2], 2, 8, 10, 1)
    p.box(GOLD[1], 0, 7, 2, 2)
    p.box(GOLD[1], 12, 7, 2, 2)


def heat_tap(p):
    # A vent alight, with a collar round it.
    p.poly(RED[1], (3.4, 7), (3, 4.4), (4.8, 2.4), (5.2, 3.2), (7, 0), (8.8, 3), (9.8, 2), (11, 4.8), (10.6, 7))
    p.poly(GOLD[1], (4.8, 7), (5.2, 4.8), (7, 2.4), (8.8, 4.8), (9.2, 7))
    p.box(GOLD[2], 6, 5, 2, 2)
    p.poly(SLATE[1], (3, 6), (11, 6), (14, 14), (0, 14))
    p.poly(SLATE[2], (3, 6), (6, 6), (4, 14), (0, 14))
    p.box(RED[1], 4, 6, 6, 1)
    p.box(CREAM[1], 1, 8, 12, 3, 0.8)
    p.box(GOLD[1], 6, 8, 2, 3)


def sentry(p):
    p.poly(SLATE[2], (6, 8), (8, 8), (12, 14), (9, 14), (7, 10.6), (5, 14), (2, 14))
    p.box(STEEL[2], 8, 1, 6, 2, 0.4)
    p.box(STEEL[1], 8, 5, 6, 2, 0.4)
    p.box(GOLD[0], 0, 0, 10, 8, 1.6)
    p.box(GOLD[1], 0, 0, 9, 7, 1.6)
    p.disc(INK, 4, 3.8, 2.4)
    p.disc(RED[1], 4, 3.8, 1.8)


def suit_bay(p):
    # A helmet under a robot's arm.
    p.line(GOLD[1], 1.8, (13, 13), (13, 3), (9, 1))
    p.disc(GOLD[0], 13, 3, 1.4)
    p.disc(STEEL[1], 5.5, 8, 5.4)
    p.disc(INK, 5.5, 8, 3.4)
    p.disc(PANE[1], 5.5, 8, 2.6)
    p.box(STEEL[0], 1, 12, 9, 2, 0.6)
    p.line(GOLD[2], 1.4, (9, 1), (7.4, 2.4))


# What a suit bay fits to a suit.

def headlamp(p):
    p.poly(BRIGHT[2], (7, 2), (14, 0), (14, 11), (7, 9))
    p.arc(SLATE[1], 5, 8, 5, 150, 330, 2.2)
    p.disc(GOLD[1], 5.4, 5.6, 3.4)
    p.disc(INK, 6.4, 5.6, 2.3)
    p.disc(BRIGHT[1], 6.8, 5.6, 1.6)


def echo_mask(p):
    p.pie(TEAL[0], 4, 7, 4.2, 100, 260, 6)
    p.box(TEAL[1], 3, 2, 2, 10, 1)
    for r in (3.4, 6, 8.6):
        p.arc(TEAL[2], 4, 7, r, -46, 46, 1.4)


def shoulder_gun(p):
    p.poly(SLATE[1], (3, 14), (4.6, 8), (7.4, 8), (9, 14))
    p.box(GOLD[1], 0, 2, 8, 7, 1.4)
    p.box(STEEL[1], 8, 4, 6, 2.4, 0.4)
    p.box(INK, 12.4, 3.6, 1.6, 3.2)
    p.disc(RED[1], 4, 5.4, 1.5)


def jolt_coil(p):
    p.box(STEEL[1], 6, 3, 2, 10)
    for y, w in ((11, 12), (8, 9.6), (5, 7.2)):
        p.box(COPPER[1], 7 - w / 2, y, w, 2, 1)
    p.poly(BRIGHT[1], (6.4, 0), (9.6, 0), (8, 2.4), (10.2, 2.4), (5.6, 6), (7, 3), (5, 3))


def booster(p):
    p.box(SLATE[1], 2, 1, 10, 3, 0.8)
    for x in (1, 8):
        p.box(COPPER[1], x, 0, 5, 6, 1.6)
        p.poly(STEEL[1], (x + 1, 6), (x + 4, 6), (x + 5, 9), (x, 9))
        p.poly(TEAL[2], (x + 0.4, 9), (x + 4.6, 9), (x + 2.5, 14))


def spare_lung(p):
    p.line(STEEL[1], 1.4, (6, 3), (6, 1), (11, 1), (13, 5))
    p.disc(COPPER[1], 6, 9, 5, 5)
    p.box(CREAM[1], 1, 7.4, 10, 3)
    p.box(STEEL[2], 4.6, 2.6, 3, 2)


def magnet(p):
    p.pie(RED[1], 7, 7, 7, 180, 360)
    p.box(RED[1], 0, 7, 5, 4)
    p.box(RED[1], 9, 7, 5, 4)
    p.d.ellipse(p.around(7, 7, 2.2), fill=(0, 0, 0, 0))
    p.d.rectangle((5 * DOTS, 7 * DOTS, 9 * DOTS - 1, 14 * DOTS), fill=(0, 0, 0, 0))
    p.box(STEEL[2], 0, 11, 5, 3)
    p.box(STEEL[2], 9, 11, 5, 3)


def muffler(p):
    p.box(SLATE[0], 0, 4, 14, 7, 2.6)
    for x in (2, 5, 8):
        p.box(STEEL[1], x, 3, 2, 9, 0.6)
    p.disc(CREAM[1], 11.6, 7.5, 2.4, 3.6)
    p.disc(INK, 11.6, 7.5, 1.2, 1.8)
    p.line(RED[1], 1.6, (1, 13), (13, 1))
def extractor(p):
    # A tank on splayed legs, and the bit between them.
    p.line(STEEL[1], 1.8, (5, 7), (1.2, 13))
    p.line(STEEL[0], 1.8, (9, 7), (12.8, 13))
    p.poly(COPPER[1], (5, 8), (9, 8), (7, 14))
    p.poly(COPPER[2], (5, 8), (7, 8), (7, 14))
    p.box(CREAM[0], 3, 1, 8, 7, 1)
    p.box(CREAM[1], 3, 1, 7, 7, 1)
    p.box(GOLD[1], 2, 0, 10, 2, 0.6)
    p.box(GREEN[1], 5, 3, 4, 1)
    p.box(GREEN[1], 5, 5, 4, 1)


def turret(p):
    # One long barrel over a drum on three feet.
    p.poly(SLATE[1], (6, 10), (8, 10), (13, 14), (10, 14), (7, 12), (4, 14), (1, 14))
    p.box(STEEL[1], 7, 3, 7, 2, 0.4)
    p.box(STEEL[2], 9, 2.4, 3, 1)
    p.box(CREAM[1], 1, 1, 7, 6, 1.2)
    p.box(TEAL[1], 3, 2, 3, 3, 0.6)
    p.box(GOLD[1], 4, 7, 6, 4, 0.8)
    p.box(GOLD[0], 6, 7, 2, 4)


def rig(p):
    # A pump that nods: its frame, its beam and the weight behind.
    p.line(STEEL[1], 1.8, (7, 5), (4, 12))
    p.line(STEEL[0], 1.8, (7, 5), (10, 12))
    p.line(GOLD[1], 2.4, (1.8, 6.4), (12, 2.4))
    p.box(SLATE[1], 0, 5, 4, 5, 0.6)
    p.poly(CREAM[1], (11, 0), (14, 1), (14, 5), (12, 5))
    p.line(STEEL[2], 1, (13, 5), (13, 12))
    p.box(GOLD[0], 0, 12, 14, 2)
    p.box(RED[1], 2, 12, 2, 2)
    p.box(RED[1], 6, 12, 2, 2)
    p.box(RED[1], 10, 12, 2, 2)


def keel_section(p):
    # A length of spine with its ribs' feet.
    p.poly(BLUE[0], (0, 9), (14, 5), (14, 9), (0, 13))
    p.poly(BLUE[1], (0, 8), (14, 4), (14, 6), (0, 10))
    for x in (1, 5, 9):
        y = 8 - x * 4 / 14
        p.poly(CREAM[1], (x, y), (x + 2.4, y - 0.7), (x + 2.4, y - 5), (x, y - 6))
        p.poly(CREAM[0], (x + 2.4, y - 0.7), (x + 3.4, y - 1), (x + 3.4, y - 4.6), (x + 2.4, y - 5))


def hull_ring(p):
    # A rib of her, with a flat foot.
    p.disc(STEEL[0], 7, 7, 7)
    p.disc(STEEL[1], 6.7, 6.7, 6.6)
    p.disc(SLATE[0], 7, 7, 5.2)
    p.disc((0, 0, 0, 0), 7, 7, 3.8)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        p.disc(GOLD[1], 7 + 5.9 * math.cos(a), 7 + 5.9 * math.sin(a), 1.2)


def great_drive(p):
    # Her engine, end on: a wheel of coils with a core that glows.
    p.box(SLATE[1], 1, 11, 12, 3, 0.6)
    p.disc(SLATE[0], 7, 6.6, 6.6)
    for k in range(6):
        a = math.tau * (k + 0.5) / 6
        p.disc(COPPER[1], 7 + 4.6 * math.cos(a), 6.6 + 4.6 * math.sin(a), 1.7)
    p.disc(TEAL[0], 7, 6.6, 2.8)
    p.disc(TEAL[2], 7, 6.6, 1.8)


# Not goods: signs the pages use.

def lock(p):
    # Smaller than a good: a page may have twenty.
    p.arc(STEEL[1], 7, 5.5, 3, 180, 360, 1.4 if p.fine else 1)
    p.box(STEEL[1], 4, 5, 1, 3)
    p.box(STEEL[1], 9, 5, 1, 3)
    p.box(GOLD[0], 2, 6, 10, 7, 1)
    p.box(GOLD[1], 2, 6, 10, 5, 1)
    p.box(INK, 6, 8, 2, 3, 0.6)


def suit(p, x, y, size=1.0):
    """A Gurnard from ahead, 14 by 14 units: a round glass on two thick legs."""
    def at(px, py):
        return (x + px * size, y + py * size)

    def slab(color, px, py, w, h, r=0):
        p.box(color, *at(px, py), w * size, h * size, r * size)
    for left in (3, 8):
        slab(SLATE[0], left, 9, 3, 3)
        slab(TEAL[1], left, 11, 3, 2)
        slab(SLATE[1], left - (1 if left == 3 else 0), 13, 4, 1)
    slab(STEEL[0], 0, 4, 3, 7, 1)
    slab(STEEL[0], 11, 4, 3, 7, 1)
    slab(CREAM[2], 0, 7, 3, 3)
    slab(CREAM[2], 11, 7, 3, 3)
    p.disc(GOLD[1], *at(7, 5), 5 * size)
    p.disc(PANE[0], *at(7, 5.6), 3.6 * size)
    p.disc(PANE[1], *at(7, 5.4), 3 * size)
    slab(GOLD[2], 4, 1, 5, 1)


def walker(p):
    suit(p, 0, 0)
    p.disc(PANE[2], 6, 4.6, 1.1)


def walker_plating(p):
    # Its glass behind a grille of plate.
    p.disc(GOLD[0], 7, 7, 6)
    p.disc(PANE[0], 7, 7, 5)
    p.disc(PANE[1], 6.6, 6.6, 4)
    for x in (3, 6, 9):
        p.box(STEEL[2], x, 2, 2, 10, 0.6)
    p.box(STEEL[0], 1, 6, 12, 2)


def uplink(p):
    # A dish on a float, and the cable under it.
    p.line(SLATE[1], 1.6, (7, 10), (7, 14))
    p.poly(CREAM[0], (1, 2), (12, 5), (7, 8.6))
    p.pie(CREAM[1], 6.2, 3.4, 5.6, 15, 195)
    p.line(STEEL[2], 1, (6.4, 4), (9, 0.8))
    p.disc(RED[1], 9.2, 1, 1.1)
    p.box(COPPER[1], 0, 9, 14, 3, 1.4)
    p.box(CREAM[2], 4, 9, 2, 3)
    p.box(CREAM[2], 9, 9, 2, 3)


def tick(p):
    p.line(GREEN[2], 2.8, (1.8, 7.4), (5.4, 11), (12.2, 3))


def credit(p):
    p.disc(GOLD[0], 7, 7, 7)
    p.disc(GOLD[1], 6.6, 6.6, 6)
    p.arc(GOLD[2], 6.8, 6.8, 3.6, 45, 315, 1.6)


def noise_maker(p):
    # A drum with a face each side, and rings of noise off it.
    p.box(GOLD[0], 4, 3, 6, 9, 1)
    p.box(GOLD[1], 4, 3, 5, 9, 1)
    p.box(VIOLET[1], 4, 6, 6, 3)
    p.box(GOLD[2], 5, 4, 1, 2)
    p.box(STEEL[2], 5, 1, 4, 2, 0.5)
    p.arc(TEAL[2], 7, 7.5, 6.6, 125, 235, 1.4)
    p.arc(TEAL[2], 7, 7.5, 6.6, -55, 55, 1.4)


def tnt(p):
    # Three sticks in a band, their fuse lit.
    for x, tones in ((0, 1), (4, 1), (8, 0)):
        p.box(RED[0], x, 5, 4, 9, 0.6)
        p.box(RED[tones], x, 5, 3, 9, 0.6)
        p.box(CREAM[2], x, 4, 4, 2, 0.6)
    p.box(INK, 0, 8, 12, 3)
    p.box(GOLD[1], 1, 9, 10, 1)
    p.line(SLATE[2], 1, (6, 4), (7, 1.6), (10, 1.6))
    p.disc(GOLD[2], 11.6, 2.2, 2.2)
    p.disc("#ffffff", 11.6, 2.2, 1.1)


def brimstone_gun(p):
    # A fat barrel, a drum of sulfur over it, and a slug that burns.
    p.poly(SLATE[1], (2, 8), (5, 8), (4, 14), (1, 14))
    p.box(COPPER[0], 0, 6, 11, 4, 0.8)
    p.box(COPPER[1], 0, 6, 11, 2, 0.8)
    p.box(SLATE[1], 8, 5, 3, 6)
    p.box(LEMON[0], 1, 2, 7, 4, 1.4)
    p.box(LEMON[1], 1, 2, 6, 3, 1.4)
    p.box(LEMON[2], 2, 2, 3, 1)
    p.disc(RED[1], 12.2, 8, 1.9)
    p.disc(LEMON[2], 12.2, 8, 1)


def rivets(p):
    # Two barrels, and the rivets that leave them.
    p.box(STEEL[0], 0, 4, 5, 6, 0.8)
    p.box(WHITE, 0, 4, 4, 5, 0.8)
    for y in (3, 9):
        p.box(STEEL[2], 4, y, 5, 2)
        p.box(GOLD[2], 11, y, 3, 2)


def warhead(p):
    # A torpedo's nose, full of sulfur, and the burst before it.
    p.box(WHITE, 0, 4, 5, 6)
    p.pie(LEMON[1], 5, 7, 4, 270, 450, 3)
    p.box(INK, 4, 4, 1, 6)
    for a in (-60, 0, 60):
        a = math.radians(a)
        p.line(LEMON[2], 1.4, (6 + 5 * math.cos(a), 7 + 5 * math.sin(a)), (6 + 7.4 * math.cos(a), 7 + 7.4 * math.sin(a)))


def launcher(p):
    # A box with two mouths, and a small torpedo out of one.
    p.box(CREAM[1], 0, 2, 7, 10, 1)
    p.box(CREAM[2], 0, 2, 7, 4, 1)
    p.box(GOLD[1], 1, 6, 5, 2)
    for y in (3, 9):
        p.box(INK, 6, y, 2, 3)
    p.box(WHITE, 8, 9, 3, 3)
    p.pie(RED[1], 11, 10.5, 1.8, 270, 450, 3)


ICONS = [
    scrap, kelp, silica, copper, garnet, jade, cobalt, sulfur, lumen, biogel,
    plate, wire, glass, weave, cell, alloy, core,
    medgel, flask, flare, patch, torpedo,
    ribbed_suit, plated_suit, thermal_suit, abyssal_suit,
    steel_tank, twin_tank, composite_tank, rebreather,
    fins, jet_fins, hand_lamp, arc_lamp, satchel, harness,
    cutter, heavy_cutter, bolt_gun, shock_lance, rail_spear,
    jetski, pike, grampus,
    fitting(HULL, pike_plating, True), fitting(HULL, pike_ribs, True), fitting(STORE, pike_hold, True),
    fitting(HULL, plating(1, COPPER)), fitting(HULL, plating(2, STEEL)), fitting(HULL, plating(3, BRIGHT)),
    fitting(STORE, crate), fitting(WEAPON, tubes), fitting(ROOM, bench), fitting(ROOM, cross),
    fitting(SCOPE, sonar), fitting(BAY, bay), fitting(ENGINE, silent), fitting(WEAPON, decoys),
    fitting(ENGINE, screws), fitting(POWER, bank), fitting(POWER, reactor), fitting(LIGHTS, lights), fitting(WEAPON, arcs),
    foundation, room, passage, shaft, hatch, window, brace, locker, bunk,
    fabricator, power_cells, turbine, base_lamp, dome, dock_pool, heat_tap, sentry, suit_bay,
    headlamp, echo_mask, shoulder_gun, jolt_coil, booster, spare_lung, magnet, muffler,
    noise_maker, tnt, brimstone_gun, fitting(WEAPON, rivets), fitting(WEAPON, warhead),
    marlin, bait, prime_catch,
    extractor, turret, rig, keel_section, hull_ring, great_drive,
    walker, fitting(HULL, walker_plating, True), uplink, fitting(WEAPON, launcher), fitting(ROOM, mender),
    # The first boat.
    tender,
    # Not goods: signs the pages use.
    lock, tick, credit,
]


def lit(icon):
    """The icon with its edges toward the light brighter, and those away darker."""
    w, h = icon.size
    here = icon.load()
    out = icon.copy()
    dots = out.load()

    def bare(x, y):
        return not (0 <= x < w and 0 <= y < h) or here[x, y][3] < 110
    for x in range(w):
        for y in range(h):
            r, g, b, a = here[x, y]
            toward = bare(x - 1, y) or bare(x, y - 1)
            away = bare(x + 1, y) or bare(x, y + 1)
            if a < 110 or toward == away:
                continue
            to, share = (255, 0.24) if toward else (0, 0.18)
            dots[x, y] = tuple(round(c + (to - c) * share) for c in (r, g, b)) + (a,)
    return out


def drawn(draw, side):
    """An icon `side` pixels wide, with a dark edge one pixel round it."""
    pen = Pen(side > 16)
    draw(pen)
    inner = side - 2
    icon = lit(pen.image.resize((inner, inner), Image.BOX))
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
        sheet.paste(drawn(draw, 16), (16 * place, 0))
        sheet.paste(drawn(draw, 32), (32 * place, 16))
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
