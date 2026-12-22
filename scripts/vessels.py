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
from mesh import Solid, TAU, write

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


def main():
    vessels()
    write("vessels.mesh", "Abyss Miner's large sub and bases from outside", "vessels.py", FILE)


if __name__ == "__main__":
    main()
