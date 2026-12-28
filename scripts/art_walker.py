"""The GURNARD, the walking suit one diver drives: in `assets/walker.mesh`.

Its parts, each with its origin at the joint it hangs from, for a figure 24 high
that stands with its middle 13 over the ground. `src/walker.rs` has the joints,
`HIP`, `KNEE`, `SHOULDER` and the rest: change both together. A limb hangs down
from its joint along -z, and everything faces +x.
"""

import math

from colors import *
from mesh import Solid, TAU, section

EIGHTH = TAU / 16

# The hull round its driver: how high over the waist, half as deep and half as wide,
# and how far ahead its middle is.
BARREL = [
    (-0.6, 2.8, 3.4, 0.0),
    (1.2, 4.6, 5.0, 0.3),
    (4.2, 5.7, 6.1, 0.6),
    (7.6, 5.6, 6.0, 0.5),
    (10.4, 4.2, 4.8, 0.0),
    (12.0, 2.0, 2.6, -0.5),
]
SIDES = 10


def barrel(grow=0.0, rings=BARREL):
    """The rings of the hull, a corner straight to each side of ahead."""
    out = []
    for z, a, b, ahead in rings:
        ring = []
        for k in range(SIDES):
            angle = TAU * (k + 0.5) / SIDES
            ring.append((ahead + (a + grow) * math.cos(angle), (b + grow) * math.sin(angle), z))
        out.append(ring)
    return out


def ahead(side):
    """How many faces round from the one straight ahead a face of the hull is."""
    side = (side + 1) % SIDES
    return min(side, SIDES - side)


def walker():
    s = Solid("walker", "The GURNARD's hull but its paint, on its waist: the glass its driver sees out of and the frame round it.")

    def skin(span, side):
        off = ahead(side)
        if span in (1, 2, 3) and off <= 1:
            return GLASS_LIGHT if (span + side) % 2 else GLASS
        if span == 0:
            return IRON
        if span == 4 and off <= 1:
            return STEEL_DARK
        return CREAM if span < 3 else CREAM_DARK

    s.loft(barrel(), skin, ends=(BLACK, STEEL_DARK))
    # The frame round the glass: a post at each edge of it and one on each bend.
    rings = barrel(0.25)
    for corner in (SIDES - 2, SIDES - 1, 0, 1):
        s.tube([rings[k][corner] for k in (1, 2, 3, 4)], 0.42 if corner in (SIDES - 2, 1) else 0.24, 4, STEEL_DARK)
    for k in (1, 4):
        s.tube([rings[k][corner] for corner in (SIDES - 2, SIDES - 1, 0, 1)], 0.5, 4, HAZARD if k == 1 else STEEL_DARK)
    # The ring it turns on, and the skirt of its belly.
    s.lathe([(-1.6, 3.4, 3.4), (-0.4, 3.9, 3.9)], 10, IRON, axis="z", ends=(BLACK, STEEL_DARK))
    # What its arms hang from: a stub to each side with a collar.
    for side in (-1, 1):
        with s.at(0.4, side * 5.2, 7.0, rz=side * 90):
            s.lathe([(0.0, 2.3, 2.3), (2.0, 2.0, 2.0), (2.6, 1.5, 1.5)], 8, lambda span, _side: IRON if span else STEEL_DARK, ends=(False, STEEL), phase=EIGHTH)
    # What the driver sits before, dim through the glass.
    s.box((4.6, 0, 2.4), (1.2, 4.4, 0.8), BLACK, top=SCREEN)
    return s


def walker_pack():
    s = Solid("walker_pack", "What the GURNARD carries, on its waist as the hull is: two tanks, the jets under them, whose mouths are at (-8.3, 2.9, -1.7) and (-8.3, -2.9, -1.7), a hose to each arm, and the two lamps on its brow.")
    # Behind: the pack, two tanks upright on it and a jet under each.
    s.soft_box((-6.0, 0, 5.4), (4.0, 7.2, 8.6), STEEL_DARK, cut=1.0, axis="z", ends=(IRON, IRON))
    for side in (-1, 1):
        with s.at(-7.4, side * 2.9, 0):
            s.lathe([(1.6, 1.4, 1.4), (2.6, 1.8, 1.8), (8.6, 1.8, 1.8), (10.4, 0.8, 0.8)], 8, lambda span, _side: HAZARD if span == 0 else (STEEL_LIGHT if span == 1 else STEEL), axis="z", ends=(IRON, IRON), phase=EIGHTH)
        with s.at(-7.0, side * 2.9, 1.2, ry=24):
            s.lathe([(-3.2, 1.9, 1.9), (-1.0, 1.1, 1.1), (0.8, 1.3, 1.3)], 8, lambda span, _side: IRON if span else STEEL_DARK, axis="z", ends=(BLACK, IRON), phase=EIGHTH)
        # A hose from the pack round to the arm.
        s.tube([(-5.4, side * 3.4, 9.0), (-4.2, side * 5.6, 9.6), (-1.4, side * 6.6, 8.4)], 0.45, 5, RUBBER)
    # Two lamps on its brow, and a hoop to lift it by.
    for side in (-1, 1):
        with s.at(2.6, side * 4.0, 11.0, rz=side * 8, ry=8):
            s.lathe([(-1.6, 0.9, 0.9), (1.0, 1.35, 1.35)], 6, IRON, ends=(None, LAMP))
    s.tube([(-0.6, -1.6, 11.6), (-0.6, -1.2, 13.0), (-0.6, 1.2, 13.0), (-0.6, 1.6, 11.6)], 0.35, 4, HAZARD)
    return s


def walker_paint(name, note, color):
    s = Solid(name, note)
    rings = barrel(0.45)
    # The shell over its back and shoulders, a hand's breadth off the hull.
    for span in (2, 3, 4):
        for side in range(SIDES):
            off = ahead(side)
            if off <= 1 and span < 4:
                continue
            key = color("s") if span == 4 else (color("r") if off == 2 else color("q"))
            after = (side + 1) % SIDES
            s.quad(rings[span][side], rings[span][after], rings[span + 1][after], rings[span + 1][side], key)
    # Its edge, so the shell has a thickness.
    inner = barrel(0.0)
    for side in range(SIDES):
        after = (side + 1) % SIDES
        low = 4 if ahead(side) <= 1 else 2
        s.quad(inner[low][side], inner[low][after], rings[low][after], rings[low][side], color("p"))
    # The brow over the glass.
    s.loft(
        [
            [(4.6, -3.4, 10.2), (4.6, 3.4, 10.2), (3.6, 3.0, 11.4), (3.6, -3.0, 11.4)],
            [(6.8, -2.2, 9.3), (6.8, 2.2, 9.3), (6.3, 2.0, 9.9), (6.3, -2.0, 9.9)],
        ],
        color("r"),
        ends=(color("q"), color("s")),
    )
    # The chin under it.
    s.loft(
        [
            [(4.4, -3.0, 0.6), (4.4, 3.0, 0.6), (5.8, 3.4, 2.0), (5.8, -3.4, 2.0)],
            [(6.4, -1.8, 0.8), (6.4, 1.8, 0.8), (7.2, 2.0, 1.9), (7.2, -2.0, 1.9)],
        ],
        color("q"),
        ends=(color("p"), color("r")),
    )
    return s


def walker_hips():
    s = Solid("walker_hips", "The GURNARD's hips, which go with its feet while its hull turns on them. The waist is 1.6 over its origin, and a leg hangs from (0, 4.4, 0) and (0, -4.4, 0).")
    s.lathe([(-1.6, 2.0, 2.4), (-0.6, 3.0, 3.2), (1.0, 3.0, 3.2), (1.7, 2.4, 2.4)], 8, lambda span, _side: STEEL_DARK if span == 1 else IRON, axis="z", ends=(BLACK, BLACK), phase=EIGHTH)
    with s.at(0, 0, 0, rz=90):
        s.lathe([(-4.6, 1.5, 1.5), (4.6, 1.5, 1.5)], 8, IRON, ends=(STEEL_LIGHT, STEEL_LIGHT), phase=EIGHTH)
    s.box((2.6, 0, -0.2), (1.2, 2.6, 2.2), HAZARD, taper=(0.7, 0.8))
    return s


def walker_thigh():
    s = Solid("walker_thigh", "A thigh of the GURNARD, 6.2 to the knee.")
    with s.at(rz=90):
        s.lathe([(-1.5, 1.9, 1.9), (1.5, 1.9, 1.9)], 8, STEEL_DARK, ends=(STEEL, STEEL), phase=EIGHTH)
    s.loft([section_z(-0.6, 1.5, 1.3), section_z(-3.0, 1.9, 1.5, 0.3), section_z(-5.8, 1.3, 1.2)], lambda span, side: STEEL if side % 2 else STEEL_LIGHT, ends=(IRON, IRON))
    # The ram that straightens the knee, behind.
    s.tube([(-1.6, 0, -0.8), (-2.2, 0, -3.4)], 0.55, 5, IRON)
    s.tube([(-2.2, 0, -3.4), (-1.5, 0, -6.0)], 0.32, 5, STEEL_LIGHT)
    return s


def section_z(z, a, b, x=0.0):
    """A box's ring with its corners cut, level at `z`."""
    cut = min(a, b) * 0.45
    return [(x + a, -b + cut, z), (x + a, b - cut, z), (x + a - cut, b, z), (x - a + cut, b, z), (x - a, b - cut, z), (x - a, -b + cut, z), (x - a + cut, -b, z), (x + a - cut, -b, z)]


def walker_shin():
    s = Solid("walker_shin", "A shin of the GURNARD, 6.4 from the knee to the ankle, but its painted guard.")
    with s.at(rz=90):
        s.lathe([(-1.7, 1.6, 1.6), (1.7, 1.6, 1.6)], 8, IRON, ends=(HAZARD, HAZARD), phase=EIGHTH)
    s.loft([section_z(-0.8, 1.5, 1.4), section_z(-2.6, 2.0, 1.8, -0.3), section_z(-5.4, 1.4, 1.4), section_z(-6.4, 1.0, 1.1)], lambda span, side: STEEL_DARK if span != 1 else STEEL, ends=(IRON, IRON))
    s.tube([(-2.0, 0, -2.2), (-1.8, 0, -6.2)], 0.45, 5, RUBBER)
    return s


def walker_guard(name, note, color):
    s = Solid(name, note)
    # A plate down the front of the shin, with a crease.
    rows = [(-0.2, 2.0, 1.2, 1.7), (-2.6, 2.7, 1.9, 1.7), (-5.6, 1.9, 1.5, 1.2)]
    for (z0, x0, w0, b0), (z1, x1, w1, b1) in zip(rows, rows[1:]):
        for side in (-1, 1):
            s.quad((x0 + 0.5, 0, z0), (x1 + 0.5, 0, z1), (x1 - 0.5, side * w1, z1), (x0 - 0.5, side * w0, z0), color("s") if side > 0 else color("r"))
            s.quad((x0 - 0.5, side * w0, z0), (x1 - 0.5, side * w1, z1), (x1 - 1.9, side * (b1 + 0.35), z1), (x0 - 1.9, side * (b0 + 0.35), z0), color("q"))
    return s


def walker_foot():
    s = Solid("walker_foot", "A foot of the GURNARD, its sole 1.6 under the ankle: a heel and three broad toes.")
    s.lathe([(-1.0, 1.7, 1.7), (0.7, 1.0, 1.0)], 8, IRON, axis="z", ends=(None, STEEL_DARK), phase=EIGHTH)
    s.box((-0.1, 0, -1.1), (4.4, 5.2, 1.0), STEEL_DARK, bottom=BLACK, taper=(0.8, 0.8))
    for turn in (-30, 0, 30):
        with s.at(0.9, turn * 0.05, -1.1, rz=turn):
            s.loft(
                [
                    [(0.6, -1.05, -0.5), (0.6, 1.05, -0.5), (0.6, 0.85, 0.7), (0.6, -0.85, 0.7)],
                    [(2.6, -1.15, -0.5), (2.6, 1.15, -0.5), (2.4, 0.85, 0.35), (2.4, -0.85, 0.35)],
                    [(3.5, -0.8, -0.5), (3.5, 0.8, -0.5), (3.3, 0.55, -0.15), (3.3, -0.55, -0.15)],
                ],
                lambda span, side: (HAZARD if span else STEEL) if side == 2 else IRON,
                ends=(IRON, HAZARD),
            )
    s.box((-2.9, 0, -1.2), (1.8, 2.2, 0.8), IRON, taper=(0.7, 0.8), bottom=BLACK)
    return s


def walker_arm():
    s = Solid("walker_arm", "An upper arm of the GURNARD, 5.4 to the elbow, on its shoulder.")
    s.ball((0, 0, 0), 2.1, lambda span, side: STEEL_DARK if span else IRON, sides=8, levels=3)
    s.loft([section_z(-1.4, 1.2, 1.2), section_z(-3.2, 1.5, 1.4), section_z(-5.0, 1.1, 1.1)], lambda span, side: STEEL if side % 2 else STEEL_LIGHT, ends=(IRON, IRON))
    s.tube([(-1.5, 0, -1.2), (-1.7, 0, -4.6)], 0.4, 5, RUBBER)
    return s


def walker_fist():
    s = Solid("walker_fist", "The GURNARD's right forearm and its fist, 9 from the elbow to the knuckles, drawn along -z as it hangs.")
    with s.at(rz=90):
        s.lathe([(-1.5, 1.5, 1.5), (1.5, 1.5, 1.5)], 8, IRON, ends=(HAZARD, HAZARD), phase=EIGHTH)
    s.loft([section_z(-0.8, 1.4, 1.4), section_z(-2.6, 2.1, 2.0), section_z(-5.2, 2.2, 2.1), section_z(-6.0, 1.5, 1.5)], lambda span, side: (CREAM if side % 2 else CREAM_DARK) if span == 1 else STEEL_DARK, ends=(IRON, IRON))
    # The ram it strikes with, behind the arm.
    s.tube([(-2.4, 0, -1.4), (-2.4, 0, -5.4)], 0.7, 6, STEEL_LIGHT, ends=(HAZARD, IRON))
    # The hand: a palm, three fingers curled over it and a thumb.
    s.box((0.2, 0, -6.9), (3.0, 3.6, 1.8), IRON, taper=(0.9, 0.9))
    for y in (-1.3, 0.0, 1.3):
        s.loft([section_z(-6.4, 0.6, 0.55, 1.9), section_z(-8.2, 0.75, 0.6, 1.9)], STEEL, ends=(STEEL_DARK, STEEL_LIGHT))
        s.box((0.6, y, -8.5), (2.8, 1.1, 1.0), STEEL_LIGHT, taper=(0.9, 1.0)) if y == 0 else s.box((0.6, y, -8.4), (2.7, 1.1, 1.0), STEEL, taper=(0.9, 1.0))
    s.box((-1.6, 0, -7.9), (0.9, 2.4, 1.6), STEEL_DARK)
    return s


def walker_drill():
    s = Solid("walker_drill", "The GURNARD's left forearm, which holds its drill: the bit goes on at (0, 0, -6.2).")
    with s.at(rz=90):
        s.lathe([(-1.5, 1.5, 1.5), (1.5, 1.5, 1.5)], 8, IRON, ends=(HAZARD, HAZARD), phase=EIGHTH)
    s.loft([section_z(-0.8, 1.4, 1.4), section_z(-2.4, 2.1, 2.1), section_z(-4.8, 2.1, 2.1)], lambda span, side: (CREAM if side % 2 else CREAM_DARK) if span == 1 else STEEL_DARK, ends=(IRON, IRON))
    s.lathe([(-4.8, 1.9, 1.9), (-5.4, 2.3, 2.3), (-6.2, 2.1, 2.1)], 10, lambda span, side: HAZARD if (side + span) % 2 else BLACK, axis="z", ends=(IRON, IRON))
    s.tube([(-2.0, 0, -1.2), (-2.8, 0, -3.0), (-2.0, 0, -4.8)], 0.45, 5, RUBBER)
    return s


def walker_bit():
    s = Solid("walker_bit", "The GURNARD's drill bit, 5 long from its collar to its point along -z, which the game spins.")
    rings = []
    for k, (z, r) in enumerate([(0.0, 1.9), (-1.2, 1.8), (-2.4, 1.4), (-3.6, 0.9)]):
        rings.append([(math.cos(TAU * n / 6 + k * 0.5) * r * (1.0 if n % 2 else 0.72), math.sin(TAU * n / 6 + k * 0.5) * r * (1.0 if n % 2 else 0.72), z) for n in range(6)])
    rings.append([(0, 0, -5.0)])
    s.loft(rings, lambda span, side: STEEL_LIGHT if side % 2 else STEEL_DARK, ends=(IRON, None))
    return s


def walker_plate():
    s = Solid("walker_plate", "What the GURNARD's plating adds on its hull: ribs over its back and a grille before its glass.")
    rings = barrel(0.8)
    for corner in (3, 4, 5, 6):
        s.tube([rings[k][corner] for k in (1, 2, 3, 4)], 0.55, 4, IRON)
    s.tube([rings[2][corner] for corner in (1, 2, 3, 4, 5, 6, 7, 8)], 0.6, 4, STEEL_DARK)
    for side in (-1, 1):
        s.tube([(5.6, side * 1.0, 1.6), (6.9, side * 1.1, 4.4), (6.7, side * 1.1, 7.6), (5.2, side * 1.0, 10.2)], 0.34, 4, HAZARD)
        s.soft_box((0.4, side * 8.6, 8.0), (4.6, 1.0, 4.4), IRON, cut=0.9, axis="y")
    return s


def walker_launcher():
    s = Solid("walker_launcher", "The GURNARD's launcher, which stands on its left shoulder and looks where its driver does: two tubes in a box, their mouths 6.8 ahead of its origin.")
    s.soft_box((0.4, 0, 0.2), (9.6, 5.0, 3.0), CREAM, cut=0.7, ends=(STEEL_DARK, STEEL_DARK))
    s.box((-1.0, 0, 1.85), (4.6, 3.2, 0.5), HAZARD, top=("s", (0, 6)))
    for side in (-1, 1):
        with s.at(0, side * 1.2, 0.2):
            s.lathe([(4.6, 1.15, 1.15), (6.8, 1.15, 1.15), (6.8, 0.8, 0.8), (5.4, 0.8, 0.8)], 8, lambda span, _side: STEEL if span == 0 else BLACK, ends=(False, BLACK), phase=EIGHTH)
            s.lathe([(-6.2, 0.7, 0.7), (-4.4, 1.0, 1.0)], 8, IRON, ends=(BLACK, False), phase=EIGHTH)
    # Its foot on the shoulder.
    s.box((-0.6, 0, -1.9), (2.6, 2.0, 1.6), IRON, taper=(0.7, 0.8))
    with s.at(-0.6, 0, -1.2, rz=90):
        s.lathe([(-1.6, 1.0, 1.0), (1.6, 1.0, 1.0)], 8, STEEL_DARK, ends=(HAZARD, HAZARD), phase=EIGHTH)
    return s


SOLIDS = [
    walker(),
    walker_pack(),
    *paints("walker_paint", "The GURNARD's shell, its brow and its chin.", walker_paint),
    walker_hips(),
    walker_thigh(),
    walker_shin(),
    *paints("walker_guard", "The plate down the front of a shin of the GURNARD.", walker_guard),
    walker_foot(),
    walker_arm(),
    walker_fist(),
    walker_drill(),
    walker_bit(),
    walker_plate(),
    walker_launcher(),
]
