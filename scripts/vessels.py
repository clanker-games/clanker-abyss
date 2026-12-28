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
from mesh import Solid, TAU, section, write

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


def hull_ring(x, wide, high, dz, grow=0.0):
    return [(x, y * (wide + grow), dz + z * (high + grow)) for y, z in SECTION]


def hull_side(z, x=0.0):
    """How far off the middle the plates are at a height, amidships."""
    points = [(y * 36, h * 36) for y, h in SECTION[:6]]
    for (y0, z0), (y1, z1) in zip(points, points[1:]):
        if z1 <= z <= z0:
            return y0 + (y1 - y0) * (z - z0) / (z1 - z0)
    return 12.0


def grampus():
    s = Solid("grampus", "The large sub, 360 long, but its paint and trim.")

    def skin(span, side):
        # Sides: 0 the starboard shoulder, 1 and 2 its flank, 3 the bilge, 4
        # the belly's edge, 5 the keel, then up the port side, 11 the back.
        port = 10 - side if side <= 10 else side
        side = min(side, port) if side <= 10 else 11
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

    s.loft([hull_ring(*r) for r in HULL], skin, ends=(IRON, BLACK))
    return s


def grampus_more(s):
    """What stands proud of the plates."""
    # Ribs where the plates meet.
    for x, wide, high, dz in HULL[4:10]:
        near, far = hull_ring(x - 0.9, wide, high, dz, 0.7), hull_ring(x + 0.9, wide, high, dz, 0.7)
        s.loft([hull_ring(x - 1.4, wide, high, dz, -0.4), near, far, hull_ring(x + 1.4, wide, high, dz, -0.4)], STEEL_DARK, ends=(False, False))
    # The visor's frame: along its top and foot, and posts across it.
    for side in (-1, 1):
        for corner, r in ((1, 1.1), (3, 1.1), (2, 0.7)):
            path = []
            for x, wide, high, dz in HULL[1:5]:
                y, z = SECTION[corner]
                path.append((x, side * y * (wide + 0.4), dz + z * (high + 0.4)))
            s.tube(path, r, 4, STEEL_DARK)
        for x, wide, high, dz in HULL[1:4]:
            s.tube([(x, side * SECTION[c][0] * (wide + 0.4), dz + SECTION[c][1] * (high + 0.4)) for c in (1, 2, 3)], 0.8, 4, STEEL_DARK)
    # The brow: a visor's peak over the glass, and the chin's lamps.
    s.loft(
        [
            [(122, -13, 35.6), (122, 13, 35.6), (122, 11, 38.4), (122, -11, 38.4)],
            [(146, -15, 30.4), (146, 15, 30.4), (146, 12, 34.4), (146, -12, 34.4)],
            [(166, -12, 19.0), (166, 12, 19.0), (166, 9, 23.0), (166, -9, 23.0)],
            [(175, -7, 9.0), (175, 7, 9.0), (174, 5, 11.6), (174, -5, 11.6)],
        ],
        "trim",
    )
    for side in (-1, 1):
        s.prism([(150, side * 13), (150, side * 21), (168, side * 15), (172, side * 9)], -31.5, -25, IRON, axis="z")
        with s.at(166, side * 13.5, -27.4, rz=side * 14):
            s.lathe([(-6, 3.0, 3.0), (3, 3.8, 3.8)], 8, STEEL_DARK, ends=(None, LAMP), phase=EIGHTH)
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
        low, high = hull_side(z0), hull_side(z1)
        frame, pane = [], []
        for grow, out, ring in ((1.8, 0.0, frame), (1.6, 1.3, frame), (0.2, 1.3, frame), (0.2, 0.8, pane)):
            ring.append([(x0 - grow, side * (low + out), z0 - grow), (x1 + grow, side * (low + out), z0 - grow), (x1 + grow, side * (high + out), z1 + grow), (x0 - grow, side * (high + out), z1 + grow)])
        s.loft(frame, STEEL_DARK, ends=(False, False))
        third = x0 + (x1 - x0) * 0.6
        a, b, c, e = pane[0]
        s.quad(a, (third, a[1], a[2]), (third + 3, e[1], e[2]), e, GLASS_LIGHT)
        s.quad((third, a[1], a[2]), b, c, (third + 3, e[1], e[2]), LAMP)
    # Vents along the bilge, and a rail each side of the back.
    for side in (-1, 1):
        for k in range(5):
            x = 60 - k * 9
            if k < 2 or side < 0:
                s.box((x - 78, side * 32.6, -20.5), (5.5, 2.4, 3.4), BLACK)
        s.tube([(8, side * 11, 36), (6, side * 11, 40), (-92, side * 11, 40), (-94, side * 11, 35)], 0.6, 3, STEEL_LIGHT)
        for x in (-20, -48, -74):
            s.tube([(x, side * 11, 35.5), (x, side * 11, 40)], 0.5, 3, STEEL_LIGHT)
    # Hatches on the back, with their wheels.
    for x in (-34, 96):
        s.lathe([(35.2, 8, 8, x, 0), (37.8, 7.2, 7.2, x, 0)], 8, STEEL_DARK, axis="z", phase=EIGHTH, ends=(None, "trim"))
        s.hoop((x, 0, 38.8), 3.0, 0.4, 6, HAZARD, axis="z")
    # The fore one is the crew's way out: a lamp to each side of it and rungs down her shoulders.
    for side in (-1, 1):
        s.box((96, side * 9.6, 37.0), (3.4, 1.2, 1.2), LAMP)
        for y, z in ((14.5, 34.9), (19.5, 32.4), (24.5, 29.8)):
            s.tube([(93.4, side * y, z), (93.4, side * (y + 1.0), z + 1.6), (98.6, side * (y + 1.0), z + 1.6), (98.6, side * y, z)], 0.35, 4, STEEL_LIGHT)
    # And in her flanks, over the dive room, for when she lies on the floor.
    for side in (-1, 1):
        s.lathe([(side * 34.6, 8, 8, 84, -6), (side * 37.4, 7.2, 7.2, 84, -6)], 8, STEEL_DARK, axis="y", phase=EIGHTH, ends=(None, "trim"))
        s.hoop((84, side * 38.4, -6), 3.0, 0.4, 6, HAZARD, axis="y")
    # The sail: a fin that leans back, a lit slit for its bridge, planes.
    s.loft(
        [
            [(78, 0, 34.5), (62, 8.5, 34.5), (22, 8.0, 34.5), (6, 0, 34.5), (22, -8.0, 34.5), (62, -8.5, 34.5)],
            [(62, 0, 48), (52, 6.8, 48), (18, 6.4, 48), (3, 0, 48), (18, -6.4, 48), (52, -6.8, 48)],
            [(52, 0, 57), (45, 5.0, 57), (17, 4.6, 57), (3, 0, 59), (17, -4.6, 57), (45, -5.0, 57)],
        ],
        lambda span, side: ("paint" if side % 2 else "paint+") if span == 0 else "paint-",
        ends=(None, "trim"),
    )
    for side in (-1, 1):
        s.prism([(50, side * 6), (34, side * 6), (28, side * 27), (37, side * 27)], 45.4, 47.4, "trim", axis="z")
        s.quad((58.4, side * 3.4, 50.4), (47.5, side * 6.9, 50.4), (45.5, side * 6.3, 53.8), (55.4, side * 3.2, 53.8), LAMP)
    s.tube([(26, 0, 57), (26, 0, 73)], [1.2, 0.7], 5, STEEL_DARK)
    s.tube([(18, 0, 57), (17, 0, 69)], [0.7, 0.3], 4, STEEL_LIGHT)
    s.box((36, 0, 60), (3, 9, 2), CREAM)
    s.box((36, 0, 58), (1.6, 1.6, 3), IRON)
    s.gem((26, 0, 74.4), 1.7, LAMP)
    # Bow planes.
    for side in (-1, 1):
        s.prism([(122, side * 33), (100, side * 33), (94, side * 52), (106, side * 52)], -11, -8.8, "trim", axis="z")
        s.box((112, side * 34.4, -10), (14, 3, 5), STEEL_DARK)
    # The stern's fins: a rudder over and under, swept like a tail.
    for sign in (-1, 1):
        s.prism([(-128, sign * 26 + 1), (-162, sign * 13 + 3), (-180, sign * 46), (-164, sign * 48)], -1.5, 1.5, "trim")
        s.prism([(-163, sign * 14 + 3), (-168, sign * 13 + 3), (-184, sign * 45), (-181, sign * 46)], -1.0, 1.0, STEEL_DARK)
    # The keel: the bay's doors in a hazard frame, and the dive hatch's ring.
    s.box((14, 0, -36.6), (62, 32, 1.8), BLACK)
    for x in (-18, 46):
        s.box((x, 0, -37), (2.4, 37, 3), HAZARD)
    for side in (-1, 1):
        s.box((14, side * 17.4, -37), (66, 2.4, 3), HAZARD)
    s.box((14, 0, -37.6), (60, 0.8, 1), STEEL_DARK)
    # The gunner's eye under her, between the two: a glass in a collar, in a cage.
    s.lathe([(-34, 7.6, 7.6, 59, 0), (-37.6, 7.6, 7.6, 59, 0), (-38.4, 6.4, 6.4, 59, 0)], 8, STEEL_DARK, axis="z", phase=EIGHTH, ends=(None, False))
    s.lathe([(-38.0, 5.6, 5.6, 59, 0), (-40.8, 4.8, 4.8, 59, 0), (-42.6, 2.6, 2.6, 59, 0), (-43.2, 0, 0, 59, 0)], 8, lambda span, side: GLASS_LIGHT if (span + side) % 3 == 0 else GLASS, axis="z", phase=EIGHTH, ends=(False, None))
    for side in (-1, 1):
        s.tube([(59, side * 6.4, -37.6), (59, side * 5.6, -41.4), (59, side * 2.6, -43.9)], 0.45, 4, HAZARD)
        s.box((50.6, side * 4.0, -37.6), (1.8, 2.2, 1.6), LAMP)
    s.lathe([(-38.4, 9.2, 9.2, 84, 0), (-38.4, 11.6, 11.6, 84, 0), (-34, 12.4, 12.4, 84, 0)], 10, "trim", axis="z", ends=(LAMP, None))


def grampus_pods(s):
    for side in (-1, 1):
        with s.at(-128, side * 45, -4):
            s.lathe(
                [(33, 5.4, 5.4), (34.5, 7.6, 7.6), (31, 9.4, 9.4), (14, 10.6, 10.6), (-16, 10.6, 10.6), (-29, 7.6, 7.6), (-36, 4.4, 4.4)],
                10,
                lambda span, _side: (STEEL_LIGHT, STEEL, "paint", "trim", "paint-", IRON)[span],
                ends=(BLACK, IRON),
            )
            # The duct round the screw, on four stays.
            s.lathe([(-34, 11.2, 11.2), (-36, 12.6, 12.6), (-45, 12.2, 12.2), (-46, 11.0, 11.0), (-36, 10.4, 10.4)], 12, lambda span, _side: HAZARD if span == 0 else STEEL_DARK, ends=(False, False))
            for k in range(4):
                with s.at(rx=45 + 90 * k):
                    s.box((-34.5, 8.6, 0), (5, 6.4, 1.2), STEEL_DARK)
            s.box((2, side * 10.4, 1.5), (22, 0.9, 1.6), LAMP)
        # Its stub.
        s.prism([(-106, side * 28), (-150, side * 22), (-146, side * 37), (-114, side * 37)], -7.2, -1.0, STEEL_DARK, axis="z")


def screw(name, note, blades, reach, hub, key=STEEL_LIGHT):
    """A propeller that the game spins about x."""
    s = Solid(name, note)
    s.lathe([(hub * 1.3, 0, 0), (hub * 0.3, hub, hub), (-hub, hub * 0.8, hub * 0.8)], 6, IRON)
    for blade in range(blades):
        with s.at(rx=360 * blade / blades):
            r, w = reach, reach * 0.26
            s.quad((w * 0.6, -w * 0.6, hub * 0.7), (-w * 0.6, w * 0.6, hub * 0.7), (-w * 0.9, w * 1.1, r * 0.62), (w * 0.7, -w * 0.9, r * 0.62), key)
            s.quad((w * 0.7, -w * 0.9, r * 0.62), (-w * 0.9, w * 1.1, r * 0.62), (-w * 0.6, w * 0.6, r), (w * 0.3, -w * 0.3, r), key)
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


def cut_square(half, cut):
    return [(half, -half + cut), (half, half - cut), (half - cut, half), (-half + cut, half), (-half, half - cut), (-half, -half + cut), (-half + cut, -half), (half - cut, -half)]


def ring_at(shape, z, grow=1.0):
    return [(x * grow, y * grow, z) for x, y in shape]


def shell(s, half, high, cut, wall):
    """A room's shell: a skirt, walls, a shoulder and a roof, its corners cut."""
    shape = cut_square(half, cut)
    s.loft([ring_at(shape, -2.4, 0.95), ring_at(shape, -1.0, 1.025), ring_at(shape, 1.4, 1.025), ring_at(shape, 1.8)], "trim", ends=(IRON, False))
    s.loft([ring_at(shape, 1.8), ring_at(shape, high - 2.6)], wall, ends=(False, False))
    s.loft([ring_at(shape, high - 2.6), ring_at(shape, high - 2.2, 1.02), ring_at(shape, high - 0.2, 1.02), ring_at(shape, high + 2.6, 0.86)], lambda span, side: "trim" if span < 2 else (CREAM_DARK if side % 2 else CREAM), ends=(False, STEEL))
    # A brace up each cut corner.
    for x in (-1, 1):
        for y in (-1, 1):
            m = half - cut * 0.42
            s.tube([(x * m, y * m, -1), (x * m, y * m, high - 1)], 1.6, 4, STEEL_DARK)


def room():
    s = Solid("base_room", "A base's room from outside, 47 wide and 26 high.")
    shell(s, ROOM, ROOM_HIGH, 7, lambda _span, side: CREAM if side % 2 == 0 else CREAM_DARK)
    # Panel lines on each wall, and what stands on the roof.
    for quarter in range(4):
        with s.at(rz=90 * quarter):
            for y in (-16.2, 16.2):
                s.box((ROOM + 0.1, y, 10), (0.5, 0.7, 16), STEEL)
            s.box((ROOM + 0.2, 0, 3.4), (0.6, 30, 0.8), STEEL)
    s.lathe([(24.0, 9, 9), (26.4, 8, 8)], 8, STEEL_DARK, axis="z", phase=EIGHTH, ends=(False, "trim"))
    s.box((12, 12, 25.6), (7, 5, 3.4), STEEL_LIGHT, top=STEEL)
    s.tube([(-13, 13, 24), (-13, 13, 29), (-13, 8, 29), (-13, 8, 24)], 1.0, 5, STEEL)
    return s


def suit_bay():
    s = Solid("base_suit", "What a suit bay has on its roof, over the shell of a room: a great diving helmet with a lit port to each side.")
    s.lathe([(25.6, 9.6, 9.6), (27.4, 9.6, 9.6), (28.2, 7.4, 7.4)], 8, lambda span, _side: "trim" if span == 0 else HAZARD, axis="z", phase=EIGHTH)
    s.ball((0, 0, 32.4), (7.6, 7.6, 6.8), lambda span, side: AMBER if side % 2 == 0 else HAZARD, sides=8, levels=4, phase=EIGHTH)
    for quarter in range(4):
        with s.at(0, 0, 32.6, rz=90 * quarter):
            s.lathe([(6.2, 3.7, 3.7), (7.9, 3.4, 3.4), (8.1, 2.7, 2.7)], 8, lambda span, _side: STEEL if span == 0 else STEEL_LIGHT, phase=EIGHTH, ends=(None, LAMP))
            s.box((8.2, 0, 0), (0.4, 0.5, 5.2), STEEL)
            s.box((8.2, 0, 0), (0.4, 5.2, 0.5), STEEL)
    s.lathe([(38.6, 1.6, 1.6), (39.8, 1.6, 1.6), (40.2, 1.0, 1.0)], 6, STEEL_LIGHT, axis="z", ends=(None, STEEL))
    # A band round the walls, and a locker of tanks on one of them.
    for quarter in range(4):
        with s.at(rz=90 * quarter):
            for y in (-19.4, 19.4):
                s.box((ROOM + 0.5, y, 13.0), (0.8, 2.6, 15.0), "trim")
    return s


def dome():
    s = Solid("base_dome", "A base's room of glass from outside.")
    shape = cut_square(ROOM, 7)
    s.loft([ring_at(shape, -2.4, 0.95), ring_at(shape, -1.0, 1.025), ring_at(shape, 2.2, 1.025), ring_at(shape, 2.6)], "trim", ends=(IRON, "trim"))
    levels = [(2.6, 0.99), (12, 0.99), (19, 0.86), (24, 0.56)]
    s.loft([ring_at(shape, z, g) for z, g in levels], lambda span, side: (GLASS_LIGHT, GLASS, "7")[(span + side) % 3 if span < 2 else 1 - side % 2], ends=(False, STEEL_LIGHT))
    for x, y in shape:
        s.tube([(x * g * 1.01, y * g * 1.01, z) for z, g in levels], 0.9, 4, CREAM)
    for z, g in levels[1:3]:
        points = ring_at(shape, z, g * 1.01)
        for k in range(8):
            s.tube([points[k], points[(k + 1) % 8]], 0.6, 3, CREAM_DARK)
    s.lathe([(23.6, 14, 14), (26.0, 11, 11)], 8, STEEL_LIGHT, axis="z", phase=EIGHTH, ends=(False, "trim"))
    return s


def dock_pool():
    s = Solid("base_pool", "A base's pool room from outside, 95 a side, a sub's way in under it.")
    shell(s, 47.5, ROOM_HIGH, 12, lambda _span, side: CREAM if side % 2 == 0 else CREAM_DARK)
    for quarter in range(4):
        with s.at(rz=90 * quarter):
            for y in (-24, 0, 24):
                s.box((47.7, y, 10), (0.6, 0.9, 16), STEEL)
            for y in (-12, 12):
                s.box((47.9, y, 12.4), (0.9, 15, 6.4), STEEL_DARK)
                s.quad((48.5, y - 6.4, 10), (48.5, y + 6.4, 10), (48.5, y + 6.4, 14.8), (48.5, y - 6.4, 14.8), GLASS)
    # The crane's rails on the roof, and the pool's frame under the floor.
    for y in (-26, 26):
        s.box((0, y, 25.6), (72, 3, 2.6), "trim")
    s.box((8, 0, 27.6), (9, 58, 3), HAZARD)
    s.box((8, 0, 30.2), (6, 9, 3), STEEL_DARK)
    for y in (-17, 17):
        s.box((0, y, -3), (54, 3.4, 2.4), HAZARD)
    for x in (-26, 26):
        s.box((x, 0, -3), (3.4, 34, 2.4), HAZARD)
    return s


def tube_hub():
    s = Solid("base_tube", "The middle of a base's passage from outside, 19 wide.")
    shape = cut_square(9.5, 2.6)
    s.loft([ring_at(shape, -1.6, 0.94), ring_at(shape, 0.2, 1.04), ring_at(shape, 1.4, 1.04)], "trim", ends=(IRON, False))
    s.loft([ring_at(shape, 1.4), ring_at(shape, 18.6), ring_at(shape, 21.4, 0.76)], lambda span, side: CREAM if side % 2 == 0 else STEEL_LIGHT, ends=(False, "trim"))
    return s


def shaft_hub():
    s = Solid("base_shaft", "The middle of a base's shaft from outside, 19 wide, which reaches the one over it.")
    shape = cut_square(9.5, 2.6)
    s.loft([ring_at(shape, -1.6, 0.94), ring_at(shape, 0.2, 1.04), ring_at(shape, 1.4, 1.04)], "trim", ends=(IRON, False))
    s.loft([ring_at(shape, 1.4), ring_at(shape, 26)], lambda _span, side: CREAM if side % 2 == 0 else STEEL_LIGHT, ends=(False, STEEL))
    for z in (9, 18):
        s.loft([ring_at(shape, z - 0.7, 1.05), ring_at(shape, z + 0.7, 1.05)], STEEL_DARK)
    return s


def join(name, note, start):
    """What joins a shell to its cell's edge at x 24: a passage with glass
    along it, or for a room, which is wide, a collar."""
    s = Solid(name, note)
    long = 24.0 - start
    if long > 6:
        shape = [(7.4, -0.6), (7.4, 15), (4.6, 19.6), (-4.6, 19.6), (-7.4, 15), (-7.4, -0.6)]
        s.loft([[(x, y, z) for y, z in shape] for x in (start - 1.5, 24.0)], lambda _span, side: [CREAM, CREAM_DARK, STEEL_LIGHT, CREAM_DARK, CREAM, IRON][side])
        for side in (-1, 1):
            s.quad((start + 1.0, side * 7.7, 7.2), (22.4, side * 7.7, 7.2), (22.4, side * 7.7, 14.6), (start + 1.0, side * 7.7, 14.6), GLASS_LIGHT)
            for x in (start + 0.6, start + long * 0.48, 22.6):
                s.box((x, side * 7.7, 10.9), (0.9, 0.9, 8.6), STEEL_DARK)
            s.box((start + long / 2, side * 7.8, 6.6), (long, 0.9, 1.0), "trim")
    outer = [(9.0, -1.2), (9.0, 16.4), (5.8, 21.0), (-5.8, 21.0), (-9.0, 16.4), (-9.0, -1.2)]
    s.loft([[(x, y, z) for y, z in outer] for x in (22.4, 24.4)], "trim")
    return s


def foundation():
    s = Solid("base_foundation", "A base's foundation: a deck of plates 47 a side over the cell it fills, its top at 24.")
    s.box((0, 0, 22.0), (47, 47, 3.0), STEEL_DARK, top=STEEL)
    for x in (-11.4, 11.4):
        for y in (-11.4, 11.4):
            s.box((x, y, 23.8), (21.4, 21.4, 0.8), STEEL_LIGHT if x * y > 0 else STEEL)
    for quarter in range(4):
        with s.at(rz=90 * quarter):
            s.box((22.6, 0, 19.6), (2.6, 42, 2.4), "trim")
            s.tube([(20, -19, 8), (4, -4, 20)], 1.1, 4, IRON)
    return s


def base_window():
    s = Solid("base_window", "A window's frame on a room's wall at +x, 31 wide, its panes drawn by the game.")
    x = ROOM
    for low, high in (((x - 0.4, -16, 4.0), (x + 1.8, 16, 5.6)), ((x - 0.4, -16, 18.4), (x + 1.8, 16, 20.0)), ((x - 0.4, -16, 4.0), (x + 1.8, -14.2, 20.0)), ((x - 0.4, 14.2, 4.0), (x + 1.8, 16, 20.0))):
        s.box(tuple((low[n] + high[n]) / 2 for n in range(3)), tuple(high[n] - low[n] for n in range(3)), STEEL_DARK)
    for y in (-4.8, 4.8):
        s.box((x + 1.2, y, 12), (1.0, 0.9, 13.4), STEEL_DARK)
    s.box((x + 1.6, 0, 21.0), (3.4, 33, 1.0), "trim")
    return s


def base_hatch():
    s = Solid("base_hatch", "A hatch on a room's wall at +x: a deep frame round the dark of its lock, a step and a rail. The game draws its door, which slides apart behind the frame.")
    x = ROOM
    frame = [(8.4, -0.6), (8.4, 14.6), (5.2, 19.4), (-5.2, 19.4), (-8.4, 14.6), (-8.4, -0.6)]
    s.loft([[(px, y, z) for y, z in frame] for px in (x - 0.4, x + 4.0)], "trim", ends=(None, False))
    door = [(6.0, 0.8), (6.0, 13.4), (3.8, 17.0), (-3.8, 17.0), (-6.0, 13.4), (-6.0, 0.8)]
    s.loft([[(px, y, z) for y, z in door] for px in (x + 4.0, x + 0.6)], STEEL_DARK, ends=(False, False))
    s.fan([(x + 0.6, y, z) for y, z in door], BLACK)
    for k in range(6):
        after = (k + 1) % 6
        s.quad(*[(x + 4.0, y, z) for y, z in (frame[k], frame[after], door[after], door[k])], "trim")
    s.box((x + 7.5, 0, -1.0), (9, 15, 1.4), STEEL, top=STEEL_LIGHT)
    for side in (-1, 1):
        s.tube([(x + 3, side * 7.6, 11), (x + 9.5, side * 7.6, 9), (x + 11.4, side * 7.6, -1)], 0.6, 4, HAZARD)
    for k in range(3):
        s.box((x + 12.4, 0, -3.4 - k * 3.4), (0.9, 9, 0.9), STEEL_LIGHT)
    for side in (-1, 1):
        s.box((x + 12.4, side * 4.4, -6), (0.9, 0.9, 11), STEEL)
    return s


def base_brace():
    s = Solid("base_brace", "Ribs on a room's wall at +x.")
    x = ROOM
    for y in (-13, 0, 13):
        s.prism([(x - 0.4, -1.6), (x + 3.6, 1.2), (x + 3.0, 18.4), (x - 2.0, 24.2), (x - 3.4, 22.4)], y - 1.8, y + 1.8, STEEL)
        s.box((x + 3.4, y, 9), (0.7, 1.4, 10), HAZARD)
    for z in (5, 15):
        s.box((x + 1.2, 0, z), (2.4, 34, 2.4), "trim")
    return s


def turbine():
    s = Solid("base_turbine", "A turbine's mast and head; its blades are at (11, 0, 28).")
    s.lathe([(-0.6, 11, 11), (1.6, 11, 11), (3.4, 6.4, 6.4)], 8, lambda span, _side: IRON if span == 0 else STEEL_DARK, axis="z", phase=EIGHTH)
    s.lathe([(3, 3.0, 3.0), (24, 1.8, 1.8)], 6, STEEL_LIGHT, axis="z")
    with s.at(0, 0, 28):
        s.lathe([(10.4, 2.6, 2.6), (8.6, 3.6, 3.6), (-4, 3.6, 3.6), (-9, 1.4, 1.4)], 8, lambda span, _side: STEEL if span == 0 else "trim", phase=EIGHTH)
        s.prism([(-6, 0.6), (-13.6, 0.4), (-15.4, 7.4), (-11.8, 7.4)], -0.5, 0.5, "trim-")
    s.box((1.6, 0, 12), (1.8, 3.4, 5), HAZARD)
    return s


def turbine_blades():
    s = Solid("base_turbine_blades", "A turbine's three blades, which the game spins about x.")
    s.lathe([(3.4, 0, 0), (1.4, 2.2, 2.2), (-1, 2.2, 2.2)], 6, STEEL_DARK)
    for k in range(3):
        with s.at(rx=120 * k):
            s.quad((0.5, -1.2, 1.6), (-0.5, 1.4, 1.6), (-0.9, 2.6, 9), (0.7, -1.6, 9), CREAM)
            s.quad((0.7, -1.6, 9), (-0.9, 2.6, 9), (-0.2, 1.0, 18), (0.2, -0.6, 18), CREAM_DARK)
    return s


def heat_tap():
    s = Solid("base_tap", "A heat tap: a core in a cage over hot ground, with fins to shed what is over.")
    s.lathe([(-0.8, 14, 14), (3.4, 13, 13), (5.4, 9, 9)], 8, lambda span, _side: IRON if span == 0 else STEEL_DARK, axis="z", phase=EIGHTH)
    s.lathe([(5.4, 5.6, 5.6), (18, 5.6, 5.6), (21, 3, 3)], 8, lambda _span, side: ("s", (-24, 0)) if side % 2 else ("u", (14, 0)), axis="z", phase=EIGHTH, ends=(False, STEEL))
    for k in range(4):
        with s.at(rz=90 * k + 45):
            s.box((10.4, 0, 11), (3, 3, 17), "trim")
            s.box((7.8, 0, 12), (4, 0.7, 11), STEEL_LIGHT)
        with s.at(rz=90 * k):
            s.box((9.4, 0, 19.6), (1.8, 15.4, 1.8), STEEL)
    s.tube([(0, 0, 20.4), (0, 0, 24.6), (7, 0, 24.6), (13.4, 0, 20), (13.4, 0, 2)], 1.3, 5, STEEL_LIGHT)
    return s


def lamp_post():
    s = Solid("base_lamp", "A flood lamp on a mast, its glass drawn by the game at (2.6, 0, 26).")
    s.lathe([(-0.6, 4.6, 4.6), (1.2, 4.2, 4.2), (2.4, 1.6, 1.6)], 6, IRON, axis="z")
    s.lathe([(2, 1.0, 1.0), (23, 0.8, 0.8)], 5, STEEL_LIGHT, axis="z")
    s.prism([(-3.4, 23.4), (2.4, 22.6), (2.4, 29.0), (-1.6, 28.6), (-3.4, 26.4)], -4.2, 4.2, "trim")
    s.box((0.4, 0, 29.6), (6, 9.6, 0.9), STEEL_DARK)
    return s


def sentry():
    s = Solid("base_sentry", "A sentry's mast and its ring; its head is at (0, 0, 22).")
    s.lathe([(-0.6, 8, 8), (1.6, 7.4, 7.4), (3.4, 4.4, 4.4)], 8, lambda span, _side: IRON if span == 0 else STEEL_DARK, axis="z", phase=EIGHTH)
    s.lathe([(3, 3.2, 3.2), (13, 2.2, 2.2), (16.6, 4.2, 4.2), (18.2, 4.2, 4.2)], 8, lambda span, _side: "trim" if span == 1 else STEEL_LIGHT, axis="z", phase=EIGHTH, ends=(None, STEEL_DARK))
    for k in range(4):
        with s.at(rz=90 * k):
            s.prism([(3, 3), (6.4, 3), (2.6, 11)], -0.6, 0.6, HAZARD if k % 2 else STEEL)
    return s


def sentry_head():
    s = Solid("base_sentry_head", "A sentry's gun, which the game turns: two barrels ahead, an eye between.")
    s.loft(
        [
            section(-7.5, [(2.2, -2.4), (2.2, 2.4), (-2.2, 2.4), (-2.2, -2.4)]),
            section(-3.0, [(3.6, -3.4), (3.6, 3.6), (-3.6, 3.6), (-3.6, -3.4)]),
            section(4.0, [(3.0, -3.0), (3.0, 2.8), (-3.0, 2.8), (-3.0, -3.0)]),
        ],
        lambda span, side: HAZARD if span == 0 else CREAM if side % 2 else STEEL_LIGHT,
        ends=(STEEL_DARK, STEEL_DARK),
    )
    for side in (-1, 1):
        s.tube([(1.0, side * 4.3, 0.2), (13.5, side * 4.3, 0.2)], 1.1, 6, IRON, ends=(STEEL_DARK, BLACK))
        s.tube([(9.6, side * 4.3, 0.2), (12.0, side * 4.3, 0.2)], 1.6, 6, STEEL_DARK, ends=(STEEL, STEEL))
        s.box((-1.0, side * 3.9, 0.2), (6, 1.6, 3.6), STEEL_DARK)
    s.gem((4.6, 0, 0.3), 1.5, LAMP)
    s.box((-2.4, 0, 4.4), (4, 1.4, 1.8), HAZARD)
    return s


def rig():
    s = Solid("base_rig", "A rig, the large extractor of a base: its skid, engine, tank and the frame its beam rocks on at (0, 0, 24).")
    s.box((0, 0, 1.4), (38, 34, 2.8), IRON)
    for side in (-1, 1):
        s.box((0, side * 16.4, 2.2), (40, 2.6, 4.4), "trim" if side > 0 else HAZARD)
        # The frame, an A on each side, and the bar across its top.
        s.tube([(-7.5, side * 6.5, 2.8), (0, side * 4.6, 24)], 1.3, 6, STEEL_LIGHT)
        s.tube([(7.5, side * 6.5, 2.8), (0, side * 4.6, 24)], 1.3, 6, STEEL_LIGHT)
        s.tube([(-3.9, side * 5.6, 13), (3.9, side * 5.6, 13)], 0.8, 6, STEEL_DARK)
    s.tube([(0, -6.4, 24), (0, 6.4, 24)], 1.5, 8, STEEL_DARK, ends=(HAZARD, HAZARD))
    # The engine under the beam's tail, and the tank under its head.
    with s.at(-13, 0, 2.8):
        s.lathe([(0, 6.4, 6.4), (5.4, 6.4, 6.4), (7.0, 4.6, 4.6)], 10, lambda span, side: "trim" if span == 0 and side % 2 else CREAM, axis="z", ends=(None, STEEL_DARK))
        s.lathe([(7.0, 1.8, 1.8), (10.4, 1.8, 1.8)], 8, IRON, axis="z", ends=(None, HAZARD))
    with s.at(13, 0, 2.8):
        s.lathe([(0, 4.4, 4.4), (4.4, 4.4, 4.4), (5.6, 2.6, 2.6)], 10, STEEL_DARK, axis="z", ends=(None, BLACK))
    for side in (-1, 1):
        with s.at(3, side * 12, 6.4, ry=90):
            s.lathe([(-10, 2.2, 2.2), (-8.6, 3.5, 3.5), (8.6, 3.5, 3.5), (10, 2.2, 2.2)], 10, lambda span, _side: CREAM if span == 1 else STEEL_DARK, axis="z", ends=(STEEL_DARK, STEEL_DARK))
            s.lathe([(-2, 3.8, 3.8), (2, 3.8, 3.8)], 10, "trim", axis="z", ends=(None, None))
    # The mast of its lamp.
    s.tube([(-15, 13, 2.8), (-15, 13, 31)], 0.9, 6, STEEL_DARK)
    s.box((-15, 13, 31.4), (3.4, 3.4, 1.2), HAZARD)
    return s


def rig_beam():
    s = Solid("rig_beam", "A rig's beam, which rocks about its middle: the head ahead over the well, the weight behind.")
    s.loft(
        [
            section(-14, [(1.8, -1.6), (1.8, 1.6), (-1.8, 1.6), (-1.8, -1.6)]),
            section(0, [(2.6, -2.2), (2.6, 2.2), (-2.6, 2.2), (-2.6, -2.2)]),
            section(12, [(1.8, -1.6), (1.8, 1.6), (-1.8, 1.6), (-1.8, -1.6)]),
        ],
        lambda span, side: HAZARD if side % 2 else CREAM,
        ends=(IRON, IRON),
    )
    s.box((-13.5, 0, -2.6), (6.4, 6.4, 6.4), IRON)
    s.box((-13.5, 0, -2.6), (3.0, 7.2, 3.0), HAZARD)
    s.prism([(11, -5.4), (14.6, -4.2), (15.4, 0), (14.6, 4.2), (11, 4.4)], -1.7, 1.7, STEEL_LIGHT)
    s.tube([(13, 0, -4.4), (13, 0, -17)], 0.7, 6, STEEL_LIGHT)
    s.gem((0, 0, 3.6), 1.4, LAMP)
    return s


def rig_cap():
    s = Solid("rig_cap", "What a rig sets on a node of ore, which turns: three claws and the cap they hang from.")
    for k in range(3):
        with s.at(rz=120 * k):
            s.tube([(10.5, 0, -0.6), (9.6, 0, 9), (6.0, 0, 16.6), (2.4, 0, 19.4)], 1.0, 5, HAZARD if k == 0 else STEEL_LIGHT, ends=(IRON, None))
            s.box((10.6, 0, 0.6), (2.8, 3.4, 2.4), IRON)
    s.lathe([(17.4, 3.2, 3.2), (20.4, 3.8, 3.8), (22.2, 2.0, 2.0)], 8, lambda span, _side: STEEL_DARK if span else CREAM, axis="z", ends=(IRON, LAMP))
    return s


def extractor():
    s = Solid("extractor", "An extractor: three legs over a node of ore, and the tank on them; its bit hangs from (0, 0, 24).")
    for k in range(3):
        with s.at(rz=120 * k + 180):
            s.tube([(14.5, 0, 0.4), (11.6, 0, 9.5), (4.6, 0, 20.4)], 1.15, 6, STEEL_LIGHT)
            s.tube([(12.4, 0, 7.2), (9.2, 0, 13.4)], 1.8, 6, HAZARD, ends=(STEEL_DARK, STEEL_DARK))
            s.box((14.6, 0, 0.5), (5.2, 5.6, 1.8), IRON)
    # The collar the legs hang from, the tank, and its hood.
    s.lathe([(18.2, 4.6, 4.6), (19.6, 6.6, 6.6), (20.4, 6.6, 6.6)], 8, lambda span, _side: IRON if span == 0 else STEEL_DARK, axis="z", phase=EIGHTH, ends=(BLACK, None))
    s.lathe([(20.4, 5.4, 5.4), (30.8, 5.4, 5.4)], 8, lambda _span, side: CREAM if side % 2 else CREAM_DARK, axis="z", phase=EIGHTH)
    s.lathe([(30.8, 6.2, 6.2), (32.4, 5.8, 5.8), (33.6, 3.0, 3.0)], 8, lambda span, _side: HAZARD if span == 0 else STEEL_DARK, axis="z", phase=EIGHTH, ends=(STEEL_DARK, IRON))
    s.tube([(0, 0, 33.4), (0, 0, 34.8)], 0.8, 6, IRON)
    # The motor on its back, and the nozzle a hose takes.
    s.box((-7.0, 0, 25.4), (4.6, 6.2, 7.0), STEEL_DARK)
    s.box((-9.5, 0, 25.4), (0.8, 4.6, 5.0), IRON)
    s.tube([(4.6, 0, 28.6), (8.4, 0, 28.6), (9.2, 0, 31.2)], 1.3, 6, HAZARD, ends=(None, BLACK))
    s.gem((5.4, 0, 23.6), 1.3, LAMP)
    return s


def extractor_bit():
    s = Solid("extractor_bit", "An extractor's bit, which turns: its shaft down from the tank, and three rows of teeth.")
    s.lathe([(-7.0, 1.5, 1.5), (-16.0, 1.5, 1.5)], 6, STEEL_DARK, axis="z")
    s.lathe([(-10.0, 3.8, 3.8), (-11.2, 4.4, 4.4), (-12.4, 3.0, 3.0)], 8, lambda span, side: HAZARD if side % 2 else IRON, axis="z", ends=(IRON, IRON))
    for row, (z, out) in enumerate([(-14.0, 7.4), (-17.0, 6.0), (-19.6, 4.0)]):
        for k in range(3):
            with s.at(0, 0, z, rz=120 * k + 40 * row):
                s.prism([(1.0, -0.9), (out, -1.7), (out + 1.0, 0.2), (1.0, 1.2)], -0.7, 0.7, STEEL_LIGHT if row % 2 else STEEL)
    s.lathe([(-15.8, 1.8, 1.8), (-20.6, 1.4, 1.4), (-23.0, 0.3, 0.3)], 6, IRON, axis="z", ends=(None, STEEL_LIGHT))
    return s


def turret():
    s = Solid("turret", "A turret's three feet, its post and the drum of its shots; its head is at (0, 0, 15).")
    for k in range(3):
        with s.at(rz=120 * k + 60):
            s.tube([(8.2, 0, 0.4), (5.6, 0, 4.0), (1.6, 0, 6.4)], 0.95, 6, STEEL_LIGHT)
            s.box((8.6, 0, 0.4), (3.6, 3.8, 1.4), IRON)
    s.lathe([(3.6, 2.8, 2.8), (5.0, 3.8, 3.8), (9.0, 3.8, 3.8), (10.4, 2.6, 2.6)], 8, lambda span, side: (HAZARD if side % 2 else CREAM) if span == 1 else STEEL_DARK, axis="z", phase=EIGHTH, ends=(IRON, None))
    s.lathe([(10.4, 1.7, 1.7), (13.0, 1.7, 1.7)], 8, IRON, axis="z", phase=EIGHTH, ends=(None, STEEL_DARK))
    return s


def turret_head():
    s = Solid("turret_head", "A turret's gun, which the game turns: a barrel ahead with a shroud, a lamp over it.")
    s.loft(
        [
            section(-5.0, [(1.6, -1.8), (1.6, 1.8), (-1.6, 1.8), (-1.6, -1.8)]),
            section(-2.0, [(2.7, -2.5), (2.7, 2.7), (-2.4, 2.7), (-2.4, -2.5)]),
            section(3.4, [(2.2, -2.2), (2.2, 2.0), (-2.2, 2.0), (-2.2, -2.2)]),
        ],
        lambda span, side: HAZARD if span == 0 else CREAM if side % 2 else STEEL_LIGHT,
        ends=(STEEL_DARK, STEEL_DARK),
    )
    s.tube([(2.0, 0, 0), (11.0, 0, 0)], 1.0, 6, IRON, ends=(STEEL_DARK, BLACK))
    s.tube([(4.0, 0, 0), (8.2, 0, 0)], 1.6, 6, STEEL_DARK, ends=(STEEL, STEEL))
    s.gem((2.6, 0, 2.9), 1.1, LAMP)
    for side in (-1, 1):
        s.box((-1.0, side * 3.0, -0.2), (4.0, 1.0, 2.6), STEEL_DARK)
    return s


def leg():
    s = Solid("base_foot", "The foot of a base's leg, on the ground.")
    s.lathe([(-1.2, 5.2, 5.2), (0.8, 4.8, 4.8), (3.4, 2.2, 2.2)], 8, lambda span, _side: IRON if span == 0 else HAZARD, axis="z", phase=EIGHTH)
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
    BASE.extend((rig_beam(), rig_cap(), extractor(), extractor_bit(), turret(), turret_head()))


def main():
    vessels()
    base()
    write("vessels.mesh", "Abyss Miner's large sub from outside", "vessels.py", FILE)
    write("base.mesh", "Abyss Miner's bases from outside", "vessels.py", BASE)


if __name__ == "__main__":
    main()
