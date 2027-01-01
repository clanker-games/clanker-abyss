"""What people made that is not the boat or a diver: the PIKE, the pods that
fall from orbit, stations, stores and what the sub fires: in
`assets/models.mesh`."""

import math

from colors import *
from mesh import Solid, TAU, cut_rect, section

EIGHTH = TAU / 16


# The PIKE, the first sub: 34 long, its nose at (15, 0, -3).


def pike_ring(x, wide, high, dz=0.0, cut=0.42):
    """The hull across at `x`: a rectangle with round corners, two faces to each."""
    c = min(wide, high) * cut
    d = c * (1 - math.sqrt(0.5))
    quarter = [(wide, high - c), (wide - d, high - d), (wide - c, high)]
    half = quarter + [(-y, z) for y, z in reversed(quarter)]
    shape = [(wide, -high + c)] + half + [(-y, -z) for y, z in half[:5]]
    return section(x, shape, 0, dz)


PIKE = [
    pike_ring(16.2, 1.15, 0.6, -2.62),
    pike_ring(15.3, 2.05, 1.25, -2.4),
    pike_ring(13.0, 3.4, 2.4, -1.9),
    pike_ring(10.2, 4.45, 3.62, -1.2),
    pike_ring(7.5, 5.22, 4.62, -0.6),
    pike_ring(4.2, 5.78, 5.28, -0.2),
    pike_ring(1.0, 6.0, 5.6, 0.0),
    pike_ring(-2.6, 5.9, 5.48, 0.04),
    pike_ring(-6.0, 5.55, 5.15, 0.1),
    pike_ring(-9.0, 4.8, 4.6, 0.2),
    pike_ring(-11.5, 3.85, 3.8, 0.3),
    pike_ring(-13.8, 2.65, 2.65, 0.37),
    pike_ring(-15.5, 1.9, 1.9, 0.4),
]
# The hull's twelve sides, by the ring's corners: 0 starboard, 1 and 2 the upper
# round, 3 the top, 4, 5, 6 port, 7 and 8 the lower round, 9 the bottom, 10, 11.
PIKE_PAINT = (1, 2, 3, 4, 5)
# The spans of it that are painted.
PIKE_SPANS = range(2, 10)


def pike_side(solid, spans, wanted, key):
    for span in spans:
        near, far = PIKE[span], PIKE[span + 1]
        for side in range(12):
            if side in wanted:
                after = (side + 1) % 12
                solid.quad(near[side], near[after], far[after], far[side], key, span, side)


def pike_flank(x):
    """How far to a side the PIKE's flank is at `x`."""
    for near, far in zip(PIKE, PIKE[1:]):
        if far[0][0] <= x <= near[0][0]:
            return near[0][1] + (far[0][1] - near[0][1]) * (x - near[0][0]) / (far[0][0] - near[0][0])
    raise SystemExit(f"the PIKE has no flank at {x}")


def pike_foil(solid, rows, key, tip=None):
    """A fin: rows of (ahead, astern, across), each a blade's section as thick as
    it is long, which keeps its faces flat, and `across` what places (x, off the
    middle) there."""
    rings = []
    for ahead, astern, across in rows:
        long = ahead - astern
        thick = long * 0.085
        rings.append([across(x, t) for x, t in ((ahead, 0), (ahead - long * 0.22, thick), (astern + long * 0.3, thick), (astern, thick * 0.45), (astern, -thick * 0.45), (astern + long * 0.3, -thick), (ahead - long * 0.22, -thick))])
    solid.loft(rings, key, (False, tip))


def sub():
    s = Solid("sub", "The PIKE's hull but its painted plates. Its nose is at +x and its screw at (-17.2, 0, 0.4).")

    def key(span, side):
        if span < 2:
            return IRON if span == 0 else STEEL_DARK
        if side in (0, 6):
            return CREAM if span < 10 else STEEL
        return STEEL_DARK if side == 9 or span >= 10 else STEEL

    pike_side(s, range(12), (0, 6, 7, 8, 9, 10, 11), key)
    pike_side(s, (0, 1), PIKE_PAINT, lambda span, _side: IRON if span == 0 else STEEL)
    pike_side(s, (10, 11), PIKE_PAINT, STEEL)
    s.fan(PIKE[0], IRON)
    s.fan(PIKE[-1], IRON)
    # A round window low in each flank, in a stout rim.
    for side in (-1, 1):
        rings = []
        for out, wide in ((-0.25, 1.28), (0.24, 1.12), (0.24, 0.8), (0.06, 0.74)):
            ring = []
            for k in range(8):
                x = 7.6 + wide * math.cos(EIGHTH + TAU * k / 8)
                ring.append((x, side * (pike_flank(x) + out), -0.9 + wide * math.sin(EIGHTH + TAU * k / 8)))
            rings.append(ring)
        s.loft(rings, lambda span, _side: IRON if span == 2 else STEEL_DARK, (False, GLASS_LIGHT))
    # The cutter's muzzle under the nose.
    s.lathe([(16.5, 0.34, 0.34, 0, -4.4), (16.8, 0.42, 0.42, 0, -4.4), (16.6, 0.64, 0.64, 0, -4.4), (14.2, 0.72, 0.72, 0, -4.4), (13.9, 0.98, 0.98, 0, -4.4), (12.0, 1.0, 1.0, 0, -4.35), (9.0, 1.1, 1.1, 0, -4.0)], 8, lambda span, _side: IRON if span in (0, 3, 4) else STEEL_LIGHT, ends=("7", False), phase=EIGHTH)
    return s


def sub_2():
    s = Solid("sub_2", "The PIKE's canopy and its frame, drawn where `sub` is.")
    # A long cockpit let into the back: each row has the foot of the glass and the
    # edge of its top. Between them its side bends once, at the same two slants in
    # every row, and the rows lean alike, so every pane lies flat.
    foot = [(12.3, 0.8, 0.62), (10.7, 1.8, 2.0), (9.1, 2.5, 3.0), (6.5, 3.0, 4.35), (3.9, 3.2, 5.25), (1.4, 3.15, 5.5), (-1.0, 2.95, 5.45), (-3.0, 2.3, 5.25), (-4.3, 1.5, 4.95)]
    top = [(0.5, 0.9), (0.72, 3.23), (1.13, 5.51), (1.53, 7.66), (1.7, 8.67), (1.61, 8.73), (1.32, 7.91), (1.0, 6.54), (0.72, 5.6)]
    rows = []
    for (x, y, z), (edge, high) in zip(foot, top):
        tall = high - z
        over = (y - edge - 0.12 * tall) / 1.18
        half = [(y, z), (edge + 1.3 * over, high - over), (edge, high)]
        half = [(x - 0.2 * (v - z), w, v) for w, v in half]
        rows.append(half + [(u, -w, v) for u, w, v in reversed(half)])

    def glass(span, side):
        if side == 2:
            return "7" if span in (2, 3) else GLASS_LIGHT
        return GLASS_LIGHT if side in (1, 3) else GLASS

    s.loft(rows, glass, (False, IRON), closed=False)
    # A hoop where the windscreen ends and one over the driver.
    for row, thick in ((2, 0.36), (4, 0.42)):
        s.tube([(x + 0.05, y * 1.03, z + 0.06) for x, y, z in rows[row]], thick, 4, IRON, phase=EIGHTH * 2)
    # The sill the glass stands in, which goes round before it.
    half = [(x, y, z + 0.05) for x, y, z in (foot[k] for k in (8, 6, 4, 2, 1))] + [(11.7, 1.15, 1.42), (11.95, 0.6, 1.3)]
    thick = [0.36, 0.42, 0.42, 0.42, 0.38, 0.36, 0.36]
    s.tube(half + [(x, -y, z) for x, y, z in reversed(half)], thick + thick[::-1], 4, STEEL_DARK, phase=EIGHTH * 2)

    return s


def sub_pods():
    s = Solid("sub_pods", "The PIKE's pods on their pylons, and its lamps.")
    for side in (-1, 1):
        # A duct ahead with a lip, a cone behind and its dark mouth.
        with s.at(-4.5, side * 9.4, -0.8):
            s.lathe(
                [(5.0, 1.45, 1.45), (6.0, 1.68, 1.68), (5.75, 2.15, 2.15), (4.9, 2.38, 2.38), (-3.1, 2.38, 2.38), (-4.9, 2.05, 2.05), (-6.8, 1.35, 1.35), (-6.75, 1.0, 1.0), (-5.8, 0.9, 0.9)],
                10,
                lambda span, _side: HAZARD if span < 3 else (STEEL if span == 3 else (STEEL_LIGHT if span == 6 else IRON)),
                phase=TAU / 20,
                ends=(BLACK, BLACK),
            )
        s.prism([(-1.5, -0.2), (-7.0, 0.0), (-7.0, -1.4), (-1.5, -1.6)], side * 5.0, side * 7.4, STEEL_DARK)
        # Lamps in the jaw.
        with s.at(12.9, side * 3.6, -1.3):
            s.lathe([(-1.6, 0.74, 0.74), (0.4, 1.17, 1.17), (1.0, 1.17, 1.17), (0.82, 0.9, 0.9)], 7, lambda span, _side: IRON if span == 0 else STEEL_DARK, ends=(None, LAMP))
    return s


def sub_pods_2():
    s = Solid("sub_pods_2", "The PIKE's skids, and the duct round its screw with the hub in it, drawn where `sub_pods` is.")
    for side in (-1, 1):
        s.tube([(8.6, side * 2.6, -4.6), (8.35, side * 3.5, -6.5), (7.0, side * 4.0, -7.58), (-7.0, side * 4.0, -7.58), (-8.5, side * 3.75, -7.2), (-9.4, side * 3.0, -6.3)], 0.63, 6, BLACK, phase=TAU / 12)
        for x in (4.5, -5.0):
            s.box((x, side * 3.7, -6.2), (1.6, 0.9, 3.0), IRON, taper=(1.5, 1.0), lean=(0, -side * 0.6))
    # Her tail steps in to the screw's hub: afloat, one looks into the duct at it.
    s.lathe([(-15.3, 1.5, 1.5, 0, 0.4), (-15.9, 1.35, 1.35, 0, 0.4), (-16.45, 0.8, 0.8, 0, 0.4)], 8, lambda span, _side: IRON if span else STEEL, ends=(False, STEEL_LIGHT))
    # A duct round the screw, thick at its lip and thin astern, on four stays.
    shape = [(-17.55, 4.98), (-17.55, 5.6), (-16.9, 5.9), (-15.9, 5.8), (-15.65, 5.4), (-16.2, 4.98)]
    rings = []
    for k in range(17):
        c, e = math.cos(TAU * k / 16), math.sin(TAU * k / 16)
        rings.append([(x, r * c, 0.4 + r * e) for x, r in shape])
    s.loft(rings, lambda _span, side: STEEL_DARK if side in (4, 5) else HAZARD, (False, False))
    for k in range(4):
        with s.at(0, 0, 0.4, rx=45 + 90 * k):
            s.loft([[(-13.0, 1.7, 0), (-14.2, 1.7, 0.42), (-15.4, 1.7, 0), (-14.2, 1.7, -0.42)], [(-15.5, 5.3, 0), (-15.9, 5.3, 0.3), (-16.3, 5.3, 0), (-15.9, 5.3, -0.3)]], STEEL_DARK, (False, False))
    return s


def sub_paint(name, note, color):
    s = Solid(name, note)
    pike_side(s, PIKE_SPANS, PIKE_PAINT, lambda span, side: color("q") if span in (6, 7) else color("r"))
    # The back fin, its rudder apart, and the tail's planes.
    pike_foil(
        s,
        [(-4.6, -13.0, lambda x, t: (x, t, 4.0)), (-10.8, -14.5, lambda x, t: (x, t, 9.3)), (-12.0, -14.6, lambda x, t: (x, t, 9.8))],
        lambda _span, side: color("r") if side in (0, 1, 5, 6) else color("q"),
        color("s"),
    )
    for side in (-1, 1):
        pike_foil(
            s,
            [(-9.0, -14.0, lambda x, t: (x, side * 2.9, 0.4 + t)), (-11.8, -14.35, lambda x, t: (x, side * 7.7, 0.4 + t)), (-12.6, -14.35, lambda x, t: (x, side * 8.2, 0.4 + t))],
            lambda _span, k: color("r") if k in (0, 6) else color("q"),
            color("s"),
        )
        # A flash on the flank, a hand's breadth off it, which bends as it does.
        slant = lambda z: (z + 2.2) * 2.5 / 3.8
        rows = [1.6, 1.6 - 3.8 * 0.5, -2.2]
        for high, low in zip(rows, rows[1:]):
            at = lambda x, z: (x, side * (pike_flank(x) + 0.09), z)
            s.quad(at(1.0 + slant(high), high), at(-2.0 + slant(high), high), at(-2.0 + slant(low), low), at(1.0 + slant(low), low), color("r"))
    return s


def sub_plate():
    s = Solid("sub_plate", "Plating for the PIKE, fitted over its flanks and its nose.")

    def plate(shape, middle, size):
        return [(middle[0] + (x - middle[0]) * size, middle[1] + (z - middle[1]) * size) for x, z in shape]

    flank = [(7.4, -3.0), (9.0, -1.2), (9.0, 0.4), (5.6, 2.0), (-7.0, 2.0), (-9.5, 0.2), (-9.5, -1.2), (-7.4, -3.2)]
    for side in (-1, 1):
        s.loft([[(x, side * y, z) for x, z in plate(flank, (-0.5, -0.6), size)] for y, size in ((4.7, 1.0), (6.7, 1.0), (7.0, 0.92))], lambda span, _side: STEEL_LIGHT if span else STEEL, (False, STEEL_LIGHT))
        for x, z in ((6.4, -1.9), (6.4, 0.6), (-7.2, -1.9), (-7.2, 0.8)):
            s.lathe([(side * 6.95, 0.5, 0.5, x, z), (side * 7.25, 0.34, 0.34, x, z)], 6, IRON, axis="y", ends=(False, None))
    # The ram on its nose, its edges cut.
    nose = [(12.0, -4.6), (16.6, -4.1), (17.4, -3.5), (17.2, -2.4), (12.4, -1.0)]
    s.loft([[(x, y, z) for x, z in plate(nose, (14.0, -2.9), size)] for y, size in ((-3.4, 0.84), (-2.9, 1.0), (2.9, 1.0), (3.4, 0.84))], lambda span, _side: STEEL_LIGHT if span == 1 else STEEL, (None, None))
    return s


def sub_hold():
    s = Solid("sub_hold", "The PIKE's hold: two baskets slung between its skids.")

    def ring(x, long, wide, z, cut):
        return [(x + a, b, z) for a, b in cut_rect(long, wide, cut)]

    for x in (3.4, -4.6):
        # The basket, its corners cut, with a lip, and its dark lid sunk in it.
        s.loft(
            [ring(x, 3.1, 2.75, -9.1, 0.5), ring(x, 3.5, 3.2, -8.7, 0.6), ring(x, 3.5, 2.62, -5.95, 0.6), ring(x, 3.5, 2.62, -5.7, 0.6), ring(x, 3.1, 2.25, -5.7, 0.45), ring(x, 3.0, 2.15, -5.95, 0.45)],
            lambda span, side: RUST if span in (0, 4) else (RUST_LIGHT if span == 1 else ORANGE),
            (RUST, STEEL_DARK),
        )
        # A strap round it and the buckle on top.
        strap = [(3.4, -8.75), (2.95, -9.2), (-2.95, -9.2), (-3.4, -8.75), (-2.82, -5.6), (-2.6, -5.5), (2.6, -5.5), (2.82, -5.6)]
        s.prism(strap, x - 0.45, x + 0.45, HAZARD, axis="x")
        s.box((x, 0, -5.4), (1.3, 1.3, 0.3), IRON, taper=(0.8, 0.8))
    return s


def sub_gun():
    s = Solid("sub_gun", "The PIKE's rivet gun: a drum and two barrels on a mount under its nose. Its muzzles are at (17.6, 0.9 and -0.9, -6.4).")
    s.soft_box((8.0, 0, -5.35), (4.2, 2.6, 1.3), IRON, cut=0.45, axis="z")
    # The body, its ends drawn in.
    s.loft([section(x, cut_rect(wide, high, 0.38), 0, -6.6) for x, wide, high in ((4.95, 1.2, 0.7), (5.5, 1.6, 1.0), (10.6, 1.6, 1.0), (11.3, 1.35, 0.78))], HAZARD, (IRON, IRON))
    for side in (-1, 1):
        # A barrel in its jacket, and a brake at the muzzle with its bore.
        s.lathe(
            [(11.2, 0.82, 0.82, side * 0.9, -6.4), (14.4, 0.8, 0.8, side * 0.9, -6.4), (14.7, 0.44, 0.44, side * 0.9, -6.4), (16.3, 0.42, 0.42, side * 0.9, -6.4), (16.45, 0.62, 0.62, side * 0.9, -6.4), (17.6, 0.58, 0.58, side * 0.9, -6.4), (17.35, 0.3, 0.3, side * 0.9, -6.4)],
            6,
            lambda span, _side: IRON if span in (0, 1) else (STEEL_LIGHT if span == 2 else STEEL_DARK),
            ends=(False, BLACK),
        )
    # The drum under it, with a band round its middle and a hub at each end.
    s.lathe([(5.75, 0.7, 0.7, 0, -8.0), (6.0, 1.35, 1.35, 0, -8.0), (6.25, 1.6, 1.6, 0, -8.0), (8.55, 1.6, 1.6, 0, -8.0), (8.8, 1.35, 1.35, 0, -8.0), (9.05, 0.7, 0.7, 0, -8.0)], 8, lambda span, _side: STEEL if span == 2 else STEEL_LIGHT, ends=(IRON, IRON))
    return s


def sub_prop():
    s = Solid("sub_prop", "The PIKE's screw, five blades that the game spins about x.")
    s.lathe([(-1.8, 0, 0), (-1.35, 0.62, 0.62), (-0.5, 1.05, 1.05), (1.0, 1.12, 1.12), (1.2, 0.9, 0.9)], 8, lambda span, _side: STEEL_DARK if span < 2 else IRON, ends=(None, IRON))
    # A blade with a ridge down each side and a round tip.
    for blade in range(5):
        with s.at(rx=72 * blade):
            rings = []
            for out, half in ((0.9, 0.7), (2.6, 1.3), (3.9, 1.3), (4.5, 0.65)):
                c, e, thick = math.cos(math.radians(42)), math.sin(math.radians(42)), half * 0.16
                rings.append([(u * e - t * c, -u * c - t * e, out) for u, t in ((half, 0), (0, thick), (-half, 0), (0, -thick))])
            s.loft(rings, STEEL_LIGHT, (False, None))
    return s


def rect_at(x, y, z, long, wide):
    """A rectangle lying at the height `z`, `long` along x and `wide` along y."""
    a, b = long / 2, wide / 2
    return [(x - a, y - b, z), (x + a, y - b, z), (x + a, y + b, z), (x - a, y + b, z)]


def capped(s, center, size, key, cut=0.3, top=None, bottom=None):
    """A box that stands as `box` has it, its top edges cut, its foot whole."""
    x, y, z = center
    low, high = z - size[2] / 2, z + size[2] / 2
    rings = [rect_at(x, y, low, size[0], size[1]), rect_at(x, y, high - cut, size[0], size[1]), rect_at(x, y, high, size[0] - 2 * cut, size[1] - 2 * cut)]
    s.loft(rings, key, (bottom, top))


def panel(s, center, size, key, out=0.2, cut=0.12):
    """A plate on a wall that faces +x: its middle on the wall, its size along y
    and z, how far it stands out, and its edges cut."""
    x, y, z = center
    b, c = size[0] / 2, size[1] / 2
    s.loft([[(x + d, y + p, z + q) for p, q in ((-b + k, -c + k), (b - k, -c + k), (b - k, c - k), (-b + k, c - k))] for d, k in ((0, 0), (out, cut))], key, (False, None))


def torpedo():
    s = Solid("torpedo", "A torpedo: a red nose, a hazard band and four fins.")
    rings = [(7.0, 0), (6.7, 0.62), (6.0, 1.08), (4.4, 1.4), (2.2, 1.4), (1.2, 1.4), (-4, 1.4), (-5.6, 0.95), (-6.2, 0.7), (-6.3, 0.45)]
    s.lathe([(x, r, r) for x, r in rings], 10, lambda span, _side: [RED, RED, RED, STEEL_LIGHT, HAZARD, STEEL, IRON, IRON, STEEL_DARK][span], ends=(None, BLACK))
    for k in range(4):
        with s.at(rx=45 + 90 * k):
            s.prism([(-3.0, 1.2), (-6.0, 0.6), (-7.2, 1.9), (-7.2, 2.9), (-5.9, 2.9)], -0.18, 0.18, HAZARD)
    return s


# From orbit.


def pod(name, note, opened):
    s = Solid(name, note)
    # A blunt shield below, a barrel of four doors, a cap. 16 tall. Three sides
    # to a door, an edge of the twelve under each of the four ribs.
    round_it = {"axis": "z", "phase": TAU / 24}

    def rings(*some):
        return [(z, r * 0.957, r * 0.957) for z, r in some]

    s.lathe(rings((-7.6, 2.0), (-7.3, 3.7), (-6.6, 5.3), (-5.0, 6.2)), 12, lambda span, _side: BLACK if span < 2 else RUST, ends=(None, None), **round_it)
    if opened:
        s.lathe(rings((-5.0, 5.2), (4.6, 4.4)), 12, lambda _span, side: BLACK if (side - 1) // 3 % 2 else IRON, ends=(False, False), **round_it)
        # What it carried, behind the doors that have dropped open, each bent as
        # the barrel is.
        for k in range(4):
            with s.at(rz=90 * k):
                s.box((4.7, 0, -2.2), (2.4, 4.2, 4.6), [("i", (40, -10)), WOOD, HAZARD, CREAM][k])
                door = [(-2.9, 0.85, 0), (-1.5, 0, 0), (1.5, 0, 0), (2.9, 0.85, 0), (2.7, 0.85, 1), (1.4, 0, 1), (-1.4, 0, 1), (-2.7, 0.85, 1)]
                ends = [[(x + 0.1 * up, y, z + rise + thick * up) for y, rise, up in door] for x, z, thick in ((5.5, -5.2, 0.5), (13.3, -3.6, 0.6))]
                for a, b in zip(door, door[1:] + door[:1]):
                    n, m = door.index(a), door.index(b)
                    s.quad(ends[0][n], ends[0][m], ends[1][m], ends[1][n], CREAM if k % 2 else ORANGE)
                for ring in ends:
                    for n in range(3):
                        s.quad(ring[n], ring[n + 1], ring[6 - n], ring[7 - n], STEEL)
    else:
        s.lathe(rings((-5.0, 5.9), (0.5, 5.6), (4.6, 4.6)), 12, lambda span, side: ORANGE if (side - 1) // 3 % 2 else CREAM, ends=(False, False), **round_it)
        for k in range(4):
            with s.at(rz=90 * k + 45):
                s.box((5.5, 0, -0.9), (0.9, 0.9, 8.6), IRON, lean=(-0.9, 0))
            # A latch on the wall by each rib.
            with s.at(rz=90 * k + 60):
                s.box((5.45, 0, -2.2), (0.8, 1.2, 0.9), STEEL_LIGHT, taper=(0.8, 0.8))
    s.lathe(rings((4.6, 4.9), (5.6, 4.7), (7.2, 2.4), (8.4, 2.0)), 12, lambda span, _side: HAZARD if span == 0 else STEEL, ends=(None, None), **round_it)
    s.gem((0, 0, 9.0), (0.9, 0.9, 1.1), LAMP)
    # The collar that keeps it afloat.
    if not opened:
        s.lathe(rings((1.6, 5.4), (2.2, 7.4), (3.8, 7.4), (4.4, 5.0)), 12, lambda _span, side: RED if side // 2 % 2 else CREAM, ends=(False, False), **round_it)
    return s


def chute():
    s = Solid("chute", "A pod's canopy, 24 wide, its lines meeting at its origin, under it.")
    # Fourteen gores, with a hem that turns in under them.
    rings = [(13.3, 11.5, 11.5), (14.3, 12.0, 12.0), (19.0, 10.6, 10.6), (22.3, 6.6, 6.6), (23.6, 0, 0)]
    s.lathe(rings, 14, lambda span, side: shifted(ORANGE if side % 2 else CREAM, 0, 0 if span else -8), axis="z", ends=(False, False))
    for k in range(7):
        angle = TAU * k / 7
        c, n = math.cos(angle) * 11.6, math.sin(angle) * 11.6
        s.tube([(0, 0, 0), (c, n, 13.5)], 0.14, 3, CREAM, (False, False))
    return s


def beacon():
    s = Solid("beacon", "A buoy with a lamp mast that calls a drop down, floating with its origin at the waterline.")
    rings = [(-4.5, 0), (-3.4, 1.4), (-1.6, 3.06), (1.1, 3.06), (1.6, 2.75), (2.2, 2.1)]
    s.lathe([(z, r, r) for z, r in rings], 12, lambda span, _side: IRON if span < 2 else (ORANGE if span == 2 else HAZARD), axis="z", phase=TAU / 24, ends=(None, STEEL_DARK))
    # A mast of three legs, a band of cream that the radar sees, a table.
    for k in range(3):
        angle = TAU * k / 3
        c, n = math.cos(angle), math.sin(angle)
        s.tube([(1.9 * c, 1.9 * n, 2.0), (0.5 * c, 0.5 * n, 9.0)], 0.27, 4, STEEL_LIGHT, (False, False))
    s.lathe([(4.9, 1.25, 1.25), (5.2, 1.4, 1.4), (6.2, 1.4, 1.4), (6.5, 1.25, 1.25)], 6, CREAM, axis="z", ends=(None, None))
    s.lathe([(8.9, 0.8, 0.8), (9.15, 1.15, 1.15), (9.45, 1.15, 1.15)], 8, IRON, axis="z", phase=EIGHTH)
    ring = [(1.1 * math.cos(TAU * k / 6), 1.1 * math.sin(TAU * k / 6)) for k in range(6)]
    s.loft([[(0, 0, 9.3)], [(x, y, 10.4) for x, y in ring], [(x, y, 11.2) for x, y in ring], [(0, 0, 12.3)]], LAMP)
    return s


def uplink_float():
    s = Solid("uplink_float", "The float of a base's uplink, 22 wide: a ring on the water and a dish that looks up, its cable from its middle down. Its origin is at the waterline.")
    rings = [(-3.6, 7.4, 7.4), (-2.6, 10.4, 10.4), (1.0, 11.0, 11.0), (2.6, 9.4, 9.4), (2.6, 6.4, 6.4), (-3.6, 6.4, 6.4)]
    s.lathe(rings + rings[:1], 16, lambda span, side: STEEL_DARK if span > 2 or span == 0 else (ORANGE if (side // 2) % 2 else CREAM), axis="z", ends=(False, False))
    for k in range(3):
        with s.at(rz=120 * k + 30):
            s.box((4.6, 0, 1.0), (6.4, 1.4, 1.2), IRON, taper=(1.0, 0.7))
            s.tube([(7.6, 0, 2.2), (1.4, 0, 11.6)], 0.5, 4, STEEL_LIGHT, (False, False))
    s.lathe([(-4.4, 1.0, 1.0), (-1.0, 2.2, 2.2), (2.4, 2.2, 2.2)], 8, IRON, axis="z", ends=(BLACK, STEEL))
    # The dish, and the mast of its lamp.
    with s.at(0, 0, 12.4, ry=-24):
        s.lathe([(-1.6, 1.2, 1.2), (0, 2.0, 2.0), (2.65, 6.4, 6.4), (0.5, 1.7, 1.7)], 12, lambda span, _side: CREAM if span == 2 else CREAM_DARK, axis="z", ends=(IRON, STEEL))
        s.tube([(0, 0, 0.4), (0, 0, 5.6)], 0.35, 4, STEEL_LIGHT, (False, False))
        s.gem((0, 0, 6.0), (0.8, 0.8, 0.8), HAZARD)
    s.tube([(-7.6, 0, 2.4), (-7.6, 0, 22.0)], 0.4, 4, STEEL_LIGHT, (False, False))
    s.gem((-7.6, 0, 23.0), (1.2, 1.2, 1.6), LAMP)
    return s


def trade_float():
    s = Solid("trade_float", "The large sub's float, which takes goods up: two bags of air over a net of crates, 26 tall, its origin in its middle.")
    for y in (-4.2, 4.2):
        s.ball((0, y, 8.0), (4.6, 4.5, 5.4), ORANGE if y < 0 else HAZARD, sides=10, levels=4)
        s.lathe([(6.6, 4.9, 4.9, 0, y), (8.0, 5.0, 5.0, 0, y)], 10, CREAM, axis="z", ends=(False, False))
    s.box((0, 0, 1.4), (8.0, 10.0, 1.2), IRON)
    for x, y in ((3.4, 4.4), (3.4, -4.4), (-3.4, 4.4), (-3.4, -4.4)):
        s.tube([(x, y, 1.4), (x * 1.2, y * 1.1, -11.0)], 0.32, 4, STEEL_LIGHT, (False, False))
    s.box((0, 0, -11.4), (10.4, 12.0, 1.0), STEEL_DARK)
    s.box((-0.8, -2.6, -8.0), (6.4, 5.0, 5.8), ("i", (40, -10)), top=("i", (40, 2)))
    s.box((0.8, 3.0, -8.6), (6.0, 4.6, 4.6), RUST_LIGHT, top=ORANGE)
    s.box((0.4, 0.4, -3.6), (4.6, 5.0, 3.0), CREAM_DARK, top=CREAM)
    # A strap round each of the large crates.
    s.box((-0.8, -2.6, -8.05), (1.2, 5.3, 6.1), IRON)
    s.box((0.8, 3.0, -8.65), (1.2, 4.9, 4.9), IRON)
    # What hums: the lamp and its horn under the bags.
    s.gem((0, 0, 14.6), (1.2, 1.2, 1.8), LAMP)
    s.tube([(0, 0, 3.0), (0, 0, 13.3)], 0.32, 4, STEEL_LIGHT, (False, False))
    s.lathe([(0, 1.2, 1.2), (3.2, 2.4, 2.4)], 8, STEEL_LIGHT, axis="z", ends=(None, BLACK))
    return s


def cradle():
    s = Solid("cradle", "The frame that carries a vessel down from orbit: 60 long, open below, four rockets at its corners.")
    for side in (-1, 1):
        s.box((0, side * 13, 12), (60, 2.4, 2.4), HAZARD)
        for x in (-28, 0, 28):
            s.tube([(x, side * 13, 12), (x, side * 13, -8), (x, side * 9, -12)], 1.0, 4, STEEL_DARK, (False, None))
        for x in (-28, 28):
            with s.at(x, side * 13, 14.5):
                s.lathe([(-6.6, 2.6, 2.6), (-3.4, 1.4, 1.4), (-2.0, 2.4, 2.4), (5.0, 2.4, 2.4), (8.0, 0, 0)], 8, lambda span, _side: BLACK if span == 0 else (STEEL if span == 1 else (CREAM if span == 2 else ORANGE)), axis="z")
    # The beams across meet the long ones' sides, those at the ends flush with them.
    for x in (-28.8, 0, 28.8):
        s.box((x, 0, 12), (2.4, 23.6, 2.4), STEEL_DARK)
    s.prism([(-9, 13.2), (9, 13.2), (6, 17), (-6, 17)], -5, 5, CREAM)
    s.gem((0, 0, 18.0), 1.4, LAMP)
    return s


def lifter():
    s = Solid("lifter", "A small rocket that takes goods up to orbit, 14 tall, standing on its fins with its origin at its foot.")
    rings = [(0.8, 1.7), (2.2, 0.9), (2.6, 2.1), (8.4, 2.1), (9.2, 2.1), (11.0, 1.78), (12.6, 1.1), (14.0, 0)]
    s.lathe([(z, r * 0.957, r * 0.957) for z, r in rings], 12, lambda span, _side: [BLACK, IRON, CREAM, HAZARD, ORANGE, ORANGE, ORANGE][span], axis="z", phase=TAU / 24)
    for k in range(4):
        with s.at(rz=90 * k):
            s.prism([(1.8, 5.2), (1.8, 2.4), (3.7, 0.0), (4.4, 0.0), (4.4, 1.8)], -0.25, 0.25, ORANGE)
    # The hatch, with a pane in it.
    panel(s, (1.95, 0, 6.2), (1.6, 2.4), IRON, 0.3, 0.16)
    panel(s, (2.24, 0, 6.6), (0.8, 0.8), "6", 0.06, 0.06)
    return s


# Stations and stores: each stands on the ground with its front to +x.


def terminal():
    s = Solid("terminal", "The order terminal: a stand with a sloped screen and a dish, its front to +x.")
    capped(s, (-0.4, 0, 0.6), (5.6, 6.4, 1.2), IRON, 0.3)
    s.prism([(-2.4, 1.2), (1.6, 1.2), (1.2, 8.2), (-2.4, 11.4)], -2.6, 2.6, CREAM)
    # The screen, sunk in a frame that lies on the slope.
    slope = []
    for off, grow in ((0.0, 0.34), (0.46, 0.3), (0.46, 0.0), (0.31, 0.0)):
        # Ends of the slope's line, drawn out along it, and off it by `off`.
        low = (1.36 + grow * 0.747, 8.06 - grow * 0.664)
        high = (-1.81 - grow * 0.747, 10.87 + grow * 0.664)
        slope.append([(x + off * 0.664, side * (2.0 + grow), z + off * 0.747) for (x, z), side in ((low, -1), (low, 1), (high, 1), (high, -1))])
    s.loft(slope, IRON, (False, lit(("6", (0, 12)))))
    # The shelf, its keys and a knob.
    s.prism([(1.3, 6.8), (3.0, 7.3), (3.0, 7.8), (1.3, 7.9)], -2.4, 2.4, STEEL_DARK)
    s.box((2.6, -0.7, 7.85), (0.5, 2.6, 0.24), CREAM, taper=(0.8, 0.94))
    s.box((1.95, -0.7, 7.9), (0.5, 2.6, 0.24), CREAM, taper=(0.8, 0.94))
    s.lathe([(7.7, 0.42, 0.42, 2.3, 1.5), (8.12, 0.3, 0.3, 2.3, 1.5)], 6, RED, axis="z", ends=(False, None))
    # A cheek at each side, its outer edge cut.
    cheek = [(-2.6, 1.2), (1.9, 1.2), (1.5, 8.2), (-2.4, 11.9)]
    inner = [(-2.4, 1.2), (1.66, 1.2), (1.3, 8.1), (-2.22, 11.5)]
    for side in (-1, 1):
        s.loft([[(x, side * y, z) for x, z in shape] for y, shape in ((2.6, cheek), (2.9, cheek), (3.1, inner))], ORANGE)
    # The hatch with two louvers.
    panel(s, (1.45, 0, 3.6), (3.4, 2.8), IRON, 0.35, 0.18)
    for z in (3.1, 4.1):
        s.prism([(1.75, z - 0.3), (2.0, z - 0.3), (1.75, z + 0.3)], -1.2, 1.2, STEEL_DARK)
    s.tube([(-2.0, 1.6, 11), (-2.0, 1.6, 15.4)], 0.3, 6, STEEL_LIGHT, (False, False))
    with s.at(-1.6, 1.6, 15.6, ry=-35):
        s.lathe([(0.0, 0.5, 0.5), (1.2, 2.2, 2.2), (0.55, 0.7, 0.7)], 10, lambda span, _side: STEEL if span else CREAM, ends=(None, STEEL))
        s.tube([(0.5, 0, 0), (2.6, 0, 0)], [0.18, 0.18], 4, RED)
    return s


def bench():
    s = Solid("bench", "The crafting bench: a table with a press over it, a vise and drawers, its front to +x.")
    capped(s, (0, 0, 6.8), (7.0, 13.0, 1.2), STEEL, 0.3, top=STEEL_LIGHT)
    for y in (-5.4, 5.4):
        # A leg with a foot before and behind.
        s.prism([(-2.9, 0), (2.9, 0), (2.9, 1.0), (2.2, 2.2), (2.2, 6.2), (-2.2, 6.2), (-2.2, 2.2), (-2.9, 1.0)], y - 0.8, y + 0.8, IRON, ends=(False, False))
        for end in (-0.8, 0.8):
            s.quad((-2.2, y + end, 2.2), (2.2, y + end, 2.2), (2.2, y + end, 6.2), (-2.2, y + end, 6.2), IRON)
            s.fan([(-2.9, y + end, 0), (2.9, y + end, 0), (2.9, y + end, 1.0), (2.2, y + end, 2.2), (-2.2, y + end, 2.2), (-2.9, y + end, 1.0)], IRON)
    s.box((0.1, -2.6, 3.8), (5.2, 4.2, 4.6), ORANGE)
    for z in (2.55, 4.85):
        panel(s, (2.7, -2.6, z), (3.8, 2.0), ORANGE, 0.2, 0.14)
        s.box((3.05, -2.6, z + 0.3), (0.4, 2.0, 0.5), STEEL_LIGHT, taper=(0.6, 0.9))
    # The press: an arch, and a head with a lit ring.
    for y in (0.6, 5.2):
        s.box((-1.6, y, 10.4), (1.6, 0.9, 6.2), HAZARD)
    s.soft_box((-1.0, 2.9, 14.0), (3.6, 6.0, 1.6), HAZARD, cut=0.4, axis="y")
    s.lathe([(9.6, 0.5, 0.5, -0.4, 2.9), (10.6, 1.35, 1.35, -0.4, 2.9), (12.6, 1.35, 1.35, -0.4, 2.9), (12.9, 1.0, 1.0, -0.4, 2.9), (13.3, 1.0, 1.0, -0.4, 2.9)], 8, lambda span, _side: IRON if span == 3 else STEEL_DARK, axis="z", phase=EIGHTH, ends=(LAMP, False))
    capped(s, (-0.4, 2.9, 7.7), (3.4, 3.4, 0.6), IRON, 0.24, top="6")
    # A vise: two jaws and the screw through them.
    s.box((1.5, -4.6, 8.2), (0.9, 1.7, 1.7), IRON, taper=(0.8, 1.0))
    s.box((2.7, -4.6, 8.3), (0.6, 1.6, 1.5), IRON, taper=(0.8, 1.0))
    s.tube([(1.5, -4.6, 8.1), (3.5, -4.6, 8.1)], 0.24, 4, STEEL_LIGHT)
    # A back board with a hammer, a wrench, a chisel and a lamp pen on it.
    s.box((-3.1, -2.8, 10.4), (0.5, 6.2, 5.4), CREAM_DARK)
    s.box((-2.7, -4.8, 10.3), (0.4, 0.4, 2.8), WOOD)
    s.box((-2.7, -4.8, 11.9), (0.6, 1.3, 0.8), RED, taper=(1.0, 0.8))
    s.box((-2.7, -3.3, 10.5), (0.4, 0.5, 2.6), STEEL_LIGHT)
    s.box((-2.7, -3.3, 12.0), (0.4, 1.0, 0.6), STEEL_LIGHT, taper=(1.0, 0.6))
    s.box((-2.7, -2.0, 11.4), (0.5, 0.6, 1.4), HAZARD)
    s.box((-2.7, -2.0, 9.9), (0.3, 0.3, 1.7), STEEL_LIGHT)
    s.box((-2.7, -0.8, 10.6), (0.5, 0.6, 3.0), "6", taper=(0.8, 0.6))
    return s


def locker():
    s = Solid("locker", "A locker of two doors, 14 tall, its front to +x.")
    capped(s, (0, 0, 7.2), (4.6, 8.0, 13.6), CREAM_DARK, 0.3, top=STEEL)
    s.box((0, 0, 0.4), (5.0, 8.4, 0.8), IRON)
    for y in (-2.0, 2.0):
        out = 1 if y > 0 else -1
        panel(s, (2.3, y, 7.3), (3.7, 12.2), CREAM, 0.4, 0.2)
        # A handle that stands off its door, and two hinges.
        s.prism([(2.6, 6.2), (3.0, 6.5), (3.0, 8.3), (2.6, 8.6)], y - out * 1.5, y - out * 1.1, IRON)
        for z in (4.6, 10.0):
            s.box((2.6, y + out * 1.78, z), (0.44, 0.3, 1.1), STEEL_DARK)
        # Louvers over a name plate.
        for z in (10.9, 11.6, 12.3):
            s.prism([(2.68, z - 0.2), (2.9, z - 0.2), (2.68, z + 0.22)], y - 1.1, y + 1.1, IRON)
        panel(s, (2.69, y, 9.4), (1.5, 0.8), STEEL_LIGHT, 0.08, 0.06)
        panel(s, (2.69, y, 3.0), (3.4, 1.0), HAZARD, 0.1, 0.05)
    return s


def crate(name, note, key, light):
    s = Solid(name, note)
    s.box((0, 0, 2.6), (6.4, 5.6, 4.4), key)
    # The lid, a little over the box.
    capped(s, (0, 0, 5.05), (6.4, 5.8, 1.1), key, 0.24, top=light)
    for side in (-1, 1):
        # An iron frame round each end, its panel, and a handle.
        end = [(3.0, 0.1), (3.0, 5.35), (2.45, 5.9), (-2.45, 5.9), (-3.0, 5.35), (-3.0, 0.1)]
        s.prism(end, side * 2.6, side * 3.6, IRON, axis="x")
        with s.at(rz=0 if side > 0 else 180):
            panel(s, (3.58, 0, 3), (4.4, 4.2), key, 0.14, 0.14)
            s.box((3.72, 0, 3.7), (0.1, 2.0, 0.5), IRON)
    for x in (-1.1, 1.1):
        s.box((x, 2.95, 4.4), (0.5, 0.3, 1.6), STEEL_LIGHT, taper=(0.8, 1.0))
    with s.at(rz=90):
        panel(s, (2.8, 0, 2.1), (3.2, 2.2), CREAM, 0.06, 0.05)
    return s


def anchor():
    s = Solid("boat_anchor", "The boat's anchor, 14 tall, hung by its ring, which is at its origin.")
    s.hoop((0, 0, 0), 1.1, 0.3, 8, IRON, axis="y")
    # The shank, its edges cut, wider at the crown; the stock, with a knob at each end.
    s.loft([[(x, y, z) for x, y in cut_rect(0.6 * k, 0.5 * k, 0.18)] for z, k in ((-1.1, 0.8), (-2.2, 1.0), (-12.1, 1.15))], IRON)
    s.lathe([(y, r, r, 0, -2.8) for y, r in ((-3.0, 0.42), (-2.8, 0.66), (-2.2, 0.66), (-2.0, 0.46), (2.0, 0.46), (2.2, 0.66), (2.8, 0.66), (3.0, 0.42))], 6, lambda span, _side: IRON if span == 3 else STEEL_DARK, axis="y")
    s.tube([(-5.0, 0, -8.8), (-4.5, 0, -10.6), (-3.1, 0, -12.2), (0, 0, -13.2), (3.1, 0, -12.2), (4.5, 0, -10.6), (5.0, 0, -8.8)], [0.3, 0.55, 0.8, 1.0, 0.8, 0.55, 0.3], 5, IRON, phase=-TAU / 20)
    # A fluke on each arm, thick in its middle.
    for side in (-1, 1):
        s.loft([[(side * 5.4, 0, -7.6)], [(side * 4.1, 1.4, -9.5), (side * 4.5, 0, -9.6), (side * 4.1, -1.4, -9.5), (side * 3.7, 0, -9.0)], [(side * 3.1, 0.8, -10.75), (side * 3.5, 0, -11.1), (side * 3.1, -0.8, -10.75), (side * 2.9, 0, -10.4)]], IRON)
    return s


def flag():
    s = Solid("marker", "A small marker flag on a pole, 10 tall, to mark a place on the seabed.")
    s.tube([(0, 0, -1), (0, 0, 10)], 0.3, 6, STEEL_LIGHT)
    # A pennant that waves a little.
    s.quad((0, 0, 10), (0, 0, 6.6), (2.1, 0.32, 7.32), (2.1, 0.32, 9.28), ORANGE)
    s.quad((2.1, 0.32, 9.28), (2.1, 0.32, 7.32), (3.7, -0.18, 7.86), (3.7, -0.18, 8.74), ("r", (-20, 5)))
    s.flat((3.7, -0.18, 8.74), (3.7, -0.18, 7.86), (5.0, 0.1, 8.3), ORANGE)
    s.ball((0, 0, 10.6), (0.6, 0.68, 0.6), LAMP, sides=6, levels=1)
    return s


# Things to pick up, craft and carry: 3 to 5 units, each on the ground.


def ingot(name, note, key, light):
    s = Solid(name, note)
    for x, y, z in ((0, -1.0, 0.6), (0, 1.0, 0.6), (0, 0, 1.7)):
        rings = [rect_at(x, y, z + h, 4.2 * a, 1.7 * b) for h, a, b in ((-0.55, 1.0, 1.0), (0.38, 0.88, 0.74), (0.55, 0.8, 0.58))]
        s.loft(rings, lambda span, _side: light if span else key, (key, light))
    return s


def plate_stack():
    s = Solid("item_plate", "Plates of steel, stacked.")
    for k in range(3):
        with s.at(0, 0, 0.3 + k * 0.6, rz=k * 9):
            s.prism(cut_rect(2.34, 1.84, 0.34), -0.225, 0.225, STEEL if k % 2 else STEEL_LIGHT, axis="z")
    return s


def wire():
    s = Solid("item_wire", "A reel of wire.")
    with s.at(0, 0, 1.6):
        s.lathe([(-1.4, 1.5, 1.5), (-1.3, 1.6, 1.6), (-1.1, 1.6, 1.6), (-1.1, 1.15, 1.15), (1.1, 1.15, 1.15), (1.1, 1.6, 1.6), (1.3, 1.6, 1.6), (1.4, 1.5, 1.5)], 12, lambda span, _side: ("r", (-16, 0)) if span == 3 else IRON, axis="y")
    return s


def circuit():
    s = Solid("item_circuit", "A circuit board.")
    s.box((0, 0, 0.3), (4.0, 3.0, 0.4), "h", top="i")
    s.box((0.4, 0.2, 0.8), (1.4, 1.4, 0.6), BLACK, top=STEEL_DARK, taper=(0.84, 0.84))
    for x, y in ((-1.4, 0.9), (-1.4, -0.9)):
        s.box((x, y, 0.7), (0.5, 0.7, 0.5), HAZARD, taper=(0.8, 0.8))
    for x in (0.9, 1.55):
        s.lathe([(0.45, 0.26, 0.26, x, -1.05), (0.95, 0.26, 0.26, x, -1.05)], 6, HAZARD, axis="z", ends=(False, STEEL_LIGHT))
    s.box((0.2, 1.3, 0.55), (2.4, 0.3, 0.2), ("s", (0, 6)))
    return s


def battery():
    s = Solid("item_battery", "A battery with a lit gauge.")
    s.soft_box((0, 0, 1.4), (4.2, 2.4, 2.4), HAZARD, cut=0.5, ends=(False, False))
    for side in (-1, 1):
        rings = [[(side * x, y * k, 1.4 + z * k) for y, z in cut_rect(1.35, 1.35, 0.55)] for x, k in ((1.7, 1.0), (2.3, 1.0), (2.5, 0.8))]
        s.loft(rings, IRON, (None, STEEL))
    s.box((0, 0, 2.65), (2.2, 0.8, 0.2), LAMP)
    for side in (-1, 1):
        with s.at(rz=90 * side):
            panel(s, (1.18, 0, 1.4), (2.0, 1.0), BLACK, 0.06, 0.05)
    return s


def glass_pane():
    s = Solid("item_glass", "Two panes of glass leaning on each other.")

    def pane(wide, high, key, glint):
        half, cut = wide / 2, 0.45
        s.prism([(half, 0), (half, high - cut), (half - cut, high), (cut - half, high), (-half, high - cut), (-half, 0)], -0.175, 0.175, key, axis="x")
        # The light across it, on both sides.
        for x in (-0.21, 0.21):
            s.quad((x, -half * 0.75, high * 0.3), (x, -half * 0.35, high * 0.3), (x, half * 0.45, high * 0.85), (x, half * 0.05, high * 0.85), glint)

    with s.at(0, 0, 0, ry=18):
        pane(3.4, 3.8, GLASS_LIGHT, "7")
    with s.at(0.4, 0.3, 0, ry=-22):
        pane(2.8, 3.2, "7", ("7", (0, 12)))
    return s


def sealant():
    s = Solid("item_sealant", "A can of sealant.")
    s.lathe([(0, 1.3, 1.3), (0.8, 1.35, 1.35), (2.4, 1.35, 1.35), (3.1, 1.3, 1.3), (3.5, 0.9, 0.9), (3.8, 0.42, 0.42), (4.6, 0.26, 0.26)], 12, lambda span, _side: ORANGE if span == 1 else (STEEL_LIGHT if span == 3 else CREAM), axis="z", ends=(None, IRON))
    return s


def medkit():
    s = Solid("item_medkit", "A medical kit.")
    s.soft_box((0, 0, 1.5), (3.92, 1.8, 2.8), CREAM, cut=0.4)
    # The seam of its lid, a clasp at each end, and the handle.
    s.box((0, 0, 2.11), (4.06, 1.88, 0.18), CREAM_DARK)
    for side in (-1, 1):
        s.box((side * 1.96, 0, 2.1), (0.2, 0.5, 0.6), IRON)
        s.box((0, side * 0.95, 1.5), (0.6, 0.15, 1.8), ("i", (10, 0)))
        s.box((0, side * 0.95, 1.5), (1.8, 0.15, 0.6), ("i", (10, 0)))
    s.tube([(-0.85, 0, 2.8), (-0.65, 0, 3.3), (0.65, 0, 3.3), (0.85, 0, 2.8)], 0.19, 4, IRON, (False, False))
    return s


def canister():
    s = Solid("item_canister", "A canister of gas or air.")
    rings = [(0, 1.1), (0.3, 1.35), (0.5, 1.4), (3.3, 1.4), (3.75, 1.1), (4.05, 0.62), (4.1, 0.46), (4.35, 0.46)]
    s.lathe([(z, r, r * 0.91) for z, r in rings], 10, lambda span, _side: [IRON, IRON, "h", STEEL_LIGHT, STEEL_LIGHT, IRON, IRON][span], axis="z", ends=(None, False))
    # The wheel of its valve.
    s.lathe([(4.3, 0.55, 0.55), (4.4, 0.7, 0.66), (4.65, 0.7, 0.66), (4.8, 0.52, 0.52)], 8, IRON, axis="z")
    return s


def core():
    s = Solid("item_core", "A lumen core: the trench's ore in a cage, for deep machines.")
    ring = [(1.2 * math.cos(TAU * (k + 0.5) / 6), 1.2 * math.sin(TAU * (k + 0.5) / 6)) for k in range(6)]
    s.loft([[(0, 0, 0.3)], [(x, y, 1.75) for x, y in ring], [(x * 0.92, y * 0.92, 2.65) for x, y in ring], [(0, 0, 4.1)]], LAMP)
    for z in (0.3, 4.1):
        s.lathe([(z - 0.3, 1.6, 1.56), (z + 0.3, 1.6, 1.56)], 10, IRON, axis="z")
    for k in range(3):
        with s.at(rz=120 * k):
            s.box((1.25, 0, 2.2), (0.35, 0.35, 3.8), STEEL_LIGHT)
    return s


def salvage():
    s = Solid("item_salvage", "A bundle of scrap from a wreck.")
    # A girder, a pipe over it, a bent plate under them and a nut.
    with s.at(0, 0, 0.9, rz=20, ry=8):
        for y in (-0.48, 0.48):
            s.box((0, y, 0), (4.4, 0.24, 0.8), RUST_LIGHT)
        s.box((0, 0, 0), (4.3, 0.8, 0.24), RUST)
    with s.at(0.3, 0.6, 1.24, rz=-40, ry=-14):
        s.lathe([(-1.9, 0.38, 0.38), (1.5, 0.38, 0.38), (1.5, 0.48, 0.48), (1.9, 0.48, 0.48), (1.86, 0.3, 0.3)], 6, lambda span, _side: STEEL_DARK if span in (1, 2) else IRON, phase=TAU / 12, ends=(BLACK, BLACK))
    with s.at(-0.4, -0.7, 1.2, rz=70):
        edge = [(-1.3, -0.14), (0.3, -0.14), (1.3, 0.2)]
        s.loft([[(x, -0.9, z - 0.01), (x, 0.9, z - 0.01), (x, 0.9 - 0.25 * (k % 2), z + 0.28), (x, -0.9, z + 0.28)] for k, (x, z) in enumerate(edge)], RUST)
    s.lathe([(0.6, 0.8, 0.8, 1.2, -0.9), (1.4, 0.8, 0.8, 1.2, -0.9), (1.36, 0.42, 0.42, 1.2, -0.9), (0.9, 0.42, 0.42, 1.2, -0.9)], 6, lambda span, _side: STEEL_DARK if span == 2 else STEEL, axis="z", ends=(None, BLACK))
    return s


def simple_gem(name, note, key):
    s = Solid(name, note)
    s.gem((0, 0, 0), 1, key)
    return s


def bubble():
    s = Solid("bubble", "A bubble.")
    s.ball((0, 0, 0), 1, lambda span, _side: "7" if span > 0 else "6", sides=7, levels=2)
    return s


def blast(name, note, ball, points):
    s = Solid(name, note)
    s.ball((0, 0, 0), 0.8, ball, sides=7, levels=3)
    for x, y, z in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)):
        s.gem((x * 0.62, y * 0.62, z * 0.62), (0.38 if x else 0.3, 0.38 if y else 0.3, 0.38 if z else 0.3), points)
    return s


SOLIDS = [
    sub(),
    sub_2(),
    sub_pods(),
    sub_pods_2(),
    *paints("sub_paint", "The PIKE's painted plates and fins.", sub_paint),
    sub_plate(),
    sub_hold(),
    sub_gun(),
    sub_prop(),
    torpedo(),
    pod("pod", "A supply pod from orbit, shut and floating: 16 tall, its origin in its middle.", False),
    pod("pod_open", "The pod with its four doors down.", True),
    chute(),
    beacon(),
    uplink_float(),
    trade_float(),
    cradle(),
    lifter(),
    terminal(),
    bench(),
    locker(),
    crate("crate_a", "A crate of stores.", ("i", (40, -10)), ("i", (40, 2))),
    crate("crate_b", "A crate of ore.", RUST_LIGHT, ORANGE),
    crate("crate_c", "A crate from orbit.", CREAM_DARK, CREAM),
    anchor(),
    flag(),
    ingot("item_copper", "Ingots of copper.", ("q", (-20, 2)), ("s", (-20, 0))),
    ingot("item_cobalt", "Ingots of cobalt.", ("5", (44, 0)), ("6", (44, -4))),
    ingot("item_steel", "Ingots of steel.", STEEL, STEEL_LIGHT),
    plate_stack(),
    wire(),
    circuit(),
    battery(),
    glass_pane(),
    sealant(),
    medkit(),
    canister(),
    core(),
    salvage(),
    blast("blast", "A lump of a blast's fire, which the game grows, at its hottest.", "t", "8"),
    blast("blast_warm", "The same as it cools.", ("s", (-14, -2)), ("s", (-4, 4))),
    blast("blast_low", "The same as it goes out.", ("v", (14, -4)), ("r", (-24, -4))),
    blast("blast_core", "The flash a blast begins with.", "8", "8"),
    bubble(),
    simple_gem("speck", "A speck adrift in the water, which the game makes small.", "O"),
]
