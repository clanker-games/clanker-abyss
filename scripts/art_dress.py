"""What makes the rooms of a sub or a base lived in: `assets/dress.mesh`.

A `hang_` hangs on a wall: its back at x 0, its front to +x, its middle at
y 0 and its height as it hangs over a floor at z 0. A `nook_` stands in a
corner, 7 a side and its origin in its middle. Each comes twice, as what is in
`rooms.mesh` does. `src/craft/dress.rs` hangs them, by a list a kind of room.
"""

import math

from art_rooms import TEAL_DARK, cap, cheek, cushion, darkened, pane, slab, torus
from colors import *
from mesh import Solid, TAU

EIGHTH = TAU / 16
LEAF = ["g", "h", "i"]
WARM_WOOD = ("q", (-22, -12))
WARM_LIGHT = ("r", (-14, -8))
BLUE = ("5", (36, -6))


# Shapes of this file's own.


def shelf(s, z, wide, deep=2.4):
    board = [(0, z - 0.22), (deep - 0.12, z - 0.22), (deep, z - 0.1), (deep, z + 0.08), (deep - 0.14, z + 0.22), (0, z + 0.22)]
    s.prism(board, -wide / 2, wide / 2, lambda _span, side: WARM_LIGHT if side in (3, 4) else WARM_WOOD, ends=(WARM_WOOD, WARM_WOOD))
    for side in (-1, 1):
        y = side * wide * 0.4
        s.prism([(0, z - 1.5), (deep - 0.3, z - 0.2), (0, z - 0.2)], y - 0.15, y + 0.15, IRON)


def books(s, y, z, sizes):
    """A row of spines from y on, each a width, a height and a color. A spine
    is round, and the taller ones have a band of their title."""
    for wide, high, key in sizes:
        a, b = y + 0.03, y + wide - 0.03
        s.prism([(0.35, a), (1.85, a), (2.06, y + wide * 0.3), (2.06, y + wide * 0.7), (1.85, b), (0.35, b)], z, z + high, key, axis="z", ends=(False, "8"))
        if high > 2.55:
            s.quad((2.1, y + wide * 0.28, z + high * 0.66), (2.1, y + wide * 0.72, z + high * 0.66), (2.1, y + wide * 0.72, z + high * 0.84), (2.1, y + wide * 0.28, z + high * 0.84), HAZARD if key not in (HAZARD, "8") else RED)
        y += wide


def rim_frame(s, x, z, wide, high, bar, deep, key, inner=None):
    """A picture's frame on the wall, its middle at y 0: a back, an eased rim
    `bar` wide, and a step in to what it frames, at `x`."""

    def ring(d, t):
        a, b = wide / 2 - d, high / 2 - d
        return [(t, -a, z - b), (t, a, z - b), (t, a, z + b), (t, -a, z + b)]

    s.loft([ring(0, 0), ring(0, deep * 0.7), ring(bar * 0.35, deep), ring(bar * 0.75, deep), ring(bar, x)], lambda span, _side: inner if inner and span == 3 else key, ends=(False, False))


def frond(s, root, a, long, up, drop, wide, keys, steps=3, curl=0.0):
    """A blade out of one place that rises by `up`, comes over and ends `drop`
    under its highest, widest a third along. One face thick."""
    edges = []
    for n in range(steps + 1):
        t = n / steps
        b = a + curl * t
        c, v = math.cos(b), math.sin(b)
        out = long * t
        rise = up * math.sin(math.pi / 2 * min(t * 1.5, 1.0)) - drop * max(t - 0.5, 0.0) ** 2 * 4
        w = wide * (0.35, 1.0, 0.72, 0.0)[round(3 * t)] if steps == 3 else wide * math.sin(math.pi * min(0.12 + t * 0.88, 1.0))
        p = (root[0] + c * out, root[1] + v * out, root[2] + rise)
        edges.append([(p[0] - v * w, p[1] + c * w, p[2]), (p[0] + v * w, p[1] - c * w, p[2])])
    for n in range(steps):
        (p, q), (u, v) = edges[n], edges[n + 1]
        key = keys[min(n, len(keys) - 1)]
        if n == steps - 1:
            s.flat(p, q, u, key)
        else:
            s.quad(p, q, v, u, key)


def broad(s, places, wide, keys):
    """A leaf with a fold down its middle, along `places` from its stalk to its
    tip, its two halves lifted a little."""
    last = len(places) - 1
    edges = []
    for n, p in enumerate(places):
        q, r = places[max(n - 1, 0)], places[min(n + 1, last)]
        dx, dy = r[0] - q[0], r[1] - q[1]
        long = math.hypot(dx, dy) or 1.0
        w = wide * (0.3, 1.0, 0.86, 0.46, 0.0)[n]
        side = (-dy / long * w, dx / long * w)
        edges.append(((p[0] + side[0], p[1] + side[1], p[2] + w * 0.35), p, (p[0] - side[0], p[1] - side[1], p[2] + w * 0.35)))
    for n in range(last):
        (a, b, c), (u, v, w) = edges[n], edges[n + 1]
        if n == last - 1:
            s.flat(a, b, v, keys[1])
            s.flat(b, c, v, keys[0])
        else:
            s.quad(a, b, v, u, keys[1])
            s.quad(b, c, w, v, keys[0])


def hang_books():
    s = Solid("hang_books", "Two shelves of books and a shell, 10 wide.")
    for z in (9.4, 13.4):
        shelf(s, z, 10)
    books(s, -4.6, 9.6, [(0.7, 2.4, RED), (0.6, 2.7, BLUE), (0.9, 2.5, "h"), (0.6, 2.2, HAZARD), (0.7, 2.6, BLUE), (0.8, 2.3, "2")])
    # A whelk: its whorls, each narrower than the last.
    s.lathe([(9.62, 0.55, 0.55, 1.2, 2.4), (10.15, 1.1, 1.1, 1.2, 2.4), (10.7, 0.7, 0.7, 1.2, 2.4), (11.05, 0.75, 0.75, 1.2, 2.4), (11.45, 0.4, 0.4, 1.2, 2.4), (12.2, 0, 0, 1.2, 2.4)], 6, lambda span, _side: ["e", "w", "x", "w", "x"][span], axis="z")
    books(s, -1.4, 13.6, [(0.6, 2.5, "2"), (0.8, 2.2, ORANGE), (0.7, 2.7, TEAL_DARK), (0.6, 2.4, "8"), (0.8, 2.6, RED), (0.6, 2.1, "h")])
    # A tin with its lid.
    cap(s, (1.2, -3.4, 14.2), (1.45, 1.65, 1.2), CREAM, taper=1.0)
    s.box((1.2, -3.4, 14.95), (1.6, 1.8, 0.5), CREAM_DARK, taper=(0.85, 0.85))
    return s


def hang_jars():
    s = Solid("hang_jars", "A shelf of jars with what was caught in them, lit, 10 wide.")
    shelf(s, 10.6, 10)
    for y, key, high in ((-3.8, "6", 2.6), (-1.3, "4", 3.1), (1.2, "i", 2.4), (3.7, "6", 2.9)):
        top = 10.8 + high
        s.lathe([(10.8, 0.8, 0.8, 1.3, y), (11.05, 0.98, 0.98, 1.3, y), (top - 0.55, 0.98, 0.98, 1.3, y), (top, 0.72, 0.72, 1.3, y)], 8, lambda span, _side, key=key: shifted(key, 0, 6) if span == 2 else key, axis="z", ends=(False, False), phase=EIGHTH)
        s.lathe([(top, 1.05, 1.05, 1.3, y), (top + 0.5, 0.95, 0.95, 1.3, y)], 8, IRON, axis="z", ends=(IRON, STEEL), phase=EIGHTH)
        # What is in it, close to the glass: a body and a tail.
        own = "2" if key != "4" else "7"
        s.gem((2.2, y, 12.0), (0.26, 0.38, 0.5), own)
        s.flat((2.26, y, 11.65), (2.26, y - 0.3, 11.15), (2.26, y + 0.3, 11.15), own)
    return s


def hang_board():
    s = Solid("hang_board", "A board with notes, prints and a string between them, 10 wide.")
    rim_frame(s, 0.42, 12.6, 10, 6.4, 0.42, 0.62, WARM_WOOD)
    s.quad((0.42, -4.6, 9.8), (0.42, 4.6, 9.8), (0.42, 4.6, 15.4), (0.42, -4.6, 15.4), "c")
    for k, (y, z, w, h, key) in enumerate(((-3.3, 13.9, 1.8, 2.2, "8"), (-3.0, 11.2, 2.2, 1.6, "x"), (-0.4, 13.2, 2.4, 1.8, BLUE), (-0.2, 11.0, 1.5, 1.5, "8"), (2.8, 14.0, 1.6, 1.6, "s"), (3.0, 11.6, 2.4, 2.4, "8"))):
        # Paper on its pin, its foot lifted off the board.
        lean = (-0.06, 0.05, 0.0, 0.08, -0.05, 0.03)[k]
        rows = [(0.5, 0.48), (-0.22, 0.5), (-0.5, 0.57)]
        s.loft([[(x, y - w / 2 + lean * f * h, z + h * f), (x, y + w / 2 + lean * f * h, z + h * f)] for f, x in rows], key, ends=(False, False), closed=False)
        s.lathe([(0.48, 0.12, 0.12, y, z + h * 0.36), (0.66, 0.24, 0.24, y, z + h * 0.36), (0.81, 0.0, 0.0, y, z + h * 0.36)], 5, RED, ends=(False, None))
    # What is on them: a fish, lines of writing, a coast and a shell.
    s.fan([(0.56, y - 3.0, z + 11.1) for y, z in ((-0.8, -0.35), (-0.3, -0.5), (0.4, -0.3), (0.8, 0.05), (0.2, 0.2), (-0.6, 0.1))], "v")
    shell = [(0.56, -0.2 + 0.42 * math.cos(TAU * k / 10), 10.9 + 0.38 * math.sin(TAU * k / 10)) for k in range(6)]
    for k in range(5):
        s.flat((0.56, -0.2, 10.55), shell[k], shell[k + 1], ORANGE if k % 2 else "w")
    s.fan([(0.57, 0.5, 13.15), (0.57, -0.1, 13.5), (0.57, -0.9, 13.1), (0.57, -0.1, 12.75)], "6")
    s.flat((0.57, -0.8, 13.1), (0.57, -1.3, 13.4), (0.57, -1.3, 12.8), "6")
    for z, long in ((12.0, 1.7), (11.6, 1.4), (11.2, 1.6)):
        s.quad((0.64, 2.1, z), (0.64, 2.1 + long, z), (0.64, 2.1 + long, z + 0.16), (0.64, 2.1, z + 0.16), STEEL_DARK)
    for z, long in ((13.9, 1.2), (13.5, 0.9)):
        s.quad((0.62, -3.95, z), (0.62, -3.95 + long, z), (0.62, -3.95 + long, z + 0.16), (0.62, -3.95, z + 0.16), STEEL_DARK)
    s.tube([(0.76, -3.3, 14.7), (0.76, -1.9, 13.95), (0.76, -0.4, 13.9), (0.76, 1.5, 12.8), (0.76, 3.0, 12.4)], 0.07, 3, RED, ends=(False, False))
    return s


def hang_map():
    s = Solid("hang_map", "A framed chart of the sea, 13 wide.")
    rim_frame(s, 0.5, 13.0, 13, 7.4, 0.5, 0.75, IRON, inner=HAZARD)
    y0, z0 = -6.0, 9.8
    s.quad((0.5, -6.0, 9.8), (0.5, 6.0, 9.8), (0.5, 6.0, 16.2), (0.5, -6.0, 16.2), BLUE)
    # The lines it is measured by.
    line = ("5", (36, 4))
    for z in (11.9, 14.1):
        s.quad((0.54, -6, z), (0.54, 6, z), (0.54, 6, z + 0.07), (0.54, -6, z + 0.07), line)
    for y in (-2.0, 2.0):
        s.quad((0.54, y, 9.8), (0.54, y + 0.07, 9.8), (0.54, y + 0.07, 16.2), (0.54, y, 16.2), line)
    # Shallows, a reef and the isle in it.
    coasts = (
        ("5", [(0.5, 1.4), (1.1, 0.5), (2.8, 0.3), (5.0, 0.6), (6.6, 1.3), (7.4, 2.5), (7.2, 4.1), (6.1, 5.3), (4.2, 5.5), (2.3, 5.9), (0.9, 5.0), (0.5, 3.3)]),
        ("6", [(1.3, 1.5), (2.6, 1.1), (4.2, 1.4), (5.2, 2.1), (5.4, 3.2), (4.5, 4.5), (3.2, 4.5), (2.1, 4.9), (1.3, 4.1), (1.0, 2.8)]),
        ("d", [(2.0, 2.3), (2.7, 1.9), (3.6, 2.2), (4.1, 2.9), (3.7, 3.7), (2.9, 4.0), (2.2, 3.4)]),
        ("h", [(2.5, 2.7), (3.1, 2.4), (3.6, 2.9), (3.1, 3.4)]),
    )
    for n, (key, points) in enumerate(coasts):
        s.fan([(0.6 + n * 0.05, y0 + y, z0 + z) for y, z in points], key)
    s.fan([(0.6, y0 + y, z0 + z) for y, z in ((9.2, 4.8), (10.2, 4.7), (11.0, 5.2), (10.6, 5.9), (9.5, 5.8))], "5")
    # A rose of the winds, four points and four.
    for turn, r, key in ((0.5, 0.62, "6"), (0, 1.0, "8")):
        rose = [(0.62 if key == "8" else 0.58, 4.7 + (r if k % 2 == 0 else r * 0.25) * math.cos(TAU * (k / 8 + turn / 4)), 11.1 + (r if k % 2 == 0 else r * 0.25) * math.sin(TAU * (k / 8 + turn / 4))) for k in range(8)]
        mid = (rose[0][0], 4.7, 11.1)
        for k in range(8):
            s.flat(mid, rose[k], rose[(k + 1) % 8], key)
    for y, z in ((3.0, 3.0), (8.6, 4.4), (7.6, 1.3)):
        s.lathe([(0.55, 0.08, 0.08, y0 + y, z0 + z), (0.85, 0.3, 0.3, y0 + y, z0 + z), (1.05, 0, 0, y0 + y, z0 + z)], 6, RED, ends=(False, None))
    s.tube([(0.84, y0 + 3.0, z0 + 3.0), (0.84, y0 + 4.9, z0 + 4.2), (0.84, y0 + 6.8, z0 + 4.7), (0.84, y0 + 8.6, z0 + 4.4)], 0.06, 3, "8", ends=(False, False))
    return s


def hang_screen():
    s = Solid("hang_screen", "Two screens on an arm, 9 wide.")
    slab(s, (0.35, 0, 12.4), (0.7, 2.0, 2.0), IRON, 0.15, axis="x", corner=0.4)
    s.tube([(0.6, -2.4, 12.6), (0.6, 2.4, 12.6)], 0.28, 5, STEEL, ends=(False, False))
    for y, z, wide, high, key, shows in ((-2.2, 13.0, 4.4, 4.2, SCREEN, "wave"), (2.3, 12.4, 3.8, 3.4, HAZARD, "bars")):
        slab(s, (1.4, y, z), (1.0, wide, high), IRON, 0.22, axis="x", corner=0.3, back=True)
        with s.at(1.94, y, z - high / 2 + 0.35):
            pane(s, wide - 0.8, high - 0.7, key, shows, frame=STEEL_DARK, rim=0.14, deep=0.1)
    # The keys under them, on a sloped desk.
    s.prism([(0.3, 9.55), (1.55, 9.55), (1.75, 9.75), (1.6, 10.25), (0.3, 10.25)], -3.0, 3.0, STEEL)
    for k in range(5):
        with s.at(1.68, -2.2 + k * 1.1, 9.95, ry=75):
            cap(s, (0, 0, 0.1), (0.42, 0.62, 0.34), [LAMP, RED, LAMP, HAZARD, LAMP][k])
    return s


def hang_tools():
    s = Solid("hang_tools", "Tools on a board, each on its peg, 11 wide.")
    slab(s, (0.2, 0, 12.65), (0.4, 11, 6.5), STEEL_DARK, 0.15, axis="x")
    s.prism([(1.0, 9.4), (0, 9.4), (0, 9.15), (1.2, 9.15), (1.2, 9.85), (1.0, 9.85)], -5.5, 5.5, IRON)
    # A hammer: its handle swells to the grip, its head has a face and a claw.
    s.lathe([(11.4, 0.24, 0.24, 0.72, -4.4), (11.8, 0.34, 0.34, 0.72, -4.4), (13.2, 0.2, 0.2, 0.72, -4.4), (15.2, 0.22, 0.22, 0.72, -4.4)], 6, WARM_WOOD, axis="z", ends=(None, False))
    s.loft([[(0.8 + x, y, z) for x, z in ((-a, 15.0 - b), (a, 15.0 - b), (a, 15.0 + b), (-a, 15.0 + b))] for y, a, b in ((-5.4, 0.36, 0.44), (-5.05, 0.36, 0.44), (-4.9, 0.28, 0.32), (-4.1, 0.3, 0.38), (-3.5, 0.24, 0.1))], STEEL_LIGHT)
    # A spanner: an open jaw on a shank.
    s.prism([(-2.2, 11.4), (-1.8, 11.4), (-1.7, 14.2), (-2.3, 14.2)], 0.58, 0.84, STEEL_LIGHT, axis="x")
    torus(s, (0.7, -2.0, 15.0), 0.66, 0.3, 8, 3, STEEL_LIGHT, start=0.36, end=1.14)
    # A driver.
    s.lathe([(11.5, 0.2, 0.2, 0.75, 0), (11.8, 0.36, 0.36, 0.75, 0), (12.9, 0.3, 0.3, 0.75, 0), (13.3, 0.16, 0.16, 0.75, 0), (15.6, 0.13, 0.13, 0.75, 0)], 6, lambda span, _side: RED if span < 3 else STEEL_LIGHT, axis="z")
    # A saw: a toothed blade and its grip.
    s.prism([(1.5, 11.4), (2.2, 11.4), (2.3, 15.0), (1.8, 15.0)], 0.5, 0.66, STEEL_LIGHT, axis="x")
    for k in range(3):
        z = 12.0 + k * 0.95
        y = 1.5 + 0.3 * (z - 11.4) / 3.6
        s.flat((0.58, y + 0.02, z), (0.58, y + 0.09, z + 0.8), (0.58, y - 0.2, z + 0.25), STEEL_LIGHT)
    slab(s, (0.7, 1.9, 10.9), (0.6, 1.1, 1.4), HAZARD, 0.2, axis="x")
    # A coil of hose, two turns.
    torus(s, (0.95, 4.1, 13.2), 1.55, 0.42, 10, 4, ORANGE)
    torus(s, (1.3, 4.1, 13.0), 1.3, 0.34, 9, 3, ORANGE)
    for y, key in ((-4.4, HAZARD), (-2.9, RED), (1.2, BLUE)):
        cap(s, (0.62, y, 9.9), (0.72, 1.1, 1.0), key, taper=0.85)
    return s


def hang_pipes():
    s = Solid("hang_pipes", "Pipes from the floor to the ceiling with a wheel and a gauge, 8 wide, 22 high.")
    for y, r, key in ((-2.8, 0.8, STEEL), (-0.7, 0.8, OXIDE), (2.4, 1.2, STEEL_LIGHT)):
        sides = 8 if r > 1 else 7
        s.tube([(1.3, y, 0), (1.3, y, 22)], r, sides, key)
        for z in (3.4, 18.4):
            s.lathe([(z, r + 0.35, r + 0.35, 1.3, y), (z + 0.8, r + 0.35, r + 0.35, 1.3, y)], sides, IRON, axis="z", ends=(IRON, IRON))
    # The cross pipe, its valve and the wheel that shuts it.
    s.tube([(1.3, -0.7, 11.0), (1.3, 2.4, 11.0)], 0.66, 6, OXIDE, ends=(False, False))
    s.lathe([(0.9, 0.95, 0.95, 0.8, 11.0), (2.1, 0.8, 0.8, 0.8, 11.0), (2.4, 0.3, 0.3, 0.8, 11.0), (3.25, 0.3, 0.3, 0.8, 11.0)], 6, IRON, ends=(False, HAZARD))
    torus(s, (3.0, 0.8, 11.0), 1.4, 0.35, 10, 3, RED)
    for turn in (0, 90):
        with s.at(3.0, 0.8, 11.0, rx=turn):
            s.box((0, 0, 0), (0.3, 2.6, 0.34), RED)
    s.lathe([(1.8, 1.1, 1.1, 2.4, 14.8), (2.9, 1.1, 1.1, 2.4, 14.8), (2.78, 0.85, 0.85, 2.4, 14.8)], 10, lambda span, _side: IRON if span == 0 else HAZARD, ends=(False, "8"))
    s.flat((2.9, 2.2, 14.5), (2.9, 2.5, 14.35), (2.9, 2.85, 15.4), RED)
    # A strap to the wall for a pair of them.
    s.box((1.05, -1.75, 7.4), (2.1, 3.9, 0.6), STEEL_DARK)
    return s


def hang_panel():
    s = Solid("hang_panel", "A fuse box with its lids open and its cables, 7 wide.")
    def ring(d, x):
        return [(x, -2.5 + d, 8.4 + d), (x, 2.5 - d, 8.4 + d), (x, 2.5 - d, 14.8 - d), (x, -2.5 + d, 14.8 - d)]

    s.loft([ring(0, 0), ring(0, 1.3), ring(0.14, 1.5), ring(0.34, 1.5), ring(0.4, 1.0)], lambda span, side: STEEL_LIGHT if side == 2 and span < 2 else STEEL, ends=(False, BLACK))
    # Three rows of fuses.
    for z in (9.8, 11.4, 13.0):
        for y, key in ((-1.4, LAMP), (-0.5, HAZARD), (0.4, LAMP), (1.3, RED if z == 11.4 else LAMP)):
            with s.at(1.3, y, z, ry=90):
                cap(s, (0, 0, 0.05), (1.1, 0.66, 0.6), IRON, taper=0.8)
            s.quad((1.72, y - 0.25, z - 0.02), (1.72, y + 0.25, z - 0.02), (1.72, y + 0.25, z + 0.42), (1.72, y - 0.25, z + 0.42), key)
    # The lid, folded at its rim, with a latch and a bolt of warning on it.
    cheek(s, [(0.9, 8.4), (3.2, 8.4), (3.2, 14.8), (0.9, 14.8)], -2.46, -2.72, HAZARD, 0.14, both=True, still=None)
    s.box((3.0, -2.38, 11.6), (0.4, 0.3, 0.9), IRON)
    s.flat((2.0, -2.38, 11.5), (2.9, -2.38, 11.8), (2.5, -2.38, 13.2), BLACK)
    s.flat((2.7, -2.38, 11.9), (1.8, -2.38, 11.6), (2.2, -2.38, 10.2), BLACK)
    for y, key in ((-1.2, HAZARD), (0.0, RED), (1.0, BLUE)):
        s.tube([(0.7, y, 14.7), (0.68, y * 1.05, 16.4), (0.6, y * 1.3 + 0.1, 18.2), (0.52, y * 1.3 + 0.7, 20.2), (0.5, y * 1.3 + 0.8, 22)], 0.27, 4, key, ends=(False, None))
    return s


def hang_lamp():
    s = Solid("hang_lamp", "A round lamp in a cage on the wall, 4 wide: a warm light.")
    s.lathe([(0, 1.7, 1.7, 0, 15.4), (0.5, 1.7, 1.7, 0, 15.4), (0.75, 1.45, 1.45, 0, 15.4)], 12, lambda span, _side: IRON if span == 0 else STEEL, ends=(False, STEEL))
    s.lathe([(0.7, 1.25, 1.25, 0, 15.4), (1.2, 1.29, 1.29, 0, 15.4), (1.75, 0.95, 0.95, 0, 15.4), (2.1, 0, 0, 0, 15.4)], 10, lit("t"), ends=(False, None))
    # The cage: four ribs over it and a hoop round it.
    for turn in (45, 135):
        with s.at(0, 0, 15.4, rx=turn):
            s.tube([(0.6, 1.45, 0), (1.5, 1.42, 0), (2.2, 0.9, 0), (2.5, 0, 0), (2.2, -0.9, 0), (1.5, -1.42, 0), (0.6, -1.45, 0)], 0.12, 3, IRON, ends=(False, False))
    torus(s, (1.5, 0, 15.4), 1.42, 0.11, 12, 3, IRON)
    return s


def hang_vent():
    s = Solid("hang_vent", "An air duct's grille under the ceiling, 9 wide.")
    def ring(d, x):
        return [(x, -4.5 + d, 16.9 + d), (x, 4.5 - d, 16.9 + d), (x, 4.5 - d, 21.1 - d), (x, -4.5 + d, 21.1 - d)]

    s.loft([ring(0, 0), ring(0, 2.1), ring(0.15, 2.3), ring(0.42, 2.3), ring(0.5, 1.5)], lambda span, side: STEEL_DARK if side == 0 and span == 0 else STEEL, ends=(False, BLACK))
    # Slats, each tipped to throw the air down.
    for k in range(5):
        z = 17.62 + k * 0.66
        s.prism([(1.8, z + 0.4), (2.38, z + 0.16), (2.44, z + 0.1), (2.44, z - 0.13), (2.32, z - 0.13)], -4.0, 4.0, STEEL_LIGHT, ends=(False, False))
    for y in (-4.25, 4.25):
        for z in (17.15, 20.85):
            s.box((2.33, y, z), (0.1, 0.18, 0.18), STEEL_DARK)
    # A ribbon in the air, to show that it blows.
    places = [(2.42, 18.0), (2.9, 17.85), (3.3, 17.45), (3.6, 17.2)]
    s.loft([[(x, 2.4 + 0.06 * n, z), (x, 2.9 - 0.06 * n, z - 0.05 * n)] for n, (x, z) in enumerate(places)], RED, ends=(False, False), closed=False)
    return s


def hang_bottle():
    s = Solid("hang_bottle", "A fire bottle on its hook under its sign, 3 wide.")
    slab(s, (0.15, 0, 13.4), (0.3, 2.4, 2.4), RED, 0.1, axis="x", corner=0.3)
    # A flame on the sign.
    s.fan([(0.34, 0, 12.6), (0.34, 0.45, 12.85), (0.34, 0.5, 13.3), (0.34, 0.1, 14.25), (0.34, -0.4, 13.5), (0.34, -0.45, 12.9)], "8")
    # The bottle, its shoulder and its neck, with a band round it.
    s.lathe([(6.4, 0.75, 0.75, 1.2, 0), (6.6, 0.9, 0.9, 1.2, 0), (8.0, 0.9, 0.9, 1.2, 0), (8.7, 0.9, 0.9, 1.2, 0), (10.0, 0.9, 0.9, 1.2, 0), (10.5, 0.68, 0.68, 1.2, 0), (10.9, 0.32, 0.32, 1.2, 0), (11.2, 0.32, 0.32, 1.2, 0)], 10, lambda span, _side: BLACK if span == 0 else "8" if span == 2 else IRON if span == 6 else RED, axis="z", ends=(BLACK, IRON))
    # The lever, the pin and the hose.
    s.prism([(-0.6, 11.15), (0.7, 11.15), (0.75, 11.35), (-0.2, 11.6), (-0.65, 11.55)], 1.0, 1.4, BLACK, axis="x")
    torus(s, (1.2, -0.75, 11.05), 0.2, 0.07, 6, 3, HAZARD)
    s.tube([(1.2, 0.3, 11.1), (1.4, 1.1, 11.0), (1.5, 1.57, 10.2), (1.5, 1.55, 9.0), (1.5, 1.2, 8.1)], 0.19, 5, BLACK, ends=(False, None))
    s.lathe([(7.3, 0.3, 0.3, 1.5, 1.15), (8.2, 0.2, 0.2, 1.5, 1.18)], 5, IRON, axis="z")
    # What holds it to the wall.
    s.box((0.3, 0, 9.0), (0.6, 2.1, 0.5), IRON)
    half = [(0.55, -1.0), (1.3, -1.02), (1.95, -0.72), (2.15, 0), (1.95, 0.72), (1.3, 1.02), (0.55, 1.0)]
    s.loft([[(x, y, 9.15) for x, y in half], [(x, y, 9.4) for x, y in half]], IRON, ends=(False, False), closed=False)
    return s


def hang_masks():
    s = Solid("hang_masks", "Hooks with a mask, fins and a belt, 10 wide.")
    slab(s, (0.25, 0, 14.0), (0.5, 10, 0.9), WARM_WOOD, 0.13, axis="x", edge=WARM_LIGHT)
    for y in (-3.8, -1.2, 1.4, 3.8):
        s.tube([(0.4, y, 13.9), (0.95, y, 13.8), (1.25, y, 14.25)], [0.16, 0.16, 0.12], 4, IRON, ends=(False, None))
    # The mask: a skirt, a rim and one pane, its strap up over the hook.
    shape = [(-1.15, 12.75), (-1.2, 12.1), (-0.85, 11.55), (-0.3, 11.5), (0, 11.85), (0.3, 11.5), (0.85, 11.55), (1.2, 12.1), (1.15, 12.75), (0.7, 13.0), (-0.7, 13.0)]
    sized = lambda f, x: [(x, -3.8 + y * f, 12.3 + (z - 12.3) * f) for y, z in shape]
    s.loft([sized(0.92, 0.45), sized(1.0, 1.25), sized(0.98, 1.62), sized(0.76, 1.67)], lambda span, _side: HAZARD if span == 1 else BLACK, ends=(False, GLASS_LIGHT))
    s.loft([[(0.7, y, z), (1.0, y, z)] for y, z in ((-4.9, 12.5), (-4.4, 13.6), (-3.8, 14.0), (-3.2, 13.6), (-2.7, 12.5))], BLACK, ends=(False, False), closed=False)
    # A pair of fins: a foot and a blade that widens.
    for y in (-1.66, -0.7):
        blade = [(0.3, 13.4), (0.36, 12.0), (0.44, 9.4), (0.3, 9.0), (-0.3, 9.0), (-0.44, 9.4), (-0.36, 12.0), (-0.3, 13.4)]
        s.loft([[(x + (13.4 - z) * -0.04, y + d, z + 0.2) for d, z in blade] for x in (0.55, 0.85)], HAZARD)
        slab(s, (0.95, y, 12.9), (0.7, 0.74, 1.2), BLACK, 0.16, axis="x")
    # The belt: a band, a weight and its buckle.
    torus(s, (0.9, 1.4, 12.4), 1.35, 0.3, 10, 4, IRON)
    with s.at(0.9, 1.4, 12.4, rx=35):
        s.box((0, 1.33, 0), (0.85, 0.66, 0.7), STEEL)
    slab(s, (1.15, 1.4, 11.1), (0.6, 1.2, 0.9), STEEL_LIGHT, 0.14, axis="x", back=True)
    # A towel over the last hook, in two folds.
    folds = [(-0.9, 0.55), (-0.3, 1.0), (0.1, 0.6), (0.5, 1.0), (0.9, 0.5)]
    s.loft([[(0.35 + (x - 0.35) * f, 3.8 + y * g, z) for y, x in folds] for z, f, g in ((13.85, 1.0, 0.55), (13.0, 1.0, 0.85), (9.9, 1.15, 1.0), (9.6, 1.15, 1.0), (9.05, 1.2, 1.0))], lambda span, _side: "8" if span == 2 else ("5", (36, -8)), ends=(False, False), closed=False)
    return s


def hang_print():
    s = Solid("hang_print", "A picture of a fish in a frame, 7 wide.")
    rim_frame(s, 0.42, 13.2, 7, 5.0, 0.42, 0.62, WARM_WOOD, inner=WARM_LIGHT)
    s.quad((0.42, -3.1, 11.1), (0.42, 3.1, 11.1), (0.42, 3.1, 15.3), (0.42, -3.1, 15.3), "e")
    x = 0.52
    # Its back is darker than its belly; fins, a gill, an eye and a forked tail.
    back = [(2.25, 13.2), (1.75, 13.8), (0.9, 14.25), (-0.1, 14.3), (-1.0, 13.9), (-1.7, 13.4), (-1.7, 13.2)]
    belly = [(2.25, 13.2), (-1.7, 13.2), (-1.7, 13.0), (-1.0, 12.6), (-0.1, 12.2), (0.9, 12.2), (1.75, 12.6)]
    s.fan([(x, y, z) for y, z in back], ORANGE)
    s.fan([(x, y, z) for y, z in belly], HAZARD)
    for points, key in (
        ([(-1.6, 13.25), (-2.7, 14.35), (-2.35, 13.2), (-2.7, 12.05), (-1.6, 13.05)], RED),
        ([(1.0, 14.2), (0.5, 14.95), (-0.9, 14.7), (-0.9, 13.9), (0.0, 14.25)], RED),
        ([(0.5, 12.25), (-0.5, 11.6), (-0.6, 12.35)], RED),
    ):
        s.fan([(x - 0.03, y, z) for y, z in points], key)
    s.fan([(x + 0.04, y, z) for y, z in ((0.55, 13.2), (-0.35, 13.5), (-0.55, 12.95), (-0.2, 12.7))], RED)
    for y in (0.3, -0.9):
        s.fan([(x + 0.03, y + 0.2, 13.35), (x + 0.03, y + 0.14, 14.0), (x + 0.03, y - 0.16, 14.0), (x + 0.03, y, 13.3)], RED)
    s.fan([(x + 0.05, 1.45 + 0.24 * math.cos(TAU * k / 7), 13.45 + 0.24 * math.sin(TAU * k / 7)) for k in range(7)], "8")
    s.fan([(x + 0.08, 1.49 + 0.13 * math.cos(TAU * k / 5), 13.45 + 0.13 * math.sin(TAU * k / 5)) for k in range(5)], BLACK)
    # Weed at its foot, and three bubbles.
    for y, h, lean in ((-2.5, 1.2, 0.2), (-2.1, 0.8, -0.15), (2.2, 0.9, -0.2), (2.6, 1.3, 0.1)):
        s.fan([(x - 0.04, y - 0.14, 11.13), (x - 0.04, y + 0.14, 11.13), (x - 0.04, y + 0.1 + lean, 11.1 + h * 0.55), (x - 0.04, y + lean * 0.4, 11.1 + h)], "h")
    for y, z, r in ((2.55, 13.7, 0.13), (2.7, 14.2, 0.17), (2.5, 14.7, 0.11)):
        s.fan([(x, y + r * math.cos(TAU * k / 6), z + r * math.sin(TAU * k / 6)) for k in range(6)], "6")
    return s


def hang_reef_print():
    s = Solid("hang_reef_print", "A tall picture of the reef under the sun, 5 wide.")
    rim_frame(s, 0.42, 13.2, 5, 6.6, 0.4, 0.57, IRON)
    # The sky, a swell for its edge, and the deep.
    swell = [(-2.1, 13.0), (-1.4, 13.25), (-0.6, 13.05), (0.2, 13.3), (1.0, 13.1), (1.6, 13.3), (2.1, 13.1)]
    s.quad((0.42, -2.1, 9.9), (0.42, 2.1, 9.9), (0.42, 2.1, 16.5), (0.42, -2.1, 16.5), "6")
    s.loft([[(0.46, y, 9.9) for y, _ in swell], [(0.46, y, z) for y, z in swell]], BLUE, ends=(False, False), closed=False)
    s.loft([[(0.49, y, 9.9) for y, _ in swell], [(0.49, y, 10.9 + (z - 13.0) * 1.2) for y, z in reversed(swell)][::-1]], ("5", (36, -14)), ends=(False, False), closed=False)
    x = 0.55
    s.fan([(0.47, 0.8 + 0.8 * math.cos(TAU * k / 12), 14.9 + 0.8 * math.sin(TAU * k / 12)) for k in range(12)], "t")
    # Rays of it in the water.
    for y, v in ((-0.1, -1.0), (0.7, 0.3), (1.4, 1.7)):
        s.quad((0.5, y, 13.0), (0.5, y + 0.3, 13.0), (0.5, v + 0.55, 11.3), (0.5, v, 11.3), ("5", (30, 6)))
    # Corals: each a stem with lobes.
    for y, h, key in ((-1.5, 2.2, "w"), (-0.4, 1.4, "4"), (0.7, 1.9, ORANGE), (1.55, 1.1, "w")):
        z, h = 10.31, h * 0.84
        s.fan([(x, y - 0.14, z), (x, y + 0.14, z), (x, y + 0.52, z + h * 0.62), (x, y + 0.46, z + h * 0.86), (x, y + 0.16, z + h * 0.78), (x, y, z + h), (x, y - 0.22, z + h * 0.88), (x, y - 0.3, z + h * 0.66), (x, y - 0.5, z + h * 0.6), (x, y - 0.46, z + h * 0.42)], key)
    for y, z, way in ((-0.9, 12.45, 1), (0.1, 12.1, 1), (-0.2, 12.6, 1)):
        s.fan([(x, y + way * 0.3, z), (x, y, z + 0.13), (x, y - way * 0.22, z), (x, y, z - 0.13)], HAZARD)
        s.flat((x, y - way * 0.15, z), (x, y - way * 0.42, z + 0.14), (x, y - way * 0.42, z - 0.14), HAZARD)
    return s


def hang_clock():
    s = Solid("hang_clock", "A brass clock and a depth gauge side by side, 7 wide.")
    for y, r in ((-1.7, 1.6), (1.9, 1.3)):
        s.lathe([(0, r + 0.3, r + 0.3, y, 14.6), (0.7, r + 0.3, r + 0.3, y, 14.6), (0.95, r + 0.1, r + 0.1, y, 14.6), (0.8, r - 0.1, r - 0.1, y, 14.6)], 16, HAZARD, ends=(False, "8"))
        # Marks round the face.
        for k in range(8):
            if r < 1.5 and k == 6:
                continue
            a = TAU * k / 8
            c, n = math.cos(a), math.sin(a)
            p = lambda f, t: (0.86, y + c * r * f - n * t, 14.6 + n * r * f + c * t)
            s.quad(p(0.7, -0.07), p(0.84, -0.07), p(0.84, 0.07), p(0.7, 0.07), BLACK)
    # Its hands taper, and one cap holds them.
    for y, a, long, t, key in ((-1.7, 90, 1.0, 0.13, BLACK), (-1.7, -10, 0.72, 0.16, BLACK), (1.9, 40, 0.95, 0.14, RED)):
        c, n = math.cos(math.radians(a)), math.sin(math.radians(a))
        p = lambda f, w: (0.94, y + c * f - n * w, 14.6 + n * f + c * w)
        s.quad(p(-0.25, 0), p(0.05, -t), p(long, 0), p(0.05, t), key)
    for y in (-1.7, 1.9):
        s.lathe([(0.9, 0.18, 0.18, y, 14.6), (1.04, 0.1, 0.1, y, 14.6)], 6, IRON, ends=(False, None))
    return s


def hang_fern():
    s = Solid("hang_fern", "A plant that hangs over the edge of its box, 8 wide.")
    slab(s, (1.3, 0, 13.0), (2.2, 6.4, 1.8), CREAM, 0.15, axis="x", back=True)
    s.quad((0.35, -3.0, 13.93), (2.1, -3.0, 13.93), (2.1, 3.0, 13.93), (0.35, 3.0, 13.93), WOOD)
    s.quad((2.47, -3.05, 12.75), (2.47, 3.05, 12.75), (2.47, 3.05, 13.25), (2.47, -3.05, 13.25), ORANGE)
    for k, y in enumerate((-2.4, -0.9, 0.7, 2.3)):
        # What stands and arches out of the soil.
        for n in range(5):
            a = TAU * n / 5 + k * 0.7
            reach = 1.72 if math.cos(a) > -0.3 else 1.25
            if abs(y) > 2 and math.sin(a) * y > 0:
                reach -= 0.5 * abs(math.sin(a))
            frond(s, (1.35, y, 13.85), a, reach, 1.75 - 0.25 * (n % 3), 1.0, 0.34, [LEAF[(k + n) % 2], LEAF[1], "i"], curl=0.5 if n % 2 else -0.4)
        # What trails over the edge, leaf by leaf down its stem.
        long = 2.95 + (k * 7 % 4) * 0.7
        for d, drop, key in ((-0.1, long, k % 3), (0.65, long * 0.7, (k + 1) % 3)):
            top = (2.35, y + d, 13.95)
            for n in range(3):
                h = drop * (0.36, 0.34, 0.3)[n]
                side = 0.36 if (n + k) % 2 else -0.36
                tip = (2.56, y + d + side * 0.3, top[2] - h)
                # Its broad half to the light, and its other under it.
                s.flat(top, (2.74, top[1] + side, top[2] - h * 0.42), tip, LEAF[key])
                s.flat(top, tip, (2.62, top[1] - side * 0.5, top[2] - h * 0.55), shifted(LEAF[key], 0, 5))
                top = tip
    return s


def hang_rack():
    s = Solid("hang_rack", "Air bottles in a rack on the wall, 9 wide, on the floor.")
    cheek(s, [(-4.5, 0), (4.5, 0), (4.5, 1.0), (-4.5, 1.0)], 0, 3.0, IRON, 0.2, axis="x")
    for k, y in enumerate((-3.0, 0.0, 3.0)):
        key = [HAZARD, CREAM, ORANGE][k]
        s.lathe([(1.0, 1.15, 1.15, 1.5, y), (4.2, 1.15, 1.15, 1.5, y), (5.0, 1.15, 1.15, 1.5, y), (8.3, 1.15, 1.15, 1.5, y), (9.1, 0.85, 0.85, 1.5, y), (9.5, 0.42, 0.42, 1.5, y), (9.8, 0.42, 0.42, 1.5, y)], 8, lambda span, _side, key=key: IRON if span == 5 else STEEL_DARK if span == 1 else key, axis="z", ends=(False, IRON), phase=0.3)
        # The valve, its knob to one side.
        s.box((1.5, y, 9.95), (0.55, 0.55, 0.7), STEEL)
        s.lathe([(y + 0.25, 0.2, 0.2, 1.5, 10.0), (y + 0.85, 0.32, 0.32, 1.5, 10.0)], 5, BLACK, axis="y", ends=(False, None))
    # The bar across them, and its catch.
    slab(s, (1.5, 0, 6.6), (3.0, 9, 0.6), STEEL, 0.18, axis="x", back=True)
    s.box((3.0, 0, 6.6), (0.14, 1.2, 0.4), HAZARD)
    return s


def nook_plant():
    s = Solid("nook_plant", "A tall plant in a tub, 13 high.")
    s.lathe([(0, 1.7, 1.7), (2.8, 2.2, 2.2), (2.95, 2.35, 2.35), (3.4, 2.35, 2.35), (3.4, 1.95, 1.95), (3.0, 1.9, 1.9)], 10, lambda span, _side: CREAM if span < 1 else ORANGE, axis="z", ends=(False, WOOD))
    for k, (x, y, z) in enumerate(((0.2, 0.1, 8.9), (-0.7, 0.5, 6.7), (0.6, -0.6, 7.3))):
        s.tube([(x * 0.4, y * 0.4, 3.0), (x * 0.5 + 0.15, y * 0.5 - 0.12, z * 0.62), (x, y, z)], [0.32, 0.24, 0.16], 4, "g", ends=(False, False))
        for n in range(7):
            a = TAU * n / 7 + k * 0.9
            frond(s, (x, y, z - 0.35 - 0.18 * (n % 2)), a, 3.3 - 0.45 * (n % 2), 2.6 - 0.5 * (n % 3), 1.5, 0.74, [LEAF[n % 2], LEAF[n % 2 + 1], "i"], curl=0.35 if n % 2 else -0.3)
    return s


def nook_palm():
    s = Solid("nook_palm", "Broad leaves in a square box, 12 high.")
    slab(s, (0, 0, 1.5), (4.4, 4.4, 3.0), WARM_WOOD, 0.1, corner=0.35)
    slab(s, (0, 0, 3.0), (4.9, 4.9, 0.8), ("q", (-20, -4)), 0.14, corner=0.45, top=WOOD, back=True)
    for k in range(9):
        young = k >= 7
        a = TAU * k / 7 if not young else TAU * (k - 7) / 2 + 0.7
        c, n = math.cos(a), math.sin(a)
        r, h = (1.3, 6.4) if young else (2.4, 11.2) if k % 2 else (2.95, 8.3)
        w = 0.7 if young else 1.15
        foot = (c * r * 0.5, n * r * 0.5, h * 0.6)
        s.tube([(c * 0.25, n * 0.25, 3.2), (c * r * 0.2, n * r * 0.2, h * 0.42), foot], [0.17, 0.15, 0.1], 3, "g", ends=(False, False))
        places = [foot, (c * r * 0.72, n * r * 0.72, h * 0.78), (c * r * 0.9, n * r * 0.9, h * 0.9), (c * (r + 0.15), n * (r + 0.15), h * 0.97), (c * (r + 0.55), n * (r + 0.55), h * 1.005)]
        broad(s, places, w, ("g", "h") if k % 2 else ("h", "i"))
    return s


def nook_tank():
    s = Solid("nook_tank", "A round tank of water with coral and two fish in it, lit, 15 high.")
    far = 2.9 * math.cos(EIGHTH) / math.cos(TAU / 24)
    s.lathe([(0, far, far), (3.0, far, far), (3.4, far * 0.93, far * 0.93)], 12, IRON, axis="z", ends=(False, "d"), phase=TAU / 24)
    s.lathe([(13.4, far, far), (14.5, far, far), (15.0, 2.3, 2.3)], 12, IRON, axis="z", ends=(LAMP, STEEL), phase=TAU / 24)
    for k in range(4):
        a = TAU * k / 4 + EIGHTH
        s.tube([(math.cos(a) * 2.7, math.sin(a) * 2.7, 3.2), (math.cos(a) * 2.7, math.sin(a) * 2.7, 13.5)], 0.22, 3, STEEL, ends=(False, False))
    s.lathe([(3.4, 0.9, 0.9), (13.4, 0.9, 0.9)], 7, BLUE, axis="z", ends=(False, False))
    # A round coral, and three that branch.
    with s.at(1.2, 0.8, 3.4):
        s.lathe([(0, 0.75, 0.75), (0.45, 0.95, 0.95), (0.95, 0.75, 0.75), (1.3, 0, 0)], 7, lambda span, side: "w" if (span + side) % 2 else "x", axis="z", ends=(False, None))
    for x, y, h, key in ((-1.4, -0.8, 7.4, "4"), (-1.7, 0.4, 6.2, "4"), (0.6, -1.7, 6.8, ORANGE)):
        mid = (x * 1.05, y * 1.05, 3.4 + (h - 3.4) * 0.5)
        s.tube([(x, y, 3.4), mid, (x * 0.96, y * 0.96, h - 0.3), (x * 0.95, y * 0.95, h)], [0.42, 0.34, 0.36, 0.2], 5, lambda span, _side, key=key: "x" if span == 2 else key, ends=(False, "x"))
        for way in (-1, 1):
            end = (mid[0] - y * 0.3 * way, mid[1] + x * 0.3 * way, mid[2] + 1.1)
            s.tube([mid, end], [0.28, 0.0], 3, key, ends=(False, None))
    for x, y, z, key, way in ((1.5, -0.6, 9.4, HAZARD, 1), (-0.4, 1.7, 11.0, "w", 1)):
        # A fish: from its nose by its deep middle to a slim stalk, a tail and a fin.
        ring = lambda d, a, b: [(x + a, y + d, z), (x, y + d, z + b), (x - a, y + d, z), (x, y + d, z - b)]
        s.loft([[(x, y + 0.85, z)], ring(0.4, 0.28, 0.45), ring(-0.2, 0.26, 0.42), ring(-0.7, 0.08, 0.12)], key)
        s.flat((x, y - 0.65, z), (x, y - 1.3, z + 0.5), (x, y - 1.1, z), key)
        s.flat((x, y - 0.65, z), (x, y - 1.1, z), (x, y - 1.3, z - 0.5), key)
        s.flat((x, y + 0.3, z + 0.4), (x, y - 0.5, z + 0.75), (x, y - 0.4, z + 0.25), shifted(key, 0, 8))
    return s


def nook_barrels():
    s = Solid("nook_barrels", "Two drums and a coil of hose on them, 8 high.")
    for x, y, key, light in ((-0.8, -1.3, BLUE, ("5", (34, 4))), (0.7, 1.6, ORANGE, HAZARD)):
        s.lathe([(0, 1.5, 1.5, x, y), (1.5, 1.5, 1.5, x, y), (1.7, 1.63, 1.63, x, y), (1.95, 1.5, 1.5, x, y), (5.4, 1.5, 1.5, x, y), (5.4, 1.33, 1.33, x, y), (5.2, 1.3, 1.3, x, y)], 10, lambda span, _side, key=key, light=light: light if span in (1, 2, 4) else key, axis="z", ends=(False, STEEL))
    # Its bung.
    s.lathe([(5.2, 0.3, 0.3, 0.9, 2.2), (5.45, 0.26, 0.26, 0.9, 2.2)], 6, IRON, axis="z", ends=(False, None))
    for z, r, key in ((5.85, 1.15, "h"), (6.55, 1.05, "i")):
        torus(s, (-0.8, -1.3, z), r, 0.45, 10, 5, key, axis="z")
    return s


def nook_crates():
    s = Solid("nook_crates", "Boxes, one on another, and a rope, 9 high.")
    for (x, y, z), size, turn, key in (((0, -0.4, 0), 4.4, 6, WARM_WOOD), ((-0.4, 0.2, 4.4), 3.2, -14, CREAM_DARK)):
        wood = key is WARM_WOOD
        with s.at(x, y, z, rz=turn):
            slab(s, (0, 0, size / 2), (size, size, size), key, 0.14, top=WARM_LIGHT if wood else CREAM)
            if wood:
                # Boards on its front and a brace across them.
                for k in range(3):
                    slab(s, (size / 2 + 0.03, 0, size * (0.19 + 0.31 * k)), (0.16, size * 0.94, size * 0.27), WARM_LIGHT, 0.06, axis="x")
                for side in (-1, 1):
                    slab(s, (size / 2 + 0.1, side * size * 0.38, size / 2), (0.24, 0.55, size * 0.98), IRON, 0.08, axis="x")
                    slab(s, (0, side * (size / 2 + 0.02), size / 2), (size * 0.9, 0.16, 0.6), IRON, 0.06, axis="y", end=side)
            else:
                # A lid, two straps over it and a plate to write on.
                slab(s, (0, 0, size - 0.25), (size + 0.16, size + 0.16, 0.5), CREAM, 0.14, back=True)
                for side in (-1, 1):
                    slab(s, (size / 2 + 0.04, side * size * 0.32, size / 2), (0.24, 0.42, size * 0.98), IRON, 0.08, axis="x")
                s.box((size / 2 + 0.02, 0, size * 0.45), (0.1, 1.1, 0.8), "8")
    # The rope, two turns and its end.
    torus(s, (1.5, 2.6, 0.34), 0.95, 0.34, 9, 4, "d", axis="z", turn=0.0)
    torus(s, (1.5, 2.6, 0.8), 0.8, 0.28, 8, 3, "e", axis="z", turn=0.0)
    return s


def nook_seat():
    s = Solid("nook_seat", "A soft chair with a cushion, 8 high, its front to +x.")
    def soft(shape, low, high, key, cut=0.3):
        cheek(s, shape, low, high, key, cut, both=True, still=None)

    # The seat and the back, each round at its front and its top.
    soft([(-2.3, 1.1), (2.3, 1.1), (2.7, 1.5), (2.7, 2.7), (2.3, 3.2), (1.6, 3.35), (-2.3, 3.3)], -2.45, 2.45, TEAL_DARK, 0.25)
    soft([(-2.8, 2.5), (-1.3, 2.5), (-1.15, 5.5), (-1.3, 7.3), (-1.75, 7.9), (-2.35, 7.9), (-2.8, 7.4)], -2.75, 2.75, TEAL_DARK, 0.3)
    for side in (-1, 1):
        # An arm, its top eased and its front round, on a runner.
        cheek(s, [(-2.1, 1.9), (2.5, 1.9), (2.5, 4.1), (2.1, 4.7), (-2.1, 4.7)], side * 2.45, side * 3.35, WARM_WOOD, 0.2, both=True, still=None)
        s.box((0.2, side * 2.9, 4.72), (4.1, 0.55, 0.14), WARM_LIGHT, taper=(0.96, 0.8))
        s.prism([(-1.8, 0), (2.2, 0), (1.9, 1.3), (-1.5, 1.3)], side * 1.7, side * 2.3, IRON)
    # The cushion, full in its middle and leaning on the back.
    with s.at(-0.75, 0.4, 4.45, ry=72):
        cushion(s, (0, 0, 0), (2.5, 2.8, 1.2), ORANGE, corner=0.45, full=0.74)
    return s


def nook_lamp():
    s = Solid("nook_lamp", "A standing lamp by a small table with a cup, 15 high: a warm light.")
    s.lathe([(0, 1.3, 1.3, -1.4, -1.2), (0.35, 1.25, 1.25, -1.4, -1.2), (0.8, 0.2, 0.2, -1.4, -1.2)], 10, IRON, axis="z", ends=(False, False))
    s.tube([(-1.4, -1.2, 0.8), (-1.4, -1.2, 12.6)], 0.2, 5, IRON, ends=(False, None))
    s.lathe([(11.6, 1.9, 1.9, -1.4, -1.2), (13.2, 1.55, 1.55, -1.4, -1.2), (14.6, 1.1, 1.1, -1.4, -1.2)], 12, lit("t"), axis="z", ends=(lit("8"), lit("s")))
    # A chain to pull.
    s.tube([(-0.6, -0.9, 11.7), (-0.6, -0.9, 10.6)], 0.05, 3, HAZARD, ends=(False, False))
    s.gem((-0.6, -0.9, 10.5), 0.15, HAZARD)
    # The table: one foot that swells, and a top with a round edge.
    s.lathe([(0, 1.0, 1.0, 1.1, 1.4), (0.7, 0.4, 0.4, 1.1, 1.4), (2.4, 0.5, 0.5, 1.1, 1.4), (4.0, 0.32, 0.32, 1.1, 1.4), (4.5, 0.9, 0.9, 1.1, 1.4)], 8, WARM_WOOD, axis="z", ends=(False, False))
    s.lathe([(4.45, 1.6, 1.6, 1.1, 1.4), (4.65, 1.8, 1.8, 1.1, 1.4), (4.9, 1.8, 1.8, 1.1, 1.4), (5.0, 1.65, 1.65, 1.1, 1.4)], 12, lambda span, _side: WARM_WOOD if span < 2 else WARM_LIGHT, axis="z", ends=(None, WARM_LIGHT))
    # A cup with its ear, and a book with its pages.
    s.lathe([(5.0, 0.36, 0.36, 1.5, 1.2), (5.25, 0.5, 0.5, 1.5, 1.2), (5.9, 0.5, 0.5, 1.5, 1.2), (5.9, 0.42, 0.42, 1.5, 1.2), (5.75, 0.4, 0.4, 1.5, 1.2)], 8, "8", axis="z", ends=(False, WOOD))
    torus(s, (1.5, 0.66, 5.5), 0.2, 0.07, 6, 3, "8", axis="x")
    with s.at(0.5, 2.0, 5.0, rz=12):
        s.box((0, 0, 0.14), (1.1, 0.84, 0.28), "8")
        s.box((0, 0, 0.32), (1.2, 0.94, 0.1), RED)
    return s


MADE = [make() for make in (hang_books, hang_jars, hang_board, hang_map, hang_screen, hang_tools, hang_pipes, hang_panel, hang_lamp, hang_vent, hang_bottle, hang_masks, hang_print, hang_reef_print, hang_clock, hang_fern, hang_rack, nook_plant, nook_palm, nook_tank, nook_barrels, nook_crates, nook_seat, nook_lamp)]
SOLIDS = [one for solid in MADE for one in (solid, darkened(solid))]
