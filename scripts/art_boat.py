"""The TENDER, the boat the crew starts on: `assets/boat.mesh`.

Its frame has its origin amidships on the waterline, the bow at +x and the
starboard side at +y. `docs/art.md` has the places a figure walks.
"""

from colors import *
from mesh import Solid, TAU, cross, cut_rect, unit
import math

# The shapes that the boats and the rig share: the edges that the light catches, cut.


def eased(s, center, size, key, top=None, bottom=None, cut=0.4, round=0.0, foot=True):
    """A box whose edges round its top are cut, and its upright ones too by `round`.
    Without a `foot` it has no underside: it stands on something."""
    x, y, z = center
    a, b, c = size[0] / 2, size[1] / 2, size[2] / 2

    def ring(off, z):
        if round:
            shape = cut_rect(a - off, b - off, max(round - off * 0.6, 0.05))
        else:
            shape = [(a - off, off - b), (a - off, b - off), (off - a, b - off), (off - a, off - b)]
        return [(x + p, y + q, z) for p, q in shape]

    s.loft([ring(0, z - c), ring(0, z + c - cut), ring(cut, z + c)], key, ((bottom or key) if foot else False, top or key))


def inset(shape, by):
    """A flat shape that bulges everywhere, its sides moved in."""
    middle = [sum(p[n] for p in shape) / len(shape) for n in (0, 1)]
    lines = []
    for p, q in zip(shape, shape[1:] + shape[:1]):
        long = math.dist(p, q)
        n = ((q[1] - p[1]) / long, (p[0] - q[0]) / long)
        if (middle[0] - p[0]) * n[0] + (middle[1] - p[1]) * n[1] < 0:
            n = (-n[0], -n[1])
        lines.append((n, n[0] * p[0] + n[1] * p[1] + by))
    out = []
    for (m, d), (n, e) in zip(lines[-1:] + lines[:-1], lines):
        det = m[0] * n[1] - m[1] * n[0]
        out.append(((d * n[1] - m[1] * e) / det, (m[0] * e - d * n[0]) / det))
    return out


def plate(s, shape, low, high, key, axis="y", cut=0.4, ends=(None, None)):
    """A prism with the edges round both its ends cut."""
    put = {"y": lambda p, t: (p[0], t, p[1]), "z": lambda p, t: (p[0], p[1], t), "x": lambda p, t: (t, p[0], p[1])}[axis]
    small = inset(shape, cut)
    rows = ((small, low), (shape, low + cut), (shape, high - cut), (small, high))
    s.loft([[put(p, t) for p in ring] for ring, t in rows], key, ends)


def raised(s, p, q, r, t, high, cut, key, top=None):
    """A low plate on a flat place of four corners, toward the side they go round
    against the clock as one looks at it. It has no back."""
    a, b = (unit(tuple(v[n] - p[n] for n in range(3))) for v in (q, t))
    out = cross(a, b)
    lid = []
    for v, da, db in ((p, 1, 1), (q, -1, 1), (r, -1, -1), (t, 1, -1)):
        lid.append(tuple(v[n] + (a[n] * da + b[n] * db) * cut + out[n] * high for n in range(3)))
    s.loft([[p, q, r, t], lid], key, (False, top or key))


def bent(path, cut, steps=1):
    """A way with its corners rounded, from `cut` before each to as far after it."""
    out = [path[0]]
    for a, b, c in zip(path, path[1:], path[2:]):
        one = tuple(b[n] + (a[n] - b[n]) * min(cut / math.dist(a, b), 0.5) for n in range(3))
        two = tuple(b[n] + (c[n] - b[n]) * min(cut / math.dist(b, c), 0.5) for n in range(3))
        for k in range(steps + 1):
            u = k / steps
            out.append(tuple((1 - u) ** 2 * one[n] + 2 * u * (1 - u) * b[n] + u * u * two[n] for n in range(3)))
    return out + [path[-1]]


def pipe(s, path, radius, key, sides=5, ends=(False, False)):
    """A tube whose ends are in something else, or are given their lids."""
    s.tube(path, radius, sides, key, ends=ends)


def rung(s, center, size, key, axis="y", bottom=None):
    """A bar to step on, with its two upper edges cut."""
    x, y, z = center
    wide, high = (size[0] if axis == "y" else size[1]) / 2, size[2] / 2
    long = (size[1] if axis == "y" else size[0]) / 2
    cut = min(wide, high) * 0.6
    shape = [(-wide, -high), (wide, -high), (wide, high - cut), (wide - cut, high), (cut - wide, high), (-wide, high - cut)]
    rings = [[(x + p, y + t, z + q) if axis == "y" else (x + t, y + p, z + q) for p, q in shape] for t in (-long, long)]
    s.loft(rings, lambda _span, side: bottom if bottom and side == 0 else key, (key, key))


def eased_rect(w, h, cut):
    """The twelve corners of a rectangle of half sizes, each of its own in two."""
    a, b = cut, cut * 0.3
    quarter = [(w, h - a), (w - b, h - b), (w - a, h)]
    flip = [(-x, y) for x, y in reversed(quarter)]
    return quarter + flip + [(-x, -y) for x, y in quarter + flip]


# (x, half its beam, the keel, the rail's top, the deck)
STATIONS = [
    (-96, 24.0, -10, 14, 9),
    (-82, 25.3, -11.7, 14, 9),
    (-64, 26.0, -13, 14, 9),
    (-32, 26.15, -13.7, 14.15, 9),
    (0, 26.0, -14, 14.5, 9),
    (22, 25.4, -14, 15.5, 9),
    (42, 24.0, -14, 17, 9),
    (42, 24.0, -14, 17, 15),
    (50, 21.3, -13.7, 18.4, 15),
    (58, 17.6, -12.9, 20, 15),
    (64, 13.8, -11.4, 21.2, 15),
    (70, 9.2, -8.7, 22.5, 15),
    (74, 5.7, -4.8, 23.5, 15),
    (77.2, 2.3, 0.6, 24.3, 15),
    (78, 0, 2, 24.5, 15),
]
# Ahead of this her sides are hollow, and have a corner more.
FLARES = 42


def half(x, b, keel, top, _deck):
    """Her side at a station, from the rail down: (y, z) of the rail, the hollow under
    it, the foot of her paint, the waterline, two of her bilge, and the keel."""
    t = max(0.0, min(1.0, (x - 12) / 46))
    lean = 1.0 - 0.1 * t * t * (3 - 2 * t)
    rise = max(0.0, (x - 70) / 8)
    low, water = 3.5 + 3.5 * rise, -1.0 + 3.4 * rise ** 4
    y = b * 0.985 * lean
    hollow = 0.014 * min(1.0, max(0.0, (x - FLARES) / 12)) * b
    return [
        (b, top),
        ((b + y) / 2 - hollow, (top + low) / 2),
        (y, low),
        (b * 0.93 * lean * lean, water),
        (b * 0.85 * lean * lean, water + (keel - water) * 0.44),
        (b * 0.6 * lean * lean, water + (keel - water) * 0.73),
        (0, keel),
    ]


def skin(s, stations, side_of, rows, key):
    """Both sides of a hull between the rows of its side that are given."""
    for near, far in zip(stations, stations[1:]):
        if far[0] == near[0]:
            continue
        one, two = side_of(*near), side_of(*far)
        for upper, lower in zip(rows, rows[1:]):
            for side in (-1, 1):
                put = lambda at, p: (at[0], side * p[0], p[1])
                p, q, r, t = put(near, one[upper]), put(near, one[lower]), put(far, two[lower]), put(far, two[upper])
                # Cut so that it bulges: along the line that lies farther out.
                if abs(p[1] + r[1]) > abs(q[1] + t[1]) + 0.01:
                    s.flat(p, q, r, key)
                    s.flat(p, r, t, key)
                else:
                    s.flat(p, q, t, key)
                    s.flat(q, r, t, key)


def side_at(stations, side_of, x, z, rows=(0, 1, 2)):
    """How far out a hull's side is at a place along her and a height."""
    for near, far in zip(stations, stations[1:]):
        if near[0] <= x <= far[0]:
            t = (x - near[0]) / (far[0] - near[0])
            line = [tuple(a + (b - a) * t for a, b in zip(p, q)) for p, q in zip(side_of(*near), side_of(*far))]
            for upper, lower in zip(rows, rows[1:]):
                (y0, z0), (y1, z1) = line[upper], line[lower]
                if z1 <= z <= z0:
                    return y1 + (y0 - y1) * (z - z1) / (z0 - z1)
    raise ValueError(f"no side at {x}, {z}")


def inboard(s, stations, wall, deck_key):
    """The cap on a hull's rail, the bulwarks' inner sides and her decks."""
    def line(x, b, keel, top, deck):
        side = max(b - wall, min(b, 0.5))
        edge = min(0.4, (b - side) / 3)
        inner = top - 0.5 if b < 3 else deck
        return [(b, top), (b - edge, top + 0.45), (side + edge, top + 0.45), (side, top), (side, inner)]

    end = line(*stations[0])
    for side in (-1, 1):
        s.fan([(stations[0][0], side * y, z) for y, z in end[:4]], STEEL)
    for near, far in zip(stations, stations[1:]):
        one, two = line(*near), line(*far)
        long = far[0] - near[0]
        for side in (-1, 1):
            put = lambda at, p: (at[0], side * p[0], p[1])
            for k, key in enumerate((STEEL, STEEL, STEEL, CREAM_DARK)):
                if long:
                    s.quad(put(near, one[k]), put(near, one[k + 1]), put(far, two[k + 1]), put(far, two[k]), key)
        (y0, z0), (y1, z1) = one[4], two[4]
        s.quad((near[0], -y0, z0), (near[0], y0, z0), (far[0], y1, z1), (far[0], -y1, z1), DECK if long else deck_key)


def outer(x, z):
    return side_at(STATIONS, half, x, z)


def hull():
    s = Solid("boat_hull", "The TENDER's hull but its painted sides: decks, bulwarks and transom.")
    skin(s, STATIONS, half, (2, 3), CREAM)
    inboard(s, STATIONS, 1.8, STEEL_DARK)
    # The transom, open in its middle over the deck.
    x, b, keel, top, deck = STATIONS[0]
    _, _, low, water, *_ = half(*STATIONS[0])
    s.fan([(x, -water[0], water[1]), (x, -low[0], low[1]), (x, -b * 0.99, deck), (x, b * 0.99, deck), (x, low[0], low[1]), (x, water[0], water[1])], CREAM)
    for side in (-1, 1):
        eased(s, (x + 0.9, side * 15.2, (deck + top) / 2), (1.8, 17.2, top - deck), CREAM_DARK, top=STEEL, foot=False)
    return s


def hull_2():
    s = Solid("boat_hull_2", "What is fixed to the TENDER's hull: her rubber, the stays of her bulwarks and the swim platform.")
    # The swim platform, its after corners cut, and the two steps up to the deck.
    shape = [(-95.75, -16.5), (-95.75, 16.5), (-106.6, 16.5), (-108.25, 14.9), (-108.25, -14.9), (-106.6, -16.5)]
    small = inset(shape, 0.35)
    s.loft([[(*p, 0.4) for p in shape], [(*p, 1.85) for p in shape], [(*p, 2.2) for p in small]], lambda span, _side: STEEL if span else DECK, (IRON, DECK))
    for side in (-1, 1):
        rung(s, (-107.4, side * 9.6, 2.5), (1.2, 10.4, 0.7), HAZARD)
        s.box((-101, side * 11, -1.2), (9, 1.5, 3.4), IRON, taper=(1.3, 1.0))
    eased(s, (-97.6, 0, 3.9), (4.2, 12, 3.4), CREAM_DARK, top=STEEL, cut=0.5, foot=False)
    eased(s, (-96.7, 0, 7.0), (2.4, 12, 2.8), CREAM_DARK, top=STEEL, cut=0.5, foot=False)
    # Rubbing strake.
    way = [(-96, 4.2), (-82, 4.2), (-64, 4.2), (-32, 4.2), (0, 4.2), (22, 4.5), (42, 5.0), (50, 5.7), (58, 6.5), (64, 7.3), (70, 8.2), (73, 8.7)]
    for side in (-1, 1):
        s.tube([(x, side * (outer(x, z) + 0.45), z) for x, z in way], [0.9] * 11 + [0.5], 4, RUBBER, phase=TAU / 8)
        # The stays that hold the bulwarks up, clear of where one climbs aboard.
        for x in (-88, -74, -46, -10, 8, 26):
            b = side_at(STATIONS, half, x, 14.0, rows=(0, 2)) - 1.7
            s.loft([[(x - 0.7, side * p, z), (x + 0.7, side * p, z)] for p, z in ((b, 13.9), (b - 1.3, 9))], CREAM_DARK, (False, False), closed=False)
            for at in (x - 0.7, x + 0.7):
                s.flat((at, side * b, 13.9), (at, side * (b - 1.3), 9), (at, side * b, 9), CREAM_DARK)
    return s


def keel():
    s = Solid("boat_keel", "The TENDER's hull under the water.")
    skin(s, STATIONS, half, (3, 4, 5, 6), OXIDE)
    wet = half(*STATIONS[0])[3:]
    x = STATIONS[0][0]
    s.fan([(x, -y, z) for y, z in wet] + [(x, y, z) for y, z in reversed(wet[:-1])], OXIDE)
    return s


def paint(name, note, color):
    s = Solid(name, note)
    aft, ahead = [at for at in STATIONS if at[0] <= FLARES], [at for at in STATIONS if at[0] >= FLARES]
    skin(s, aft, half, (0, 2), color("r"))
    skin(s, ahead, half, (0, 1, 2), color("r"))
    # A slash of the lighter shade by the bow, and the roof's band.
    for side in (-1, 1):
        for low, high in (((10, 16), (18, 24)), ((19, 22), (27, 30))):
            at = lambda x, z: (x, side * (outer(x, z) + 0.3), z)
            s.quad(at(low[0], 5.4), at(low[1], 5.4), at(high[1], 13.7), at(high[0], 13.7), color("t"))
    rim = eased_rect(21.5, 18.5, 3.4)
    rings = [[(23 + x, y, z) for x, y in inset(rim, off)] for off, z in ((0, 32.8), (0, 33.7), (0.9, 34.4))]
    s.loft(rings, color("r"), (False, color("r")))
    return s


HOUSE = (4.0, 42.0, 16.0, 9.0, 31.0)
# Its windows: two to each side, from and to along it, and three ahead, across it.
SIDE_WINDOWS = ((11.0, 21.5), (23.5, 40.0))
FRONT_WINDOWS = ((-13.7, -5.6), (-4.4, 4.4), (5.6, 13.7))


def house():
    s = Solid("boat_house", "The wheelhouse, open inside: walls with their windows cut, and the roof.")
    x0, x1, w, z0, z1 = HOUSE
    sill, head = 18.0, 27.0
    wall = CREAM
    # Side walls: under the window, over it, and the posts between.
    for side in (-1, 1):
        y = side * (w - 0.6)
        s.box(((x0 + x1) / 2, y, (z0 + sill) / 2), (x1 - x0 - 2.4, 1.2, sill - z0), wall)
        s.box(((x0 + x1) / 2, y, (head + z1) / 2), (x1 - x0 - 2.4, 1.2, z1 - head), wall)
        for x, wide in ((x0 + 4.1, 5.8), (22.5, 2.0), (x1 - 1.6, 0.8)):
            s.box((x, y, (sill + head) / 2), (wide, 1.2, head - sill), wall)
    # The front, its glass leaning ahead over the foredeck.
    s.box((x1 - 0.6, 0, (z0 + sill) / 2), (1.2, 2 * w - 2.4, sill - z0), wall)
    s.box((x1 - 0.6, 0, (head + z1) / 2), (1.2, 2 * w - 2.4, z1 - head), wall)
    for y in (-w + 1.7, -5, 5, w - 1.7):
        s.box((x1 - 0.6, y, (sill + head) / 2), (1.2, 1.2, head - sill), wall)
    # The aft wall, with the door 10 wide and 17 high.
    for side in (-1, 1):
        s.box((x0 + 0.6, side * (w + 3.8) / 2, (z0 + z1) / 2), (1.2, w - 6.2, z1 - z0), wall)
        # Her four corners, rounded.
        for x, out in ((x0, 1), (x1, -1)):
            turn = [(x + out * 1.2, w), (x + out * 0.35, w - 0.35), (x, w - 1.2)]
            s.loft([[(p, side * q, z) for p, q in turn] for z in (z0, z1)], wall, (False, False), closed=False)
    s.box((x0 + 0.6, 0, (z0 + 17 + z1) / 2), (1.2, 10, z1 - z0 - 17), wall)

    def nook(put, t, z, along, up, key=wall, cut=1.15):
        """A corner of a window, filled so that it is not square."""
        spots = [(t, z), (t + along * cut, z), (t, z + up * cut)]
        for deep in (0.0, 1.2):
            s.flat(*(put(*spot, deep) for spot in spots), key)
        s.loft([[put(*spot, deep) for deep in (0.0, 1.2)] for spot in spots[1:]], key, (False, False), closed=False)

    for z, up in ((sill, 1), (head, -1)):
        for low, high in SIDE_WINDOWS:
            for t, along in ((low, 1), (high, -1)):
                for side in (-1, 1):
                    nook(lambda t, z, deep: (t, side * (w - deep), z), t, z, along, up)
        for low, high in FRONT_WINDOWS:
            for t, along in ((low, 1), (high, -1)):
                nook(lambda t, z, deep: (x1 - deep, t, z), t, z, along, up)
    return s


def house_2():
    s = Solid("boat_house_2", "The wheelhouse's floor, roof and door frame, the brow over its front windows, a rail to hold along each side, and the ladder to the roof.")
    x0, x1, w, z0, _ = HOUSE
    s.box(((x0 + x1) / 2, 0, z0 + 0.1), (x1 - x0 - 2.4, 2 * w - 2.4, 0.4), IRON)
    rim = eased_rect(22.5, 19, 3.6)
    s.loft([[(23 + x, y, z) for x, y in inset(rim, off)] for off, z in ((0.7, 31.1), (0, 31.7), (0, 32.9))], CREAM_DARK)
    plate(s, [(42, 27.7), (42, 29.6), (44.4, 28.3), (44.4, 27.6)], -14.4, 14.4, CREAM_DARK, cut=0.3)
    # The frame of its door.
    s.box((x0 - 0.2, 0, z0 + 17.5), (1.0, 11.4, 1.0), STEEL_DARK)
    for side in (-1, 1):
        s.box((x0 - 0.2, side * 5.3, z0 + 8.8), (1.0, 0.9, 17.6), STEEL_DARK)
        y = side * 17.0
        pipe(s, bent([(13.5, side * 15.9, 16.2), (13.5, y, 16.2), (39.5, y, 16.2), (39.5, side * 15.9, 16.2)], 0.8), 0.38, STEEL_LIGHT)
        pipe(s, [(26.5, side * 15.9, 16.2), (26.5, y, 16.2)], 0.3, STEEL_LIGHT, sides=4)
    # The rungs up the wheelhouse's aft wall to its roof.
    for k in range(6):
        s.box((2.6, 11.5, 13 + k * 3.6), (0.9, 5, 0.8), STEEL_LIGHT)
    for y in (9, 14):
        pipe(s, bent([(2.6, y, 10), (2.6, y, 36.5), (5.4, y, 36.5), (5.4, y, 33)], 1.1), 0.45, STEEL_LIGHT, sides=4, ends=(None, False))
    return s


def desks():
    s = Solid("boat_desks", "What stands in the wheelhouse: the helm's desk, the chart table with its chart, and a seat.")
    # The helm: a desk, a sloped panel and two screens; then the chart table and a seat.
    s.box((38.8, 0, 9.7), (4.0, 20.8, 1.4), BLACK)
    s.box((38.4, 0, 14.1), (4.8, 21.7, 7.4), IRON)
    for y in (-7.2, 0, 7.2):
        raised(s, (36, y + 3.2, 11.2), (36, y - 3.2, 11.2), (36, y - 3.2, 16.8), (36, y + 3.2, 16.8), 0.3, 0.3, STEEL_DARK)
    plate(s, [(35.4, 17.2), (41, 17.2), (41, 20.2), (40.2, 20.2), (35.4, 18.0)], -11, 11, STEEL_DARK, cut=0.3)
    slope = lambda x, y, up=0.0: (x - up * 0.42, y, 18.0 + (x - 35.4) * 2.2 / 4.8 + up * 0.91)
    for y in (-7.4, 7.4):
        raised(s, slope(39.7, y - 3.1), slope(35.9, y - 3.1), slope(35.9, y + 3.1), slope(39.7, y + 3.1), 0.3, 0.2, IRON)
        s.quad(slope(36.2, y - 2.6, 0.36), slope(36.2, y + 2.6, 0.36), slope(39.4, y + 2.6, 0.36), slope(39.4, y - 2.6, 0.36), lit(("6", (0, 12))))
    # Between them the compass under its dome and the throttles.
    with s.at(38.6, 0, 19.3, ry=-24):
        s.lathe([(-0.2, 1.5, 1.5), (0.5, 1.4, 1.4), (1.0, 0.8, 0.8)], 8, lambda span, _side: GLASS_LIGHT if span else BLACK, axis="z", ends=(False, GLASS_LIGHT))
    for y, back in ((3.0, 0.5), (3.8, 0.0)):
        s.tube([slope(37.4, y), slope(36.9 - back, y, 1.4)], 0.2, 4, STEEL_LIGHT, ends=(False, None))
        s.gem(slope(36.9 - back, y, 1.6), 0.4, RED)
    # The chart table: a slab on a chest of three drawers.
    s.box((9.5, -12.2, 11.8), (7.4, 4.5, 5.6), WOOD)
    eased(s, (9.5, -12, 15.3), (8, 5, 1.4), WOOD, top=("c", (-10, 0)), cut=0.3)
    for z in (10.9, 12.4, 13.9):
        raised(s, (12.9, -9.95, z - 0.6), (6.1, -9.95, z - 0.6), (6.1, -9.95, z + 0.6), (12.9, -9.95, z + 0.6), 0.2, 0.15, ("c", (-10, -6)))
    # The chart on it: a pale sheet, the sea in three blues from the shallows to the deep.
    s.box((9.5, -12, 16.1), (7, 4, 0.3), "8")
    # Each a little higher than the last, where one lies over another.
    for k, ((x, y, wide, long), key) in enumerate((((9.6, -11.1, 4.4, 1.5), "6"), ((8.6, -12.2, 3.6, 1.1), "5"), ((10.4, -13.1, 3.8, 1.0), ("5", (18, -16))))):
        s.box((x, y, 16.3), (wide, long, 0.25 + 0.08 * k), key)
    s.tube([(6.0, -14.1, 16.55), (13.0, -14.1, 16.55)], 0.55, 6, ("8", (0, -6)))
    # The seat: a chest with a cushion on it, and another for the back.
    cloth = ("h", (40, -8))
    s.box((9.5, 12.8, 9.9), (8.6, 3.8, 1.8), IRON)
    eased(s, (9.5, 12.5, 11.9), (9, 4.2, 2.2), cloth, cut=0.6)
    eased(s, (9.5, 14.2, 14.7), (9, 1.1, 3.8), cloth, cut=0.4)
    return s


def glass():
    s = Solid("boat_glass", "The wheelhouse's panes. Draw them only while the eye is outside: the engine has no clear glass.")
    x0, x1, w, _, _ = HOUSE
    for side in (-1, 1):
        y = side * (w - 0.3)
        for a, b in ((x0 + 7, 21.5), (23.5, x1 - 2)):
            third = a + (b - a) * 0.62
            s.quad((a, y, 18), (third, y, 18), (third + 3, y, 27), (a, y, 27), GLASS)
            s.quad((third, y, 18), (b, y, 18), (b, y, 27), (third + 3, y, 27), GLASS_LIGHT)
    for a, b in ((-13.7, -5.6), (-4.4, 4.4), (5.6, 13.7)):
        third = a + (b - a) * 0.55
        s.quad((x1 - 0.3, a, 18), (x1 - 0.3, third, 18), (x1 - 0.3, third + 2, 27), (x1 - 0.3, a, 27), GLASS)
        s.quad((x1 - 0.3, third, 18), (x1 - 0.3, b, 18), (x1 - 0.3, b, 27), (x1 - 0.3, third + 2, 27), GLASS_LIGHT)
    return s


def rails():
    s = Solid("boat_rails", "The TENDER's rails: round the bow and along the stern.")
    r = 0.55
    for side in (-1, 1):
        # A hand inboard of the rail's cap all the way round, as the hull curves.
        way = [(44, 23.2, 24), (50, 20.7, 25.4), (58, 16.8, 27), (64, 13.0, 28.3), (69, 8.9, 29.4), (73, 4.6, 30.2), (75, 0, 30.6)]
        foot = (44, side * 22.4, 17.4)
        s.tube(bent([foot, (44, side * 23.2, 24), *[(x, side * y, z) for x, y, z in way[1:]]], 1.2)[:3] + [(x, side * y, z) for x, y, z in way[1:]], r, 5, STEEL_LIGHT, ends=(False, False))
        for x, y, low, high in ((58, 16.8, 20, 27), (69, 8.9, 22.2, 29.4)):
            pipe(s, [(x, side * y, low), (x, side * y, high)], 0.5, STEEL_LIGHT)
    pipe(s, [(75, 0, 24), (75, 0, 30.6)], r, STEEL_LIGHT)
    # The stern's rail, either side of the opening.
    for side in (-1, 1):
        path = [(-95.2, side * 7, 9), (-95.2, side * 7, 19), (-95.2, side * 22.6, 19), (-95.2, side * 22.6, 14)]
        pipe(s, bent(path, 1.6), r, STEEL_LIGHT)
        pipe(s, [(-95.2, side * 14.8, 14), (-95.2, side * 14.8, 19)], 0.45, STEEL_LIGHT, sides=4)
    return s


# Where her ladders are cut in two: what is under it is seen through the water alone, as
# her keel is, or it would be drawn over a sub that floats before it.
WATERLINE = -1


def ladder(top):
    s = Solid("boat_ladder_top", "What of the TENDER's stern ladder is out of the water, hung on her platform.") if top else Solid("boat_ladder", "The ladder at the TENDER's stern, what of it is in the water. It is a solid of its own so that a swimmer under the water sees it.")
    for side in (-1, 1):
        over = [(-106, side * 3.6, 2), (-106, side * 3.6, 9), (-108.6, side * 3.6, 9), (-108.6, side * 3.6, WATERLINE)]
        s.tube(bent(over, 1.2) if top else [over[-1], (-108.6, side * 3.6, -20)], 0.7, 5, HAZARD, ends=(False, False) if top else (False, None))
    for z in (-14 + k * 3.8 for k in range(-1, 5)):
        if (z > WATERLINE) == top:
            rung(s, (-108.6, 0, z), (1.2, 7.2, 0.9), STEEL_LIGHT)
    return s


def rope(top):
    s = Solid("boat_rope_top", "What of a ladder of rope is out of the water, over the TENDER's side at +y from her bulwark. The other side's is this one turned half round.") if top else Solid("boat_rope", "A ladder of rope at the TENDER's side at +y, where one climbs aboard: what of it is in the water. The other side's is this one turned half round.")
    for off in (-3.6, 3.6):
        over = [(off, 24.4, 12.4), (off, 24.4, 14.9), (off, 26.8, 14.9), (off, 27.7, 4.2), (off, 27.7, WATERLINE)]
        s.tube((bent(over[:4], 0.9) + over[4:])[::-1] if top else [over[-1], (off, 27.7, -19)], 0.6, 5, HAZARD, ends=(False, None))
    for z in (-17.6 + k * 3.8 for k in range(8)):
        if (z > WATERLINE) == top:
            rung(s, (0, 27.7, z), (8.6, 1.2, 1.0), CREAM, axis="x", bottom=STEEL_LIGHT)
    return s


def gear():
    s = Solid("boat_gear", "What is fixed to the TENDER's roof and foredeck: mast, lamps, panels, hatch and winch.")
    # The mast on the roof, with a yard, two lamps and an aerial.
    plate(s, [(10, 34), (17, 34), (14.4, 50), (12.4, 50)], -1.3, 1.3, STEEL_DARK, cut=0.5)
    rung(s, (13.4, 0, 45), (1.2, 16, 1.0), STEEL)
    s.tube([(13.4, 6.5, 45), (13.4, 6.6, 48), (13.4, 7, 61)], [0.6, 0.4, 0.18], 5, STEEL_LIGHT)
    s.ball((13.4, -7.4, 46.4), 1.3, RED, sides=6, levels=2)
    s.ball((13.4, 0, 51.4), 1.5, LAMP, sides=6, levels=2)
    for y in (-13, 13):
        with s.at(41.5, y, 36.6):
            s.lathe([(-2, 1.1, 1.1), (-1.4, 1.7, 1.7), (1.6, 2.2, 2.2), (2.4, 2.5, 2.5)], 8, lambda span, _side: IRON if span > 1 else STEEL_DARK, ends=(None, LAMP))
            s.box((0, 0, -2.3), (1.4, 1.6, 1.4), IRON)
    # Panels that drink the sun, each of six plates in a frame, and a vent.
    for x in (24.5, 33.5):
        s.box((x, 0, 35.2), (7.6, 19, 0.8), IRON)
        for i in (-1, 1):
            for j in (-1, 0, 1):
                a, b, c, e = x + i * 1.8 - 1.5, x + i * 1.8 + 1.5, j * 6.1 - 2.75, j * 6.1 + 2.75
                s.quad((a, c, 35.7), (b, c, 35.7), (b, e, 35.7), (a, e, 35.7), ("5", (60, -20)))
    s.lathe([(34.2, 1.5, 1.5, 8, 11), (36.2, 1.3, 1.3, 8, 11), (36.2, 2.0, 2.0, 8, 11), (37.4, 2.0, 2.0, 8, 11), (38.2, 1.1, 1.1, 8, 11)], 8, CREAM_DARK, axis="z", ends=(False, None))
    return s


def gear_2():
    s = Solid("boat_gear_2", "What is fixed to the TENDER's foredeck: the hatch and the winch.")
    s.lathe([(15, 5.4, 5.4, 53, 0), (16.0, 5.4, 5.4, 53, 0), (16.6, 4.7, 4.7, 53, 0)], 12, STEEL, axis="z", ends=(False, STEEL_LIGHT))
    s.tube(bent([(50.4, 0, 16.5), (50.4, 0, 17.4), (55.6, 0, 17.4), (55.6, 0, 16.5)], 0.5), 0.4, 4, HAZARD, ends=(False, False), phase=TAU / 8)
    for y in (-4.6, 4.6):
        s.box((49.4, y * 0.6, 16.1), (1.6, 1.4, 0.9), IRON)
    with s.at(64.5, 0, 17.2):
        s.lathe([(-3.4, 2.6, 2.6), (-2.8, 2.6, 2.6), (-2.6, 1.6, 1.6), (2.6, 1.6, 1.6), (2.8, 2.6, 2.6), (3.4, 2.6, 2.6)], 8, lambda span, side: (CREAM if side % 2 else CREAM_DARK) if span == 2 else IRON, axis="y")
    # What it stands on, and the motor that turns it.
    s.box((64.5, 0, 15.4), (3.4, 4.6, 1.0), STEEL_DARK)
    return s


def stores():
    s = Solid("boat_stores", "What lies on the TENDER's aft deck: bollards, crates and the lines round where drops land.")
    for x, y, z in ((-90, 21, 9), (-90, -21, 9), (47, 17, 15), (47, -17, 15)):
        s.lathe([(z, 1.3, 1.3, x, y), (z + 2.4, 1.2, 1.2, x, y), (z + 2.7, 1.9, 1.9, x, y), (z + 3.6, 1.5, 1.5, x, y)], 7, BLACK, axis="z", ends=(False, None))
    # A crate under its strap, its lid apart from it.
    teal = lambda light: ("i", (40, light))
    s.box((-58, 18.5, 12.0), (9.6, 7.6, 6.0), teal(-10))
    eased(s, (-58, 18.5, 15.2), (10, 8, 1.6), teal(-8), top=teal(0), cut=0.4)
    s.soft_box((-58, 18.5, 12.85), (2, 8.4, 7.7), IRON, cut=0.5)
    # And one of boards, a batten at each corner that is seen and three planks for a lid.
    s.box((-49, 20, 11.3), (5.5, 5.5, 4.6), ("b", (-10, -12)))
    for x, y in ((-51.6, 17.4), (-46.4, 17.4), (-46.4, 22.6)):
        s.box((x, y, 11.3), (1.0, 1.0, 4.6), WOOD)
    for y in (18, 20, 22):
        s.box((-49, y, 13.8), (6, 1.8, 0.5), ("c", (-10, 0)))
    s.box((-49, 17.2, 11.3), (4.2, 0.4, 1.3), WOOD)
    # Lines painted on the aft deck where drops are landed.
    for a, b in (((-56, -9), (-20, -9)), ((-56, 9), (-20, 9))):
        s.box(((a[0] + b[0]) / 2, a[1], 9.1), (36, 1.2, 0.3), HAZARD)
    # Where one stands by the PIKE that hangs over the starboard side, and boards her.
    s.box((-80, 21.8, 9.1), (13, 2.0, 0.3), HAZARD)
    for x in (-56, -20):
        s.box((x, 0, 9.1), (1.2, 19.2, 0.3), HAZARD)
    return s


def stores_2():
    s = Solid("boat_stores_2", "The air bottles against the TENDER's port bulwark, and their rack.")
    for k in range(4):
        x = -26 - k * 4.4
        key = ORANGE if k % 2 else HAZARD
        s.lathe([(9, 1.8, 1.8, x, -21), (16.8, 1.8, 1.8, x, -21), (18.2, 1.1, 1.1, x, -21), (18.5, 0.7, 0.7, x, -21), (19.4, 0.7, 0.7, x, -21)], 7, lambda span, _side: STEEL_LIGHT if span == 3 else key, axis="z", ends=(False, None))
        s.box((x, -20.7, 19.6), (0.6, 1.8, 0.8), IRON)
    # The rack: two bars before the bottles and one behind, held by three.
    for z in (11.6, 15.2):
        s.box((-32.6, -18.95, z), (18.6, 0.5, 0.9), IRON)
    s.box((-32.6, -23.05, 15.2), (18.6, 0.5, 0.9), IRON)
    for x in (-23.6, -32.6, -41.6):
        s.box((x, -21, 15.2), (0.6, 4.2, 0.6), IRON)
        s.box((x, -18.95, 12.2), (0.7, 0.7, 6.4), IRON)
    return s


def ring():
    s = Solid("life_ring", "A life ring, flat to y: two hang on the wheelhouse, at (7.5, 16.8, 22.5) and (7.5, -16.8, 22.5).")
    # Flatter than it is round, as the cork was, in eight bands; and its line.
    spots = [TAU * k / 16 for k in range(17)]
    shape = [(-0.75, -0.3), (-0.75, 0.3), (0.05, 0.75), (0.75, 0.25), (0.75, -0.25), (0.05, -0.75)]
    rings = [[((2.7 + p) * math.cos(a), q, (2.7 + p) * math.sin(a)) for p, q in shape] for a in spots]
    s.loft(rings, lambda span, _side: RED if span // 2 % 2 else CREAM, (False, False))
    return s


def screw():
    s = Solid("boat_screw", "The TENDER's screw, which the game spins about x, at (-90, 0, -8).")
    s.lathe([(-2.4, 0, 0), (-1.8, 0.8, 0.8), (-0.8, 1.2, 1.2), (1.6, 1.2, 1.2)], 8, RUST_LIGHT, ends=(None, None))
    for blade in range(4):
        with s.at(rx=90 * blade):
            # Broad and round, and twisted less toward its tip.
            rows = [((0.6, -0.4, 1), (-0.8, 0.6, 1)), ((1.3, -1.6, 3.0), (-1.3, 1.5, 2.8)), ((1.3, -2.0, 4.8), (-1.3, 1.9, 4.5)), ((0.7, -1.2, 5.75), (-0.8, 1.0, 5.55))]
            for near, far in zip(rows, rows[1:]):
                s.quad(near[0], near[1], far[1], far[0], RUST_LIGHT)
    return s


def radar():
    s = Solid("boat_radar", "The mast's radar bar, which the game turns about z, at (13.4, 0, 53.5).")
    plate(s, [(-0.8, -0.1), (0.8, -0.1), (0.8, 0.8), (0.3, 1.7), (-0.3, 1.7), (-0.8, 0.8)], -6.5, 6.5, CREAM, cut=0.25)
    s.lathe([(-1.4, 0.8, 0.8), (-0.5, 0.8, 0.8), (0.0, 0.5, 0.5)], 6, IRON, axis="z", ends=(None, False))
    return s


def wheel():
    s = Solid("boat_wheel", "The helm's wheel, which the game turns about x, at (35, 0, 19).")
    spots = [TAU * k / 12 for k in range(13)]
    shape = [(0.4, 0.0), (0.0, 0.4), (-0.4, 0.0), (0.0, -0.4)]
    s.loft([[(q, (2.6 + p) * math.cos(a), (2.6 + p) * math.sin(a)) for p, q in shape] for a in spots], BLACK, (False, False))
    for k in range(3):
        with s.at(rx=60 * k):
            s.box((0, 0, 0), (0.4, 0.6, 5), STEEL)
    s.lathe([(-0.45, 0.5, 0.5), (-0.3, 0.8, 0.8), (0.4, 0.8, 0.8)], 6, STEEL_DARK)
    return s


def sheave(s, half_wide, radius):
    """A wheel with a groove for a line, its axle along y."""
    r, w = radius, half_wide
    s.lathe([(-w, r, r), (-w * 0.5, r, r), (0, r * 0.72, r * 0.72), (w * 0.5, r, r), (w, r, r)], 8, lambda span, _side: STEEL if span in (1, 2) else IRON, axis="y")


def crane():
    s = Solid("boat_crane", "The aft deck's crane, its foot on the deck, its arm along +x: the game turns it about z.")
    s.lathe([(0, 3.0, 3.0), (1.2, 3.0, 3.0), (1.6, 2.7, 2.7), (2, 1.9, 1.9), (17, 1.6, 1.6)], 8, HAZARD, axis="z", ends=(False, None))
    plate(s, cut_rect(2.3, 2.3, 0.6), 8.0, 11.0, IRON, axis="z", cut=0.4)
    plate(s, [(-4, 16), (1, 15.4), (30, 25.4), (30, 27.2), (-4, 19)], -1.4, 1.4, HAZARD, cut=0.4)
    eased(s, (-4.5, 0, 17), (4, 5, 4.6), IRON, cut=0.6)
    eased(s, (-4.5, 0, 19.5), (4.4, 1.4, 0.7), HAZARD, cut=0.2, foot=False)
    # The ram that lifts it: a barrel and a bright rod.
    s.tube([(2.0, 0, 9.6), (9, 0, 15.7)], 1.0, 8, STEEL_DARK)
    s.tube([(8.6, 0, 15.3), (14, 0, 20)], 0.6, 6, STEEL_LIGHT, ends=(False, False))
    with s.at(29.5, 0, 25.6):
        sheave(s, 1.8, 1.7)
    return s


def davit():
    s = Solid("boat_davit", "The davit that a PIKE hangs from, its foot on the aft deck, its arm along +x to a sheave 28 out and 33 up, with a lamp on its head: the game turns it over the starboard side.")
    s.lathe([(0, 3.0, 3.0), (1.2, 3.0, 3.0), (1.6, 2.6, 2.6), (24, 2.2, 2.2)], 8, HAZARD, axis="z", ends=(False, HAZARD))
    eased(s, (0, 0, 7), (6, 6, 6), IRON, top=STEEL_DARK, cut=0.5, round=0.8)
    # The drum its line is wound on.
    with s.at(3.0, 0, 7):
        s.lathe([(-1.9, 1.5, 1.5), (-1.5, 1.5, 1.5), (-1.4, 1.0, 1.0), (1.4, 1.0, 1.0), (1.5, 1.5, 1.5), (1.9, 1.5, 1.5)], 7, lambda span, _side: CREAM_DARK if span == 2 else STEEL, axis="y", ends=(None, None))
    s.soft_box((0, 0, 22), (5.4, 5.4, 3.4), STEEL_DARK, cut=0.7, axis="z")
    # The arm and the brace under it. Nothing of it reaches over the deck behind the
    # column: the eye of one who stands amidships is there.
    plate(s, [(-2.4, 19.6), (0, 19.6), (28, 32.0), (28, 34.0), (-1, 25.4), (-2.4, 24.6)], -1.5, 1.5, HAZARD, cut=0.4)
    s.tube([(2.2, 0, 11), (8.6, 0, 18.5)], 1.1, 8, STEEL_DARK)
    s.tube([(8.2, 0, 18.0), (15, 0, 26)], 0.65, 6, STEEL_LIGHT, ends=(False, False))
    with s.at(27.6, 0, 32.6):
        sheave(s, 2.0, 2.0)
    # Its lamp, over the deck and what hangs there.
    s.tube([(0, 0, 21), (0, 0, 33)], 0.55, 6, STEEL, ends=(False, None))
    s.ball((0, 0, 35), 1.7, LAMP, sides=6, levels=2)
    return s


def hook():
    s = Solid("boat_hook", "A crane's hook, its origin where the line holds it.")
    plate(s, [(-0.55, -0.3), (0.55, -0.3), (1, -0.9), (1, -2.3), (0.5, -2.9), (-0.5, -2.9), (-1, -2.3), (-1, -0.9)], -0.8, 0.8, HAZARD, cut=0.25)
    s.tube([(0, 0, -2.6), (0, 0, -4.0), (0.35, 0, -5.1), (1.3, 0, -5.75), (2.2, 0, -5.4), (2.6, 0, -4.6)], [0.5, 0.55, 0.6, 0.55, 0.35, 0.12], 6, STEEL)
    return s


SOLIDS = [hull(), hull_2(), keel(), *paints("boat_paint", "The TENDER's painted sides and roof.", paint), house(), house_2(), desks(), glass(), rails(), ladder(False), ladder(True), rope(False), rope(True), gear(), gear_2(), stores(), stores_2(), ring(), screw(), radar(), wheel(), crane(), davit(), hook()]
