"""The GURNARD, the walking suit one diver drives: in `assets/walker.mesh`.

Its parts, each with its origin at the joint it hangs from, for a figure 24 high
that stands with its middle 13 over the ground. `src/walker.rs` has the joints,
`HIP`, `KNEE`, `SHOULDER` and the rest: change both together. A limb hangs down
from its joint along -z, and everything faces +x.
"""

import math

from colors import *
from mesh import Solid, TAU, cut_rect, section

EIGHTH = TAU / 16

# The hull round its driver: how high over the waist, half as deep and half as wide,
# and how far ahead its middle is.
BARREL = [
    (-0.6, 2.8, 3.4, 0.0),
    (1.2, 4.6, 5.0, 0.3),
    (2.7, 5.35, 5.72, 0.48),
    (4.2, 5.7, 6.1, 0.6),
    (7.6, 5.6, 6.0, 0.5),
    (9.2, 5.02, 5.5, 0.27),
    (10.4, 4.2, 4.8, 0.0),
    (11.4, 3.05, 3.65, -0.28),
    (12.0, 2.0, 2.6, -0.5),
]
SIDES = 20
# The faces of it that are glass, between which corners and which rings.
GLASS_SIDES = (17, 18, 19, 0, 1, 2)
GLASS_CORNERS = (17, 18, 19, 0, 1, 2, 3)
GLASS_SPANS = range(1, 6)


def barrel(grow=0.0, rings=BARREL):
    """The rings of the hull, a corner straight ahead and one to each side."""
    out = []
    for z, a, b, ahead in rings:
        ring = []
        for k in range(SIDES):
            angle = TAU * k / SIDES
            ring.append((ahead + (a * 0.975 + grow) * math.cos(angle), (b + grow) * math.sin(angle), z))
        out.append(ring)
    return out


def drum(s, half, r, key, lid, stud, sides=10):
    """A joint's barrel along y, its edges cut, and a stud on each end."""
    with s.at(rz=90):
        s.lathe([(-half, r - 0.36, r - 0.36), (-half + 0.3, r, r), (half - 0.3, r, r), (half, r - 0.36, r - 0.36)], sides, key, ends=(lid, lid), phase=EIGHTH)
        for end in (-1, 1):
            s.lathe([(end * (half - 0.05), r * 0.4, r * 0.4), (end * (half + 0.08), r * 0.32, r * 0.32)], 6, stud, ends=(False, None))


def limb(s, rows, key):
    """A limb's casing: rows of (z, half as deep, half as wide, how far ahead)."""
    s.loft([section_z(*row) for row in rows], key, ends=(IRON, IRON))


def walker():
    s = Solid("walker", "The GURNARD's hull but its paint and its frame, on its waist: the glass its driver sees out of, and the belly. Under the paint's shell it is open.")
    rings = barrel()
    for span in range(6):
        for side in range(SIDES):
            glass = side in GLASS_SIDES and span in GLASS_SPANS
            if span > 2 and not glass:
                continue
            after = (side + 1) % SIDES
            shade = (GLASS_LIGHT if side in (19, 0) or span == 5 else GLASS) if glass else (CREAM if span else IRON)
            s.quad(rings[span][side], rings[span][after], rings[span + 1][after], rings[span + 1][side], shade)
    s.fan(rings[-1], STEEL_DARK)
    # The ring it turns on, and the skirt of its belly.
    s.lathe([(-1.6, 3.3, 3.3), (-1.25, 3.75, 3.75), (-0.75, 3.9, 3.9), (-0.4, 3.55, 3.55)], 16, lambda span, _side: STEEL_DARK if span == 1 else IRON, axis="z", ends=(BLACK, STEEL_DARK))
    # What the driver sits before, dim through the glass.
    s.box((4.65, 0, 2.4), (1.2, 3.3, 0.8), BLACK, top=SCREEN)
    return s


def walker_2():
    s = Solid("walker_2", "The frame round the GURNARD's glass and what its arms hang from, drawn where `walker` is.")
    # A post at each edge of the glass and two between, a sill and a header.
    rings = barrel(0.27)
    for corner in (17, 19, 1, 3):
        s.tube([rings[k][corner] for k in (1, 2, 3, 4, 5, 6)], 0.42 if corner in (17, 3) else 0.24, 4, STEEL_DARK)
    s.tube([rings[1][corner] for corner in GLASS_CORNERS], 0.5, 4, HAZARD)
    s.tube([rings[6][corner] for corner in GLASS_CORNERS[1:-1]], 0.5, 4, STEEL_DARK)
    # What its arms hang from: a stub to each side with a collar.
    for side in (-1, 1):
        with s.at(0.4, side * 5.2, 7.0, rz=side * 90):
            s.lathe([(0.0, 2.1, 2.1), (0.5, 2.35, 2.35), (1.5, 2.35, 2.35), (1.9, 1.95, 1.95), (2.6, 1.5, 1.5)], 10, lambda span, _side: IRON if span > 2 else STEEL_DARK, ends=(False, STEEL), phase=EIGHTH)
    return s


def walker_pack():
    s = Solid("walker_pack", "What the GURNARD carries, on its waist as the hull is: the pack and two tanks upright on it.")
    # The pack, its edges cut, and the ribs that cool it between the tanks.
    level = lambda a, b, z: [(x - 6.0, y, z) for x, y in cut_rect(a, b, 1.0)]
    s.loft([level(1.6, 3.2, 1.1), level(2.0, 3.6, 1.7), level(2.0, 3.6, 9.1), level(1.6, 3.2, 9.7)], STEEL_DARK, ends=(IRON, IRON))
    for z in (3.0, 5.2, 7.4):
        s.box((-8.15, 0, z), (0.5, 1.9, 0.9), IRON, taper=(0.5, 1.0))
    for side in (-1, 1):
        with s.at(-7.4, side * 2.9, 0):
            s.lathe([(1.6, 1.3, 1.3), (2.05, 1.7, 1.7), (2.7, 1.82, 1.82), (8.4, 1.82, 1.82), (9.6, 1.4, 1.4), (10.3, 0.7, 0.7)], 10, lambda span, _side: HAZARD if span < 2 else (STEEL_LIGHT if span == 2 else STEEL), axis="z", ends=(IRON, IRON), phase=EIGHTH)
            # A strap round each, and its valve.
            s.lathe([(6.6, 1.92, 1.92), (7.2, 1.92, 1.92)], 10, IRON, axis="z", ends=(False, False), phase=EIGHTH)
            s.box((0, 0, 10.45), (0.9, 0.9, 0.6), STEEL_DARK, taper=(0.7, 0.7))
    return s


def walker_pack_2():
    s = Solid("walker_pack_2", "The rest of what the GURNARD carries, drawn where `walker_pack` is: the jets under the tanks, whose mouths are at (-8.3, 2.9, -1.7) and (-8.3, -2.9, -1.7), a hose to each arm, and the two lamps on its brow.")
    for side in (-1, 1):
        with s.at(-7.0, side * 2.9, 1.2, ry=24):
            s.lathe([(-2.2, 1.1, 1.1), (-3.2, 1.6, 1.6), (-3.2, 1.9, 1.9), (-1.0, 1.05, 1.05), (-0.6, 1.35, 1.35), (0.8, 1.35, 1.35)], 10, lambda span, _side: BLACK if span == 0 else (STEEL_DARK if span < 3 else IRON), axis="z", ends=(BLACK, False), phase=EIGHTH)
        # A hose from the pack round to the arm.
        s.tube([(-5.4, side * 3.2, 8.9), (-4.8, side * 4.8, 9.6), (-3.4, side * 6.1, 9.45), (-1.3, side * 6.6, 8.3)], 0.45, 6, RUBBER)
    # Two lamps on its brow, in their hoods, and a hoop to lift it by.
    for side in (-1, 1):
        with s.at(2.6, side * 4.0, 11.0, rz=side * 8, ry=8):
            s.lathe([(-1.6, 0.8, 0.8), (0.3, 1.37, 1.37), (1.0, 1.37, 1.37), (0.85, 1.08, 1.08)], 8, lambda span, _side: IRON if span == 0 else STEEL_DARK, ends=(None, LAMP))
    s.tube([(-0.6, -1.65, 11.6), (-0.6, -1.5, 12.6), (-0.6, -1.0, 13.0), (-0.6, 1.0, 13.0), (-0.6, 1.5, 12.6), (-0.6, 1.65, 11.6)], 0.35, 4, HAZARD)
    return s


def walker_paint(name, note, color):
    s = Solid(name, note)
    rings = barrel(0.45)
    # The shell over its back and shoulders, a hand's breadth off the hull.
    for span in range(3, 8):
        for side in range(SIDES):
            if side in GLASS_SIDES and span < 6:
                continue
            key = color("s") if span > 5 else (color("r") if side in (3, 4, 15, 16) or span == 5 else color("q"))
            after = (side + 1) % SIDES
            s.quad(rings[span][side], rings[span][after], rings[span + 1][after], rings[span + 1][side], key)
    # Its edge, so the shell has a thickness.
    inner = barrel(0.0)
    for side in range(SIDES):
        after = (side + 1) % SIDES
        low = 6 if side in GLASS_SIDES else 3
        s.quad(inner[low][side], inner[low][after], rings[low][after], rings[low][side], color("p"))
        # And at the top, where it closes round the hatch.
        s.quad(rings[8][side], rings[8][after], inner[8][after], inner[8][side], color("q"))

    def lip(rows, top, under):
        """What stands out before the glass, bent round it: rows from side to
        side of its root and its edge, each (x, low, high)."""
        made = []
        for y, root, edge in rows:
            made.append([(root[0], y, root[1]), (edge[0], y * 0.94, edge[1]), (edge[0], y * 0.94, edge[2]), (root[0], y, root[2])])
        s.loft(made, lambda _span, side: under if side == 0 else (color("s") if side == 1 else top), ends=(color("q"), color("q")))

    both = lambda rows: [(-y, a, b) for y, a, b in rows] + [(y, a, b) for y, a, b in reversed(rows[:-1])]
    # The brow over the glass, and the chin under it.
    lip(both([(3.5, (2.6, 10.15, 11.0), (4.7, 9.95, 10.55)), (2.0, (3.4, 10.15, 11.4), (6.4, 9.5, 10.05)), (0.0, (3.6, 10.15, 11.5), (6.9, 9.3, 9.9))]), color("r"), color("q"))
    lip(both([(3.4, (3.6, 0.6, 1.9), (5.4, 0.9, 1.8)), (1.8, (4.4, 0.6, 2.0), (6.8, 0.85, 1.9)), (0.0, (4.6, 0.6, 2.0), (7.2, 0.8, 1.9))]), color("r"), color("p"))
    return s


def walker_hips():
    s = Solid("walker_hips", "The GURNARD's hips, which go with its feet while its hull turns on them. The waist is 1.6 over its origin, and a leg hangs from (0, 4.4, 0) and (0, -4.4, 0).")
    s.lathe([(-1.6, 1.95, 2.4), (-0.7, 2.86, 3.2), (0.9, 2.86, 3.2), (1.3, 2.55, 2.7), (1.7, 2.35, 2.4)], 12, lambda span, _side: STEEL_DARK if span == 1 else IRON, axis="z", ends=(BLACK, BLACK), phase=EIGHTH)
    with s.at(0, 0, 0, rz=90):
        s.lathe([(-4.6, 1.15, 1.15), (-4.3, 1.5, 1.5), (4.3, 1.5, 1.5), (4.6, 1.15, 1.15)], 10, IRON, ends=(STEEL_LIGHT, STEEL_LIGHT), phase=EIGHTH)
    # The plate before it, a cut round its edge.
    front = lambda x, size: [(x, y * size, z * size - 0.2) for y, z in ((-1.2, 1.1), (1.2, 1.1), (1.35, 0.7), (0.85, -1.1), (-0.85, -1.1), (-1.35, 0.7))]
    s.loft([front(2.4, 1.0), front(2.95, 1.0), front(3.2, 0.78)], HAZARD, (False, None))
    return s


def walker_thigh():
    s = Solid("walker_thigh", "A thigh of the GURNARD, 6.2 to the knee.")
    drum(s, 1.5, 1.9, STEEL_DARK, STEEL, IRON)
    limb(s, [(-0.6, 1.4, 1.25), (-1.7, 1.75, 1.42, 0.15), (-3.1, 1.9, 1.5, 0.3), (-4.6, 1.6, 1.38, 0.15), (-5.8, 1.25, 1.15)], lambda span, side: STEEL if side % 2 else STEEL_LIGHT)
    # The ram that straightens the knee, behind: its barrel with a collar at the
    # end, its bright rod, and the lug that holds it.
    s.tube([(-1.5, 0, -0.7), (-2.06, 0, -2.9), (-2.1, 0, -3.05), (-2.16, 0, -3.5)], [0.5, 0.5, 0.64, 0.64], 6, IRON)
    s.tube([(-2.14, 0, -3.4), (-1.55, 0, -5.9)], 0.32, 6, STEEL_LIGHT)
    s.box((-1.35, 0, -5.55), (0.9, 1.1, 0.9), STEEL_DARK, taper=(0.8, 1.0))
    return s


def section_z(z, a, b, x=0.0):
    """A box's ring with its corners cut, level at `z`."""
    cut = min(a, b) * 0.45
    return [(x + a, -b + cut, z), (x + a, b - cut, z), (x + a - cut, b, z), (x - a + cut, b, z), (x - a, b - cut, z), (x - a, -b + cut, z), (x - a + cut, -b, z), (x + a - cut, -b, z)]


def walker_shin():
    s = Solid("walker_shin", "A shin of the GURNARD, 6.4 from the knee to the ankle, but its painted guard.")
    drum(s, 1.7, 1.6, IRON, HAZARD, STEEL_DARK)
    limb(s, [(-0.8, 1.45, 1.35), (-1.7, 1.85, 1.7, -0.2), (-2.8, 2.0, 1.8, -0.3), (-4.3, 1.7, 1.6, -0.15), (-5.5, 1.35, 1.35), (-6.4, 1.0, 1.1)], lambda span, side: STEEL if span in (1, 2) else STEEL_DARK)
    # The hose down its calf, in a clip.
    s.tube([(-1.7, 0, -1.5), (-2.05, 0, -2.6), (-1.95, 0, -4.4), (-1.45, 0, -6.1)], 0.4, 6, RUBBER)
    s.box((-1.8, 0, -4.1), (0.9, 1.3, 0.6), IRON)
    return s


def walker_guard(name, note, color):
    s = Solid(name, note)
    # A plate down the front of the shin with a crease, its edges folded back.
    rows = [(-0.35, 1.55, 1.0, 1.5), (-0.2, 2.0, 1.2, 1.7), (-1.3, 2.42, 1.62, 1.72), (-2.6, 2.7, 1.9, 1.7), (-4.2, 2.35, 1.74, 1.5), (-5.6, 1.9, 1.5, 1.2), (-5.4, 1.45, 1.3, 1.0)]
    made = []
    for z, x, w, b in rows:
        half = [(max(x - 2.0, 0.0), b, z), (max(x - 1.9, 0.05), b + 0.35, z), (x - 0.5, w, z)]
        made.append([(px, -y, pz) for px, y, pz in half] + [(x + 0.5, 0, z)] + list(reversed(half)))

    def key(span, side):
        if side in (0, 5):
            return color("p")
        if side in (1, 4) or span in (0, 5):
            return color("q")
        return color("s") if side == 3 else color("r")

    s.loft(made, key, (False, False), closed=False)
    return s


def walker_foot():
    s = Solid("walker_foot", "A foot of the GURNARD, its sole 1.6 under the ankle: a heel and three broad toes.")
    s.lathe([(-1.0, 1.75, 1.75), (-0.1, 1.5, 1.5), (0.15, 1.05, 1.05), (0.7, 0.95, 0.95)], 8, lambda span, _side: IRON if span else STEEL_DARK, axis="z", ends=(False, STEEL_DARK), phase=EIGHTH)
    level = lambda a, b, cut, z: [(x - 0.1, y, z) for x, y in cut_rect(a, b, cut)]
    s.loft([level(2.2, 2.6, 0.4, -1.55), level(2.2, 2.6, 0.4, -1.15), level(1.75, 2.1, 0.5, -0.6)], lambda span, _side: IRON if span == 0 else STEEL_DARK, (BLACK, None))
    for turn in (-30, 0, 30):
        with s.at(0.9, turn * 0.05, -1.1, rz=turn):
            # A toe across: its sole, its sides and its narrower top.
            toe = lambda x, wide, mid, high, back=0.0: [(x, -wide, -0.5), (x, wide, -0.5), (x, wide, mid), (x - back, wide * 0.62, high), (x - back, -wide * 0.62, high), (x, -wide, mid)]
            s.loft(
                [toe(0.6, 1.05, 0.25, 0.7), toe(1.7, 1.15, 0.2, 0.62), toe(2.6, 1.15, 0.0, 0.35, 0.1), toe(3.3, 0.9, -0.22, -0.02, 0.12), toe(3.5, 0.75, -0.36, -0.26, 0.05)],
                lambda span, side: IRON if side == 0 else ((HAZARD if span > 1 else STEEL) if side == 3 else (STEEL_DARK if span < 2 else IRON)),
                ends=(False, HAZARD),
            )
    heel = lambda a, b, z: [(x - 2.9, y, z) for x, y in cut_rect(a, b, 0.35)]
    s.loft([heel(0.9, 1.1, -1.6), heel(0.9, 1.1, -1.25), heel(0.6, 0.8, -0.8)], IRON, (BLACK, None))
    return s


def walker_arm():
    s = Solid("walker_arm", "An upper arm of the GURNARD, 5.4 to the elbow, on its shoulder.")
    s.ball((0, 0, 0), (2.2, 2.2, 2.1), lambda span, side: STEEL_DARK if span > 1 else IRON, sides=10, levels=4)
    limb(s, [(-1.4, 1.1, 1.1), (-2.2, 1.4, 1.32), (-3.3, 1.5, 1.4), (-4.3, 1.3, 1.25), (-5.0, 1.05, 1.05)], lambda span, side: STEEL if side % 2 else STEEL_LIGHT)
    # The ram that bends the elbow, behind it, and its bright rod.
    s.tube([(-1.35, 0, -1.3), (-1.68, 0, -2.3), (-1.7, 0, -3.3), (-1.7, 0, -3.35)], [0.36, 0.42, 0.42, 0.3], 6, RUBBER)
    s.tube([(-1.75, 0, -3.3), (-1.68, 0, -5.2)], 0.24, 6, STEEL_LIGHT)
    return s


def walker_fist():
    s = Solid("walker_fist", "The GURNARD's right forearm and its fist, 9 from the elbow to the knuckles, drawn along -z as it hangs.")
    drum(s, 1.5, 1.5, IRON, HAZARD, STEEL_DARK, 8)
    limb(s, [(-0.8, 1.35, 1.35), (-2.0, 1.95, 1.85), (-2.6, 2.15, 2.05), (-5.1, 2.2, 2.1), (-5.6, 1.9, 1.85), (-6.0, 1.45, 1.45)], lambda span, side: (CREAM if side % 2 else CREAM_DARK) if span == 2 else STEEL_DARK)
    # The ram it strikes with, behind the arm: a collar and a bright rod.
    s.tube([(-2.4, 0, -1.4), (-2.4, 0, -2.5), (-2.4, 0, -2.6), (-2.4, 0, -5.4)], [0.7, 0.7, 0.52, 0.52], 6, lambda span, _side: STEEL_LIGHT if span == 2 else IRON, ends=(HAZARD, IRON))
    # The hand: a palm, three fingers curled over it and a thumb.
    palm = lambda a, b, z: [(x + 0.2, y, z) for x, y in cut_rect(a, b, 0.4)]
    s.loft([palm(1.5, 1.8, -7.8), palm(1.45, 1.75, -6.3), palm(1.2, 1.5, -5.9)], IRON, (None, False))
    for y in (-1.3, 0.0, 1.3):
        bone, tip = (STEEL_LIGHT, STEEL) if y == 0 else (STEEL, STEEL_LIGHT)
        with s.at(0, y, 0):
            s.loft([section_z(-6.35, 0.55, 0.5, 1.85), section_z(-8.1, 0.7, 0.6, 1.95)], bone, ends=(STEEL_DARK, None))
            # The fist's front, its knuckle cut round.
            curl = [(2.55, -8.0), (2.35, -8.72), (1.95, -9.0), (-0.5, -8.95), (-0.8, -8.5), (-0.7, -7.9)]
            s.prism(curl, -0.56, 0.56, tip, ends=(STEEL_DARK, STEEL_DARK))
    s.loft([[(-1.3, -1.2, -7.1), (-1.3, 1.2, -7.1), (-2.0, 1.0, -7.3), (-2.0, -1.0, -7.3)], [(-1.2, -1.2, -8.4), (-1.2, 1.2, -8.4), (-2.05, 0.9, -8.2), (-2.05, -0.9, -8.2)], [(-0.7, -0.9, -8.85), (-0.7, 0.9, -8.85), (-1.3, 0.8, -8.8), (-1.3, -0.8, -8.8)]], STEEL_DARK)
    return s


def walker_drill():
    s = Solid("walker_drill", "The GURNARD's left forearm, which holds its drill: the bit goes on at (0, 0, -6.2).")
    drum(s, 1.5, 1.5, IRON, HAZARD, STEEL_DARK)
    limb(s, [(-0.8, 1.35, 1.35), (-1.9, 1.95, 1.95), (-2.5, 2.15, 2.15), (-4.5, 2.15, 2.15), (-4.9, 1.8, 1.8)], lambda span, side: (CREAM if side % 2 else CREAM_DARK) if span == 2 else STEEL_DARK)
    s.lathe([(-4.75, 1.8, 1.8), (-5.0, 2.25, 2.25), (-5.55, 2.28, 2.28), (-6.1, 2.15, 2.15), (-6.2, 1.9, 1.9)], 12, lambda span, side: IRON if span in (0, 3) else (HAZARD if (side + span) % 2 else BLACK), axis="z", ends=(False, IRON))
    s.tube([(-1.9, 0, -1.1), (-2.6, 0, -2.0), (-2.8, 0, -3.1), (-2.55, 0, -4.2), (-1.8, 0, -5.1)], 0.45, 6, RUBBER)
    return s


def walker_bit():
    s = Solid("walker_bit", "The GURNARD's drill bit, 5 long from its collar to its point along -z, which the game spins.")
    # Three flutes that wind down it to its point, under a round collar.
    rings = []
    for k, (z, r) in enumerate([(-0.5, 1.74), (-1.2, 1.72), (-1.95, 1.54), (-2.7, 1.26), (-3.45, 0.93), (-4.2, 0.54)]):
        rings.append([(math.cos(TAU * n / 6 + k * 0.5) * r * (1.0 if n % 2 else 0.64), math.sin(TAU * n / 6 + k * 0.5) * r * (1.0 if n % 2 else 0.64), z) for n in range(6)])
    rings.append([(0, 0, -5.0)])
    s.loft(rings, lambda span, side: STEEL_LIGHT if side % 2 else STEEL_DARK, ends=(False, None))
    s.lathe([(0.0, 1.7, 1.7), (-0.15, 1.88, 1.88), (-0.45, 1.88, 1.88), (-0.6, 1.66, 1.66)], 8, IRON, axis="z", ends=(IRON, IRON))
    return s


def walker_plate():
    s = Solid("walker_plate", "What the GURNARD's plating adds on its hull: ribs over its back and a grille before its glass.")
    rings = barrel(0.8)
    for corner in (7, 9, 11, 13):
        s.tube([rings[k][corner] for k in (1, 2, 3, 4, 5, 6)], 0.55, 4, IRON)
    s.tube([rings[3][corner] for corner in range(3, 18)], 0.6, 4, STEEL_DARK)
    for side in (-1, 1):
        s.tube([(5.6, side * 1.0, 1.6), (6.75, side * 1.1, 3.2), (7.05, side * 1.1, 4.6), (6.9, side * 1.1, 7.4), (6.4, side * 1.05, 9.0), (5.2, side * 1.0, 10.2)], 0.34, 4, HAZARD)
        # A plate beside each shoulder, its edges cut.
        plate = lambda y, size: [(0.4 + x * size, side * y, 8.0 + z * size) for x, z in cut_rect(2.3, 2.2, 0.9)]
        s.loft([plate(8.1, 1.0), plate(8.85, 1.0), plate(9.1, 0.86)], lambda span, _side: IRON if span == 0 else STEEL_DARK, (None, IRON))
    return s


def walker_launcher():
    s = Solid("walker_launcher", "The GURNARD's launcher, which stands on its left shoulder and looks where its driver does: two tubes in a box, their mouths 6.8 ahead of its origin.")
    across = lambda x, b, c: section(x, cut_rect(b, c, 0.7), 0, 0.2)
    s.loft([across(-4.4, 2.15, 1.15), across(-4.0, 2.5, 1.5), across(4.8, 2.5, 1.5), across(5.2, 2.2, 1.2)], lambda span, _side: CREAM if span == 1 else CREAM_DARK, ends=(STEEL_DARK, STEEL_DARK))
    lid = lambda a, b, z: [(x - 1.0, y, z) for x, y in cut_rect(a, b, 0.4)]
    s.loft([lid(2.3, 1.6, 1.6), lid(2.3, 1.6, 1.95), lid(2.1, 1.4, 2.1)], HAZARD, (False, ("s", (0, 6))))
    for side in (-1, 1):
        with s.at(0, side * 1.2, 0.2):
            s.lathe([(4.9, 1.15, 1.15), (6.5, 1.15, 1.15), (6.8, 1.02, 1.02), (6.8, 0.82, 0.82), (5.3, 0.78, 0.78)], 8, lambda span, _side: STEEL if span == 0 else (STEEL_LIGHT if span < 3 else BLACK), ends=(False, BLACK), phase=EIGHTH)
            s.lathe([(-5.5, 0.55, 0.55), (-6.2, 0.75, 0.75), (-6.0, 0.95, 0.95), (-4.2, 1.0, 1.0)], 6, IRON, ends=(BLACK, False), phase=EIGHTH)
    # Its foot on the shoulder.
    s.box((-0.6, 0, -1.9), (2.6, 2.0, 1.6), IRON, taper=(0.7, 0.8))
    with s.at(-0.6, 0, -1.2):
        drum(s, 1.55, 1.0, STEEL_DARK, HAZARD, IRON, 8)
    return s


SOLIDS = [
    walker(),
    walker_2(),
    walker_pack(),
    walker_pack_2(),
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
