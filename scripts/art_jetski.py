"""The JETSKI, which one diver rides astride: in `assets/jetski.mesh`.

She floats with her origin at the water's line under the rider, her nose at
+x: 27 long, 11 wide and 11 high to the grips. `src/jetski.rs` has her
measures, `SEAT` and `BARS`: change both together.
"""

import math

from colors import *
from mesh import Solid, TAU, section

EIGHTH = TAU / 16


def ring(x, wide, chine, keel, rail):
    """The hull across at `x`: her rail, the chine under it and the keel."""
    return section(x, [(wide, rail), (wide * 0.94, chine), (wide * 0.42, keel * 0.7 + chine * 0.3), (0.0, keel), (-wide * 0.42, keel * 0.7 + chine * 0.3), (-wide * 0.94, chine), (-wide, rail)])


HULL = [
    ring(14.2, 0.9, 2.3, 1.5, 3.3),
    ring(11.6, 3.0, 0.9, -0.7, 3.0),
    ring(7.0, 4.7, -0.1, -2.2, 2.6),
    ring(0.0, 5.2, -0.5, -2.7, 2.3),
    ring(-8.0, 5.1, -0.5, -2.6, 2.3),
    ring(-12.4, 4.5, -0.3, -2.0, 2.4),
]


def hood(x, wide, low, high, flat):
    """The fairing across at `x`: straight sides, a cut and a flat top."""
    mid = low + (high - low) * 0.62
    return section(x, [(wide, low), (wide * 0.92, mid), (flat, high), (-flat, high), (-wide * 0.92, mid), (-wide, low)])


HOOD = [
    hood(14.4, 0.8, 2.9, 3.5, 0.4),
    hood(11.4, 2.8, 2.7, 5.0, 1.2),
    hood(7.4, 4.0, 2.4, 7.0, 1.7),
    hood(4.2, 3.7, 2.2, 8.0, 1.6),
    hood(1.6, 2.5, 2.1, 7.4, 1.3),
]


def jetski():
    s = Solid("jetski", "The JETSKI but her painted plates and her bars. Her nose is at +x, and her line at z = 0.")

    def key(_span, side):
        if side in (0, 5):
            return CREAM
        return STEEL_DARK if side in (1, 4) else IRON

    s.loft(HULL, key, (CREAM, IRON))
    # The rubber round her rail.
    for side in (-1, 1):
        rail = [(14.5, 0.9, 3.3), (11.7, 3.2, 3.0), (7.0, 5.0, 2.6), (0.0, 5.5, 2.3), (-8.0, 5.4, 2.3), (-12.6, 4.7, 2.4)]
        s.tube([(x, side * y, z) for x, y, z in rail], 0.42, 4, BLACK, phase=EIGHTH * 2)
    s.tube([(-12.6, -4.7, 2.4), (-12.6, 4.7, 2.4)], 0.42, 4, BLACK, phase=EIGHTH * 2)
    # The footwells' mats, and the lip that keeps a boot in.
    for side in (-1, 1):
        s.box((-3.4, side * 3.3, 2.25), (13.4, 2.6, 0.5), RUBBER, top=BLACK)
        s.prism([(4.6, 2.2), (3.0, 3.7), (-9.6, 3.4), (-11.4, 2.2)], side * 4.5, side * 5.2, CREAM)
    # The seat: a long saddle, a hump behind the rider for a friend's grip.
    saddle = [(2.6, 0.9, 6.6), (0.4, 1.7, 6.0), (-3.2, 2.0, 5.7), (-6.0, 2.0, 6.1), (-9.2, 1.7, 6.5), (-10.6, 1.0, 5.6)]
    s.loft([section(x, [(w, z - 1.5), (w, z - 0.45), (w * 0.62, z), (-w * 0.62, z), (-w, z - 0.45), (-w, z - 1.5)]) for x, w, z in saddle], lambda span, side: RUBBER if side in (1, 2, 3) else BLACK)
    # Astern: a step to climb on by, a grab rail and the jet.
    s.box((-11.4, 0, 2.7), (2.4, 7.0, 0.7), STEEL, top=RUBBER)
    s.tube([(-9.6, 2.3, 3.0), (-11.0, 2.3, 5.6), (-11.0, -2.3, 5.6), (-9.6, -2.3, 3.0)], 0.32, 4, HAZARD)
    with s.at(-12.6, 0, -0.5):
        s.lathe([(1.4, 1.7, 1.2), (-0.6, 1.5, 1.2), (-2.2, 1.0, 1.0)], 8, lambda span, _side: STEEL_DARK if span == 0 else STEEL_LIGHT, ends=(None, BLACK), phase=EIGHTH)
    # The screen before the bars, dark at its foot.
    s.quad((7.2, -1.9, 7.0), (7.2, 1.9, 7.0), (4.8, 1.5, 9.9), (4.8, -1.5, 9.9), GLASS_LIGHT)
    for side in (-1, 1):
        s.quad((7.2, side * 1.9, 7.0), (4.4, side * 2.6, 7.4), (3.6, side * 2.1, 9.2), (4.8, side * 1.5, 9.9), GLASS)
    # Two lamps low in the nose, on their dark brow.
    for side in (-1, 1):
        with s.at(11.9, side * 1.75, 4.1, rz=side * 14):
            s.lathe([(-1.8, 0.8, 0.6), (0.9, 1.1, 0.8)], 6, IRON, ends=(None, LAMP))
    return s


def jetski_paint(name, note, color):
    s = Solid(name, note)
    s.loft(HOOD, lambda span, side: color("s") if side == 2 else (color("r") if side in (1, 3) else color("q")), (color("r"), color("q")))
    # What the saddle stands on.
    s.loft([section(x, [(w, 2.3), (w * 0.85, z), (-w * 0.85, z), (-w, 2.3)]) for x, w, z in ((2.4, 2.4, 5.4), (-3.2, 2.3, 4.5), (-9.0, 2.2, 5.1), (-11.0, 1.5, 4.4))], lambda span, side: color("r") if span != 1 else color("q"))
    # A flash along each side of the hull, a hand's breadth off it.
    for side in (0, 6):
        chine = 1 if side == 0 else 5
        out = 0.07 if side == 0 else -0.07

        def on(ring, down):
            rail, low = HULL[ring][side], HULL[ring][chine]
            x, y, z = (rail[n] + (low[n] - rail[n]) * down for n in range(3))
            return (x, y + out, z)

        for near, far, (a, b, c, e) in ((1, 2, (0.2, 0.55, 0.92, 0.2)), (2, 3, (0.2, 0.92, 0.8, 0.24)), (3, 4, (0.24, 0.8, 0.62, 0.4)), (4, 5, (0.4, 0.62, 0.5, 0.46))):
            s.quad(on(near, a), on(near, b), on(far, c), on(far, e), color("r") if near < 3 else color("q"))
    return s


def jetski_bars():
    s = Solid("jetski_bars", "The JETSKI's handlebars, which turn about z where they stand, at (4, 0, 8.3): a hand holds a grip at (-1.6, 3.1, 1.2) and at (-1.6, -3.1, 1.2).")
    s.box((-0.3, 0, 0.3), (1.8, 1.5, 2.0), IRON, taper=(0.8, 0.8), lean=(-0.5, 0))
    s.box((-1.0, 0, 1.6), (1.2, 2.4, 0.7), BLACK, top=SCREEN, taper=(0.8, 0.9))
    for side in (-1, 1):
        s.tube([(-0.7, side * 0.4, 1.0), (-1.2, side * 2.0, 1.2), (-1.8, side * 4.0, 1.1)], 0.3, 5, STEEL)
        s.tube([(-1.45, side * 2.5, 1.2), (-1.85, side * 4.2, 1.1)], 0.48, 5, RUBBER)
        s.tube([(-0.9, side * 2.2, 1.2), (-0.6, side * 3.8, 1.1)], 0.16, 4, HAZARD)
    return s


SOLIDS = [
    jetski(),
    *paints("jetski_paint", "The JETSKI's hood, her saddle's sides and the flash on her hull.", jetski_paint),
    jetski_bars(),
]
