"""The MARLIN, the armed fishing boat: in `assets/marlin.mesh`.

Her frame has its origin amidships on the waterline, the bow at +x and the
starboard side at +y: 122 long and 34 wide. `src/marlin.rs` has the places a
figure walks and where each gun stands: change both together.
"""

import math

from art_boat import bent, eased, eased_rect, inboard, inset, pipe, plate, raised, rung, sheave, side_at, skin
from colors import *
from mesh import Solid, TAU, cut_rect

# (x, half her beam, the keel, the rail's top, the deck)
STATIONS = [
    (-58, 15.6, -7, 11.6, 7),
    (-44, 16.6, -8.2, 11.65, 7),
    (-30, 17.0, -9, 11.8, 7),
    (-9, 17.1, -9.7, 12.1, 7),
    (12, 17.0, -10, 12.7, 7),
    (24, 16.4, -10, 13.5, 7),
    (34, 15.3, -10, 14.6, 7),
    (34, 15.3, -10, 14.6, 11),
    (41, 13.4, -9.5, 15.9, 11),
    (48, 10.8, -8.5, 17.4, 11),
    (53, 8.3, -7, 18.55, 11),
    (58, 5.5, -4.7, 19.75, 11),
    (62, 3.0, -1.2, 20.8, 11),
    (64.4, 1.3, 1.9, 21.45, 11),
    (65, 0, 3, 21.6, 11),
]
# Ahead of this her sides are hollow, and have a corner more.
FLARES = 34


def half(x, b, keel, top, _deck):
    """Her side at a station, from the rail down, as the TENDER's `half` gives it."""
    t = max(0.0, min(1.0, (x - 18) / 36))
    flare = 1.0 - 0.14 * t * t * (3 - 2 * t)
    rise = max(0.0, (x - 58) / 7)
    low, water = 2.6 + 4.4 * rise, -1.0 + 4.5 * rise ** 4
    low += (top - low) * 0.35
    y = b * 0.98 * flare
    hollow = 0.014 * min(1.0, max(0.0, (x - FLARES) / 12)) * b
    return [
        (b, top),
        ((b + y) / 2 - hollow, (top + low) / 2),
        (y, low),
        (b * 0.94 * flare * flare, water),
        (b * 0.84 * flare * flare, water + (keel - water) * 0.42),
        (b * 0.58 * flare * flare, water + (keel - water) * 0.72),
        (0, keel),
    ]


def outer(x, z):
    return side_at(STATIONS, half, x, z)


def hull():
    s = Solid("marlin_hull", "The MARLIN's hull but her painted sides: decks, bulwarks and transom.")
    skin(s, STATIONS, half, (2, 3), CREAM)
    inboard(s, STATIONS, 1.6, STEEL_DARK)
    x, b, _, top, deck = STATIONS[0]
    rail, _, low, water, *_ = half(*STATIONS[0])
    s.fan([(x, -y, z) for y, z in (water, low, rail)] + [(x, y, z) for y, z in (rail, low, water)], CREAM)
    # A hair inside the transom, so that the two do not lie in one plane.
    eased(s, (x + 0.95, 0, (deck + top + 0.45) / 2), (1.8, 2 * b - 3.2, top + 0.45 - deck), CREAM_DARK, top=STEEL, foot=False)
    return s


def hull_2():
    s = Solid("marlin_hull_2", "What is fixed to the MARLIN's hull: the rubber along her sides, the stays of her bulwarks, mats, and the hatch over the ball.")
    way = [(-58, 4.4), (-44, 4.5), (-30, 4.6), (-9, 4.9), (12, 5.2), (24, 5.7), (34, 6.4), (41, 7.3), (48, 8.4), (59, 10.6)]
    for side in (-1, 1):
        # Clear of the foot of her paint, as it always was.
        s.tube([(x, side * (side_at(STATIONS, half, x, z, rows=(0, 1, 2, 3)) + 0.4), z) for x, z in way], [0.8] * 9 + [0.45], 4, RUBBER, phase=TAU / 8)
        for x in (-32, 10, 21):
            b = side_at(STATIONS, half, x, 11.5, rows=(0, 2)) - 1.5
            s.loft([[(x - 0.6, side * p, z), (x + 0.6, side * p, z)] for p, z in ((b, 11.5), (b - 1.1, 7))], CREAM_DARK, (False, False), closed=False)
            for at in (x - 0.6, x + 0.6):
                s.flat((at, side * b, 11.5), (at, side * (b - 1.1), 7), (at, side * b, 7), CREAM_DARK)
    # Mats where the crew stands to a gun.
    s.box((38.5, 0, 11.1), (7, 13, 0.3), BLACK)
    s.box((-38.5, 0, 7.1), (6, 11, 0.3), BLACK)
    # The hatch over the ball: a low coaming, a lid with a port in it and a wheel.
    s.lathe([(7.0, 7.4, 7.4, -24, 0), (7.7, 7.1, 7.1, -24, 0), (7.7, 5.9, 5.9, -24, 0)], 14, lambda span, side: (HAZARD if side % 2 else BLACK) if span else STEEL_DARK, axis="z", ends=(False, False))
    s.lathe([(7.5, 5.9, 5.9, -24, 0), (7.9, 5.3, 5.3, -24, 0)], 14, STEEL, axis="z", ends=(False, CREAM_DARK))
    s.lathe([(7.9, 2.3, 2.3, -24, 0), (8.15, 2.1, 2.1, -24, 0)], 10, IRON, axis="z", ends=(False, GLASS_LIGHT))
    for x in (-28.0, -20.0):
        s.tube([(x, -1.7, 7.8), (x, -1.3, 8.3), (x, 1.3, 8.3), (x, 1.7, 7.8)], 0.3, 4, HAZARD, ends=(False, False), phase=TAU / 8)
    return s


def keel():
    s = Solid("marlin_keel", "The MARLIN's hull under the water, her two screws' shafts and her rudders.")
    skin(s, STATIONS, half, (3, 4), shifted(OXIDE, 0, 5))
    skin(s, STATIONS, half, (4, 5, 6), OXIDE)
    wet, x = half(*STATIONS[0])[3:], STATIONS[0][0]
    s.fan([(x, -y, z) for y, z in wet] + [(x, y, z) for y, z in reversed(wet[:-1])], OXIDE)
    for side in (-1, 1):
        s.tube([(-38, side * 7, -7.4), (-55, side * 7, -9.6)], 0.8, 6, STEEL_DARK, ends=(False, None))
        # The strut that holds its end, and the rudder behind the screw.
        s.prism([(-52.4, -6), (-50.0, -6), (-51.0, -9.2), (-52.6, -9.2)], side * 7 - 0.35, side * 7 + 0.35, STEEL_DARK, ends=(None, None))
        rows = [[(-61, -4), (-57.4, -4)], [(-61.2, -9), (-57.5, -9)], [(-60.9, -12), (-58, -13)]]
        s.loft([[(a, side * 7, z), ((a + b) / 2 + 0.6, side * 7 - 0.55, (z + w) / 2), (b, side * 7, w), ((a + b) / 2 + 0.6, side * 7 + 0.55, (z + w) / 2)] for (a, z), (b, w) in rows], IRON)
    # The collar the ball comes out of: open below, dark within.
    s.lathe([(-5.8, 12.0, 12.0, -24, 0), (-7.6, 11.6, 11.6, -24, 0), (-10.3, 10.9, 10.9, -24, 0), (-10.8, 10.5, 10.5, -24, 0), (-10.8, 9.3, 9.3, -24, 0), (-7.6, 9.3, 9.3, -24, 0)], 16, lambda span, side: (HAZARD if side % 4 else IRON) if span == 3 else (STEEL_DARK if span < 3 else BLACK), axis="z", ends=(False, BLACK))
    return s


def paint(name, note, color):
    s = Solid(name, note)
    aft, ahead = [at for at in STATIONS if at[0] <= FLARES], [at for at in STATIONS if at[0] >= FLARES]
    skin(s, aft, half, (0, 2), color("r"))
    skin(s, [at for at in ahead if at[0] <= 48], half, (0, 1, 2), color("q"))
    skin(s, [at for at in ahead if at[0] >= 48], half, (0, 1, 2), color("r"))

    # A bill along the bow: two pale slashes that run to her stem, each cut where the
    # hull bends under it.
    def slash(low, high):
        cuts = sorted({low[0][0], low[1][0], *(at[0] for at in STATIONS if low[0][0] < at[0] < low[1][0])})
        along = lambda line, x: line[0][1] + (line[1][1] - line[0][1]) * (x - line[0][0]) / (line[1][0] - line[0][0])
        for a, b in zip(cuts, cuts[1:]):
            for side in (-1, 1):
                at = lambda x, z: (x, side * (outer(x, z) + 0.36), z)
                last = high[1][0] if b == cuts[-1] else b
                s.quad(at(a, along(low, a)), at(b, along(low, b)), at(last, along(high, last)), at(a, along(high, a)), color("t"))

    slash(((12, 7.4), (34, 8.4)), ((12, 9.4), (34, 11.4)))
    slash(((34, 8.8), (50, 13.2)), ((34, 11.4), (50, 14.6)))
    slash(((-52, 8.2), (-37, 8.2)), ((-52, 9.8), (-34, 9.8)))
    # The roof over her helm.
    rim = eased_rect(15, 11.5, 3.2)
    s.loft([[(5 + x, y, z) for x, y in inset(rim, off)] for off, z in ((0.5, 28.0), (0, 28.4), (0, 29.1), (0.7, 29.6))], color("r"))
    eased(s, (5, 0, 29.8), (20, 13, 0.5), color("q"), cut=0.25, foot=False)
    return s


def top():
    s = Solid("marlin_top", "The MARLIN's helm under its roof: the console, and the seat with the pump in its back.")
    # The console, sloped to the helmsman, with two screens and the throttles.
    rings = [(7.0, 4.6, 5.8), (15.7, 4.26, 5.59), (16.2, 3.8, 5.15)]
    s.loft([[(13.4 + x, y, z) for x, y in cut_rect(a, b, 0.9)] for z, a, b in rings], CREAM, (False, CREAM_DARK))
    plate(s, [(8.2, 15.4), (13, 15.4), (13, 18.6), (11, 18.6), (8.2, 16.0)], -5.6, 5.6, IRON, cut=0.3)
    slope = lambda t, y, up=0.0: (8.2 + 2.8 * t - up * 0.68, y, 16.0 + 2.6 * t + up * 0.73)
    for y in (-3.0, 3.0):
        raised(s, slope(0.97, y - 2.4), slope(0.03, y - 2.4), slope(0.03, y + 2.4), slope(0.97, y + 2.4), 0.25, 0.2, STEEL_DARK)
        s.quad(slope(0.12, y - 2.0, 0.31), slope(0.12, y + 2.0, 0.31), slope(0.88, y + 2.0, 0.31), slope(0.88, y - 2.0, 0.31), lit(("6", (0, 12))))
    for y in (4.4, 5.2):
        s.tube([(8.3, y, 15.2), (6.8, y, 17.4)], 0.25, 5, STEEL, ends=(False, None))
        s.gem((6.8, y, 17.6), 0.6, RED)
    # A locker's door to each side of it, and one under the helmsman's knees.
    for side in (-1, 1):
        y = lambda z, side=side: side * (5.8 - (z - 7) * 0.024)
        spots = [(10.6, 8.2), (16.2, 8.2), (16.0, 14.4), (10.8, 14.4)]
        raised(s, *[(x, y(z), z) for x, z in (spots[::-1] if side > 0 else spots)], 0.25, 0.3, CREAM_DARK)
    raised(s, (8.86, 3.8, 8.2), (8.86, -3.8, 8.2), (9.1, -3.8, 14.2), (9.1, 3.8, 14.2), 0.25, 0.3, CREAM_DARK)
    # The seat one leans on, and in its back the pump and the tools.
    s.box((-4.6, 0, 9.6), (4.4, 9.6, 5.2), CREAM_DARK)
    eased(s, (-4.6, 0, 12.6), (4.8, 10, 0.9), RUBBER, cut=0.35, round=0.5)
    eased(s, (-3.4, 0, 14.2), (1.6, 9.6, 2.8), RUBBER, cut=0.5, round=0.4)
    raised(s, (-6.8, 4.3, 7.7), (-6.8, -4.3, 7.7), (-6.8, -4.3, 12.2), (-6.8, 4.3, 12.2), 0.5, 0.3, IRON)
    with s.at(-7.3, -2.2, 10.2):
        s.lathe([(0, 1.7, 1.7), (-0.9, 1.7, 1.7), (-1.3, 1.4, 1.4), (-1.3, 0.8, 0.8), (-1.7, 0.8, 0.8)], 10, lambda span, _side: HAZARD if span < 3 else STEEL_LIGHT, ends=(False, STEEL_LIGHT))
    s.box((-7.8, 2.4, 11.2), (0.7, 2.6, 1.6), RED)
    s.box((-7.8, 2.4, 9.0), (0.7, 2.6, 1.6), LAMP)
    return s


def top_2():
    s = Solid("marlin_top_2", "The posts of the roof over the MARLIN's helm, and its lamps, aerial and dome.")
    # The roof's posts, off the console and off the seat, so that one walks by.
    for y in (-5.0, 5.0):
        for a, b, r in (((16.6, 15.4), (17.0, 28.2), 0.62), ((9.6, 18.0), (8.0, 28.2), 0.5), ((-4.6, 12.6), (-6.4, 28.2), 0.62)):
            pipe(s, [(a[0], y, a[1]), (b[0], y * 1.5, b[1])], r, STEEL_LIGHT, sides=6)
    # On the roof: a lamp ahead, one astern, and a whip aerial.
    for x, turn in ((19.4, 0), (-9.0, 180)):
        for y in (-5, 5):
            with s.at(x, y, 31.0, rz=turn):
                s.lathe([(-1.8, 0.7, 0.7), (-1.2, 1.15, 1.15), (1.8, 1.45, 1.45)], 8, IRON, ends=(None, LAMP))
            s.box((x, y, 29.6), (1.0, 1.0, 1.0), IRON)
    s.tube([(-4, 8, 29.4), (-4.3, 8.1, 32), (-6, 8.4, 47)], [0.5, 0.28, 0.08], 5, STEEL_LIGHT)
    s.lathe([(29.6, 3.2, 3.2, 4, 0), (30.6, 3.1, 3.1, 4, 0), (31.8, 2.2, 2.2, 4, 0), (32.4, 0, 0, 4, 0)], 10, CREAM, axis="z", ends=(False, None))
    return s


def frame():
    s = Solid("marlin_frame", "The frame over the MARLIN's stern that the call's line runs over, to a sheave at (-64, 0, 31), and the winch's cheeks.")
    for side in (-1, 1):
        s.tube([(-52, side * 12.6, 7), (-54.6, side * 11.0, 20.5), (-55.9, side * 10.0, 25.6), (-58.2, side * 8.3, 28.9), (-62, side * 5.4, 33)], [1.3, 1.15, 1.1, 1.0, 0.9], 6, HAZARD, ends=(False, None))
        pipe(s, [(-45, side * 13.4, 7), (-55.3, side * 10.4, 23.6)], 0.65, STEEL, sides=5)
        s.box((-52, side * 12.6, 7.5), (4.4, 4.4, 1.2), IRON, taper=(0.8, 0.8))
        # The winch stands on two cheeks.
        plate(s, [(-50.4, 7), (-44.4, 7), (-46, 13.4), (-49, 13.4)], side * 4.0 - 0.5, side * 4.0 + 0.5, IRON, cut=0.2)
    s.tube([(-62, -6, 33), (-62, 6, 33)], 0.9, 6, HAZARD)
    with s.at(-63.6, 0, 31.4):
        sheave(s, 1.0, 2.1)
    s.ball((-62, 5.4, 35.2), 1.1, LAMP, sides=6, levels=2)
    s.ball((-62, -5.4, 35.2), 1.1, ("v", (0, 10)), sides=6, levels=2)
    # What the winch is worked by: two levers and a dial that is lit.
    eased(s, (-43.4, 0, 9.8), (1.6, 7, 5.6), STEEL_DARK, cut=0.3, foot=False)
    s.quad((-42.4, -2.0, 10.7), (-42.4, 2.0, 10.7), (-42.52, 2.0, 12.05), (-42.52, -2.0, 12.05), lit(("6", (0, 12))))
    for y in (-2.8, 2.8):
        s.tube([(-43.2, y, 12.2), (-41.6, y, 15.0)], 0.3, 5, STEEL, ends=(False, None))
        s.gem((-41.6, y, 15.2), 0.6, HAZARD)
    return s


def rails():
    s = Solid("marlin_rails", "The MARLIN's rails round the bow.")
    r = 0.45
    rail = [(36, 14.0, 21), (42, 12.35, 22.1), (48, 10.0, 23.4), (53, 7.7, 24.6), (57, 5.3, 25.6), (60.8, 2.4, 26.3), (62.6, 0, 26.6)]
    for side in (-1, 1):
        s.tube([(36, side * 14.0, 20), (36.4, side * 13.9, 20.9)] + [(x, side * y, z) for x, y, z in rail[1:]], r, 5, STEEL_LIGHT, ends=(False, False))
        for x, y, z in (rail[0], rail[2], rail[4]):
            pipe(s, [(x, side * y, z - 6), (x, side * y, z - (1.0 if x == 36 else 0))], r, STEEL_LIGHT)
    pipe(s, [(62.6, 0, 21), (62.6, 0, 26.6)], r, STEEL_LIGHT)
    return s


def rails_2():
    s = Solid("marlin_rails_2", "The rods in their holders along the MARLIN's sides.")
    for side in (-1, 1):
        # Rods in their holders along the bulwark, each with its reel, their tips bent out.
        for x in (-6, 0, 6):
            s.tube([(x + 0.1, side * 16.25, 11.5), (x - 0.7, side * 16.5, 14)], 0.7, 5, STEEL_DARK, ends=(False, None))
            s.tube([(x - 0.6, side * 16.4, 13.6), (x - 1.7, side * 17.0, 18), (x - 3.2, side * 17.9, 23), (x - 4.8, side * 19.1, 27.5), (x - 6.3, side * 20.5, 31)], [0.42, 0.34, 0.25, 0.16, 0.08], 4, BLACK, ends=(False, None))
            with s.at(x - 1.9, side * 16.9, 16.0, rx=90):
                s.lathe([(-0.7, 0.9, 0.9), (0.7, 0.9, 0.9)], 6, HAZARD, axis="x", ends=(IRON, IRON))
    return s


def gear():
    s = Solid("marlin_gear", "What is fixed to the MARLIN's decks: the box of chum, the rack of the depth charges, cleats and the harpoon's stand.")
    for side in (-1, 1):
        # A cleat on the rail's cap.
        s.box((26, side * 15.4, 14.1), (1.6, 0.8, 0.9), BLACK)
        s.tube([(23.9, side * 15.4, 14.9), (25.2, side * 15.4, 14.6), (26.8, side * 15.4, 14.6), (28.1, side * 15.4, 14.9)], [0.25, 0.42, 0.42, 0.25], 5, BLACK)
    # The harpoon gun's, on the foredeck: a foot, a post and a collar.
    s.lathe([(11, 3.6, 3.6, 44, 0), (12.2, 3.5, 3.5, 44, 0), (12.6, 3.0, 3.0, 44, 0), (13.4, 1.8, 1.8, 44, 0), (17.2, 1.55, 1.55, 44, 0), (17.4, 1.9, 1.9, 44, 0), (18.4, 1.8, 1.8, 44, 0)], 10, lambda span, _side: IRON if span > 3 else STEEL_DARK, axis="z", ends=(False, IRON))
    # To starboard aft the box of chum, its lid propped open on what is in it.
    rim, hole = [(-55, 10.1), (-43, 10.1), (-43, 14.7), (-55, 14.7)], [(-54.4, 10.7), (-43.6, 10.7), (-43.6, 14.1), (-54.4, 14.1)]
    s.loft([[(x, y, z) for x, y in ring] for ring, z in ((rim, 7), (rim, 11.9), (hole, 11.9), (hole, 11.0))], CREAM, (False, ("v", (-6, -14))))
    eased(s, (-49, 14.6, 13.6), (11.8, 0.8, 4.2), CREAM_DARK, cut=0.25)
    for x in (-53.0, -45.0):
        s.box((x, 14.9, 11.6), (1.4, 0.5, 1.2), STEEL)
    for x, y, z, a, b in ((-52.4, 12.0, 11.4, 1.6, 1.2), (-49.4, 12.8, 11.5, 1.7, 1.1), (-46, 11.8, 11.4, 1.6, 1.0), (-50.6, 11.5, 11.2, 1.1, 0.7), (-44.9, 13.2, 11.2, 1.0, 0.8)):
        s.gem((x, y, z), (a, b, 1.1), ("v", (4, -6)) if x < -46 else ("v", (4, -2)))
    # To port the rack the depth charges roll off by: two rails on three bars.
    for y in (-14.2, -10.2):
        s.prism([(-57, 7.9), (-39.6, 7.9), (-39, 8.5), (-39, 9.4), (-57, 9.4)], y - 0.4, y + 0.4, HAZARD)
    for x in (-41, -48, -55):
        s.box((x, -12.2, 7.6), (1.4, 5.4, 1.2), IRON)
    return s


def glass():
    s = Solid("marlin_glass", "The screen before the MARLIN's helm.")
    # Bent in five round the console, and a rim on top of it.
    foot = [(9.6, 6.0, 16.4), (13.6, 5.9, 16.4), (14.7, 4.6, 16.4)]
    head = [(9.0, 5.4, 19.7), (11.6, 5.3, 21.1), (12.5, 4.2, 21.45)]
    for side in (-1, 1):
        put = lambda p: (p[0], side * p[1], p[2])
        for k, key in enumerate((GLASS, GLASS_LIGHT)):
            s.quad(put(foot[k]), put(foot[k + 1]), put(head[k + 1]), put(head[k]), key)
    s.quad((14.7, -4.6, 16.4), (14.7, 4.6, 16.4), (12.5, 4.2, 21.45), (12.5, -4.2, 21.45), GLASS_LIGHT)
    s.tube([(x, -y, z) for x, y, z in head] + [(x, y, z) for x, y, z in head[::-1]], 0.2, 4, STEEL_LIGHT)
    return s


# As on the TENDER, what is under this is seen through the water alone.
WATERLINE = -1


def ladder(over):
    s = Solid("marlin_ladder_top", "What of the MARLIN's ladder is out of the water, over her side at +y. The other side's is this one turned half round.") if over else Solid("marlin_ladder", "The ladder over the MARLIN's side at +y: what of it is in the water.")
    for off in (-3.2, 3.2):
        path = [(off, 15.0, 10.4), (off, 15.0, 12.8), (off, 17.6, 12.8), (off, 18.4, 4.0), (off, 18.4, WATERLINE)]
        # From the waterline both ways, so that the two meet side to side.
        s.tube((bent(path[:4], 0.9) + path[4:])[::-1] if over else [path[-1], (off, 18.4, -15)], 0.55, 5, HAZARD, ends=(False, None))
    for z in (-13.4 + k * 3.8 for k in range(7)):
        if (z > WATERLINE) == over:
            rung(s, (0, 18.4, z), (7.4, 1.1, 0.9), CREAM, axis="x", bottom=STEEL_LIGHT)
    return s


def harpoon():
    s = Solid("marlin_harpoon", "The harpoon gun but its stand, its origin where it turns, at (44, 0, 20.4), its muzzle 13 ahead. A hand holds a grip at (-7.4, 2.2, -0.4) and at (-7.4, -2.2, -0.4).")
    # The yoke, the breech and the barrel, open along its top.
    for side in (-1, 1):
        plate(s, [(-1.6, -2.0), (1.6, -2.0), (1.1, 1.0), (0.5, 1.5), (-0.5, 1.5), (-1.1, 1.0)], side * 2.0 - 0.35, side * 2.0 + 0.35, IRON, cut=0.15)
    eased(s, (-2.4, 0, 0.2), (6.4, 3.0, 3.0), STEEL_DARK, top=STEEL, cut=0.5)
    s.lathe([(0.4, 1.7, 1.7), (1.4, 1.7, 1.7), (1.8, 1.45, 1.45), (9.4, 1.2, 1.2), (9.6, 1.6, 1.6), (12.0, 1.6, 1.6), (12.4, 1.3, 1.3)], 8, lambda span, _side: STEEL_DARK if span in (0, 1) else STEEL, ends=(False, BLACK))
    s.box((5.2, 0, 1.6), (8.2, 0.7, 0.5), HAZARD)
    # The drum of line under the barrel, in its bracket.
    with s.at(4.6, 0, -2.2):
        s.lathe([(-1.9, 1.9, 1.9), (-1.5, 1.9, 1.9), (-1.4, 1.35, 1.35), (1.4, 1.35, 1.35), (1.5, 1.9, 1.9), (1.9, 1.9, 1.9)], 8, lambda span, _side: CREAM if span == 2 else IRON, axis="y")
    # The bolt on the breech, drawn back by its knob.
    s.tube([(-2.4, 1.4, 1.0), (-2.6, 2.3, 1.5)], 0.22, 5, STEEL_LIGHT, ends=(False, None))
    s.gem((-2.6, 2.5, 1.6), 0.42, RED)
    # A plate before the gunner, with a slot to see by.
    for side in (-1, 1):
        shape = [(1.7, -2.2), (4.6, -2.2), (5.4, -1.4), (5.4, 4.4), (4.4, 5.4), (1.7, 5.4)]
        rings = []
        for off, back in ((0.25, 0.0), (0.0, 0.2), (0.0, 0.5)):
            rings.append([(-3.0 - (z + 2.2) * 0.184 - back + 0.2, side * y, z) for y, z in inset(shape, off)])
        s.loft(rings, STEEL_LIGHT)
        s.tube([(-5.0, side * 0.9, -0.2), (-6.4, side * 2.2, -0.4), (-8.0, side * 2.2, -0.4)], [0.35, 0.42, 0.46], 5, RUBBER, ends=(False, None))
    return s


def spear():
    s = Solid("marlin_spear", "A harpoon, loaded in the gun or on its way: its origin at its tail, its head 21 ahead.")
    s.tube([(0, 0, 0), (17.4, 0, 0)], 0.45, 6, STEEL_LIGHT)
    s.lathe([(16.2, 0.55, 0.55), (16.8, 1.0, 1.0), (17.8, 1.0, 1.0), (19.2, 0.75, 0.75), (21.6, 0, 0)], 6, HAZARD)
    for turn in (0, 90, 180, 270):
        with s.at(rx=turn + 45):
            # A barb, thick at its root.
            for w in (-0.25, 0.25):
                s.flat((18.4, w, 0.5), (14.6, 0, 2.3), (16.2, w, 0.4), STEEL)
            s.flat((18.4, -0.25, 0.5), (18.4, 0.25, 0.5), (14.6, 0, 2.3), STEEL)
            s.flat((16.2, -0.25, 0.4), (16.2, 0.25, 0.4), (14.6, 0, 2.3), STEEL)
    s.hoop((1.0, 0, 0), 0.9, 0.18, 8, HAZARD, axis="y")
    return s


# The ball under her: its glass, as far from its middle as `marlin::BALL_ROUND`.
ROUND = 8.6


def on_ball(turn, off, r=ROUND):
    """A place on the ball: `off` degrees from straight ahead, `turn` degrees round that."""
    a, b = math.radians(off), math.radians(turn)
    return (r * math.cos(a), r * math.sin(a) * math.cos(b), r * math.sin(a) * math.sin(b))


def ball():
    s = Solid("marlin_ball", "The ball turret under the MARLIN but its glass: the frame round its panes, its origin in its middle, where the gunner's eye is.")

    def ring(off, r, sides, key, count):
        s.tube([on_ball(360 * k / count, off) for k in range(count + 1)], r, sides, key)
    # The round pane ahead, and the ribs that run back from it.
    ring(24, 0.17, 3, STEEL_DARK, 18)
    ring(62, 0.24, 3, STEEL_DARK, 16)
    for k in range(8):
        turn = 45 * k + 22.5
        s.tube([on_ball(turn, off) for off in (24, 45, 70, 94)], 0.14, 3, STEEL)
    ring(94, 0.6, 3, HAZARD, 16)
    return s


def shell():
    s = Solid("marlin_shell", "The ball turret's plates, behind its gunner: its origin in the ball's middle.")
    # From the frame's last ring back.
    rows = [94, 116, 140, 162]
    count = 16
    for span, (near, far) in enumerate(zip(rows, rows[1:])):
        for k in range(count):
            t0, t1 = 360 * k / count, 360 * (k + 1) / count
            key = CREAM if (k // 2 + span) % 2 else CREAM_DARK
            s.quad(on_ball(t0, near), on_ball(t0, far), on_ball(t1, far), on_ball(t1, near), key)
            # And its inside, dark.
            s.quad(on_ball(t0, near, 8.3), on_ball(t1, near, 8.3), on_ball(t1, far, 8.3), on_ball(t0, far, 8.3), IRON)
    s.fan([on_ball(360 * k / count, 162) for k in range(count)][::-1], STEEL)
    return s


def barrels():
    s = Solid("marlin_barrels", "What turns with the ball turret: its two barrels, whose muzzles are 13.4 ahead of the ball's middle, 5.4 to a side and 4.2 down, its trunnions and its lamp. A hand holds a grip at (4.2, 2.6, -2.2) and at (4.2, -2.6, -2.2).")
    # What it tilts about.
    for side in (-1, 1):
        with s.at(0, side * 8.3, 0, rz=side * 90):
            s.lathe([(0.0, 2.2, 2.2), (1.2, 1.9, 1.9)], 8, IRON, ends=(None, STEEL_DARK))
        # The barrels: a box of belts low at each side, and a sleeve with holes.
        s.soft_box((1.6, side * 5.4, -4.2), (5.2, 1.9, 2.2), IRON, cut=0.5)
        with s.at(0, side * 5.4, -4.2):
            s.lathe([(4.2, 0.62, 0.62), (9.4, 0.55, 0.55), (9.4, 0.38, 0.38), (12.6, 0.36, 0.36), (12.6, 0.56, 0.56), (13.4, 0.56, 0.56)], 8, lambda span, sd: (STEEL_DARK if sd % 2 else STEEL) if span == 0 else STEEL_DARK, ends=(None, BLACK))
        s.tube([(2.6, side * 4.6, -3.6), (3.6, side * 3.2, -3.0), (4.6, side * 2.6, -2.2)], 0.24, 5, RUBBER)
    # The lamp under the pane.
    with s.at(6.4, 0, -6.2, ry=12):
        s.lathe([(-1.0, 0.8, 0.8), (1.0, 1.15, 1.15)], 8, IRON, ends=(None, LAMP))
    return s


def pane():
    s = Solid("marlin_pane", "The glass of the ball turret, which the game draws see-through for whoever is outside it: its origin in its middle.")
    s.ball((0, 0, 0), (ROUND - 0.15,) * 3, GLASS_LIGHT, sides=16, levels=7)
    return s


def yoke():
    s = Solid("marlin_yoke", "What the ball turret hangs from: a ring in the collar and an arm down each side, its origin in the ball's middle. It turns with the ball and does not tilt.")
    s.lathe([(7.6, 9.0, 9.0), (8.4, 9.0, 9.0), (8.4, 5.2, 5.2), (7.6, 5.2, 5.2)], 20, lambda span, _side: STEEL_DARK if span else STEEL, axis="z", ends=(False, IRON))
    for side in (-1, 1):
        plate(s, [(-1.6, 8.4), (1.6, 8.4), (1.5, -0.6), (0.8, -1.8), (-0.8, -1.8), (-1.5, -0.6)], side * 9.2 - 0.55, side * 9.2 + 0.55, STEEL_DARK, cut=0.25, ends=(HAZARD, HAZARD))
    return s


def tubes():
    s = Solid("marlin_tubes", "The two torpedo tubes on the ball turret, one to each side of it, which tilt with it: their mouths are 9 ahead, 10.6 to a side and 1 down.")
    for side in (-1, 1):
        with s.at(0, side * 11.6, -1.0):
            s.lathe([(-7.0, 0.9, 0.9), (-6.6, 1.5, 1.5), (-5.8, 1.9, 1.9), (7.6, 1.9, 1.9), (9.0, 2.15, 2.15), (8.6, 1.6, 1.6)], 12, lambda span, sd: (HAZARD if sd % 2 else BLACK) if span == 3 else BLACK if span == 4 else (CREAM if sd % 2 else CREAM_DARK), ends=(IRON, BLACK))
            for x in (-3.4, 3.6):
                s.lathe([(x - 0.5, 2.15, 2.15), (x + 0.5, 2.15, 2.15)], 10, IRON, ends=(STEEL_DARK, STEEL_DARK))
    return s


def drum():
    s = Solid("marlin_drum", "The winch's drum with its line, which the game turns about y, at (-47.4, 0, 11).")
    # The line lies on it in four thick coils.
    coils = [(-2.9 + 1.45 * k + out, r, r) for k in range(4) for out, r in ((0.0, 1.9), (0.72, 2.15))]
    s.lathe([(-3.4, 2.5, 2.5), (-3.3, 2.7, 2.7), (-3.0, 2.7, 2.7)] + coils + [(2.9, 1.9, 1.9), (3.0, 2.7, 2.7), (3.3, 2.7, 2.7), (3.4, 2.5, 2.5)], 8, lambda span, side: (CREAM if side % 2 else CREAM_DARK) if 2 < span < 11 else HAZARD, axis="y")
    return s


def screw():
    s = Solid("marlin_screw", "One of the MARLIN's two screws, which the game spins about x, at (-55.6, 7, -9.7) and the same to port.")
    s.lathe([(-1.6, 0, 0), (-1.2, 0.6, 0.6), (-0.5, 0.9, 0.9), (1.2, 0.9, 0.9)], 7, RUST_LIGHT)
    for blade in range(3):
        with s.at(rx=120 * blade):
            rows = [((0.4, -0.3, 0.7), (-0.5, 0.4, 0.7)), ((0.9, -1.2, 2.0), (-0.9, 1.3, 1.9)), ((0.9, -1.7, 3.2), (-0.9, 1.9, 3.0)), ((0.5, -1.1, 3.85), (-0.5, 1.2, 3.7))]
            for near, far in zip(rows, rows[1:]):
                s.quad(near[0], near[1], far[1], far[0], RUST_LIGHT)
    return s


def pot():
    s = Solid("marlin_pot", "The call: a cage for chum round a beating drum, its origin where the line holds it. A lamp on its foot.")
    s.tube([(0, 0, 0), (0, 0, -2.2)], 0.4, 6, STEEL)
    s.lathe([(-1.7, 0.6, 0.6), (-2.1, 1.3, 1.3), (-2.8, 2.5, 2.5), (-3.2, 2.7, 2.7), (-3.4, 2.5, 2.5)], 10, IRON, axis="z", ends=(False, IRON))
    for k in range(8):
        angle = TAU * k / 8
        x, y = math.cos(angle), math.sin(angle)
        # Each bar bellies a little.
        s.tube([(x * 2.4, y * 2.4, -3.0), (x * 2.75, y * 2.75, -6.0), (x * 2.5, y * 2.5, -9.0)], 0.26, 4, HAZARD if k % 2 else STEEL_LIGHT, ends=(False, False))
    s.lathe([(-8.4, 1.6, 1.6), (-7.8, 1.9, 1.9), (-4.2, 1.9, 1.9), (-3.6, 1.6, 1.6)], 8, ("v", (-6, -14)), axis="z", ends=(None, None))
    s.lathe([(-10.0, 1.6, 1.6), (-9.2, 2.8, 2.8), (-8.7, 2.8, 2.8), (-8.5, 2.5, 2.5)], 10, IRON, axis="z")
    s.ball((0, 0, -10.6), 1.1, LAMP, sides=6, levels=2)
    return s


def bait():
    s = Solid("marlin_bait", "A maw's heart on the winch's hook: its origin where the line holds it.")
    s.tube([(0, 0, 0), (0, 0, -8.6), (0.6, 0, -10.6), (2.0, 0, -11.5), (3.7, 0, -10.9), (4.4, 0, -9.6), (4.4, 0, -8.2)], [0.5, 0.5, 0.55, 0.55, 0.45, 0.35, 0.08], 5, STEEL_LIGHT)

    def ring(z, front, back, wide, drop=0.0):
        """Eight round a middle: broader ahead than behind, and tipped."""
        out = []
        for k in range(8):
            a = TAU * (k + 0.5) / 8
            c, d = math.cos(a), math.sin(a)
            out.append(((front if c > 0 else back) * c * 1.08, wide * d * 1.08, z + drop * c))
        return out

    s.loft([ring(-3.3, 2.0, 2.0, 1.2, -0.4), ring(-4.9, 3.7, 3.9, 2.4, -0.3), ring(-7.6, 4.4, 4.6, 3.0), ring(-10.6, 4.2, 4.3, 2.9), ring(-13.6, 3.1, 3.2, 2.1, 0.3), ring(-16.0, 1.6, 1.6, 1.1, 0.2), ring(-17.2, 0.5, 0.5, 0.4)],
           lambda span, side: ("w", (0, 6)) if side == 1 else (("v", (0, -4)) if side in (2, 3, 4) else ("1", (0, 6))))
    # Two stumps of its vessels, and the bone in it.
    s.tube([(-1.6, 0.4, -3.9), (-2.6, 0.8, -2.2)], [0.9, 0.7], 6, ("v", (0, -4)), ends=(False, ("1", (0, 6))))
    s.lathe([(-3.9, 1.1, 1.1, 1.5, -0.4), (-2.3, 0.8, 0.8, 1.9, -0.6)], 6, CREAM, axis="z", ends=(False, None))
    s.mottle(2)
    return s


def charge():
    s = Solid("marlin_charge", "A depth charge: a drum on its side, its axis along y.")
    s.lathe([(-1.9, 1.45, 1.45), (-1.6, 1.8, 1.8), (-0.55, 1.8, 1.8), (0.55, 1.8, 1.8), (1.6, 1.8, 1.8), (1.9, 1.45, 1.45)], 10, lambda span, _side: RED if span == 2 else STEEL_DARK, axis="y", ends=(HAZARD, HAZARD))
    return s


SOLIDS = [
    hull(),
    hull_2(),
    keel(),
    *paints("marlin_paint", "The MARLIN's painted sides and the roof over her helm.", paint),
    top(),
    top_2(),
    frame(),
    rails(),
    rails_2(),
    gear(),
    glass(),
    ladder(False),
    ladder(True),
    harpoon(),
    spear(),
    ball(),
    shell(),
    barrels(),
    pane(),
    yoke(),
    tubes(),
    drum(),
    screw(),
    pot(),
    bait(),
    charge(),
]
