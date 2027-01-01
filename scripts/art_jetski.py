"""The JETSKI, which one diver rides astride: in `assets/jetski.mesh`.

She floats with her origin at the water's line under the rider, her nose at
+x: 27 long, 11 wide and 11 high to the grips. `src/jetski.rs` has her
measures, `SEAT` and `BARS`: change both together.
"""

import math

from colors import *
from mesh import Solid, TAU, cut_rect, section

EIGHTH = TAU / 16


def ring(x, wide, chine, keel, rail):
    """The hull across at `x`: her rail, the chine under it with the lip that
    throws the spray off, the bilge and the keel."""
    half = [(wide, rail), (wide * 0.94, chine), (wide * 0.8, chine - (chine - keel) * 0.06), (wide * 0.42, keel * 0.72 + chine * 0.28)]
    return section(x, half + [(0.0, keel)] + [(-y, z) for y, z in reversed(half)])


HULL = [
    ring(14.2, 0.9, 2.3, 1.5, 3.3),
    ring(13.0, 2.1, 1.5, 0.25, 3.16),
    ring(11.4, 3.15, 0.8, -0.85, 2.98),
    ring(9.3, 4.1, 0.25, -1.7, 2.78),
    ring(7.0, 4.75, -0.1, -2.25, 2.6),
    ring(3.6, 5.13, -0.35, -2.6, 2.42),
    ring(0.0, 5.2, -0.5, -2.7, 2.3),
    ring(-8.0, 5.1, -0.5, -2.6, 2.3),
    ring(-12.4, 4.5, -0.3, -2.0, 2.4),
]


def hood(x, wide, low, high, flat):
    """The fairing across at `x`: round shoulders and a flat top. Its sides have
    the same three slants at every `x`, so each face of it lies flat."""
    tall = high - low
    last = (wide - flat - 0.2 * tall) / 1.44
    half = [(wide, low), (wide - 0.06 * (tall * 0.64 - last), low + tall * 0.64 - last), (flat + 1.5 * last, high - last), (flat, high)]
    return section(x, half + [(-y, z) for y, z in reversed(half)])


HOOD = [
    hood(14.4, 0.8, 2.9, 3.5, 0.4),
    hood(13.1, 1.85, 2.8, 4.25, 0.8),
    hood(11.4, 2.8, 2.7, 5.05, 1.15),
    hood(9.4, 3.5, 2.55, 6.1, 1.45),
    hood(7.4, 3.95, 2.4, 7.0, 1.65),
    hood(5.7, 3.98, 2.3, 7.65, 1.65),
    hood(4.2, 3.7, 2.2, 8.0, 1.55),
    hood(2.8, 3.15, 2.15, 7.9, 1.4),
    hood(1.6, 2.5, 2.1, 7.3, 1.0),
]


def jetski():
    s = Solid("jetski", "The JETSKI's hull, its rail and the lips of her footwells. Her nose is at +x, and her line at z = 0.")

    def key(_span, side):
        if side in (0, 7):
            return CREAM
        return IRON if side in (1, 6, 8) else STEEL_DARK

    s.loft(HULL, key, (CREAM, IRON))
    # The rubber round her rail.
    rail = [(-12.6, 4.7, 2.4)] + [(ring[0][0], ring[0][1] + 0.27, ring[0][2]) for ring in HULL[-2:0:-1]] + [(14.15, 1.3, 3.27), (14.5, 0.6, 3.3)]
    s.tube(rail + [(x, -y, z) for x, y, z in reversed(rail)], 0.42, 4, BLACK, phase=EIGHTH * 2)
    s.tube([(-12.6, -4.7, 2.4), (-12.6, 4.7, 2.4)], 0.42, 4, BLACK, phase=EIGHTH * 2)
    # The lip of each footwell, that keeps a boot in.
    for side in (-1, 1):
        rows = [(4.6, 5.1, 2.5), (4.0, 5.16, 3.2), (2.8, 5.2, 3.7), (-9.3, 5.02, 3.42), (-10.6, 4.8, 3.05), (-11.4, 4.66, 2.5)]
        s.loft([[(x, side * (y - 0.75), 2.28), (x, side * (y - 0.65), z - 0.1), (x, side * (y - 0.35), z), (x, side * y, z - 0.3), (x, side * (y + 0.04), 2.28)] for x, y, z in rows], CREAM)
    return s


def jetski_2():
    s = Solid("jetski_2", "What the JETSKI carries, drawn where `jetski` is: the saddle, the mats, the screen, two lamps, the step, the grab rail and the jet.")
    # The footwells' mats, with ridges along them.
    for side in (-1, 1):
        mat = [(4.6, 2.0), (4.6, 2.5), (4.05, 2.36), (3.7, 2.56), (3.3, 2.36), (2.9, 2.56), (2.0, 2.36), (2.0, 2.0)]
        s.prism([(side * y, z) for y, z in mat], -10.1, 3.3, lambda _span, k: BLACK if k in (1, 3, 5) else RUBBER, axis="x")
    # The seat: a long saddle, a step behind the rider up to a friend's place.
    saddle = [(2.6, 0.9, 6.6), (1.3, 1.5, 6.25), (-0.6, 1.85, 5.85), (-3.2, 2.0, 5.7), (-5.5, 2.0, 5.95), (-6.3, 1.96, 6.45), (-9.2, 1.7, 6.5), (-10.6, 1.0, 5.6)]
    rows = []
    for x, w, z in saddle:
        half = [(w * 0.94, z - 1.5), (w, z - 0.62), (w * 0.84, z - 0.16), (w * 0.45, z)]
        rows.append(section(x, half + [(-y, v) for y, v in reversed(half)]))
    s.loft(rows, lambda span, side: BLACK if side in (0, 6) or span == 4 else RUBBER, closed=False)
    # Astern: a step to climb on by, a grab rail and the jet.
    s.soft_box((-11.4, 0, 2.7), (2.4, 7.0, 0.7), STEEL, cut=0.5, axis="z", ends=(None, RUBBER))
    s.tube([(-9.6, 2.3, 3.0), (-10.9, 2.3, 5.1), (-11.0, 1.7, 5.6), (-11.0, -1.7, 5.6), (-10.9, -2.3, 5.1), (-9.6, -2.3, 3.0)], 0.32, 4, HAZARD)
    with s.at(-12.6, 0, -0.5):
        s.lathe([(1.4, 1.7, 1.2), (-0.5, 1.55, 1.25), (-0.8, 1.35, 1.1), (-2.2, 1.05, 1.0), (-2.1, 0.78, 0.74), (-1.0, 0.7, 0.66)], 8, lambda span, _side: STEEL_DARK if span < 2 else (STEEL_LIGHT if span == 2 else IRON), ends=(False, BLACK), phase=EIGHTH)
    # The screen before the bars, bent round them, with a rim along its top.
    low = [(4.4, 2.6, 6.6), (6.0, 2.45, 6.84), (7.3, 1.6, 6.98)]
    top = [(3.6, 2.1, 9.15), (4.25, 1.75, 9.55), (4.85, 1.15, 9.8)]
    low, top = (row + [(x, -y, z) for x, y, z in reversed(row)] for row in (low, top))
    s.loft([low, top], lambda _span, side: GLASS_LIGHT if side in (1, 2, 3) else GLASS, (False, False), closed=False)
    s.tube(top, 0.13, 3, IRON, phase=TAU / 12)
    # Two lamps low in the nose, in their dark hoods.
    for side in (-1, 1):
        with s.at(11.9, side * 1.75, 4.1, rz=side * 14):
            s.lathe([(-1.8, 0.8, 0.6), (0.9, 1.15, 0.85), (0.8, 0.95, 0.69)], 7, IRON, ends=(False, LAMP))
    return s


def jetski_paint(name, note, color):
    s = Solid(name, note)
    s.loft(HOOD, lambda span, side: color("s") if side == 3 else (color("q") if side in (0, 6) else color("r")), (color("r"), False), closed=False)
    s.fan(HOOD[-1], color("q"))
    # What the saddle stands on.
    rows = ((2.4, 2.4, 5.4), (0.0, 2.38, 4.8), (-3.2, 2.3, 4.5), (-6.0, 2.28, 4.8), (-9.0, 2.15, 5.1), (-10.4, 1.8, 4.7), (-11.0, 1.4, 3.9))
    s.loft([section(x, [(w, 2.3), (w - 0.03 * (z - 2.3), 0.92 + z * 0.6), (w - 0.16 * (z - 2.3), z), (0.16 * (z - 2.3) - w, z), (0.03 * (z - 2.3) - w, 0.92 + z * 0.6), (-w, 2.3)]) for x, w, z in rows], lambda span, side: color("q") if side in (0, 4) else color("r"), (False, color("q")), closed=False)
    # A flash along each side of the hull, a hand's breadth off it.
    for side in (0, 8):
        chine = 1 if side == 0 else 7
        out = 0.07 if side == 0 else -0.07

        def on(ring, down):
            rail, low = HULL[ring][side], HULL[ring][chine]
            x, y, z = (rail[n] + (low[n] - rail[n]) * down for n in range(3))
            return (x, y + out, z)

        edges = [(0.2, 0.5), (0.2, 0.74), (0.2, 0.92), (0.22, 0.86), (0.24, 0.8), (0.4, 0.62), (0.46, 0.5)]
        for k, ((a, b), (e, c)) in enumerate(zip(edges, edges[1:])):
            s.quad(on(k + 2, a), on(k + 2, b), on(k + 3, c), on(k + 3, e), color("r") if k < 4 else color("q"))
    return s


def jetski_bars():
    s = Solid("jetski_bars", "The JETSKI's handlebars, which turn about z where they stand, at (4, 0, 8.3): a hand holds a grip at (-1.6, 3.1, 1.2) and at (-1.6, -3.1, 1.2).")

    def level(x, long, wide, z, cut):
        return [(x + a, b, z) for a, b in cut_rect(long, wide, cut)]

    # The stem, and the console on it with its lit screen sunk in.
    s.loft([level(-0.3, 0.9, 0.75, -0.7, 0.25), level(-0.45, 0.85, 0.72, 0.3, 0.25), level(-0.8, 0.7, 0.6, 1.3, 0.2)], lambda span, _side: IRON if span == 0 else STEEL_DARK, (None, False))
    s.loft([level(-1.0, 0.45, 1.05, 1.22, 0.2), level(-1.0, 0.6, 1.2, 1.5, 0.25), level(-1.0, 0.55, 1.12, 1.95, 0.25), level(-1.0, 0.4, 0.95, 1.95, 0.15), level(-1.0, 0.38, 0.92, 1.87, 0.15)], lambda span, _side: IRON if span == 2 else BLACK, (None, SCREEN))
    for side in (-1, 1):
        s.tube([(-0.7, side * 0.4, 1.0), (-1.2, side * 2.0, 1.2), (-1.5, side * 2.7, 1.2)], 0.3, 6, STEEL, (False, False))
        # A grip, with a flange to each side of the hand.
        s.tube([(-1.42, side * 2.38, 1.2), (-1.46, side * 2.54, 1.2), (-1.47, side * 2.6, 1.2), (-1.76, side * 4.0, 1.11), (-1.78, side * 4.14, 1.1), (-1.8, side * 4.25, 1.1)], [0.58, 0.58, 0.45, 0.45, 0.52, 0.42], 6, RUBBER)
        s.tube([(-1.15, side * 1.9, 1.2), (-0.72, side * 2.3, 1.2), (-0.62, side * 3.5, 1.13), (-0.8, side * 3.9, 1.1)], 0.15, 4, HAZARD)
    return s


SOLIDS = [
    jetski(),
    jetski_2(),
    *paints("jetski_paint", "The JETSKI's hood, her saddle's sides and the flash on her hull.", jetski_paint),
    jetski_bars(),
]
