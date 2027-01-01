"""Writes assets/vessels.mesh: the large sub's outside and the bases' parts.

Run it from the game's folder: `python scripts/vessels.py`. It builds on the
toolkit of `mesh.py` and the colors of `colors.py`, as `models.py` does. Each
solid faces +x with its origin where the craft's frame has its own, z up. A
craft's outside is three solids laid beside each other: what is never painted,
`NAME`, what takes the paint, `NAME_paint_N`, and what takes the trim,
`NAME_trim_N`, one of each for every paint of `colors.py`, since a
solid's colors are the file's. In here a face's color is a palette key, or
`paint` or `trim`, with `+` or `-` after it for a shade up or down. The sizes
are the plan's in `src/craft/grampus.rs` and `src/base/plan.rs`: keep them.
"""

import math

from colors import *
from mesh import Solid, TAU, cut_rect, section, write

EIGHTH = TAU / 16

FILE = []


# The GRAMPUS, the large sub: 360 long, 72 wide and high. A blunt brow over a
# visor of glass, a flat back, a chine along each side, a sail like a fin.

# Its section, from the top's starboard corner round by starboard to the keel
# and up by port: 12 corners, as shares of the half beam and the half height.
SECTION = [(0.34, 1.0), (0.77, 0.78), (0.985, 0.32), (1.0, -0.24), (0.78, -0.74), (0.34, -1.0)]
SECTION = SECTION + [(-y, z) for y, z in reversed(SECTION)]

# (x, half its beam, half its height, its middle's height)
HULL = [
    (178, 10, 6, -10),
    (172, 20, 15, -6),
    (160, 27.5, 24, -2.5),
    (142, 32.5, 31.5, -0.8),
    (120, 35.4, 35.4, 0),
    (74, 36, 36, 0),
    (28, 36, 36, 0),
    (-18, 36, 36, 0),
    (-64, 36, 36, 0),
    (-106, 34.6, 34.6, 0),
    (-138, 28, 28, 1.5),
    (-162, 17, 17, 3),
    (-177, 8, 8, 4),
]

# The rings between them that round her bow and her stern, by the plate each is in.
BETWEEN = {2: (151.5, 30.6, 28.4, -1.5), 3: (131.5, 34.4, 33.9, -0.3), 10: (-151, 23.3, 23.3, 2.2)}


def off_corners(shape, cut, less=()):
    """A shape of two measures with each corner cut in two, `cut` from it along
    both sides: twice the corners, the one toward the corner before first.
    `less` has (corner, 0 before it or 1 after it, its own cut)."""
    less = {(k, way): own for k, way, own in less}
    out = []
    for k, (y, z) in enumerate(shape):
        for way, (ty, tz) in enumerate((shape[k - 1], shape[(k + 1) % len(shape)])):
            share = less.get((k, way), cut) / math.hypot(ty - y, tz - z)
            out.append((y + (ty - y) * share, z + (tz - z) * share))
    return out


# The section as the plates have it, its corners rounded off: side 2k is the
# bevel at corner k, side 2k + 1 the flat from it to the next. The flat along her
# flank, the trim's, is cut less at both its ends, to stay as broad as it was.
ROUND = off_corners(SECTION, 0.125, ((2, 1, 0.07), (3, 0, 0.045), (9, 0, 0.07), (8, 1, 0.045)))


def hull_ring(x, wide, high, dz, grow=0.0):
    # At the very bow the bevels run out to nothing.
    shape = ROUND if x < 178 else [corner for corner in SECTION for _ in range(2)]
    return [(x, y * (wide + grow), dz + z * (high + grow)) for y, z in shape]


def hull_side(z):
    """How far off the middle the plates are at a height, amidships."""
    points = [(y * 36, h * 36) for y, h in ROUND[:12]]
    for (y0, z0), (y1, z1) in zip(points, points[1:]):
        if z1 <= z <= z0:
            return y0 + (y1 - y0) * (z - z0) / (z1 - z0)
    return 12.0


# What more than one thing here is made with.


def inset(shape, by):
    """A shape that bulges everywhere with each side moved in."""
    turn = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(shape, shape[1:] + shape[:1]))
    turn = 1 if turn > 0 else -1
    out = []
    for k, p in enumerate(shape):
        ways = []
        for a, b in ((shape[k - 1], p), (p, shape[(k + 1) % len(shape)])):
            long = math.hypot(b[0] - a[0], b[1] - a[1])
            ways.append((-turn * (b[1] - a[1]) / long, turn * (b[0] - a[0]) / long))
        (ax, ay), (bx, by_) = ways
        share = by / (1 + ax * bx + ay * by_)
        out.append((p[0] + (ax + bx) * share, p[1] + (ay + by_) * share))
    return out


def plump(s, shape, low, high, key, axis="y", cut=0.4, ends=(None, None)):
    """A `prism` with the edges of its two ends cut. An end of False is open
    and has no cut: it lies on something."""

    def put(p, t):
        return {"y": (p[0], t, p[1]), "z": (p[0], p[1], t), "x": (t, p[0], p[1])}[axis]

    less, way = inset(shape, cut), 1 if high > low else -1
    rings = [(shape, low)] if ends[0] is False else [(less, low), (shape, low + cut * way)]
    rings += [(shape, high)] if ends[1] is False else [(shape, high - cut * way), (less, high)]
    s.loft([[put(p, t) for p in ring] for ring, t in rings], key, ends)


def pad(s, center, size, key, way="x", cut=0.3, top=None, corner=0.0):
    """A box on something, its far face cut round and its near one open. `way`
    is where that face looks: an axis, with a `-` before it for back along it.
    `corner` cuts its four corners too."""
    axis = way[-1]
    n = "xyz".index(axis)
    a, b = (m for m in range(3) if m != n)
    w, h, half = size[a] / 2, size[b] / 2, size[n] / 2 * (-1 if way[0] == "-" else 1)
    shape = cut_rect(w, h, corner) if corner else [(w, -h), (w, h), (-w, h), (-w, -h)]
    shape = [(center[a] + p, center[b] + q) for p, q in shape]
    plump(s, shape, center[n] - half, center[n] + half, key, axis, cut, (False, top))


def eased(path, cut):
    """A way with its corners cut, for a pipe that bends."""
    out = [path[0]]
    for a, p, b in zip(path, path[1:], path[2:]):
        for to in (a, b):
            share = min(0.45, cut / math.dist(p, to))
            out.append(tuple(p[n] + (to[n] - p[n]) * share for n in range(3)))
    return out + [path[-1]]


def wing(s, root, tip, thick, key, axis="z", mid=0.0, sharp=False, end=None):
    """A fin from its root to its tip, each from its leading edge to its
    trailing one: thickest a quarter back, thin at both edges. It lies flat
    across `axis` at `mid`, and its root is open. `sharp` is a plainer one, its
    tip as thin as keeps the flat behind its thickest part one plane."""
    shares = [(0, 0), (0.3, 1), (1, 0), (0.3, -1)] if sharp else [(0, 0), (0.2, 1), (0.75, 0.8), (1, 0), (0.75, -0.8), (0.2, -1)]
    off = lambda lead, trail: abs((lead[0] - trail[0]) * (tip[1][1] - root[1][1]) - (lead[1] - trail[1]) * (tip[1][0] - root[1][0]))
    rings = []
    for (lead, trail), deep in ((root, thick), (tip, thick * (off(*tip) / off(*root) if sharp else 0.7))):
        ring = []
        for along, out in shares:
            a, b = (lead[n] + (trail[n] - lead[n]) * along for n in range(2))
            t = mid + out * deep
            ring.append((a, b, t) if axis == "z" else (a, t, b))
        rings.append(ring)
    s.loft(rings, key, (False, end))


def grampus():
    s = Solid("grampus", "The large sub, 360 long, but its paint and trim.")
    rings, plates = [], []
    for plate, ring in enumerate(HULL):
        rings.append(ring)
        plates.append(plate)
        if plate in BETWEEN:
            rings.append(BETWEEN[plate])
            plates.append(plate)

    def skin(span, side):
        # Sides of the section: 0 the starboard shoulder, 1 and 2 its flank, 3
        # the bilge, 4 the belly's edge, 5 the keel, then up the port side, 11
        # the back. A bevel goes with the side it is cut for: see `bevel`.
        span = plates[span]
        bevel, side = side % 2 == 0, side // 2
        if bevel:
            corner = min(side, 11 - side)
            side = (0, 0, 1, 3, 4, 4)[corner]
        elif side <= 10:
            side = min(side, 10 - side)
        if span <= 3:
            if side in (1, 2) and span >= 1:
                return GLASS_LIGHT if (span + side) % 2 else GLASS
            if side in (0, 11):
                return "paint" if span else "trim"
            return IRON if side >= 3 else "trim"
        if span >= 10:
            return IRON if span == 11 else STEEL_DARK
        if side == 11:
            return "paint+" if span % 2 else "paint"
        if side == 0:
            return "paint" if span % 2 else "paint-"
        if side == 1:
            return CREAM if span % 2 else CREAM_DARK
        if side == 2:
            return "trim" if span % 2 else "trim-"
        return IRON if (span + side) % 2 else ("L", (0, -3))

    s.loft([hull_ring(*r) for r in rings], skin, ends=(IRON, BLACK))
    return s


def side_window(s, x0, x1, side, z0, z1):
    """A window in her flank: a round-cornered frame proud of the plates, and a
    pane set back in it, a part of it lit."""
    low, high = hull_side(z0), hull_side(z1)

    def at(x, z, out):
        return (x, side * (low + (high - low) * (z - z0) / (z1 - z0) + out), z)

    def outline(grow, cut):
        mid = ((x0 + x1) / 2, (z0 + z1) / 2)
        shape = cut_rect((x1 - x0) / 2 + grow, (z1 - z0) / 2 + grow, cut)
        return [(mid[0] + x, mid[1] + z) for x, z in shape]

    # The pane stands clear of a rib that it goes over.
    deep = 0.15 + max(hull_side(z0 + (z1 - z0) * k / 20) + 0.7 - at(0, z0 + (z1 - z0) * k / 20, 0)[1] * side for k in range(21))
    frame = [(1.8, -0.8, 2.4), (1.5, deep + 0.7, 2.3), (0.2, deep + 0.8, 1.8), (0.0, deep, 1.7)]
    s.loft([[at(x, z, out) for x, z in outline(grow, cut)] for grow, out, cut in frame], lambda span, _side: STEEL if span == 1 else STEEL_DARK, ends=(False, False))
    # The pane, cut by a line that leans: dim before it and lit behind it.
    pane = outline(0.0, 1.7)
    split = x0 + (x1 - x0) * 0.6
    over = lambda p: p[0] - split - 3 * (p[1] - z0) / (z1 - z0)
    dim, lit_part = [], []
    for p, q in zip(pane, pane[1:] + pane[:1]):
        (dim if over(p) < 0 else lit_part).append(p)
        if over(p) * over(q) < 0:
            share = over(p) / (over(p) - over(q))
            cut = tuple(p[n] + (q[n] - p[n]) * share for n in range(2))
            dim.append(cut)
            lit_part.append(cut)
    s.fan([at(x, z, deep) for x, z in dim], GLASS_LIGHT)
    s.fan([at(x, z, deep) for x, z in lit_part], LAMP)


def hull_hatch(s, seat):
    """A round hatch on the plates, its wheel over it, z out of the hull, from
    `seat` under its origin."""
    s.lathe([(seat, 8, 8), (0.7, 8, 8), (1.5, 7.3, 7.3), (1.5, 6.4, 6.4), (2.0, 5.6, 5.6)], 10, lambda span, _side: STEEL if span in (1, 3) else STEEL_DARK, axis="z", phase=EIGHTH, ends=(False, "trim"))
    s.lathe([(1.9, 1.0, 1.0), (3.0, 0.7, 0.7)], 6, STEEL_DARK, axis="z", ends=(False, None))
    rim = [(3.0 * math.cos(TAU * k / 10), 3.0 * math.sin(TAU * k / 10), 2.7) for k in range(10)]
    s.loft([[(x * g, y * g, z + up) for x, y, z in rim] for g, up in ((0.86, 0.3), (1.14, 0.3), (1.0, -0.4), (0.86, 0.3))], HAZARD, ends=(False, False))
    for k in range(3):
        with s.at(rz=120 * k):
            s.tube([(0.6, 0, 2.7), (2.8, 0, 2.7)], 0.32, 3, HAZARD, ends=(False, False))


# The sail from the plates up: how high, and half of its outline from its nose
# back to its tail, each corner with how much higher it is.
SAIL = [
    (34.5, [(78, 0, 0), (73, 4.7, 0), (61, 8.5, 0), (24, 8.1, 0), (11.5, 3.8, 0), (6, 0, 0)]),
    (40.5, [(69, 0, 0), (65, 4.0, 0), (55.5, 7.4, 0), (21.6, 7.1, 0), (9.4, 3.3, 0), (4.3, 0, 0)]),
    (48, [(62, 0, 0), (58.6, 3.7, 0), (51.5, 6.8, 0), (20, 6.5, 0), (8, 3.0, 0), (3, 0, 0)]),
    (57, [(52, 0, 0), (49.6, 2.7, 0), (44.5, 5.0, 0), (18, 4.7, 0.4), (8, 2.2, 1.2), (3, 0, 2)]),
]


def sail_ring(level):
    z, half = SAIL[level]
    shape = half + [(x, -y, up) for x, y, up in reversed(half[1:-1])]
    return [(x, y, z + up) for x, y, up in shape]


def sail_at(corner, z, side, out=0.0):
    """Where a corner of the sail's upper half is at a height, a little proud."""
    (z0, low), (z1, high) = SAIL[2], SAIL[3]
    share = (z - z0) / (z1 - z0)
    x, y = (low[corner][n] + (high[corner][n] - low[corner][n]) * share for n in range(2))
    return (x + out * 0.6, side * (y + out), z)


def grampus_more(s):
    """What stands proud of the plates."""
    # Ribs where the plates meet.
    for x, wide, high, dz in HULL[4:10]:
        near, far = hull_ring(x - 0.9, wide, high, dz, 0.7), hull_ring(x + 0.9, wide, high, dz, 0.7)
        s.loft([hull_ring(x - 1.4, wide, high, dz, -0.9), near, far, hull_ring(x + 1.4, wide, high, dz, -0.9)], lambda span, _side: STEEL if span == 1 else STEEL_DARK, ends=(False, False))
    # The visor's frame: along its top and foot, and posts across it.
    bow = HULL[1:3] + [BETWEEN[2], HULL[3], BETWEEN[3], HULL[4]]
    for side in (-1, 1):
        for (y, z), r, sides in ((ROUND[3], 1.1, 5), (ROUND[6], 1.1, 5), (ROUND[5], 0.7, 5)):
            s.tube([(x, side * y * (wide + 0.4), dz + z * (high + 0.4)) for x, wide, high, dz in bow], r, sides, STEEL_DARK)
        for x, wide, high, dz in HULL[1:4]:
            s.tube([(x, side * ROUND[c][0] * (wide + 0.4), dz + ROUND[c][1] * (high + 0.4)) for c in (3, 4, 5, 6)], 0.8, 5, STEEL_DARK)
    # The brow: a visor's peak over the glass, and the chin's lamps.
    brow = []
    for x, half, low, high, back in ((122, 13, 35.4, 38.4, 0), (134, 14.4, 33.4, 37.0, 0), (148, 14.8, 29.6, 33.9, 0), (164, 12, 20.4, 25.2, 0), (175, 6.6, 9.0, 11.8, 1)):
        edge = low + (high - low) * 0.5
        brow.append([(x, -half, low), (x, half, low), (x - back * 0.5, half, edge), (x - back, half * 0.74, high), (x - back, -half * 0.74, high), (x - back * 0.5, -half, edge)])
    s.loft(brow, "trim")
    for side in (-1, 1):
        plump(s, [(150, side * 13), (150, side * 21), (168, side * 15), (172, side * 9)], -31.5, -25, IRON, axis="z", cut=0.8, ends=(None, False))
        with s.at(166, side * 13.5, -27.4, rz=side * 14):
            s.lathe([(-7, 2.0, 2.0), (-5.6, 3.1, 3.1), (1.6, 3.4, 3.4), (2.0, 3.9, 3.9), (3.4, 3.9, 3.9), (3.5, 3.4, 3.4), (3.2, 3.2, 3.2)], 10, lambda span, _side: STEEL if span in (3, 4) else STEEL_DARK, ends=(None, LAMP), phase=EIGHTH)
    # Side windows, each in a frame proud of the plates.
    for x0, x1, side, z0, z1 in (
        (80, 96, -1, 10, 18),
        (80, 104, 1, 10, 18),
        (20, 34, -1, 10, 18),
        (12, 32, 1, 12, 19),
        (96, 108, 1, -17, -8),
        (-6, 24, -1, -16, -8),
        (-6, 24, 1, -16, -8),
        (-72, -56, -1, -16, -9),
    ):
        side_window(s, x0, x1, side, z0, z1)
    # Vents along the bilge, and a rail each side of the back.
    for side in (-1, 1):
        way = "y" if side > 0 else "-y"
        for k in range(5):
            x = 60 - k * 9
            if k < 2 or side < 0:
                pad(s, (x - 78, side * 31.9, -20.5), (6.3, 3.0, 4.2), STEEL_DARK, way, cut=0.5, top=BLACK)
                for z in (-21.6, -19.6):
                    pad(s, (x - 78, side * 33.3, z), (4.6, 0.8, 0.8), STEEL, way, cut=0.0)
        s.tube(eased([(8, side * 11, 35), (6, side * 11, 40), (-92, side * 11, 40), (-94, side * 11, 34)], 2.0), 0.6, 5, STEEL_LIGHT, ends=(False, False))
        for x in (-20, -48, -74):
            s.tube([(x, side * 11, 35), (x, side * 11, 40)], 0.5, 5, STEEL_LIGHT, ends=(False, False))
            s.lathe([(35.0, 1.2, 1.2, x, side * 11), (36.5, 0.7, 0.7, x, side * 11)], 6, STEEL_DARK, axis="z", ends=(False, None))
    # Hatches on the back, with their wheels.
    for x in (-34, 96):
        with s.at(x, 0, 36):
            hull_hatch(s, -0.8)
    # The fore one is the crew's way out: a lamp to each side of it and rungs down her shoulders.
    for side in (-1, 1):
        pad(s, (96, side * 9.6, 36.6), (4.4, 2.2, 1.2), STEEL_DARK, "z", cut=0.3)
        s.box((96, side * 9.6, 37.2), (3.4, 1.2, 0.8), LAMP)
        for y, z in ((14.5, 34.6), (19.5, 32.0), (24.5, 29.4)):
            s.tube([(93.4, side * y, z), (93.4, side * (y + 1.1), z + 2.0), (98.6, side * (y + 1.1), z + 2.0), (98.6, side * y, z)], 0.35, 4, STEEL_LIGHT, ends=(False, False))
    # And in her flanks, over the dive room, for when she lies on the floor.
    for side in (-1, 1):
        with s.at(84, side * 35.6, -6, rx=-90 * side):
            hull_hatch(s, -2.6)
    # The sail: a fin that leans back, a lit slit for its bridge, planes.
    s.loft([sail_ring(level) for level in range(4)], lambda span, side: ("paint" if side in (0, 2, 4, 6, 8) else "paint+") if span < 2 else "paint-", ends=(False, "trim"))
    for side in (-1, 1):
        wing(s, ((50, side * 6), (34, side * 6)), ((37, side * 27), (28, side * 27)), 1.1, "trim", mid=46.4, sharp=True)
        slit = []
        for z in (50.4, 53.8):
            nose, near, far = (sail_at(corner, z, side, 0.35) for corner in (0, 1, 2))
            slit.append([tuple(near[n] + (nose[n] - near[n]) * 0.55 for n in range(3)), near, tuple(near[n] + (far[n] - near[n]) * 0.95 for n in range(3))])
        for k in range(2):
            s.quad(slit[0][k], slit[0][k + 1], slit[1][k + 1], slit[1][k], LAMP)
        s.tube(slit[0] + slit[1][::-1] + slit[0][:1], 0.4, 4, STEEL_DARK, ends=(False, False))
    s.lathe([(56.6, 2.4, 2.4, 26, 0), (58.6, 1.5, 1.5, 26, 0)], 8, STEEL_DARK, axis="z", ends=(False, None))
    s.tube([(26, 0, 58), (26, 0, 73)], [1.1, 0.7], 8, STEEL_DARK, ends=(False, None))
    s.tube([(18, 0, 57), (17, 0, 69)], [0.7, 0.3], 5, STEEL_LIGHT)
    plump(s, [(37.5, 59), (37.5, 61), (34.5, 61), (34.5, 59)], -4.5, 4.5, CREAM, cut=0.5)
    s.lathe([(56.6, 1.5, 1.5, 36, 0), (59.2, 0.8, 0.8, 36, 0)], 6, IRON, axis="z", ends=(False, False))
    s.ball((26, 0, 74.4), 1.7, LAMP, sides=6, levels=2)
    # Bow planes.
    for side in (-1, 1):
        wing(s, ((122, side * 33), (100, side * 33)), ((106, side * 52), (94, side * 52)), 1.3, "trim", mid=-9.9, sharp=True)
        way = "y" if side > 0 else "-y"
        pad(s, (112, side * 34.4, -10), (15, 3.4, 5.4), STEEL_DARK, way, cut=0.7, corner=1.4)
    # The stern's fins: a rudder over and under, swept like a tail.
    for sign in (-1, 1):
        wing(s, ((-128, sign * 26 + 1), (-162, sign * 13 + 3)), ((-164, sign * 48), (-180, sign * 46)), 1.7, "trim", axis="y", sharp=True)
        s.loft(
            [
                [(-162, -1.0, sign * 13 + 3), (-162, 1.0, sign * 13 + 3), (-168, 0.5, sign * 13 + 3), (-168, -0.5, sign * 13 + 3)],
                [(-179.4, -0.8, sign * 46), (-179.4, 0.8, sign * 46), (-184, 0.4, sign * 45), (-184, -0.4, sign * 45)],
            ],
            STEEL_DARK,
        )
        for share in (0.3, 0.75):
            x, z = -163.4 - 17 * share, sign * (13 + 33 * share) + 3 * (1 - share)
            s.lathe([(-1.9, 0.9, 0.9, x, z), (-1.9, 1.6, 1.6, x, z), (1.9, 1.6, 1.6, x, z)], 6, IRON, axis="y")
    # The keel: the bay's doors in a hazard frame, and the dive hatch's ring.
    for side in (-1, 1):
        pad(s, (14, side * 8.1, -36.2), (60, 15.8, 2.8), BLACK, "-z", cut=0.5)
        for x in (-6, 14, 34):
            pad(s, (x, side * 8.1, -37.5), (2.0, 12.6, 1.0), STEEL_DARK, "-z", cut=0.3)
        pad(s, (14, side * 17.4, -35.5), (66, 2.4, 6.0), HAZARD, "-z", cut=0.6)
    for x in (-18, 46):
        pad(s, (x, 0, -35.8), (2.4, 32.4, 5.4), HAZARD, "-z", cut=0.6)
    # The gunner's eye under her, between the two: a glass in a collar, in a cage.
    s.lathe([(-34, 7.6, 7.6, 59, 0), (-36.8, 7.6, 7.6, 59, 0), (-37.8, 7.0, 7.0, 59, 0), (-38.4, 6.0, 6.0, 59, 0)], 12, lambda span, _side: STEEL if span == 1 else STEEL_DARK, axis="z", phase=EIGHTH, ends=(False, False))
    s.lathe([(-38.0, 5.6, 5.6, 59, 0), (-40.0, 5.2, 5.2, 59, 0), (-41.8, 3.9, 3.9, 59, 0), (-42.8, 2.1, 2.1, 59, 0), (-43.2, 0, 0, 59, 0)], 12, lambda span, side: GLASS_LIGHT if (span + side) % 3 == 0 else GLASS, axis="z", phase=EIGHTH, ends=(False, None))
    for side in (-1, 1):
        s.tube([(59, side * 6.5, -37.4), (59, side * 6.2, -40.2), (59, side * 4.8, -42.4), (59, side * 2.4, -43.9)], 0.45, 5, HAZARD)
        s.box((50.6, side * 4.0, -37.6), (1.8, 2.2, 1.6), LAMP)
    s.lathe([(-37.9, 9.0, 9.0, 84, 0), (-38.4, 9.5, 9.5, 84, 0), (-38.4, 11.3, 11.3, 84, 0)], 10, lambda span, _side: STEEL if span else STEEL_DARK, axis="z", ends=(LAMP, False))
    s.lathe([(-38.4, 11.3, 11.3, 84, 0), (-37.7, 11.9, 11.9, 84, 0), (-34, 12.4, 12.4, 84, 0)], 10, "trim", axis="z", ends=(False, False))


def grampus_pods(s):
    for side in (-1, 1):
        with s.at(-128, side * 45, -4):
            around = 12
            s.lathe(
                [(29, 4.6, 4.6), (33.2, 5.6, 5.6), (34.5, 7.2, 7.2), (33.6, 8.5, 8.5), (30, 9.6, 9.6), (14, 10.6, 10.6), (-16, 10.6, 10.6), (-29, 7.6, 7.6), (-36, 4.4, 4.4)],
                around,
                lambda span, _side: (BLACK, STEEL_LIGHT, STEEL_LIGHT, STEEL, "paint", "trim", "paint-", IRON)[span],
                ends=(BLACK, IRON),
                phase=TAU / around / 2,
            )
            # The boss in its mouth, on three vanes.
            s.lathe([(28.6, 1.9, 1.9), (31.6, 1.7, 1.7), (33.8, 0, 0)], 6, STEEL_DARK, ends=(False, None))
            for k in range(3):
                with s.at(rx=90 + 120 * k):
                    s.quad((30.6, 1.2, 0), (29.2, 1.2, 0.4), (29.2, 5.0, 0.4), (30.6, 5.0, 0), STEEL)
            # A band where the plates of its middle end, each side of them.
            for x in (14, -16):
                s.lathe([(x + 1.2, 10.3, 10.3), (x, 11.0, 11.0), (x - 1.2, 10.3, 10.3)], around, STEEL_DARK, ends=(False, False), phase=TAU / around / 2)
            # The duct round the screw, on four stays.
            s.lathe([(-34, 11.2, 11.2), (-36, 12.6, 12.6), (-41, 12.6, 12.6), (-45.2, 12.0, 12.0), (-46, 11.1, 11.1), (-36, 10.4, 10.4), (-34, 11.2, 11.2)], 16, lambda span, _side: HAZARD if span == 0 else STEEL if span == 3 else STEEL_DARK, ends=(False, False))
            for k in range(4):
                with s.at(rx=45 + 90 * k):
                    s.loft([[(x, y, z) for x, z in ((-31.6, 0), (-33.4, 0.8), (-37.2, 0), (-33.4, -0.8))] for y in (5.0, 11.4)], STEEL_DARK, ends=(False, False))
            way = "y" if side > 0 else "-y"
            pad(s, (2, side * 10.3, 1.5), (24, 0.9, 2.8), STEEL_DARK, way, cut=0.25, corner=0.8)
            s.box((2, side * 10.6, 1.5), (22, 0.5, 1.6), LAMP)
        # Its stub.
        wing(s, ((-106, side * 28), (-150, side * 22)), ((-113, side * 37), (-147, side * 37)), 3.6, STEEL_DARK, mid=-4.1, end=False)


def screw(name, note, blades, reach, hub, key=STEEL_LIGHT):
    """A propeller that the game spins about x."""
    s = Solid(name, note)
    s.lathe([(hub * 1.3, 0, 0), (hub * 0.95, hub * 0.6, hub * 0.6), (hub * 0.2, hub, hub), (-hub, hub * 0.8, hub * 0.8)], 9, lambda span, _side: STEEL_DARK if span < 2 else IRON, ends=(None, IRON))
    w = reach * 0.26
    for blade in range(blades):
        with s.at(rx=360 * blade / blades):
            # Across it at four places out: its leading edge, its belly and its trailing edge.
            across = []
            for out, lead, trail, turn in ((hub * 0.7, 0.75, 0.75, 1.0), (reach * 0.4, 1.0, 1.05, 0.95), (reach * 0.7, 1.0, 1.1, 0.8), (reach * 0.93, 0.5, 0.95, 0.65)):
                across.append([(w * 0.8 * lead * turn, -w * 0.95 * lead, out), (w * 0.14, w * 0.1, out + reach * 0.03), (-w * 0.8 * trail * turn, w * 0.95 * trail, out)])
            s.loft(across, lambda span, side: (key, STEEL)[side] if span < 2 else STEEL if side else key, ends=(False, False), closed=False)
            s.fan([across[3][0], across[3][1], across[3][2], (-w * 0.3, w * 0.35, reach)], key)
    return s


def vessels():
    big = grampus()
    grampus_more(big)
    grampus_pods(big)
    coats("grampus", big.note, big, FILE)
    FILE.append(screw("grampus_screw", "A screw of the large sub's, one a nacelle.", 6, 9.8, 2.8))


# The bases: `src/base/draw.rs` puts these at the middle of a cell, on its
# floor, a cell 48 a side and 26 high. A part on a wall is made for the wall at
# +x and turned by quarters. Shells are outside only: inside draws itself.


BASE = []

ROOM = 23.5
ROOM_HIGH = 22.0

# Where a thing of eight sides has twelve, its radius is this much of what it
# was and its flats lie as they did; and the phase that puts them there.
TWELVE = 0.975
TWELFTH = TAU / 24


def cut_square(half, cut):
    return [(half, -half + cut), (half, half - cut), (half - cut, half), (-half + cut, half), (-half, half - cut), (-half, -half + cut), (-half + cut, -half), (half - cut, -half)]


def round_square(half, cut):
    """A square with its corners rounded, in two faces each: side 0 and every
    third from it are its walls, as long as those of `cut_square`."""
    mid = half - cut * 0.293
    out = []
    for p, q, corner in zip(cut_square(half, cut)[1::2], cut_square(half, cut)[2::2] + cut_square(half, cut)[:1], ((mid, mid), (-mid, mid), (-mid, -mid), (mid, -mid))):
        out += [p, corner, q]
    return out[-1:] + out[:-1]


def ring_at(shape, z, grow=1.0):
    return [(x * grow, y * grow, z) for x, y in shape]


def twelve(s, rings, key, **more):
    """A `lathe` about z of twelve sides in the place of one of eight."""
    s.lathe([(z, ra * TWELVE, rb * TWELVE) for z, ra, rb in rings], 12, key, axis="z", phase=TWELFTH, **more)


def shell(s, half, high, cut):
    """A room's shell: a skirt, walls, a shoulder and a roof, its corners round."""
    shape = round_square(half, cut)
    s.loft([ring_at(shape, -2.4, 0.95), ring_at(shape, -1.0, 1.025), ring_at(shape, 1.2, 1.025), ring_at(shape, 1.8)], "trim", ends=(IRON, False))
    s.loft([ring_at(shape, 1.8), ring_at(shape, high - 2.6)], lambda _span, side: CREAM_DARK if side % 3 else CREAM, ends=(False, False))
    s.loft(
        [ring_at(shape, high - 2.6), ring_at(shape, high - 2.1, 1.02), ring_at(shape, high - 0.5, 1.02), ring_at(shape, high, 0.995), ring_at(shape, high + 2.0, 0.895), ring_at(shape, high + 2.6, 0.855)],
        lambda span, side: "trim" if span < 3 else STEEL_LIGHT if span == 4 else (CREAM if side % 3 else CREAM_DARK),
        ends=(False, STEEL),
    )
    # A brace up each corner.
    m = half - cut * 0.293 + 0.1
    for x in (-1, 1):
        for y in (-1, 1):
            s.lathe([(-1, 1.4, 1.4, x * m, y * m), (high - 1, 1.4, 1.4, x * m, y * m)], 6, STEEL_DARK, axis="z", ends=(None, None))


def room():
    s = Solid("base_room", "A base's room from outside, 47 wide and 26 high.")
    shell(s, ROOM, ROOM_HIGH, 7)
    # Panel lines on each wall, and what stands on the roof.
    for quarter in range(4):
        with s.at(rz=90 * quarter):
            for y in (-16.2, 16.2):
                pad(s, (ROOM + 0.1, y, 10), (0.5, 0.8, 16), STEEL, cut=0.0)
            pad(s, (ROOM + 0.2, 0, 3.4), (0.6, 30, 0.9), STEEL, cut=0.0)
    twelve(s, [(24.0, 9.4, 9.4), (25.2, 9.0, 9.0), (26.0, 8.2, 8.2)], lambda span, _side: STEEL if span else STEEL_DARK, ends=(False, False))
    twelve(s, [(26.0, 8.2, 8.2), (26.4, 7.4, 7.4)], "trim", ends=(False, "trim"))
    # A box of its air, with its grille, and a pipe over the other side.
    pad(s, (12, 12, 25.7), (7, 5, 3.4), STEEL_LIGHT, "z", cut=0.6, top=STEEL)
    for x in (10.2, 12, 13.8):
        pad(s, (x, 12, 27.4), (0.9, 3.0, 0.5), STEEL_DARK, "z", cut=0.0)
    s.tube(eased([(-13, 13, 23.8), (-13, 13, 29), (-13, 8, 29), (-13, 8, 23.8)], 1.5), 1.0, 6, STEEL, ends=(False, False))
    for y in (8, 13):
        s.lathe([(24.4, 1.7, 1.7, -13, y), (25.3, 1.7, 1.7, -13, y)], 6, STEEL_DARK, axis="z", ends=(False, None))
    return s


def suit_bay():
    s = Solid("base_suit", "What a suit bay has on its roof, over the shell of a room: a great diving helmet with a lit port to each side.")
    twelve(s, [(25.6, 9.6, 9.6), (27.2, 9.6, 9.6), (27.8, 8.9, 8.9)], "trim", ends=(None, False))
    twelve(s, [(27.8, 8.9, 8.9), (28.4, 7.2, 7.2)], HAZARD, ends=(False, None))
    # The helmet, in eight gores of two sides each.
    s.ball((0, 0, 32.4), (7.6, 7.6, 6.8), lambda span, side: HAZARD if side // 2 % 2 else AMBER, sides=16, levels=4, phase=EIGHTH)
    for quarter in range(4):
        with s.at(0, 0, 32.6, rz=90 * quarter):
            s.lathe([(5.8, 3.8, 3.8), (7.6, 3.6, 3.6), (8.1, 3.0, 3.0), (7.8, 2.6, 2.6)], 12, lambda span, _side: STEEL if span == 0 else STEEL_LIGHT, phase=TWELFTH, ends=(False, LAMP))
            for turn in (0, 90):
                with s.at(8.0, 0, 0, rx=turn):
                    pad(s, (0, 0, 0), (0.8, 0.5, 5.4), STEEL, cut=0.0)
    s.lathe([(38.4, 2.2, 2.2), (39.0, 2.0, 2.0), (39.2, 1.3, 1.3), (39.9, 1.3, 1.3), (40.2, 0.9, 0.9)], 8, lambda span, _side: STEEL if span < 2 else STEEL_LIGHT, axis="z", ends=(False, STEEL))
    # A band round the walls, and a locker of tanks on one of them.
    for quarter in range(4):
        with s.at(rz=90 * quarter):
            for y in (-19.4, 19.4):
                pad(s, (ROOM - 0.25, y, 13.0), (2.3, 2.6, 15.0), "trim", cut=0.4)
    return s


def dome():
    s = Solid("base_dome", "A base's room of glass from outside.")
    shape = round_square(ROOM, 7)
    s.loft([ring_at(shape, -2.4, 0.95), ring_at(shape, -1.0, 1.025), ring_at(shape, 2.0, 1.025), ring_at(shape, 2.6, 1.0)], "trim", ends=(IRON, "trim"))
    levels = [(2.6, 0.99), (12, 0.99), (16, 0.945), (19.6, 0.85), (22.2, 0.72), (24, 0.56)]

    def pane(span, side):
        # The checker of old, by its eight sides and three heights.
        high, side = (0, 1, 1, 2, 2)[span], side // 3 * 2 + (1 if side % 3 else 0)
        return (GLASS_LIGHT, GLASS, "7")[(high + side) % 3 if high < 2 else 1 - side % 2]

    s.loft([ring_at(shape, z, g) for z, g in levels], pane, ends=(False, STEEL_LIGHT))
    # A rib where each wall ends, and a band round at two heights.
    for k, (x, y) in enumerate(shape):
        if k % 3 != 2:
            s.tube([(x * g * 1.01, y * g * 1.01, z) for z, g in levels], 0.9, 4, CREAM, ends=(False, False))
    for z, g in levels[1:4:2]:
        s.loft([ring_at(shape, z - 0.7, g * 0.99), ring_at(shape, z, g * 1.02), ring_at(shape, z + 0.7, g * 0.97)], CREAM_DARK, ends=(False, False))
    twelve(s, [(23.4, 14.3, 14.3), (24.6, 13.6, 13.6), (25.4, 12.0, 12.0)], lambda span, _side: STEEL if span else STEEL_LIGHT, ends=(False, False))
    twelve(s, [(25.4, 12.0, 12.0), (26.0, 10.6, 10.6)], "trim", ends=(False, "trim"))
    return s


def dock_pool():
    s = Solid("base_pool", "A base's pool room from outside, 95 a side, a sub's way in under it.")
    shell(s, 47.5, ROOM_HIGH, 12)
    for quarter in range(4):
        with s.at(rz=90 * quarter):
            for y in (-24, 0, 24):
                pad(s, (47.6, y, 10), (0.8, 1.0, 16), STEEL, cut=0.0)
            for y in (-12, 12):
                # A window: a frame with its corners cut, its pane set back in it.
                rings = []
                for x, grow, cut in ((47.4, 0.0, 1.5), (48.5, -0.3, 1.4), (48.0, -1.2, 1.1)):
                    rings.append([(x, y + p, 12.4 + q) for p, q in cut_rect(7.5 + grow, 3.2 + grow, cut)])
                s.loft(rings, STEEL_DARK, ends=(False, GLASS))
    # The crane's rails on the roof, and the pool's frame under the floor.
    for y in (-26, 26):
        plump(s, [(y - 1.5, 24.0), (y + 1.5, 24.0), (y + 1.5, 25.9), (y + 0.9, 26.9), (y - 0.9, 26.9), (y - 1.5, 25.9)], -36, 36, "trim", axis="x", cut=0.5)
        pad(s, (8, y, 27.2), (11, 4.0, 2.6), STEEL_DARK, "z", cut=0.0)
    plump(s, [(4, 26.3), (12, 26.3), (12.5, 28.4), (11.7, 29.1), (4.3, 29.1), (3.5, 28.4)], -29, 29, HAZARD, axis="y", cut=0.6)
    pad(s, (8, 0, 30.1), (6, 9, 3.2), STEEL_DARK, "z", cut=0.7)
    for y in (-17, 17):
        pad(s, (0, y, -3.1), (57.4, 3.4, 2.2), HAZARD, "-z", cut=0.6)
    for x in (-26, 26):
        pad(s, (x, 0, -3.1), (3.4, 30.6, 2.2), HAZARD, "-z", cut=0.0)
    return s


def tube_hub():
    s = Solid("base_tube", "The middle of a base's passage from outside, 19 wide.")
    shape = cut_square(9.5, 2.6)
    s.loft([ring_at(shape, -1.6, 0.94), ring_at(shape, 0.0, 1.04), ring_at(shape, 1.1, 1.04), ring_at(shape, 1.5, 1.0)], "trim", ends=(IRON, False))
    s.loft([ring_at(shape, 1.4), ring_at(shape, 18.6), ring_at(shape, 20.4, 0.92), ring_at(shape, 21.0, 0.8)], lambda span, side: STEEL_LIGHT if span == 2 or side % 2 else CREAM, ends=(False, STEEL_LIGHT))
    s.loft([ring_at(shape, 20.9, 0.72), ring_at(shape, 21.4, 0.68)], "trim", ends=(False, "trim"))
    # A rib up each cut corner.
    for x, y in ((8.2, 8.2), (8.2, -8.2), (-8.2, 8.2), (-8.2, -8.2)):
        s.lathe([(0.6, 1.0, 1.0, x, y), (18.4, 1.0, 1.0, x, y), (19.4, 0.5, 0.5, x, y)], 4, STEEL, axis="z", ends=(False, None))
    return s


def shaft_hub():
    s = Solid("base_shaft", "The middle of a base's shaft from outside, 19 wide, which reaches the one over it.")
    shape = cut_square(9.5, 2.6)
    s.loft([ring_at(shape, -1.6, 0.94), ring_at(shape, 0.0, 1.04), ring_at(shape, 1.1, 1.04), ring_at(shape, 1.5, 1.0)], "trim", ends=(IRON, False))
    s.loft([ring_at(shape, 1.4), ring_at(shape, 26)], lambda _span, side: CREAM if side % 2 == 0 else STEEL_LIGHT, ends=(False, STEEL))
    for z in (9, 18):
        s.loft([ring_at(shape, z - 1.1, 1.0), ring_at(shape, z - 0.6, 1.05), ring_at(shape, z + 0.6, 1.05), ring_at(shape, z + 1.1, 1.0)], lambda span, _side: STEEL if span == 1 else STEEL_DARK, ends=(False, False))
    for x, y in ((8.2, 8.2), (8.2, -8.2), (-8.2, 8.2), (-8.2, -8.2)):
        s.lathe([(0.6, 0.95, 0.95, x, y), (25.4, 0.95, 0.95, x, y)], 4, STEEL, axis="z", ends=(False, None))
    return s


def join(name, note, start):
    """What joins a shell to its cell's edge at x 24: a passage with glass
    along it, or for a room, which is wide, a collar."""
    s = Solid(name, note)
    long = 24.0 - start
    outer = [(9.0, -1.2), (9.0, 16.4), (5.8, 21.0), (-5.8, 21.0), (-9.0, 16.4), (-9.0, -1.2)]
    if long > 6:
        shape = [(7.4, -0.6), (7.4, 15), (4.6, 19.6), (-4.6, 19.6), (-7.4, 15), (-7.4, -0.6)]
        s.loft([[(x, y, z) for y, z in shape] for x in (start - 1.5, 24.0)], lambda _span, side: [CREAM, CREAM_DARK, STEEL_LIGHT, CREAM_DARK, CREAM, IRON][side])
        # Its glass on each side: two panes in a frame with its corners cut.
        mid = (start + 22.4) / 2
        for side in (-1, 1):
            for x in (mid - 3.3, mid + 3.3):
                rings = []
                for out, grow, cut in ((7.3, 0.0, 1.1), (8.0, -0.25, 1.1), (7.65, -0.85, 0.9)):
                    rings.append([(x + p, side * out, 10.9 + q) for p, q in cut_rect(3.35 + grow, 4.5 + grow, cut)])
                s.loft(rings, STEEL_DARK, ends=(False, GLASS_LIGHT))
            pad(s, (start + long / 2, side * 7.8, 5.6), (long - 0.5, 0.9, 1.0), "trim", "y" if side > 0 else "-y", cut=0.25)
        # A hoop over its back, and the collar's near edge cut.
        hoop = [(7.75, 5.9), (7.75, 15.15), (4.75, 19.95), (-4.75, 19.95), (-7.75, 15.15), (-7.75, 5.9)]
        near = [(y * 0.95, 9.9 + (z - 9.9) * 0.95) for y, z in hoop]
        s.loft([[(x, y, z) for y, z in ring] for x, ring in ((mid - 0.7, near), (mid - 0.4, hoop), (mid + 0.4, hoop), (mid + 0.7, near))], STEEL_DARK, ends=(False, False), closed=False)
        s.loft([[(x, y * g, 9.9 + (z - 9.9) * g) for y, z in outer] for x, g in ((22.1, 0.9), (22.8, 1.0), (24.4, 1.0))], "trim")
    else:
        # All of it that is seen is its faces and its edge, which the next one lies on.
        s.loft([[(x, y, z) for y, z in outer] for x in (22.4, 24.4)], "trim")
    return s


def foundation():
    s = Solid("base_foundation", "A base's foundation: a deck of plates 47 a side over the cell it fills, its top at 24.")
    s.box((0, 0, 22.0), (47, 47, 3.0), STEEL_DARK, top=STEEL)
    for x in (-11.4, 11.4):
        for y in (-11.4, 11.4):
            pad(s, (x, y, 23.8), (21.6, 21.6, 0.8), STEEL_LIGHT if x * y > 0 else STEEL, "z", cut=0.35)
    for quarter in range(4):
        with s.at(rz=90 * quarter):
            plump(s, [(21.3, 18.4), (23.2, 18.4), (23.9, 19.1), (23.9, 20.8), (21.3, 20.8)], -21, 21, "trim", axis="y", cut=0.4)
            s.tube([(20, -19, 8), (2.9, -3, 20.8)], 1.1, 6, IRON, ends=(None, False))
    return s


def base_window():
    s = Solid("base_window", "A window's frame on a room's wall at +x, 31 wide, its panes drawn by the game.")
    # The frame in one, its corners cut, round the pane, which ends behind it.
    rings = []
    for x, grow, cut in ((ROOM - 0.4, 0.0, 1.5), (ROOM + 1.3, 0.0, 1.5), (ROOM + 1.8, -0.5, 1.4), (ROOM + 1.8, -1.5, 1.2), (ROOM + 0.9, -1.8, 1.2)):
        rings.append([(x, p, 12 + q) for p, q in cut_rect(16 + grow, 8 + grow, cut)])
    s.loft(rings, lambda span, _side: STEEL if span == 1 else STEEL_DARK, ends=(False, False))
    for y in (-4.8, 4.8):
        pad(s, (ROOM + 1.1, y, 12), (1.4, 1.0, 13.0), STEEL_DARK, cut=0.3)
    plump(s, [(ROOM - 0.1, 20.5), (ROOM + 3.3, 20.5), (ROOM + 3.3, 20.9), (ROOM + 2.3, 21.5), (ROOM - 0.1, 21.5)], -16.5, 16.5, "trim", axis="y", cut=0.35)
    return s


def base_hatch():
    s = Solid("base_hatch", "A hatch on a room's wall at +x: a deep frame round the dark of its lock, a step and a rail. The game draws its door, which slides apart behind the frame.")
    x = ROOM
    frame = [(8.4, -0.6), (8.4, 13.4), (7.3, 16.9), (4.7, 19.4)]
    frame = frame + [(-y, z) for y, z in reversed(frame)]
    door = [(6.0, 0.8), (6.0, 12.6), (5.2, 15.2), (3.4, 17.0)]
    door = door + [(-y, z) for y, z in reversed(door)]
    face = [(y * 0.94, 9.4 + (z - 9.4) * 0.95) for y, z in frame]
    s.loft([[(px, y, z) for y, z in ring] for px, ring in ((x - 0.4, frame), (x + 3.4, frame), (x + 4.0, face), (x + 4.0, door))], "trim", ends=(None, False))
    s.loft([[(px, y, z) for y, z in door] for px in (x + 4.0, x + 0.6)], STEEL_DARK, ends=(False, BLACK))
    plump(s, [(x + 3, -7.5), (x + 11.2, -7.5), (x + 12, -6.7), (x + 12, 6.7), (x + 11.2, 7.5), (x + 3, 7.5)], -1.7, -0.3, STEEL, axis="z", cut=0.3, ends=(None, STEEL_LIGHT))
    for side in (-1, 1):
        s.tube(eased([(x + 3, side * 7.6, 11), (x + 9.5, side * 7.6, 9), (x + 11.4, side * 7.6, -1)], 1.4), 0.6, 6, HAZARD, ends=(False, None))
    for k in range(3):
        s.tube([(x + 12.4, -4.5, -3.4 - k * 3.4), (x + 12.4, 4.5, -3.4 - k * 3.4)], 0.5, 6, STEEL_LIGHT, ends=(False, False))
    for side in (-1, 1):
        s.soft_box((x + 12.4, side * 4.4, -6), (0.9, 0.9, 11), STEEL, cut=0.25, axis="z")
    return s


def base_brace():
    s = Solid("base_brace", "Ribs on a room's wall at +x.")
    x = ROOM
    for y in (-13, 0, 13):
        plump(s, [(x - 0.4, -1.6), (x + 2.6, 0.2), (x + 3.6, 1.8), (x + 3.0, 18.4), (x + 1.6, 20.9), (x - 2.0, 24.2), (x - 3.4, 22.4)], y - 1.8, y + 1.8, STEEL, axis="y", cut=0.45)
        pad(s, (x + 3.3, y, 9), (0.9, 1.5, 10), HAZARD, cut=0.25)
    for z in (5, 15):
        plump(s, [(x, z - 1.2), (x + 2.4, z - 0.8), (x + 2.4, z + 0.8), (x, z + 1.2)], -17, 17, "trim", axis="y", cut=0.5)
    return s


def turbine():
    s = Solid("base_turbine", "A turbine's mast and head; its blades are at (11, 0, 28).")
    twelve(s, [(-0.6, 11, 11), (1.2, 11, 11), (1.9, 10.3, 10.3), (3.4, 6.2, 6.2), (4.4, 2.9, 2.9)], lambda span, _side: IRON if span == 0 else STEEL if span == 1 else STEEL_DARK, ends=(None, False))
    s.lathe([(3.4, 3.0, 3.0), (23.4, 1.9, 1.9), (24.9, 2.7, 2.7)], 9, lambda span, _side: STEEL_DARK if span else STEEL_LIGHT, axis="z", ends=(False, None))
    with s.at(0, 0, 28):
        s.lathe([(10.4, 2.4, 2.4), (9.8, 2.9, 2.9), (8.6, 3.5, 3.5)], 12, STEEL, phase=TWELFTH, ends=(None, False))
        s.lathe([(8.6, 3.5, 3.5), (-4, 3.5, 3.5), (-7, 2.5, 2.5), (-9, 1.3, 1.3)], 12, "trim", phase=TWELFTH, ends=(False, None))
        wing(s, ((-5.4, 0.6), (-13.6, 0.4)), ((-11.4, 7.4), (-15.4, 7.4)), 0.7, "trim-", axis="y")
    pad(s, (1.9, 0, 12), (2.0, 3.0, 5), HAZARD, cut=0.4)
    return s


def turbine_blades():
    s = Solid("base_turbine_blades", "A turbine's three blades, which the game spins about x.")
    s.lathe([(3.4, 0, 0), (2.7, 1.4, 1.4), (1.4, 2.2, 2.2), (-1, 2.2, 2.2)], 9, lambda span, _side: STEEL if span == 0 else STEEL_DARK)
    for k in range(3):
        with s.at(rx=120 * k):
            # Lead, back and trailing edge at each place out, hollow side toward +x.
            across = []
            for out, lead, trail, turn in ((1.6, 0.9, 1.0, 0.75), (4.5, 1.5, 2.1, 0.8), (9, 1.6, 2.6, 0.75), (13.5, 1.15, 1.9, 0.45), (17.2, 0.6, 1.05, 0.2)):
                across.append([(0.9 * turn, -lead, out), (-0.35 * turn, 0.15 * trail, out), (-1.1 * turn, trail, out)])
            s.loft(across, lambda span, _side: CREAM if span < 2 else CREAM_DARK, ends=(None, False), closed=False)
            s.fan([across[4][0], across[4][1], across[4][2], (-0.05, 0.45, 18)], CREAM_DARK)
    return s


def heat_tap():
    s = Solid("base_tap", "A heat tap: a core in a cage over hot ground, with fins to shed what is over.")
    twelve(s, [(-0.8, 14, 14), (2.8, 13.2, 13.2), (3.7, 12.3, 12.3), (5.4, 9, 9)], lambda span, _side: IRON if span == 0 else STEEL if span == 1 else STEEL_DARK)
    s.lathe([(5.4, 5.5, 5.5), (17.6, 5.5, 5.5), (19.6, 4.6, 4.6), (21, 3, 3)], 12, lambda _span, side: ("s", (-24, 0)) if side % 2 else ("u", (14, 0)), axis="z", phase=TWELFTH, ends=(False, STEEL))
    for k in range(4):
        with s.at(rz=90 * k + 45):
            plump(s, [(8.9, -1.5), (11.2, -1.5), (11.9, -0.8), (11.9, 0.8), (11.2, 1.5), (8.9, 1.5)], 2.5, 19.5, "trim", axis="z", cut=0.5, ends=(False, None))
            s.prism([(5.0, 7.0), (9.4, 6.5), (9.4, 17.5), (7.4, 17.5), (5.0, 15.5)], -0.35, 0.35, STEEL_LIGHT)
        with s.at(rz=90 * k):
            s.soft_box((9.4, 0, 19.6), (1.8, 15.4, 1.8), STEEL, cut=0.5, axis="y")
    s.tube(eased([(0, 0, 20.4), (0, 0, 24.6), (7, 0, 24.6), (13.4, 0, 20), (13.4, 0, 2)], 1.8), 1.3, 7, STEEL_LIGHT, ends=(False, False))
    return s


def lamp_post():
    s = Solid("base_lamp", "A flood lamp on a mast, its glass drawn by the game at (2.6, 0, 26).")
    s.lathe([(-0.6, 4.6, 4.6), (0.8, 4.4, 4.4), (1.5, 3.8, 3.8), (2.6, 1.7, 1.7)], 10, lambda span, _side: STEEL_DARK if span == 1 else IRON, axis="z")
    s.lathe([(2, 1.1, 1.1), (23, 0.8, 0.8)], 7, STEEL_LIGHT, axis="z", ends=(False, False))
    # The lamp's shade, its back round, and a yoke that holds it.
    plump(s, [(-2.9, 23.4), (2.4, 22.6), (2.4, 29.0), (-1.2, 28.8), (-3.4, 26.8)], -4.2, 4.2, "trim", axis="y", cut=0.6)
    plump(s, [(-2.6, 28.5), (3.0, 28.8), (3.4, 29.4), (3.0, 30.05), (-2.2, 30.05), (-2.6, 29.6)], -4.8, 4.8, STEEL_DARK, axis="y", cut=0.3)
    for side in (-1, 1):
        s.tube([(0, 0, 21.4), (0, side * 4.5, 22.6), (0, side * 4.5, 26)], 0.45, 4, STEEL_DARK, ends=(False, None))
    return s


def sentry():
    s = Solid("base_sentry", "A sentry's mast and its ring; its head is at (0, 0, 22).")
    twelve(s, [(-0.6, 8, 8), (1.2, 7.6, 7.6), (1.9, 6.9, 6.9), (3.4, 4.2, 4.2)], lambda span, _side: IRON if span == 0 else STEEL if span == 1 else STEEL_DARK)
    s.lathe([(3, 3.1, 3.1), (13, 2.3, 2.3)], 12, STEEL_LIGHT, axis="z", phase=TWELFTH, ends=(False, False))
    twelve(s, [(13, 2.3, 2.3), (14.4, 2.9, 2.9), (16.4, 4.2, 4.2)], "trim", ends=(False, False))
    twelve(s, [(16.4, 4.2, 4.2), (17.7, 4.2, 4.2), (18.2, 3.6, 3.6)], lambda span, _side: STEEL if span else STEEL_LIGHT, ends=(False, STEEL_DARK))
    for k in range(4):
        with s.at(rz=90 * k):
            plump(s, [(2.6, 2.6), (6.5, 2.4), (6.2, 3.6), (2.2, 11)], -0.65, 0.65, HAZARD if k % 2 else STEEL, axis="y", cut=0.25)
    return s


def cut_section(x, w, low, high, cut):
    """A box's section across +x with its corners cut: a ring of eight."""
    mid = (low + high) / 2
    return section(x, cut_rect(w, (high - low) / 2, cut), dz=mid)


def sentry_head():
    s = Solid("base_sentry_head", "A sentry's gun, which the game turns: two barrels ahead, an eye between.")
    s.loft(
        [cut_section(-7.5, 2.1, -2.3, 2.3, 0.7), cut_section(-3.0, 3.6, -3.4, 3.6, 1.1), cut_section(2.8, 3.2, -3.1, 3.0, 1.0), cut_section(4.0, 2.5, -2.4, 2.3, 0.8)],
        lambda span, side: HAZARD if span == 0 else STEEL_DARK if span == 2 else CREAM if side % 4 == 2 else STEEL_LIGHT,
        ends=(STEEL_DARK, STEEL_DARK),
    )
    for side in (-1, 1):
        with s.at(0, side * 4.3, 0.2):
            s.lathe([(1.0, 1.1, 1.1), (13.5, 1.1, 1.1), (12.9, 0.6, 0.6)], 8, lambda span, _side: STEEL_DARK if span else IRON, ends=(STEEL_DARK, BLACK))
            s.lathe([(9.2, 1.0, 1.0), (9.7, 1.6, 1.6), (11.9, 1.6, 1.6), (12.4, 1.0, 1.0)], 8, lambda span, _side: STEEL_DARK if span == 1 else STEEL, ends=(False, False))
        pad(s, (-1.0, side * 3.9, 0.2), (6, 1.8, 3.6), STEEL_DARK, "y" if side > 0 else "-y", cut=0.5)
    s.lathe([(3.9, 1.9, 1.9), (4.5, 1.5, 1.5)], 8, STEEL, ends=(False, False))
    s.ball((4.6, 0, 0.3), 1.45, LAMP, sides=6, levels=2)
    plump(s, [(-4.4, 3.4), (-0.4, 3.0), (-1.3, 5.3), (-3.8, 5.3)], -0.7, 0.7, HAZARD, axis="y", cut=0.25)
    return s


def rig():
    s = Solid("base_rig", "A rig, the large extractor of a base: its skid, engine, tank and the frame its beam rocks on at (0, 0, 24).")
    s.box((0, 0, 1.4), (38, 34, 2.8), IRON)
    for side in (-1, 1):
        # A runner down each side, its ends turned up.
        plump(s, [(-20, 1.2), (-19.5, 0), (19.5, 0), (20, 1.2), (20, 3.8), (19.4, 4.4), (-19.4, 4.4), (-20, 3.8)], side * 16.4 - 1.3, side * 16.4 + 1.3, "trim" if side > 0 else HAZARD, axis="y", cut=0.4)
        # The frame, an A on each side, and the bar across its top.
        for x in (-7.5, 7.5):
            s.tube([(x, side * 6.5, 2.8), (0, side * 4.6, 24)], 1.3, 6, STEEL_LIGHT, ends=(False, None))
            pad(s, (x, side * 6.5, 3.3), (4.4, 4.0, 1.4), STEEL_DARK, "z", cut=0.5)
        s.tube([(-3.9, side * 5.6, 13), (3.9, side * 5.6, 13)], 0.8, 6, STEEL_DARK, ends=(False, False))
        s.lathe([(side * 3.4, 2.5, 2.5, 0, 24), (side * 6.4, 2.2, 2.2, 0, 24)], 8, STEEL_DARK, axis="y", ends=(None, HAZARD))
    s.tube([(0, -6.9, 24), (0, 6.9, 24)], 1.3, 6, STEEL_DARK, ends=(IRON, IRON))
    # The engine under the beam's tail, and the tank under its head.
    with s.at(-13, 0, 2.8):
        s.lathe([(0, 6.4, 6.4), (5.0, 6.4, 6.4), (6.2, 5.8, 5.8), (7.0, 4.4, 4.4)], 14, lambda span, side: "trim" if span == 0 and side % 2 else CREAM, axis="z", ends=(None, STEEL_DARK))
        s.lathe([(7.0, 1.9, 1.9), (10.4, 1.9, 1.9), (10.0, 1.3, 1.3)], 8, IRON, axis="z", ends=(False, HAZARD))
    with s.at(13, 0, 2.8):
        s.lathe([(0, 4.5, 4.5), (4.4, 4.3, 4.3), (5.6, 2.6, 2.6)], 12, lambda span, _side: STEEL if span else STEEL_DARK, axis="z", ends=(None, BLACK))
    for side in (-1, 1):
        with s.at(3, side * 12, 6.4, ry=90):
            s.lathe([(-10, 2.0, 2.0), (-8.6, 3.5, 3.5), (8.6, 3.5, 3.5), (10, 2.0, 2.0)], 12, lambda span, _side: CREAM if span == 1 else STEEL_DARK, axis="z", ends=(STEEL_DARK, STEEL_DARK))
            s.lathe([(-2.3, 3.4, 3.4), (-1.9, 3.85, 3.85), (1.9, 3.85, 3.85), (2.3, 3.4, 3.4)], 12, "trim", axis="z", ends=(False, False))
        for x in (-3, 9):
            pad(s, (x, side * 12, 3.6), (2.2, 6.4, 1.8), STEEL_DARK, "z", cut=0.0)
    # The mast of its lamp.
    s.tube([(-15, 13, 2.8), (-15, 13, 31)], 0.9, 6, STEEL_DARK, ends=(False, False))
    s.soft_box((-15, 13, 31.4), (3.4, 3.4, 1.2), HAZARD, cut=0.7, axis="z")
    return s


def rig_beam():
    s = Solid("rig_beam", "A rig's beam, which rocks about its middle: the head ahead over the well, the weight behind.")
    s.loft(
        [cut_section(-14, 1.8, -1.6, 1.6, 0.45), cut_section(-2.5, 2.6, -2.2, 2.2, 0.6), cut_section(2.5, 2.6, -2.2, 2.2, 0.6), cut_section(12, 1.8, -1.6, 1.6, 0.45)],
        lambda span, side: HAZARD if side % 4 == 2 else CREAM if side % 2 == 0 else CREAM_DARK,
        ends=(IRON, IRON),
    )
    # The weight, on a pin.
    plump(s, [(-16.7, -4.8), (-15.7, -5.8), (-11.3, -5.8), (-10.3, -4.8), (-10.3, -0.4), (-11.3, 0.6), (-15.7, 0.6), (-16.7, -0.4)], -3.2, 3.2, IRON, axis="y", cut=0.6)
    s.lathe([(-3.6, 1.5, 1.5, -13.5, -2.6), (3.6, 1.5, 1.5, -13.5, -2.6)], 8, HAZARD, axis="y")
    # The head, a part of a wheel, with the line in its rim.
    plump(s, [(11, -5.4), (13.2, -5.1), (14.7, -3.6), (15.4, -1.2), (15.4, 1.2), (14.7, 3.2), (13.2, 4.3), (11, 4.5)], -1.7, 1.7, STEEL_LIGHT, axis="y", cut=0.5)
    s.lathe([(-1.9, 1.1, 1.1, 12.6, -0.3), (1.9, 1.1, 1.1, 12.6, -0.3)], 8, STEEL_DARK, axis="y")
    s.tube([(13, 0, -4.4), (13, 0, -17)], 0.7, 6, STEEL_LIGHT)
    s.lathe([(2.0, 1.5, 1.5), (2.8, 1.2, 1.2)], 6, STEEL_DARK, axis="z", ends=(False, None))
    s.ball((0, 0, 3.6), 1.4, LAMP, sides=6, levels=2)
    return s


def rig_cap():
    s = Solid("rig_cap", "What a rig sets on a node of ore, which turns: three claws and the cap they hang from.")
    for k in range(3):
        with s.at(rz=120 * k):
            s.tube([(10.5, 0, -0.6), (10.3, 0, 5), (9.3, 0, 10.5), (6.6, 0, 15.8), (2.4, 0, 19.4)], [0.95, 1.05, 1.05, 1.0, 0.9], 6, HAZARD if k == 0 else STEEL_LIGHT, ends=(IRON, False))
            plump(s, [(9.2, -1.3), (11.6, -1.7), (12.0, 0), (11.6, 1.7), (9.2, 1.3)], -0.6, 1.8, IRON, axis="z", cut=0.4, ends=(None, STEEL_DARK))
    s.lathe([(17.4, 3.1, 3.1), (20.2, 3.8, 3.8), (20.8, 3.5, 3.5), (21.8, 2.2, 2.2)], 12, lambda span, _side: CREAM if span == 0 else STEEL if span == 1 else STEEL_DARK, axis="z", ends=(IRON, False))
    s.lathe([(21.8, 2.2, 2.2), (22.2, 1.7, 1.7)], 12, LAMP, axis="z", ends=(False, None))
    return s


def extractor():
    s = Solid("extractor", "An extractor: three legs over a node of ore, and the tank on them; its bit hangs from (0, 0, 24).")
    for k in range(3):
        with s.at(rz=120 * k + 180):
            s.tube([(14.5, 0, 0.4), (13.0, 0, 6.2), (9.6, 0, 13.4), (4.6, 0, 20.4)], 1.15, 6, STEEL_LIGHT, ends=(False, False))
            # A sleeve on it, and a foot with a toe cut round.
            with s.at(11.2, 0, 10.0, ry=-25.3):
                s.lathe([(-3.5, 1.35, 1.35), (-3.0, 1.85, 1.85), (3.0, 1.85, 1.85), (3.5, 1.35, 1.35)], 7, lambda span, _side: HAZARD if span == 1 else STEEL_DARK, axis="z", ends=(False, False))
            foot = [(12.0, -2.2), (16.0, -2.8), (17.2, -1.4), (17.2, 1.4), (16.0, 2.8), (12.0, 2.2)]
            plump(s, foot, -0.4, 1.4, IRON, axis="z", cut=0.5, ends=(False, None))
            s.fan([(x, y, -0.4) for x, y in foot], IRON)
    # The collar the legs hang from, the tank, and its hood.
    twelve(s, [(18.2, 4.6, 4.6), (19.6, 6.7, 6.7), (20.5, 6.5, 6.5)], lambda span, _side: IRON if span == 0 else STEEL_DARK, ends=(BLACK, None))
    # The lamps of how full it is lie on its flats to each side: keep those.
    s.lathe([(20.4, 5.25, 5.25), (30.8, 5.25, 5.25)], 16, lambda _span, side: CREAM if side // 2 % 2 else CREAM_DARK, axis="z", phase=EIGHTH, ends=(False, False))
    twelve(s, [(30.7, 6.3, 6.3), (32.1, 6.2, 6.2), (32.8, 5.3, 5.3), (33.6, 3.0, 3.0)], lambda span, _side: HAZARD if span == 0 else STEEL if span == 1 else STEEL_DARK, ends=(STEEL_DARK, IRON))
    s.tube([(0, 0, 33.4), (0, 0, 34.8)], 0.8, 8, IRON)
    # The motor on its back, and the nozzle a hose takes.
    pad(s, (-6.8, 0, 25.4), (5.0, 6.2, 7.0), STEEL_DARK, "-x", cut=0.6, corner=1.2)
    for z in (23.3, 25.4, 27.5):
        pad(s, (-9.5, 0, z), (0.8, 4.4, 1.1), IRON, "-x", cut=0.2)
    s.tube(eased([(4.6, 0, 28.6), (8.4, 0, 28.6), (9.0, 0, 31.2)], 1.2), 1.25, 8, HAZARD, ends=(False, BLACK))
    s.lathe([(4.6, 1.75, 1.75, 0, 23.6), (5.5, 1.6, 1.6, 0, 23.6)], 8, STEEL, ends=(False, None))
    s.ball((5.5, 0, 23.6), (1.2, 1.3, 1.3), LAMP, sides=6, levels=2)
    return s


def extractor_bit():
    s = Solid("extractor_bit", "An extractor's bit, which turns: its shaft down from the tank, and three rows of teeth.")
    s.lathe([(-7.0, 1.5, 1.5), (-16.0, 1.5, 1.5)], 8, STEEL_DARK, axis="z", ends=(None, False))
    s.lathe([(-9.8, 3.4, 3.4), (-10.3, 4.1, 4.1), (-11.4, 4.4, 4.4), (-12.4, 3.0, 3.0)], 12, lambda span, side: (HAZARD if side % 2 else IRON) if span == 1 else STEEL_DARK, axis="z", ends=(IRON, IRON))
    for row, (z, out) in enumerate([(-14.0, 7.4), (-17.0, 6.0), (-19.6, 4.0)]):
        for k in range(3):
            with s.at(0, 0, z, rz=120 * k + 40 * row):
                # A tooth: a paddle on edge, its leading face cut round.
                shape = [(1.0, -0.9), (out, -1.7), (out + 0.8, -0.9), (out + 1.0, 0.2), (1.0, 1.2)]
                rings = [(shape, -0.7), (shape, 0.25), (inset(shape, 0.4), 0.7)]
                s.loft([[(a, y, b) for a, b in ring] for ring, y in rings], STEEL_LIGHT if row % 2 else STEEL)
    s.lathe([(-15.8, 1.8, 1.8), (-20.6, 1.4, 1.4), (-22.0, 0.8, 0.8), (-23.0, 0.25, 0.25)], 8, lambda span, _side: STEEL if span else IRON, axis="z", ends=(None, STEEL_LIGHT))
    return s


def turret():
    s = Solid("turret", "A turret's three feet, its post and the drum of its shots; its head is at (0, 0, 15).")
    for k in range(3):
        with s.at(rz=120 * k + 60):
            s.tube([(8.2, 0, 0.4), (7.2, 0, 2.8), (5.2, 0, 4.8), (1.6, 0, 6.4)], 0.95, 6, STEEL_LIGHT, ends=(False, False))
            foot = [(6.8, -1.5), (9.4, -1.9), (10.4, -0.9), (10.4, 0.9), (9.4, 1.9), (6.8, 1.5)]
            plump(s, foot, -0.3, 1.1, IRON, axis="z", cut=0.4, ends=(False, None))
            s.fan([(x, y, -0.3) for x, y in foot], IRON)
    s.lathe([(3.6, 2.6, 2.6), (5.0, 3.8, 3.8), (9.0, 3.8, 3.8), (9.7, 3.3, 3.3), (10.4, 2.3, 2.3)], 12, lambda span, side: (HAZARD if side % 2 else CREAM) if span == 1 else STEEL if span == 2 else STEEL_DARK, axis="z", phase=TWELFTH, ends=(IRON, None))
    s.lathe([(10.4, 1.7, 1.7), (12.0, 1.7, 1.7), (12.3, 2.2, 2.2), (13.0, 2.2, 2.2)], 8, lambda span, _side: STEEL_DARK if span else IRON, axis="z", phase=EIGHTH, ends=(False, STEEL_DARK))
    return s


def turret_head():
    s = Solid("turret_head", "A turret's gun, which the game turns: a barrel ahead with a shroud, a lamp over it.")
    s.loft(
        [cut_section(-5.0, 1.5, -1.7, 1.7, 0.5), cut_section(-2.0, 2.6, -2.5, 2.7, 0.8), cut_section(2.6, 2.3, -2.3, 2.15, 0.7), cut_section(3.4, 1.8, -1.8, 1.65, 0.6)],
        lambda span, side: HAZARD if span == 0 else STEEL_DARK if span == 2 else CREAM if side % 4 == 2 else STEEL_LIGHT,
        ends=(STEEL_DARK, STEEL_DARK),
    )
    s.lathe([(2.0, 1.0, 1.0), (11.0, 1.0, 1.0), (10.4, 0.55, 0.55)], 8, lambda span, _side: IRON if span == 0 else STEEL_DARK, ends=(False, BLACK))
    s.lathe([(3.6, 1.1, 1.1), (4.1, 1.6, 1.6), (8.0, 1.6, 1.6), (8.5, 1.0, 1.0)], 8, lambda span, _side: STEEL_DARK if span == 1 else STEEL, ends=(False, False))
    s.ball((2.6, 0, 3.0), (1.05, 1.05, 1.0), LAMP, sides=6, levels=2)
    for side in (-1, 1):
        pad(s, (-1.0, side * 2.9, -0.2), (4.0, 1.2, 2.6), STEEL_DARK, "y" if side > 0 else "-y", cut=0.4, corner=0.6)
    return s


def leg():
    s = Solid("base_foot", "The foot of a base's leg, on the ground.")
    twelve(s, [(-1.2, 5.2, 5.2), (0.5, 4.95, 4.95), (1.1, 4.4, 4.4), (3.4, 2.3, 2.3)], lambda span, _side: IRON if span == 0 else HAZARD)
    return s


def base():
    for made in (room(), suit_bay(), dome(), dock_pool(), tube_hub(), shaft_hub(), foundation(), base_window(), base_hatch(), base_brace(), turbine(), heat_tap(), lamp_post(), sentry(), rig()):
        coats(made.name, made.note, made, BASE)
    for made in (
        join("base_join", "What joins a room to its cell's edge at +x.", 23.0),
        join("base_link", "A passage from a tube or a shaft to its cell's edge at +x.", 9.0),
    ):
        coats(made.name, made.note, made, BASE)
    BASE.append(turbine_blades())
    BASE.append(leg())
    BASE.append(sentry_head())
    BASE.extend((rig_beam(), rig_cap()))
    drill = extractor()
    BASE.extend(pieces(drill.name, drill.note, drill.faces))
    BASE.extend((extractor_bit(), turret(), turret_head()))


def main():
    vessels()
    base()
    write("vessels.mesh", "Abyss Miner's large sub from outside", "vessels.py", FILE)
    write("base.mesh", "Abyss Miner's bases from outside", "vessels.py", BASE)


if __name__ == "__main__":
    main()
