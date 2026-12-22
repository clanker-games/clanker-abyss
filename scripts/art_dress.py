"""What makes the rooms of a sub or a base lived in: `assets/dress.mesh`.

A `hang_` hangs on a wall: its back at x 0, its front to +x, its middle at
y 0 and its height as it hangs over a floor at z 0. A `nook_` stands in a
corner, 7 a side and its origin in its middle. Each comes twice, as what is in
`rooms.mesh` does. `src/craft/dress.rs` hangs them, by a list a kind of room.
"""

import math

from art_rooms import TEAL_DARK, darkened, screen
from colors import *
from mesh import Solid, TAU

EIGHTH = TAU / 16
LEAF = ["g", "h", "i"]
WARM_WOOD = ("q", (-22, -12))
WARM_LIGHT = ("r", (-14, -8))
BLUE = ("5", (36, -6))


def leaves(s, x, y, z, count, long, up, keys=LEAF, wide=0.7, turn=0.0):
    """Blades out of one place, bent over at the tip."""
    for k in range(count):
        a = turn + TAU * k / count + (k % 3) * 0.2
        c, n = math.cos(a), math.sin(a)
        reach, high = long * (0.75 + 0.25 * (k % 2)), up * (1.0 - 0.22 * (k % 3))
        mid = (x + c * reach * 0.55, y + n * reach * 0.55, z + high)
        tip = (x + c * reach, y + n * reach, z + high * 0.55)
        left, right = (mid[0] - n * wide, mid[1] + c * wide, mid[2]), (mid[0] + n * wide, mid[1] - c * wide, mid[2])
        s.flat((x, y, z), left, right, keys[k % len(keys)])
        s.flat(left, tip, right, keys[(k + 1) % len(keys)])


def shelf(s, z, wide, deep=2.4):
    s.box((deep / 2, 0, z), (deep, wide, 0.45), WARM_WOOD, top=WARM_LIGHT)
    for side in (-1, 1):
        s.prism([(0, z - 1.5), (0.4, z - 1.5), (deep - 0.3, z - 0.2), (0, z - 0.2)], side * wide * 0.4 - 0.15, side * wide * 0.4 + 0.15, IRON)


def books(s, y, z, sizes):
    """A row of spines from y on, each a width, a height and a color."""
    for wide, high, key in sizes:
        s.box((1.2, y + wide / 2, z + high / 2), (1.7, wide - 0.08, high), key, top="8")
        y += wide


def hang_books():
    s = Solid("hang_books", "Two shelves of books and a shell, 10 wide.")
    for z in (9.4, 13.4):
        shelf(s, z, 10)
    books(s, -4.6, 9.6, [(0.7, 2.4, RED), (0.6, 2.7, BLUE), (0.9, 2.5, "h"), (0.6, 2.2, HAZARD), (0.7, 2.6, BLUE), (0.8, 2.3, "2")])
    s.lathe([(9.6, 0.9, 0.9, 1.2, 2.4), (10.4, 1.1, 1.1, 1.2, 2.4), (11.4, 0.5, 0.5, 1.2, 2.4), (12.2, 0, 0, 1.2, 2.4)], 6, lambda span, _side: ["e", "w", "x"][span], axis="z")
    books(s, -1.4, 13.6, [(0.6, 2.5, "2"), (0.8, 2.2, ORANGE), (0.7, 2.7, TEAL_DARK), (0.6, 2.4, "8"), (0.8, 2.6, RED), (0.6, 2.1, "h")])
    s.box((1.2, -3.4, 14.4), (1.6, 1.8, 1.6), CREAM, top=CREAM_DARK)
    return s


def hang_jars():
    s = Solid("hang_jars", "A shelf of jars with what was caught in them, lit, 10 wide.")
    shelf(s, 10.6, 10)
    for y, key, high in ((-3.8, "6", 2.6), (-1.3, "4", 3.1), (1.2, "i", 2.4), (3.7, "6", 2.9)):
        s.lathe([(10.8, 0.95, 0.95, 1.3, y), (10.8 + high, 0.95, 0.95, 1.3, y)], 6, lambda _span, side, key=key: key, axis="z")
        s.lathe([(10.8 + high, 1.05, 1.05, 1.3, y), (11.3 + high, 1.05, 1.05, 1.3, y)], 6, IRON, axis="z", ends=(IRON, STEEL))
        s.gem((2.2, y, 11.9), (0.3, 0.35, 0.6), "2" if key != "4" else "7")
    return s


def hang_board():
    s = Solid("hang_board", "A board with notes, prints and a string between them, 10 wide.")
    s.box((0.2, 0, 12.6), (0.4, 10, 6.4), WARM_WOOD)
    s.box((0.42, 0, 12.6), (0.2, 9.3, 5.7), "c")
    for y, z, w, h, key in ((-3.3, 13.9, 1.8, 2.2, "8"), (-3.0, 11.2, 2.2, 1.6, "x"), (-0.4, 13.2, 2.4, 1.8, BLUE), (-0.2, 11.0, 1.5, 1.5, "8"), (2.8, 14.0, 1.6, 1.6, "s"), (3.0, 11.6, 2.4, 2.4, "8")):
        s.box((0.58, y, z), (0.12, w, h), key)
        s.box((0.7, y, z + h * 0.36), (0.16, 0.3, 0.3), RED)
    s.tube([(0.75, -3.3, 14.7), (0.75, -0.4, 13.9), (0.75, 3.0, 12.4)], 0.07, 3, RED)
    return s


def hang_map():
    s = Solid("hang_map", "A framed chart of the sea, 13 wide.")
    s.box((0.25, 0, 13.0), (0.5, 13, 7.4), IRON)
    y0, z0 = -6.0, 9.8
    s.box((0.5, 0, 13.0), (0.2, 12.0, 6.4), BLUE)
    for ring, (key, points) in enumerate((("5", [(0.5, 0.4), (5.0, 0.6), (7.4, 2.4), (6.2, 5.2), (2.4, 5.8), (0.6, 3.4)]), ("6", [(1.2, 1.2), (4.2, 1.4), (5.4, 2.8), (4.4, 4.6), (2.2, 4.8), (1.2, 3.0)]), ("d", [(2.0, 2.2), (3.6, 2.2), (4.0, 3.2), (3.0, 4.0), (2.2, 3.4)]))):
        s.fan([(0.62 + ring * 0.06, y0 + y, z0 + z) for y, z in points], key)
    for y, z in ((3.0, 3.0), (8.6, 4.4), (10.0, 1.6)):
        s.gem((0.85, y0 + y, z0 + z), (0.2, 0.35, 0.35), RED)
    s.tube([(0.8, y0 + 3.0, z0 + 3.0), (0.8, y0 + 6.4, z0 + 4.6), (0.8, y0 + 8.6, z0 + 4.4)], 0.06, 3, "8")
    return s


def hang_screen():
    s = Solid("hang_screen", "Two screens on an arm, 9 wide.")
    s.box((0.5, 0, 12.4), (1.0, 2.0, 2.0), IRON)
    s.box((1.5, -2.2, 13.0), (0.9, 4.4, 4.2), IRON)
    screen(s, 2.0, -2.2, 11.2, 3.8, 3.6)
    s.box((1.5, 2.3, 12.4), (0.9, 3.8, 3.4), IRON)
    screen(s, 2.0, 2.3, 11.0, 3.2, 2.8, HAZARD)
    s.box((1.3, 0, 9.9), (0.8, 6.0, 0.7), STEEL)
    for k in range(5):
        s.box((1.8, -2.2 + k * 1.1, 9.9), (0.3, 0.5, 0.4), [LAMP, RED, LAMP, HAZARD, LAMP][k])
    return s


def hang_tools():
    s = Solid("hang_tools", "Tools on a board, each on its peg, 11 wide.")
    s.box((0.2, 0, 12.8), (0.4, 11, 6.2), STEEL_DARK)
    s.box((0.6, 0, 9.4), (1.2, 11, 0.5), IRON)
    s.box((0.7, -4.4, 13.2), (0.4, 0.6, 3.6), WARM_WOOD)
    s.box((0.8, -4.4, 15.0), (0.8, 2.0, 0.9), STEEL_LIGHT)
    s.box((0.7, -2.0, 12.8), (0.3, 0.6, 3.4), STEEL_LIGHT)
    s.hoop((0.7, -2.0, 15.0), 0.7, 0.3, 6, STEEL_LIGHT, end=0.8, start=0.35)
    s.box((0.7, 0.0, 14.4), (0.3, 0.3, 2.4), STEEL_LIGHT)
    s.box((0.75, 0.0, 12.4), (0.6, 0.6, 1.8), RED)
    s.prism([(0.45, 11.2), (0.7, 11.2), (0.7, 15.0), (0.45, 15.0)], 1.5, 2.3, STEEL_LIGHT)
    s.box((0.75, 1.9, 10.8), (0.7, 1.1, 1.3), HAZARD)
    s.hoop((0.9, 4.1, 13.2), 1.5, 0.5, 8, ORANGE)
    s.hoop((1.2, 4.1, 13.0), 1.3, 0.4, 8, ORANGE)
    for y, key in ((-4.4, HAZARD), (-2.9, RED), (1.2, BLUE)):
        s.box((0.9, y, 10.0), (0.8, 1.1, 0.8), key)
    return s


def hang_pipes():
    s = Solid("hang_pipes", "Pipes from the floor to the ceiling with a wheel and a gauge, 8 wide, 22 high.")
    for y, r, key in ((-2.8, 0.8, STEEL), (-0.7, 0.8, OXIDE), (2.4, 1.2, STEEL_LIGHT)):
        s.tube([(1.3, y, 0), (1.3, y, 22)], r, 6, key)
        for z in (3.4, 18.4):
            s.lathe([(z, r + 0.35, r + 0.35, 1.3, y), (z + 0.8, r + 0.35, r + 0.35, 1.3, y)], 6, IRON, axis="z", ends=(IRON, IRON))
    s.tube([(1.3, -0.7, 11.0), (1.3, 2.4, 11.0)], 0.7, 5, OXIDE)
    s.hoop((3.0, 0.8, 11.0), 1.4, 0.35, 8, RED)
    s.box((2.6, 0.8, 11.0), (1.2, 2.6, 0.35), RED)
    s.lathe([(1.8, 1.1, 1.1, 2.4, 14.8), (2.8, 1.1, 1.1, 2.4, 14.8)], 8, IRON, ends=(None, "8"))
    s.box((2.9, 2.6, 15.1), (0.1, 0.8, 0.2), RED)
    return s


def hang_panel():
    s = Solid("hang_panel", "A fuse box with its lids open and its cables, 7 wide.")
    s.box((0.7, 0, 11.6), (1.4, 5.0, 6.4), STEEL, top=STEEL_LIGHT)
    s.box((1.42, 0, 11.6), (0.1, 4.2, 5.6), BLACK)
    for z in (9.8, 11.4, 13.0):
        for y, key in ((-1.4, LAMP), (-0.5, HAZARD), (0.4, LAMP), (1.3, RED if z == 11.4 else LAMP)):
            s.box((1.6, y, z), (0.35, 0.6, 1.0), IRON, top=key)
            s.box((1.8, y, z + 0.2), (0.1, 0.4, 0.3), key)
    s.prism([(1.4, 8.4), (3.2, 8.4), (3.2, 14.8), (1.4, 14.8)], -2.7, -2.5, HAZARD)
    for y, key in ((-1.2, HAZARD), (0.0, RED), (1.0, BLUE)):
        s.tube([(0.7, y, 14.8), (0.6, y * 1.3, 18), (0.5, y * 1.3 + 0.8, 22)], 0.28, 3, key)
    return s


def hang_lamp():
    s = Solid("hang_lamp", "A round lamp in a cage on the wall, 4 wide: a warm light.")
    s.lathe([(0, 1.7, 1.7, 0, 15.4), (0.7, 1.7, 1.7, 0, 15.4)], 8, IRON, ends=(None, STEEL))
    s.lathe([(0.7, 1.25, 1.25, 0, 15.4), (1.7, 1.0, 1.0, 0, 15.4), (2.1, 0, 0, 0, 15.4)], 8, lit("t"))
    for side in (-1, 1):
        s.tube([(0.6, side * 1.4, 15.4), (2.0, side * 1.1, 15.4), (2.5, 0, 15.4)], 0.13, 3, IRON)
    s.tube([(0.6, 0, 16.8), (2.0, 0, 16.5), (2.5, 0, 15.4), (2.0, 0, 14.3), (0.6, 0, 14.0)], 0.13, 3, IRON)
    return s


def hang_vent():
    s = Solid("hang_vent", "An air duct's grille under the ceiling, 9 wide.")
    s.box((1.1, 0, 19.0), (2.2, 9, 4.2), STEEL, bottom=STEEL_DARK)
    s.box((2.22, 0, 19.0), (0.1, 8.0, 3.2), BLACK)
    for k in range(4):
        s.box((2.35, 0, 17.8 + k * 0.8), (0.25, 8.0, 0.3), STEEL_LIGHT)
    s.flat((2.4, 2.4, 18.0), (2.4, 2.9, 18.0), (3.6, 2.9, 17.2), RED)
    return s


def hang_bottle():
    s = Solid("hang_bottle", "A fire bottle on its hook under its sign, 3 wide.")
    s.box((0.15, 0, 13.4), (0.3, 2.4, 2.4), RED)
    s.box((0.34, 0, 13.4), (0.1, 0.7, 1.4), "8")
    s.lathe([(6.4, 0.9, 0.9, 1.2, 0), (10.0, 0.9, 0.9, 1.2, 0), (10.9, 0.35, 0.35, 1.2, 0)], 7, RED, axis="z", ends=(BLACK, IRON))
    s.box((1.2, 0, 11.3), (0.5, 1.4, 0.6), BLACK)
    s.tube([(1.2, 0.6, 11.2), (1.6, 1.5, 9.6), (1.5, 1.2, 7.8)], 0.22, 3, BLACK)
    s.box((0.3, 0, 9.0), (0.6, 2.1, 0.5), IRON)
    return s


def hang_masks():
    s = Solid("hang_masks", "Hooks with a mask, fins and a belt, 10 wide.")
    s.box((0.25, 0, 14.0), (0.5, 10, 0.9), WARM_WOOD)
    for y in (-3.8, -1.2, 1.4, 3.8):
        s.box((0.8, y, 14.0), (0.9, 0.35, 0.35), IRON)
    s.soft_box((1.0, -3.8, 12.2), (1.1, 2.4, 1.6), BLACK, cut=0.4)
    s.box((1.6, -3.8, 12.2), (0.15, 1.8, 1.0), GLASS_LIGHT)
    for y, key in ((-1.6, HAZARD), (-0.7, HAZARD)):
        s.prism([(0.5, 9.2), (0.8, 9.2), (1.2, 13.6), (0.5, 13.6)], y - 0.42, y + 0.42, key)
    s.hoop((0.9, 1.4, 12.4), 1.3, 0.35, 8, IRON)
    s.box((1.2, 1.4, 11.1), (0.6, 1.2, 0.9), STEEL_LIGHT)
    s.prism([(0.3, 9.4), (1.1, 9.0), (1.0, 13.8), (0.4, 13.8)], 2.9, 4.7, ("5", (36, -8)))
    return s


def hang_print():
    s = Solid("hang_print", "A picture of a fish in a frame, 7 wide.")
    s.box((0.2, 0, 13.2), (0.4, 7, 5.0), WARM_WOOD)
    s.box((0.42, 0, 13.2), (0.15, 6.2, 4.2), "e")
    x = 0.55
    s.fan([(x, 2.2, 13.2), (x, 0.9, 14.4), (x, -0.8, 14.2), (x, -1.6, 13.2), (x, -0.8, 12.2), (x, 0.9, 12.0)], ORANGE)
    s.flat((x, -1.4, 13.2), (x, -2.6, 14.3), (x, -2.6, 12.1), RED)
    s.box((x, 1.3, 13.6), (0.1, 0.35, 0.35), BLACK)
    return s


def hang_reef_print():
    s = Solid("hang_reef_print", "A tall picture of the reef under the sun, 5 wide.")
    s.box((0.2, 0, 13.2), (0.4, 5, 6.6), IRON)
    s.box((0.42, 0, 14.6), (0.15, 4.2, 3.0), "6")
    s.box((0.42, 0, 11.6), (0.15, 4.2, 3.0), BLUE)
    x = 0.56
    s.lathe([(x - 0.05, 0.8, 0.8, 0.8, 14.8), (x, 0.8, 0.8, 0.8, 14.8)], 7, "t", ends=(None, "t"))
    for y, h, key in ((-1.5, 2.2, "w"), (-0.4, 1.4, "4"), (0.7, 1.9, ORANGE), (1.6, 1.1, "w")):
        s.fan([(x, y - 0.5, 10.1), (x, y + 0.5, 10.1), (x, y + 0.6, 10.1 + h * 0.8), (x, y, 10.1 + h), (x, y - 0.6, 10.1 + h * 0.7)], key)
    return s


def hang_clock():
    s = Solid("hang_clock", "A brass clock and a depth gauge side by side, 7 wide.")
    for y, r, face in ((-1.7, 1.6, "8"), (1.9, 1.3, "8")):
        s.lathe([(0, r + 0.3, r + 0.3, y, 14.6), (0.9, r + 0.3, r + 0.3, y, 14.6), (0.9, r, r, y, 14.6)], 10, HAZARD, ends=(None, face))
    s.box((1.0, -1.7, 15.1), (0.12, 0.25, 1.2), BLACK)
    s.box((1.0, -1.3, 14.6), (0.12, 0.9, 0.25), BLACK)
    s.box((1.0, 2.2, 14.9), (0.12, 0.25, 1.0), RED, lean=(0, 0.4))
    return s


def hang_fern():
    s = Solid("hang_fern", "A plant that hangs over the edge of its box, 8 wide.")
    s.box((1.3, 0, 13.0), (2.2, 6.4, 1.8), CREAM, top=WOOD)
    s.box((2.42, 0, 13.0), (0.1, 6.4, 0.5), ORANGE)
    for k, y in enumerate((-2.4, -0.9, 0.7, 2.3)):
        leaves(s, 1.4, y, 13.8, 5, 1.9, 1.7, wide=0.4, turn=k * 0.7)
        long = 2.6 + (k * 7 % 4) * 0.7
        s.flat((2.4, y - 0.3, 13.9), (2.7, y + 0.35, 13.7), (2.6, y + 0.3, 13.6 - long), LEAF[k % 3])
        s.flat((2.4, y + 0.5, 13.8), (2.7, y + 0.9, 13.6), (2.6, y + 0.6, 13.9 - long * 0.7), LEAF[(k + 1) % 3])
    return s


def hang_rack():
    s = Solid("hang_rack", "Air bottles in a rack on the wall, 9 wide, on the floor.")
    s.box((1.5, 0, 0.5), (3.0, 9, 1.0), IRON)
    for k, y in enumerate((-3.0, 0.0, 3.0)):
        s.lathe([(1.0, 1.15, 1.15, 1.5, y), (8.4, 1.15, 1.15, 1.5, y), (9.6, 0.45, 0.45, 1.5, y), (10.3, 0.45, 0.45, 1.5, y)], 7, lambda span, _side, k=k: IRON if span == 2 else ([HAZARD, CREAM, ORANGE][k]), axis="z", ends=(None, IRON))
    s.box((1.6, 0, 6.6), (3.0, 9, 0.6), STEEL)
    return s


def nook_plant():
    s = Solid("nook_plant", "A tall plant in a tub, 13 high.")
    s.lathe([(0, 1.7, 1.7), (3.0, 2.3, 2.3), (3.4, 2.3, 2.3), (3.4, 1.9, 1.9), (3.0, 1.9, 1.9)], 8, lambda span, _side: CREAM if span < 1 else ORANGE, axis="z", ends=(None, WOOD))
    for k, (x, y, z) in enumerate(((0.2, 0.1, 9.0), (-0.7, 0.5, 6.8), (0.6, -0.6, 7.4))):
        s.tube([(x * 0.4, y * 0.4, 3.0), (x, y, z)], [0.32, 0.18], 3, "g")
        leaves(s, x, y, z - 0.4, 7, 3.0, 2.4, wide=0.8, turn=k * 0.9)
    return s


def nook_palm():
    s = Solid("nook_palm", "Broad leaves in a square box, 12 high.")
    s.box((0, 0, 1.7), (4.6, 4.6, 3.4), WARM_WOOD, top=WOOD, taper=(1.08, 1.08))
    for k in range(7):
        a = TAU * k / 7
        c, n = math.cos(a), math.sin(a)
        r, h = (2.4, 11.4) if k % 2 else (3.1, 8.4)
        w = 1.2
        s.tube([(0, 0, 3.0), (c * r * 0.5, n * r * 0.5, h * 0.6)], 0.16, 3, "g")
        base, mid, tip = (c * r * 0.5, n * r * 0.5, h * 0.6), (c * r * 0.85, n * r * 0.85, h * 0.85), (c * (r + 0.5), n * (r + 0.5), h)
        s.flat(base, (mid[0] - n * w, mid[1] + c * w, mid[2]), mid, "h")
        s.flat(base, mid, (mid[0] + n * w, mid[1] - c * w, mid[2]), "g")
        s.flat((mid[0] - n * w, mid[1] + c * w, mid[2]), tip, mid, "i")
        s.flat(mid, tip, (mid[0] + n * w, mid[1] - c * w, mid[2]), "h")
    return s


def nook_tank():
    s = Solid("nook_tank", "A round tank of water with coral and two fish in it, lit, 15 high.")
    s.lathe([(0, 2.9, 2.9), (3.4, 2.9, 2.9)], 8, IRON, axis="z", ends=(None, "d"), phase=EIGHTH)
    s.lathe([(13.4, 2.9, 2.9), (15.0, 2.6, 2.6)], 8, IRON, axis="z", ends=(LAMP, STEEL), phase=EIGHTH)
    for k in range(4):
        a = TAU * k / 4 + EIGHTH
        s.box((math.cos(a) * 2.75, math.sin(a) * 2.75, 8.4), (0.35, 0.35, 10), STEEL)
    s.lathe([(3.5, 0.9, 0.9), (13.3, 0.9, 0.9)], 6, BLUE, axis="z")
    s.ball((1.2, 0.8, 4.0), (0.9, 0.9, 0.7), "w", sides=6, levels=2)
    for x, y, h, key in ((-1.4, -0.8, 7.4, "4"), (-1.7, 0.4, 6.2, "4"), (0.6, -1.7, 6.8, ORANGE)):
        s.lathe([(3.4, 0.4, 0.4, x, y), (h, 0.5, 0.5, x, y)], 5, key, axis="z", ends=(None, "x"))
    for x, y, z, key in ((1.5, -0.6, 9.4, HAZARD), (-0.4, 1.7, 11.0, "w")):
        s.gem((x, y, z), (0.35, 0.8, 0.5), key)
        s.flat((x, y - 0.7, z), (x, y - 1.3, z + 0.5), (x, y - 1.3, z - 0.5), key)
    return s


def nook_barrels():
    s = Solid("nook_barrels", "Two drums and a coil of hose on them, 8 high.")
    for x, y, key, light in ((-0.8, -1.3, BLUE, ("5", (34, 4))), (0.7, 1.6, ORANGE, HAZARD)):
        s.lathe([(0, 1.5, 1.5, x, y), (2.0, 1.6, 1.6, x, y), (2.3, 1.6, 1.6, x, y), (5.4, 1.5, 1.5, x, y)], 8, lambda span, _side, key=key, light=light: light if span == 1 else key, axis="z", ends=(None, STEEL))
    s.hoop((-0.8, -1.3, 5.9), 1.1, 0.5, 8, "h", axis="z")
    s.hoop((-0.8, -1.3, 6.5), 1.0, 0.5, 8, "i", axis="z")
    return s


def nook_crates():
    s = Solid("nook_crates", "Boxes, one on another, and a rope, 9 high.")
    for (x, y, z), size, turn, key in (((0, -0.4, 0), 4.4, 6, WARM_WOOD), ((-0.4, 0.2, 4.4), 3.2, -14, CREAM_DARK)):
        with s.at(x, y, z, rz=turn):
            s.box((0, 0, size / 2), (size, size, size), key, top=WARM_LIGHT if key is WARM_WOOD else CREAM)
            for side in (-1, 1):
                s.box((size / 2 + 0.06, side * size * 0.32, size / 2), (0.2, 0.5, size), IRON)
    s.hoop((1.5, 2.6, 0.4), 0.9, 0.5, 7, "d", axis="z")
    return s


def nook_seat():
    s = Solid("nook_seat", "A soft chair with a cushion, 8 high, its front to +x.")
    s.soft_box((0.2, 0, 2.2), (5.0, 5.6, 2.2), TEAL_DARK, cut=0.6, axis="y")
    s.soft_box((-2.0, 0, 5.2), (1.6, 5.6, 5.4), TEAL_DARK, cut=0.5, axis="y")
    for side in (-1, 1):
        s.box((0.2, side * 2.9, 3.3), (4.6, 0.9, 2.8), WARM_WOOD, top=WARM_LIGHT)
        s.box((0.2, side * 2.0, 0.6), (4.0, 0.6, 1.2), IRON)
    s.soft_box((-0.8, 0.4, 4.2), (1.2, 2.6, 2.4), ORANGE, cut=0.5)
    return s


def nook_lamp():
    s = Solid("nook_lamp", "A standing lamp by a small table with a cup, 15 high: a warm light.")
    s.lathe([(0, 1.3, 1.3, -1.4, -1.2), (0.5, 1.1, 1.1, -1.4, -1.2)], 7, IRON, axis="z", ends=(None, IRON))
    s.tube([(-1.4, -1.2, 0.4), (-1.4, -1.2, 12.6)], 0.2, 4, IRON)
    s.lathe([(11.6, 1.9, 1.9, -1.4, -1.2), (14.6, 1.1, 1.1, -1.4, -1.2)], 8, lit("t"), axis="z", ends=(lit("8"), lit("s")))
    s.lathe([(0, 0.9, 0.9, 1.1, 1.4), (4.4, 0.4, 0.4, 1.1, 1.4), (4.5, 1.8, 1.8, 1.1, 1.4), (5.0, 1.8, 1.8, 1.1, 1.4)], 8, WARM_WOOD, axis="z", ends=(None, WARM_LIGHT))
    s.lathe([(5.0, 0.45, 0.45, 1.5, 1.2), (5.9, 0.5, 0.5, 1.5, 1.2)], 6, "8", axis="z", ends=(None, WOOD))
    s.box((0.5, 2.0, 5.15), (1.2, 0.9, 0.3), RED)
    return s


MADE = [make() for make in (hang_books, hang_jars, hang_board, hang_map, hang_screen, hang_tools, hang_pipes, hang_panel, hang_lamp, hang_vent, hang_bottle, hang_masks, hang_print, hang_reef_print, hang_clock, hang_fern, hang_rack, nook_plant, nook_palm, nook_tank, nook_barrels, nook_crates, nook_seat, nook_lamp)]
SOLIDS = [one for solid in MADE for one in (solid, darkened(solid))]
