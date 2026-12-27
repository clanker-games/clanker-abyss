"""What is giant in the deep: `assets/giants.mesh`. Kelp to the surface, fans and
shelves of coral on the wall, the lit trees of the trench and the bones of what
swam there.

Each is put together by `src/giants.rs` out of these: a stalk of kelp out of
lengths of 44, a tree out of a trunk and boughs, a skeleton out of a pair of ribs
a joint. The capsules that stop what would pass through are in that file and
have these numbers, so change the two together.
"""

import math
import random

from art_reef import AMBER_C, PLUM_C, WINE_C, BONE_C
from colors import *
from mesh import Solid, TAU, cross, shifted, unit

# Kelp. A length begins at (0, 0, 0) and ends at (0, 0, 44), where the next begins.

LENGTH = 44
KELP_STEM = ("f", (-8, 0))


def blade(s, z, a, long, wide, lift, droop, keys):
    """A blade of kelp off the stem at a height: out and up, then its end hangs."""
    c, n = math.cos(a), math.sin(a)
    at = lambda r, w, up: (c * r - n * w, n * r + c * w, z + up)
    s.flat(at(0.8, 0, 0), at(long * 0.34, -wide, lift), at(long * 0.34, wide, lift), keys[0])
    s.quad(at(long * 0.34, -wide, lift), at(long * 0.72, -wide * 0.8, lift * 0.9), at(long * 0.72, wide * 0.8, lift * 0.9), at(long * 0.34, wide, lift), keys[1])
    s.flat(at(long * 0.72, -wide * 0.8, lift * 0.9), at(long, 0, lift * 0.9 - droop), at(long * 0.72, wide * 0.8, lift * 0.9), keys[2])


GREENS = [("g", (-10, 0)), "h", ("h", (-10, 4))]
GREENS_2 = [("g", (0, 0)), ("h", (-16, 0)), ("i", (-14, -6))]


def kelp_giant():
    s = Solid("kelp_giant", "A length of giant kelp, 44 of its stem, with seven blades and their floats. The next goes on its end.")
    path = [(0, 0, 0), (1.5, 0.9, 15), (-1.2, -0.6, 30), (0, 0, LENGTH)]
    s.tube(path, [1.7, 1.55, 1.5, 1.7], 5, KELP_STEM, ends=(False, False))
    for k in range(7):
        z, a = 3 + k * 6.0, k * 2.4
        blade(s, z, a, 27 - (k % 3) * 3.0, 3.9, 6.0, 7.0, GREENS if k % 2 else GREENS_2)
        if k % 2 == 0:
            s.gem((math.cos(a) * 2.6, math.sin(a) * 2.6, z + 1.4), (1.7, 1.7, 2.3), ("c", (16, 0)))
    return s


def kelp_giant_far():
    s = Solid("kelp_giant_far", "The length of giant kelp for far off.")
    s.tube([(0, 0, 0), (0, 0, LENGTH)], 1.7, 3, KELP_STEM, ends=(False, False))
    for k in range(7):
        z, a = 3 + k * 6.0, k * 2.4
        long, wide = 27 - (k % 3) * 3.0, 3.6
        c, n = math.cos(a), math.sin(a)
        at = lambda r, w, up: (c * r - n * w, n * r + c * w, z + up)
        s.quad(at(0.8, 0, 0), at(long * 0.55, -wide, 6), at(long, 0, -1), at(long * 0.55, wide, 6), (GREENS if k % 2 else GREENS_2)[1])
    return s


def kelp_giant_foot():
    s = Solid("kelp_giant_foot", "The foot of a giant kelp: its holdfast, 22 wide, and the first 44 of its stem.")
    s.tube([(0, 0, 1), (1.2, -0.8, 16), (-0.8, 0.8, 30), (0, 0, LENGTH)], [3.4, 2.2, 1.8, 1.7], 5, KELP_STEM, ends=(False, False))
    for k in range(7):
        a = TAU * k / 7 + 0.3 * (k % 2)
        c, n = math.cos(a), math.sin(a)
        far = 11 - 2.5 * (k % 2)
        s.tube([(c * 1.4, n * 1.4, 8 - k % 3), (c * far * 0.6, n * far * 0.6, 3.4), (c * far, n * far, -3)], [1.5, 1.2, 0.7], 3, ("p", (6, -14)), ends=(False, False))
    for k in range(3):
        blade(s, 24 + k * 7, k * 2.4 + 1, 19 + k * 2, 3.2, 4.5, 6.0, GREENS)
    return s


def kelp_giant_top():
    s = Solid("kelp_giant_top", "The top of a giant kelp, 34 high and 60 wide: it spreads under the surface.")
    s.tube([(0, 0, 0), (1.6, 0.6, 12), (0, 0, 24)], [1.7, 1.3, 0.4], 4, KELP_STEM, ends=(False, False))
    for k in range(9):
        blade(s, 4 + k * 2.4, k * 2.4, 32 - k * 1.3, 4.3, 8.0 + k * 0.4, 3.0 + (k % 3) * 2, GREENS if k % 2 else GREENS_2)
        if k % 2 == 0:
            s.gem((math.cos(k * 2.4) * 2.8, math.sin(k * 2.4) * 2.8, 5.6 + k * 2.4), (1.8, 1.8, 2.4), ("c", (16, 0)))
    return s


def in_amber(made):
    """A solid of the giant kelp in the amber of the east: `kelp_giant_top` as
    `kelp_giant_amber_top`."""
    s = Solid(made.name.replace("giant", "giant_amber"), made.note.rstrip(".") + ", in the amber of the east.")
    turned = {"f": ("p", (4, -14)), "g": ("q", (8, -10)), "h": ("q", (10, 4)), "i": ("r", (12, 2))}
    s.faces = [(p, q, r) + turned.get(key, (key, nudge)) for p, q, r, key, nudge in made.faces]
    return s


# The wall.


def fan_giant(name, note, colors, seed):
    """A sea fan as high as a house: one flat tree of forks with skin between the
    first of them, that bows over what goes under it, to +y."""
    s = Solid(name, note)
    dice = random.Random(seed)
    bow = lambda x, z: 26.0 * max(0.0, z / 150.0) ** 2 + 6.0 * math.sin(x * 0.03)
    s.tube([(0, 0, -12), (0, 0, 4), (0, bow(0, 17), 17)], [13.0, 7.4, 5.0], 6, colors[0], ends=(False, False))

    def grow(near, x, z, angle, long, wide, depth):
        c, n = math.cos(angle), math.sin(angle)
        x2, z2 = x + c * long, z + n * long
        if depth == 0:
            s.flat(near[0], near[1], (x2, bow(x2, z2), z2), colors[3])
            return [(x2, bow(x2, z2), z2)]
        slim = wide * 0.76
        end = [(x2 - n * slim, bow(x2, z2) - 0.6, z2 + c * slim), (x2 + n * slim, bow(x2, z2) + 0.6, z2 - c * slim)]
        s.quad(near[0], near[1], end[1], end[0], colors[1 if depth > 2 else 2])
        out = math.atan2(z2 - 13, x2)
        ways = [(angle * 0.55 + out * 0.45 + side * (0.27 + 0.05 * depth) * dice.uniform(0.85, 1.12), long * dice.uniform(0.78, 0.93)) for side in (-1, 1)]
        far = [grow(end, x2, z2, a, l, slim, depth - 1) for a, l in ways]
        if depth < 4:
            # The skin in the crook of the fork.
            s.flat(end[0], far[0][0], far[1][-1], shifted(colors[1], 0, -7) if depth % 2 else shifted(colors[2], 0, -10))
        return end

    for angle, long in ((2.74, 28), (2.12, 31), (1.54, 32), (0.96, 31), (0.38, 28)):
        c, n = math.cos(angle) * 3.4, math.sin(angle) * 3.4
        grow([(-n, bow(0, 15) - 1, 15 + c), (n, bow(0, 15) + 1, 15 - c)], 0, 15, angle, long, 3.3, 4 if angle not in (2.74, 0.38) else 3)
    return s


def shelf_trunk(name, note, colors):
    """The trunk that a giant shelf coral's plates go on, `giants::SHELF`: it leans to +x."""
    s = Solid(name, note)
    s.lathe([(-14, 22, 20, -6, 0), (4, 15, 14, -4, 0), (34, 10.5, 10, 2, 0), (62, 10, 9.5, 8, 0), (96, 8, 8, 6, 2), (134, 6, 6, 2, 0)], 8, lambda span, side: colors[0] if side % 2 else shifted(colors[0], 0, 4), axis="z", ends=(False, False))
    for k in range(9):
        a, z = k * 2.4, 8 + k * 11
        r = 17 - k * 0.9
        s.ball((math.cos(a) * r * 0.9 + 1, math.sin(a) * r * 0.85, z), (4.5, 4.5, 3.4), lambda span, side: colors[1 + span % 2], sides=5, levels=2)
    s.rough(1.0, low=-12)
    return s


def shelf_plate(name, note, colors, under):
    """One plate, 62 to its rim, its middle at its origin and its root toward -x."""
    s = Solid(name, note)
    s.lathe(
        [(-9, 12, 11, -20, 0), (-2.6, 45, 42, -3, 0), (0.6, 62, 58), (3.0, 60, 56), (1.0, 37, 35, -6, 0)],
        14,
        lambda span, side: [under if side % 2 else shifted(under, 0, 5), shifted(under, 0, 9) if side % 2 else shifted(under, 0, 2), colors[3], colors[2] if side % 2 else colors[1]][span],
        axis="z",
        ends=(under, colors[1]),
    )
    for k in range(11):
        a = TAU * k / 11 + 0.2
        px, py = math.cos(a) * 50, math.sin(a) * 47
        s.tube([(px, py, -1), (px + 0.8, py, -9 - (k % 3) * 5)], [1.5, 0.0], 3, colors[2])
    s.rough(1.0)
    return s


# The trench.

BARK = ("L", (30, -4))
BARK_LIGHT = ("M", (26, -6))
VEIN = lit("6")
VEIN_2 = lit("5")
POD = lit("7")


def tree_trunk():
    """The foot of a tree: roots a diver swims among, and a trunk with lit veins."""
    s = Solid("tree_trunk", "The foot of a tree of the trench: roots 120 wide and a trunk to 150, 40 thick, with lit veins that climb it.")
    rings = []
    for z, r, x, y in ((-10, 30, 0, 0), (12, 23, 0, 0), (40, 18, 3, 1), (74, 15.5, 1, 4), (112, 14, -4, 2), (150, 12.5, 0, 0)):
        rings.append((z, r, r, x, y))
    s.lathe(rings, 9, lambda span, side: BARK if (side + span) % 2 else BARK_LIGHT, axis="z", ends=(False, False))
    for k in range(6):
        a = TAU * k / 6 + (0.25 if k % 2 else 0)
        c, n = math.cos(a), math.sin(a)
        far = 60 if k % 2 else 48
        s.tube([(c * 12, n * 12, 38 - 6 * (k % 2)), (c * 30, n * 30, 24), (c * far * 0.8, n * far * 0.8, 9), (c * far, n * far, -9)], [8, 7, 5.5, 3.5], 5, BARK if k % 2 else BARK_LIGHT, ends=(False, False))
    s.rough(1.3, low=-8)
    # Veins: strips that wind up the trunk, a little off it.
    path = lambda z: (rings[-1][3:5] if z >= 150 else next((p[3] + (q[3] - p[3]) * (z - p[0]) / (q[0] - p[0]), p[4] + (q[4] - p[4]) * (z - p[0]) / (q[0] - p[0])) for p, q in zip(rings, rings[1:]) if p[0] <= z <= q[0]))
    thick = lambda z: next((p[1] + (q[1] - p[1]) * (z - p[0]) / (q[0] - p[0]) for p, q in zip(rings, rings[1:]) if p[0] <= z <= q[0]), 12.5)
    for k in range(3):
        a0 = TAU * k / 3
        steps = 8
        last = None
        for t in range(steps + 1):
            z = 30 + 118 * t / steps
            a = a0 + t * 0.24
            x, y = path(z)
            r = thick(z) * 1.04 + 0.8
            wide = 0.075 if t % 2 else 0.05
            if t in (0, steps):
                wide = 0.02
            edge = [(x + math.cos(a - wide) * r, y + math.sin(a - wide) * r, z), (x + math.cos(a + wide) * r, y + math.sin(a + wide) * r, z)]
            if last:
                s.quad(last[0], last[1], edge[1], edge[0], VEIN if k % 2 else VEIN_2)
            last = edge
    return s


def tree_mid():
    s = Solid("tree_mid", "The trunk of a tree of the trench from 150, where its origin is, to 280, forked in three at its top.")
    s.lathe([(-1, 12.6, 12.6), (36, 11, 11, 3, -2), (74, 10, 10, 1, 1), (100, 11, 11, 0, 0)], 8, lambda span, side: BARK if (side + span) % 2 else BARK_LIGHT, axis="z", ends=(False, BARK))
    for k in range(3):
        a = TAU * k / 3 + 0.5
        c, n = math.cos(a), math.sin(a)
        s.tube([(c * 4, n * 4, 92), (c * 13, n * 13, 112), (c * 17, n * 17, 134)], [7.5, 6, 4.5], 6, BARK_LIGHT, ends=(False, BARK))
    s.rough(0.9, low=0)
    for k in range(2):
        last = None
        for t in range(6):
            z, a = 2 + 90 * t / 5, TAU * k / 2 + 1 + t * 0.3
            r, wide = 13.0 - t * 0.4, 0.09 if t % 2 else 0.05
            edge = [(math.cos(a - wide) * r + (3 if t in (2, 3) else 0), math.sin(a - wide) * r, z), (math.cos(a + wide) * r + (3 if t in (2, 3) else 0), math.sin(a + wide) * r, z)]
            if last:
                s.quad(last[0], last[1], edge[1], edge[0], VEIN)
            last = edge
    return s


def tree_bough(name, note, long, count, seed):
    """A bough along +x that rises, arches and hangs, its strands of lit pods under it."""
    s = Solid(name, note)
    dice = random.Random(seed)
    path = [(0, 0, 0), (long * 0.24, 3, long * 0.2), (long * 0.52, -2, long * 0.29), (long * 0.8, 2, long * 0.2), (long, 0, 0)]
    s.tube(path, [6.0, 4.8, 3.8, 2.6, 0.8], 5, lambda span, side: BARK_LIGHT if side % 2 else BARK, ends=(False, None))
    for k in range(count):
        t = 0.3 + 0.7 * k / (count - 1)
        seg = min(3, next(n for n in range(4) if path[n + 1][0] >= long * t - 1e-6))
        p, q = path[seg], path[seg + 1]
        f = (long * t - p[0]) / (q[0] - p[0])
        root = tuple(p[n] + (q[n] - p[n]) * f for n in range(3))
        side = (1 if k % 2 else -1) * dice.uniform(4, 13)
        drop = long * dice.uniform(0.34, 0.62) * (1.05 - abs(t - 0.75) * 0.6)
        tip = (root[0] + dice.uniform(-3, 3), root[1] + side, root[2] - drop)
        knee = (root[0], root[1] + side * 0.8, root[2] - drop * 0.35)
        s.tube([root, knee, tip], [0.7, 0.55, 0.4], 3, ("f", (34, -4)), ends=(False, False))
        for m, share in enumerate((0.45, 0.72, 1.0)):
            at = tuple(knee[n] + (tip[n] - knee[n]) * (share - 0.35) / 0.65 for n in range(3))
            size = (1.9, 2.4, 3.3)[m]
            s.gem(at, (size, size, size * 1.5), POD if m == 2 else VEIN)
    # A crest of leaves along its back.
    for k in range(6):
        t = 0.2 + 0.13 * k
        seg = next(n for n in range(4) if path[n + 1][0] >= long * t)
        p, q = path[seg], path[seg + 1]
        f = (long * t - p[0]) / (q[0] - p[0])
        x, y, z = (p[n] + (q[n] - p[n]) * f for n in range(3))
        way = 1 if k % 2 else -1
        s.quad((x - 4, y, z + 2), (x + 3, y + way * 10, z + 9), (x + 12, y + way * 20, z + 5), (x + 7, y + way * 5, z + 2), ("3", (-34, -14)) if k % 2 else ("2", (-34, -4)))
    return s


# The bones of what swam in the trench. One joint is 46 long.

BONE = lambda span, side: ("e", (-6, -6)) if (span + side) % 2 else ("d", (-4, 4))
BONE_DARK = ("d", (-6, -8))


def bones_rib():
    s = Solid("bones_rib", "A joint of a leviathan's ribs, from the spine, 180 over its origin, to the floor on both sides, 226 wide.")
    s.lathe([(-23, 6.0, 6.0, 0, 180), (-17, 10, 10, 0, 180), (0, 8, 8, 0, 180), (17, 10.5, 10.5, 0, 180), (23, 6, 6, 0, 180)], 7, BONE, axis="x")
    s.loft([[(-9, -2.4, 188), (9, -2.4, 188), (9, 2.4, 188), (-9, 2.4, 188)], [(-15, -1.4, 214), (-4, -1.4, 218), (-4, 1.4, 218), (-15, 1.4, 214)]], BONE)

    def side():
        s.tube([(0, 5, 180), (-1, 46, 184), (-3, 88, 158), (-6, 112, 108), (-9, 112, 56), (-13, 98, 10), (-15, 88, -16)], [6.5, 6.5, 6.4, 6.0, 5.2, 4.0, 2.4], 5, BONE, ends=(False, None))

    s.both(side)
    return s


def bones_rib_broken():
    s = Solid("bones_rib_broken", "The joint of ribs with its left one broken off short.")
    s.lathe([(-23, 6.0, 6.0, 0, 180), (-17, 10, 10, 0, 180), (0, 8, 8, 0, 180), (17, 10.5, 10.5, 0, 180), (23, 6, 6, 0, 180)], 7, BONE, axis="x")
    s.tube([(0, 5, 180), (-1, 46, 184), (-3, 88, 158), (-6, 112, 108), (-9, 112, 56), (-13, 98, 10), (-15, 88, -16)], [6.5, 6.5, 6.4, 6.0, 5.2, 4.0, 2.4], 5, BONE, ends=(False, None))
    s.tube([(0, -5, 180), (-1, -46, 184), (-3, -84, 162)], [6.5, 6.5, 5.0], 5, BONE, ends=(False, BONE_DARK))
    return s


def bones_joint():
    s = Solid("bones_joint", "A joint of a leviathan's tail or neck, 46 long, its middle at its origin, with its fins of bone.")
    s.lathe([(-23, 6.0, 6.0), (-16, 10, 10), (0, 7.6, 7.6), (16, 10.5, 10.5), (23, 6, 6)], 7, BONE, axis="x")
    s.loft([[(-8, -2, 8), (8, -2, 8), (8, 2, 8), (-8, 2, 8)], [(-15, -1.2, 27), (-6, -1.2, 30), (-6, 1.2, 30), (-15, 1.2, 27)]], BONE)

    def side():
        s.loft([[(-6, 7, -2), (7, 7, -2), (7, 7, 2), (-6, 7, 2)], [(-14, 26, -5), (-6, 28, -5), (-6, 28, -3.4), (-14, 26, -3.4)]], BONE)

    s.both(side)
    return s


def bones_skull():
    """The skull, its jaws open to +x, wide enough for a PIKE to go in."""
    s = Solid("bones_skull", "A leviathan's skull, 210 long and 104 wide, its jaws open to +x: a small sub fits between them.")
    # The brow and the snout.
    s.lathe([(-70, 16, 14, 0, 74), (-48, 36, 28, 0, 74), (-14, 46, 30, 0, 76), (26, 38, 22, 0, 78), (74, 27, 14, 0, 80), (112, 17, 9, 0, 78), (130, 7, 5, 0, 74)], 10, lambda span, side: BONE(span, side), axis="x")
    s.rough(1.2)

    def side():
        # The eye's pit, the cheek and the teeth.
        s.fan([(-2, 45, 96), (14, 43, 100), (26, 39.5, 94), (24, 41.5, 82), (8, 46.8, 80), (-4, 47.6, 86)], "9")
        s.fan([(-1, 46.6, 97), (15, 44.6, 101.4), (27, 41, 95), (14, 45.6, 108)], ("e", (0, 0)))
        s.tube([(-46, 38, 66), (-40, 48, 34), (-14, 50, 14)], [9, 8, 9], 5, BONE)
        for k in range(7):
            x = 24 + k * 14
            wide = 36 - (k * 14 + 0) * 0.27
            long = 21 - k * 1.2 + (k % 2) * 6
            s.tube([(x, wide * 0.92, 70), (x + 3, wide * 0.96, 70 - long)], [4.0, 0.0], 4, ("e", (0, 5)))

    s.both(side)
    # Horns, swept back.
    def horn():
        s.tube([(-34, 26, 98), (-66, 40, 124), (-104, 46, 132)], [8, 5.5, 0.0], 5, BONE_DARK)

    s.both(horn)
    return s


def bones_jaw():
    s = Solid("bones_jaw", "The lower jaw of the skull, at the same place.")

    def side():
        s.tube([(-18, 50, 14), (36, 42, 8), (88, 26, 9), (120, 5, 14)], [9.5, 8, 6.5, 5], 6, BONE)
        for k in range(0, 6, 2):
            x, long = 24 + k * 14, 21 - k * 1.2
            w = 42 - max(0, x - 36) * 0.31
            s.tube([(x + 5, w, 13), (x + 7, w * 0.98, 13 + long * 0.9)], [3.6, 0.0], 4, ("e", (0, 5)))

    s.both(side)
    return s


SHELF_TEAL = [("M", (-150, -4)), ("5", (26, -10)), ("5", (18, 0)), ("6", (20, 2))]
SHELF_ROSE = [("M", (170, -4)), ("v", (8, -6)), ("w", (6, 0)), ("x", (4, 4))]

SOLIDS = [
    kelp_giant_foot(),
    kelp_giant(),
    kelp_giant_far(),
    kelp_giant_top(),
    in_amber(kelp_giant_foot()),
    in_amber(kelp_giant()),
    in_amber(kelp_giant_far()),
    in_amber(kelp_giant_top()),
    fan_giant("fan_giant", "A giant sea fan of the wall, 150 high and 190 wide, wine red, that bows over to +y.", WINE_C, 5),
    fan_giant("fan_giant_v", "The giant sea fan in plum.", PLUM_C, 11),
    fan_giant("fan_giant_g", "The giant sea fan in gold.", AMBER_C, 21),
    shelf_trunk("shelf_trunk", "The trunk of a giant shelf coral, 134 high, leaning to +x.", SHELF_TEAL),
    shelf_plate("shelf_plate", "A plate of it, 124 wide, its rim pale.", SHELF_TEAL, ("5", (20, 2))),
    shelf_trunk("shelf_trunk_r", "The trunk in rose.", SHELF_ROSE),
    shelf_plate("shelf_plate_r", "The plate in rose.", SHELF_ROSE, ("u", (14, 4))),
    tree_trunk(),
    tree_mid(),
    tree_bough("tree_bough", "A bough of a tree of the trench, 105 long along +x, that arches and hangs, with strands of lit pods.", 105, 7, 3),
    tree_bough("tree_bough_b", "A shorter bough, 78 long.", 78, 5, 8),
    bones_rib(),
    bones_rib_broken(),
    bones_joint(),
    bones_skull(),
    bones_jaw(),
]
