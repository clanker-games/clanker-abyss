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


def blade(s, z, a, long, wide, lift, droop, keys, hand=1):
    """A blade of kelp off the stem at a height: out and up, then its end hangs.
    It is broadest a third of the way out, its edges go up and down in waves, one
    up where the other is down, and its end swings to one `hand`."""
    c, n = math.cos(a), math.sin(a)

    def at(t, side, wave):
        r = 0.8 + (long - 0.8) * t
        w = wide * side + hand * long * 0.1 * t * (t - 0.62)
        up = lift * min(1.0, t / 0.36) ** 0.8 - (droop + lift * 0.1) * max(0.0, (t - 0.5) / 0.5) ** 1.7
        return (c * r - n * w, n * r + c * w, z + up + wave * wide * 0.24 * hand)

    rows = [(0.17, 0.62, 0.3), (0.37, 1.0, -1.0), (0.58, 0.95, 1.0), (0.8, 0.66, -0.8)]
    edges = [[at(t, -w, wave), at(t, w, -wave)] for t, w, wave in rows]
    s.flat(at(0, 0, 0), *edges[0], keys[0])
    for k, tone in enumerate((keys[0], keys[1], shifted(keys[1], 0, 3))):
        s.quad(edges[k][0], edges[k + 1][0], edges[k + 1][1], edges[k][1], tone)
    s.flat(edges[3][0], at(1, 0.1 * hand, 0), edges[3][1], keys[2])


GREENS = [("g", (-10, 0)), "h", ("h", (-10, 4))]
GREENS_2 = [("g", (0, 0)), ("h", (-16, 0)), ("i", (-14, -6))]


def kelp_float(s, a, out, z, size):
    """A float of kelp at the root of a blade: round, and drawn to a point over and
    under, leaning out."""
    c, n = math.cos(a), math.sin(a)
    with s.at(c * out, n * out, z):
        s.lathe([(-size * 1.35, 0, 0, -c * 0.5, -n * 0.5), (-size * 0.38, size * 0.94, size * 0.94), (size * 0.5, size * 0.84, size * 0.84, c * 0.3, n * 0.3), (size * 1.35, 0, 0, c * 0.6, n * 0.6)], 5, ("c", (16, 0)), axis="z", phase=a)


def kelp_giant():
    s = Solid("kelp_giant", "A length of giant kelp, 44 of its stem, with seven blades and their floats. The next goes on its end.")
    path = [(0, 0, 0), (1.2, 0.7, 9), (1.3, 0.8, 18), (-0.7, -0.3, 27), (-1.1, -0.5, 35), (0, 0, LENGTH)]
    s.tube(path, [1.7, 1.58, 1.5, 1.5, 1.55, 1.7], 6, KELP_STEM, ends=(False, False))
    for k in range(7):
        z, a = 3 + k * 6.0, k * 2.4
        blade(s, z, a, 27 - (k % 3) * 3.0, 3.9, 6.0, 7.0, GREENS if k % 2 else GREENS_2, -1 if k % 2 else 1)
        if k % 2 == 0:
            kelp_float(s, a, 2.6, z + 1.4, 1.7)
    return s


def kelp_giant_far():
    s = Solid("kelp_giant_far", "The length of giant kelp for far off.")
    s.tube([(0, 0, 0), (0, 0, LENGTH)], 1.7, 3, KELP_STEM, ends=(False, False))
    for k in range(7):
        z, a = 3 + k * 6.0, k * 2.4
        long, wide = 27 - (k % 3) * 3.0, 3.6
        c, n = math.cos(a), math.sin(a)
        at = lambda r, w, up: (c * r - n * w, n * r + c * w, z + up)
        s.quad(at(0.8, 0, 0), at(long * 0.5, -wide, 6), at(long, 0, -1.4), at(long * 0.5, wide, 6), (GREENS if k % 2 else GREENS_2)[1])
    return s


def kelp_giant_foot():
    s = Solid("kelp_giant_foot", "The foot of a giant kelp: its holdfast, 22 wide, and the first 44 of its stem.")
    path = [(0, 0, 1), (0.9, -0.6, 8), (1.2, -0.8, 17), (-0.6, 0.6, 28), (-0.5, 0.5, 36), (0, 0, LENGTH)]
    s.tube(path, [3.8, 2.7, 2.1, 1.8, 1.7, 1.7], 6, KELP_STEM, ends=(False, False))
    for k in range(7):
        a = TAU * k / 7 + 0.3 * (k % 2)
        far = 11 - 2.5 * (k % 2)
        # A root that grips: out of the stem, over in a knuckle, and down into the floor.
        swing = 0.22 if k % 2 else -0.18
        line = [(1.4, 8 - k % 3, 0.0), (far * 0.42, 5.9 - 0.4 * (k % 3), 0.2), (far * 0.72, 2.9, 0.7), (far, -3, 1.0)]
        spots = [(math.cos(a + swing * b) * r, math.sin(a + swing * b) * r, z) for r, z, b in line]
        s.tube(spots, [1.5, 1.4, 1.25, 0.7], 4, lambda span, side: ("p", (6, -14 + (4 if side % 2 else 0) - 2 * (k % 2))), ends=(False, False))
    for k in range(3):
        blade(s, 24 + k * 7, k * 2.4 + 1, 19 + k * 2, 3.2, 4.5, 6.0, GREENS, -1 if k % 2 else 1)
    return s


def kelp_giant_top():
    s = Solid("kelp_giant_top", "The top of a giant kelp, 34 high and 60 wide: it spreads under the surface.")
    s.tube([(0, 0, 0), (1.3, 0.5, 7), (1.2, 0.4, 14), (0.4, 0.1, 20), (0, 0, 24.4)], [1.7, 1.5, 1.2, 0.8, 0.0], 6, KELP_STEM, ends=(False, False))
    for k in range(9):
        blade(s, 4 + k * 2.4, k * 2.4, 32 - k * 1.3, 4.3, 8.0 + k * 0.4, 3.0 + (k % 3) * 2, GREENS if k % 2 else GREENS_2, -1 if k % 2 else 1)
        if k % 2 == 0:
            kelp_float(s, k * 2.4, 2.8, 5.6 + k * 2.4, 1.78)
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
    """A sea fan as high as a house: one flat tree of forks with skin between them,
    cut in a round notch at its edge, that bows over what goes under it, to +y. The
    first forks are as thick as they are wide."""
    s = Solid(name, note)
    dice = random.Random(seed)
    bow = lambda x, z: 26.0 * max(0.0, z / 150.0) ** 2 + 6.0 * math.sin(x * 0.03)
    s.tube([(0, 0, -12), (0, 0, 4), (0, bow(0, 17), 17)], [13.0, 7.4, 5.0], 6, lambda span, _side: shifted(colors[0], 0, 3 * span), ends=(False, False))

    def grow(near, x, z, angle, long, wide, depth, back=None):
        c, n = math.cos(angle), math.sin(angle)
        x2, z2 = x + c * long, z + n * long
        if depth == 0:
            s.flat(near[0], near[1], (x2, bow(x2, z2), z2), colors[3])
            return [(x2, bow(x2, z2), z2)]
        slim = wide * 0.76
        end = [(x2 - n * slim, bow(x2, z2) - 0.6, z2 + c * slim), (x2 + n * slim, bow(x2, z2) + 0.6, z2 - c * slim)]
        key = colors[1 if depth > 2 else 2]
        s.quad(near[0], near[1], end[1], end[0], key)
        ridge = None
        if back:
            # The far side of a thick one: a ridge behind, which its forks run out from.
            ridge = (x2, bow(x2, z2) + slim * 1.25, z2)
            s.quad(near[1], back, ridge, end[1], shifted(key, 0, -4))
            s.quad(back, near[0], end[0], ridge, shifted(key, 0, -7))
        out = math.atan2(z2 - 13, x2)
        ways = [(angle * 0.55 + out * 0.45 + side * (0.27 + 0.05 * depth) * dice.uniform(0.85, 1.12), long * dice.uniform(0.78, 0.93)) for side in (-1, 1)]
        far = [grow(end, x2, z2, a, l, slim, depth - 1) for a, l in ways]
        if ridge:
            for tip in far:
                s.flat(ridge, tip[1], end[1], shifted(key, 0, -4))
                s.flat(ridge, end[0], tip[0], shifted(key, 0, -7))
        if depth < 4:
            # The skin in the crook of the fork.
            skin = shifted(colors[1], 0, -7) if depth % 2 else shifted(colors[2], 0, -10)
            left, right = far[0][0], far[1][-1]
            if depth > 1:
                s.flat(end[0], left, right, skin)
            else:
                notch = tuple((left[k] + right[k]) * 0.39 + end[0][k] * 0.22 for k in range(3))
                s.flat(end[0], left, notch, skin)
                s.flat(end[0], notch, right, skin)
        return end

    for angle, long in ((2.74, 28), (2.12, 31), (1.54, 32), (0.96, 31), (0.38, 28)):
        c, n = math.cos(angle) * 3.4, math.sin(angle) * 3.4
        grow([(-n, bow(0, 15) - 1, 15 + c), (n, bow(0, 15) + 1, 15 - c)], 0, 15, angle, long, 3.3, 4 if angle not in (2.74, 0.38) else 3, (0, bow(0, 15) + 4.4, 15))
    return s


def shelf_trunk(name, note, colors):
    """The trunk that a giant shelf coral's plates go on, `giants::SHELF`: it leans to +x."""
    s = Solid(name, note)
    rings = [(-14, 22, 20, -6, 0), (-4, 18.5, 17, -5, 0), (8, 14.2, 13.4, -3.4, 0), (22, 11.8, 11.2, -0.6, 0), (40, 10.4, 9.9, 3.2, 0), (62, 10, 9.5, 8, 0), (96, 8, 8, 6, 2), (134, 6, 6, 2, 0)]
    # Four ridges run up it.
    made = []
    for z, ra, rb, x, y in rings:
        made.append([(x + math.cos(TAU * k / 12) * ra * (1.01, 0.93, 0.98)[k % 3], y + math.sin(TAU * k / 12) * rb * (1.01, 0.93, 0.98)[k % 3], z) for k in range(12)])
    s.loft(made, lambda span, side: shifted(colors[0], 0, 4) if side % 3 == 2 else shifted(colors[0], 0, 2 * (side % 3)), ends=(False, False))
    for k in range(9):
        # Two stand over the plates that go on at 62 and at 100, not in them.
        a, z = k * 2.4, 8 + k * 11 + {5: 6, 8: 10}.get(k, 0)
        p, q = next((p, q) for p, q in zip(rings, rings[1:]) if p[0] <= z <= q[0])
        f = (z - p[0]) / (q[0] - p[0])
        r, x, y = (p[n] + (q[n] - p[n]) * f for n in (1, 3, 4))
        # A young shelf on its side: rounded under, flat over, its edge pale.
        out = r + 1.3
        size = 5.6 - k * 0.14
        with s.at(x + math.cos(a) * out, y + math.sin(a) * out, z):
            s.lathe([(-3.6, 0, 0, -math.cos(a) * 2, -math.sin(a) * 2), (-1.5, size * 0.72, size * 0.72), (0.7, size, size), (1.9, size * 0.8, size * 0.8), (2.3, 0, 0)], 5, lambda span, _side: colors[(1, 1, 3, 2)[span]], axis="z", phase=a)
    s.rough(0.8, low=-12)
    return s


def shelf_plate(name, note, colors, under):
    """One plate, 62 to its rim, its middle at its origin and its root toward -x."""
    s = Solid(name, note)
    sides = 20

    def ring(z, ra, rb, x=0.0, wave=0.0):
        """A ring whose edge goes in and out in five broad lobes."""
        out = []
        for k in range(sides):
            a = TAU * k / sides
            lobe = 1 + wave * math.cos(5 * a)
            out.append((x + math.cos(a) * ra * lobe, math.sin(a) * rb * lobe, z + 14 * wave * math.cos(5 * a)))
        return out

    top, band = shifted(colors[1], 0, 2), colors[2]
    s.loft(
        [ring(-9, 12, 11, -20), ring(-5.2, 30, 28, -10), ring(-2.4, 48, 45, -2), ring(0.5, 60.6, 56.6, 0, 0.022), ring(2.9, 58.6, 54.6, 0, 0.022), ring(2.2, 48, 45, -2, 0.01), ring(1.0, 31, 29, -8), [(-9, 0, 0.8)]],
        # Over it the pale of the rim runs in, in a tongue for each lobe.
        lambda span, side: [shifted(under, 0, -2), under if side % 2 else shifted(under, 0, 3), shifted(under, 0, 6), colors[3], band if side % 2 else shifted(band, 0, 3), shifted(band, 0, -2) if side % 4 in (0, 3) else top, colors[1]][span],
        ends=(under, False),
    )
    for k in range(13):
        a = TAU * k / 13 + 0.2
        out = 50 if k % 2 else 41
        px, py = math.cos(a) * out, math.sin(a) * out * 0.94
        low = -9 - (k % 3) * 5
        s.tube([(px, py, -1), (px + 0.5, py, low * 0.55), (px + 1.2, py, low)], [1.8, 1.2, 0.0], 3, colors[2], ends=(False, False))
    s.rough(0.8)
    return s


# The trench.

BARK = ("L", (30, -4))
BARK_LIGHT = ("M", (26, -6))
VEIN = lit("6")
VEIN_2 = lit("5")
POD = lit("7")


def bark_ring(z, r, x, y, sides, rough, dice):
    """A ring of a trunk of the trench: where two light plates of bark meet it stands
    out, where two dark ones do it is in. A ring of no `rough` is the same each time."""
    out = []
    for k in range(sides):
        swell = (bark_light(k) + bark_light(k - 1) - 1) * 0.045
        a = TAU * k / sides
        far = r * (1 + swell) + dice.uniform(-rough, rough)
        out.append((x + math.cos(a) * far, y + math.sin(a) * far, z + dice.uniform(-rough, rough)))
    return out


def bark_light(side):
    return side % 10 in (0, 1, 4, 6, 7)


def bark_key(span, side):
    return shifted(BARK_LIGHT if bark_light(side) else BARK, 0, 1 if span % 2 else -1)


def on_trunk(rings, a, z, off):
    """The place `off` a trunk's own faces, at an angle round its middle and a height."""
    middle = lambda ring: [sum(p[n] for p in ring) / len(ring) for n in range(3)]
    near, far = next((p, q) for p, q in zip(rings, rings[1:]) if z <= middle(q)[2] + 1e-6 or q is rings[-1])
    f = (z - middle(near)[2]) / (middle(far)[2] - middle(near)[2])
    sides = len(near)
    place = (a % TAU) / TAU * sides
    k, part = int(place) % sides, place - int(place)
    spots = []
    for ring in (near, far):
        p, q = ring[k], ring[(k + 1) % sides]
        spots.append([p[n] + (q[n] - p[n]) * part for n in range(2)])
    return (spots[0][0] + (spots[1][0] - spots[0][0]) * f + math.cos(a) * off, spots[0][1] + (spots[1][1] - spots[0][1]) * f + math.sin(a) * off, z)


def tree_trunk():
    """The foot of a tree: roots a diver swims among, and a trunk with lit veins."""
    s = Solid("tree_trunk", "The foot of a tree of the trench: roots 120 wide and a trunk to 150, 40 thick, with lit veins that climb it.")
    dice = random.Random("tree_trunk")
    rings = []
    for z, r, x, y in ((-10, 30, 0, 0), (8, 24, 0, 0), (28, 19.5, 1.6, 0.4), (54, 17.2, 2.8, 2), (82, 15.4, 0.6, 3.8), (114, 14, -3.8, 2), (150, 12.5, 0, 0)):
        # The next length goes on its top, so that ring is the one `tree_mid` begins with.
        rings.append(bark_ring(z, r, x, y, 10, 0 if z in (-10, 150) else 0.9, dice))
    s.loft(rings, bark_key, ends=(False, False))
    for k in range(6):
        a = TAU * k / 6 + (0.25 if k % 2 else 0)
        far = 60 if k % 2 else 48
        # Out of the trunk as a shoulder, over in a knee, and down to a point in the floor.
        bend = 0.1 if k % 3 else -0.12
        line = [(11, 40 - 6 * (k % 2), 0.0), (24, 31 - 2 * (k % 2), 0.4), (far * 0.73, 16, 1.0), (far * 0.95, -1, 0.4), (far + 2, -10, 0.0)]
        spots = [(math.cos(a + bend * b) * r, math.sin(a + bend * b) * r, z) for r, z, b in line]
        s.tube(spots, [9.0, 7.7, 6.2, 4.3, 0.0], 5, lambda span, side: BARK_LIGHT if side in (0, 1, 4) else BARK, ends=(False, False), phase=0.3)
    # Veins: strips that wind up the trunk, a little off it.
    for k in range(3):
        a0 = TAU * k / 3
        steps = 8
        last = None
        for t in range(steps + 1):
            z = 30 + 118 * t / steps
            a = a0 + t * 0.24
            wide = 0.02 if t in (0, steps) else 0.075 if t % 2 else 0.05
            edge = [on_trunk(rings, a - wide, z, 1.0), on_trunk(rings, a + wide, z, 1.0)]
            if last:
                s.quad(last[0], last[1], edge[1], edge[0], VEIN if k % 2 else VEIN_2)
            last = edge
    return s


def tree_mid():
    s = Solid("tree_mid", "The trunk of a tree of the trench from 150, where its origin is, to 280, forked in three at its top.")
    dice = random.Random("tree_mid")
    rings = [bark_ring(-1, 11.6, 0, 0, 10, 0, dice)]
    for z, r, x, y in ((0, 12.5, 0, 0), (19, 11.6, 1.8, -1.2), (40, 10.9, 2.9, -1.8), (62, 10.2, 1.6, 0), (84, 11.2, 0.5, 0.6), (100, 10.4, 0, 0)):
        rings.append(bark_ring(z, r, x, y, 10, 0 if z == 0 else 0.7, dice))
    s.loft(rings, bark_key, ends=(False, BARK))
    for k in range(3):
        a = TAU * k / 3 + 0.5
        c, n = math.cos(a), math.sin(a)
        spots = [(c * r, n * r, z) for r, z in ((3.5, 90), (9.2, 102), (13.6, 113), (16.2, 124), (17, 134))]
        s.tube(spots, [8.0, 7.0, 6.0, 5.2, 4.6], 6, lambda span, side: BARK if side in (1, 4) else BARK_LIGHT, ends=(False, BARK), phase=a)
    for k in range(2):
        last = None
        for t in range(6):
            z, a = 2 + 90 * t / 5, TAU * k / 2 + 1 + t * 0.3
            wide = 0.09 if t % 2 else 0.05
            edge = [on_trunk(rings[1:], a - wide, z, 1.0), on_trunk(rings[1:], a + wide, z, 1.0)]
            if last:
                s.quad(last[0], last[1], edge[1], edge[0], VEIN)
            last = edge
    return s


def tree_bough(name, note, long, count, seed):
    """A bough along +x that rises, arches and hangs, its strands of lit pods under it."""
    s = Solid(name, note)
    dice = random.Random(seed)
    # The longer bough has strands enough to fill a solid: the shorter is rounder.
    fine = count < 7
    line = [(0, 0, 0, 6.0), (0.16, 2.4, 0.145, 5.3), (0.34, 1.6, 0.25, 4.6), (0.54, -1.8, 0.293, 3.8), (0.8, 2, 0.2, 2.6), (1, 0, 0, 0.0)]
    if fine:
        line[4:5] = [(0.68, 0.4, 0.262, 3.2), (0.84, 2, 0.172, 2.3)]
    s.tube([(long * x, y, long * z) for x, y, z, _ in line], [r for *_, r in line], 6 if fine else 5, lambda span, side: BARK_LIGHT if side in (0, 1, 3) else BARK, ends=(False, None))
    path = [(0, 0, 0), (long * 0.24, 3, long * 0.2), (long * 0.52, -2, long * 0.29), (long * 0.8, 2, long * 0.2), (long, 0, 0)]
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
        over = tuple(root[n] + (knee[n] - root[n]) * (0.45, 0.72, 0.45)[n] for n in range(3))
        s.tube([root, over, knee, tip] if fine else [root, knee, tip], [0.0, 0.66, 0.55, 0.0] if fine else [0.0, 0.6, 0.0], 3, ("f", (34, -4)), ends=(False, False))
        for m, share in enumerate((0.45, 0.72, 1.0)):
            at = tuple(knee[n] + (tip[n] - knee[n]) * (share - 0.35) / 0.65 for n in range(3))
            size = (1.9, 2.4, 3.3)[m]
            if m < 2:
                s.gem(at, (size, size, size * 1.5), VEIN)
                continue
            # The last hangs as a lamp does: round over, and drawn to a point under.
            with s.at(*at):
                s.lathe([(-size * 1.5, 0, 0), (-size * 0.3, size, size), (size * 0.65, size * 0.72, size * 0.72), (size * 1.5, 0, 0)], 5 if fine else 4, POD, axis="z", phase=k)
    # A crest of leaves along its back, each bent over its middle.
    for k in range(6):
        t = 0.2 + 0.13 * k
        seg = next(n for n in range(4) if path[n + 1][0] >= long * t)
        p, q = path[seg], path[seg + 1]
        f = (long * t - p[0]) / (q[0] - p[0])
        x, y, z = (p[n] + (q[n] - p[n]) * f for n in range(3))
        way = 1 if k % 2 else -1
        key = ("3", (-34, -14)) if k % 2 else ("2", (-34, -4))
        foot, left, right = (x + 1, y, z + 1.5), (x - 2.4, y + way * 7, z + 7), (x + 8.5, y + way * 6, z + 5.4)
        ridge, far, tip = (x + 5, y + way * 10, z + 9.6), (x + 3.4, y + way * 14, z + 8), (x + 12, y + way * 20, z + 5)
        s.flat(foot, left, ridge, key)
        s.flat(foot, ridge, right, shifted(key, 0, 4))
        s.flat(left, far, ridge, key)
        s.flat(ridge, far, tip, shifted(key, 0, 2))
        s.flat(ridge, tip, right, shifted(key, 0, 6))
    return s


# The bones of what swam in the trench. One joint is 46 long.

BONE = lambda span, side: ("e", (-6, -6)) if (span + side) % 2 else ("d", (-4, 4))
BONE_DARK = ("d", (-6, -8))


def rounded(path, radii, share=0.26, push=0.5):
    """A path with each of its bends cut in two, the cut pushed back out by a part of
    its depth, and its radii."""
    out, wide = [path[0]], [radii[0]]
    for k in range(1, len(path) - 1):
        p = path[k]
        cuts = [tuple(p[n] + (path[m][n] - p[n]) * share for n in range(3)) for m in (k - 1, k + 1)]
        off = [(p[n] - (cuts[0][n] + cuts[1][n]) / 2) * push for n in range(3)]
        for m, cut in zip((k - 1, k + 1), cuts):
            out.append(tuple(cut[n] + off[n] for n in range(3)))
            wide.append(radii[k] + (radii[m] - radii[k]) * share)
    return out + [path[-1]], wide + [radii[-1]]


def bone_pale(span, side):
    """Bone by the way a side of it faces, its lit sides pale."""
    return ("e", (-6, -6 + span % 2)) if side in (0, 1, 5) else ("d", (-4, 4 - span % 2))


def backbone(s, z, thick):
    """A joint of the spine along x: two round ends with a lip, a waist between them."""
    rings = [(-23, 6.0), (-19.5, thick * 0.97), (-14.5, thick * 0.95), (-6, 7.7), (6, 7.7), (14.5, thick * 0.98), (19, thick * 1.03), (23, 6.0)]
    tone = lambda span, side: [("d", (-4, 2)), ("e", (-6, -3)), ("e", (-6, -6)), ("d", (-4, 4)), ("e", (-6, -6)), ("e", (-6, -3)), ("d", (-4, 2))][span]
    s.lathe([(x, r, r, 0, z) for x, r in rings], 9, tone, axis="x", phase=0.2)


def spine_blade(s, rows):
    """The blade of bone on a joint: rows of its middle x, half its length, half its
    thickness and its heights before and behind. Its edges before and behind are thin."""
    rings = []
    for x, a, b, z, z2 in rows:
        put = lambda u, w: (x + u * a, w * b, z + (z2 - z) * (u + 1) / 2)
        rings.append([put(1, 0), put(0.45, 1), put(-0.45, 1), put(-1, 0), put(-0.45, -1), put(0.45, -1)])
    s.loft(rings, lambda span, side: ("e", (-6, -6)) if side in (0, 5) else ("d", (-4, 4 + span)) if side in (2, 3) else ("e", (-6, -9 + span)), ends=(False, ("e", (-6, -2))))


def rib_line():
    """The middle of a right rib, from the spine to the floor, and its radii."""
    path = [(0, 5, 180), (-1, 46, 184), (-3, 88, 158), (-6, 112, 108), (-9, 112, 56), (-13, 98, 10), (-15, 88, -16)]
    return rounded(path, [7.0, 6.5, 6.4, 6.0, 5.2, 4.0, 2.4])


def bones_rib():
    s = Solid("bones_rib", "A joint of a leviathan's ribs, from the spine, 180 over its origin, to the floor on both sides, 226 wide.")
    backbone(s, 180, 10.2)
    spine_blade(s, [(0, 9.5, 3.0, 187, 187), (-4.5, 7.2, 2.3, 201, 202), (-9.5, 5.5, 1.5, 214, 218)])

    def side():
        path, radii = rib_line()
        s.tube(path, radii, 6, bone_pale, ends=(False, None))

    s.both(side)
    return s


def bones_rib_broken():
    s = Solid("bones_rib_broken", "The joint of ribs with its left one broken off short.")
    backbone(s, 180, 10.2)
    path, radii = rib_line()
    s.tube(path, radii, 6, bone_pale, ends=(False, None))
    # The left one, its end in splinters round a dark hollow.
    path, radii = rounded([(0, -5, 180), (-1, -46, 184), (-2.6, -80, 164.5)], [7.0, 6.5, 5.7])
    left = Solid("left", "")
    left.tube(path, radii, 6, bone_pale, ends=(False, False))
    way = unit(tuple(path[-1][n] - path[-2][n] for n in range(3)))
    rim = []
    for p, q, r, key, nudge in left.faces:
        for v in (p, q, r):
            if math.dist(v, path[-1]) < 6 and v not in rim:
                rim.append(v)
    jag = {v: tuple(v[n] + way[n] * (5.5, -2.5, 2.0, -3.5, 4.5, -1.0)[k] for n in range(3)) for k, v in enumerate(rim)}
    s.faces += [(*(jag.get(v, v) for v in face[:3]), *face[3:]) for face in left.faces]
    hollow = tuple(path[-1][n] - way[n] * 7 for n in range(3))
    for p, q, r, key, nudge in left.faces:
        edge = [v for v in (p, q, r) if v in jag]
        if len(edge) == 2:
            s.flat(jag[edge[0]], jag[edge[1]], hollow, BONE_DARK)
    return s


def bones_joint():
    s = Solid("bones_joint", "A joint of a leviathan's tail or neck, 46 long, its middle at its origin, with its fins of bone.")
    backbone(s, 0, 10.1)
    spine_blade(s, [(0, 8.5, 2.6, 7, 7), (-5, 6.2, 1.9, 18, 18.5), (-10.5, 4.6, 1.2, 27, 30)])

    def side():
        rings = []
        for x, a, y, z, b in ((0.5, 7.5, 6, 0, 2.2), (-3.4, 5.6, 17, -1.8, 1.4), (-10, 4.2, 28, -4.2, 0.8)):
            rings.append([(x + a, y, z), (x, y - 0.6, z + b), (x - a, y - 1.6, z), (x, y - 0.6, z - b)])
        s.loft(rings, lambda span, side: ("e", (-6, -6)) if side in (0, 1) else ("d", (-4, 4)), ends=(False, None))

    s.both(side)
    return s


def bones_skull():
    """The skull, its jaws open to +x, wide enough for a PIKE to go in."""
    s = Solid("bones_skull", "A leviathan's skull, 210 long and 104 wide, its jaws open to +x: a small sub fits between them.")
    # The brow and the snout: pale over, darker on its flanks and under.
    shape = [(-70, 16, 14, 0, 74), (-50, 35, 27, 0, 74), (-14, 46, 30, 0, 76), (14, 42, 25.5, 0, 77.4), (40, 34.5, 19, 0, 78.8), (76, 26.5, 13.6, 0, 80), (112, 17, 9, 0, 78), (130, 7, 5, 0, 74)]
    tone = lambda span, side: ("e", (-6, -4 - (span + side) % 2 * 3)) if side in (1, 2, 3) else ("e", (-6, -9)) if side in (0, 4) else ("d", (-4, 4 - span % 2 * 2))
    s.lathe(shape, 10, tone, axis="x")
    s.rough(1.2)

    def in_skull(x, z):
        """How far out a place just under the skull's flank is."""
        p, q = next((p, q) for p, q in zip(shape, shape[1:]) if p[0] <= x <= q[0])
        w, h, mid = (p[n] + (q[n] - p[n]) * (x - p[0]) / (q[0] - p[0]) for n in (1, 2, 4))
        return w * 0.95 * math.sqrt(max(0.0, 1 - ((z - mid) / (h * 0.95)) ** 2)) - 2

    def side():
        # The eye's pit: a ridge of bone that stands out of the skull round the dark.
        pit = [(-2, 45, 96), (14, 43, 100), (26, 39.5, 94), (24, 41.5, 82), (8, 46.8, 80), (-4, 47.6, 86)]
        middle = [sum(p[n] for p in pit) / 6 for n in range(3)]
        ridge = [(middle[0] + (x - middle[0]) * 1.2, y + 2.6 - (1.0 if z < 90 else 0.0), middle[2] + (z - middle[2]) * 1.22) for x, y, z in pit]
        # It goes down all round into the skull, in front in a long slope to the snout.
        root = [(x, in_skull(x, z), z) for x, z in ((-13, 98), (15, 97), (46, 90), (43, 79), (10, 71), (-17, 80))]
        s.loft([root, ridge, pit], lambda span, side: ("d", (-6, -6)) if span else ("e", (0, 0)) if side in (0, 1, 5) else ("d", (-4, 6)), ends=(False, "9"))
        # The cheek down to the jaw, the teeth and the horn, swept back.
        s.tube([(-46, 30, 73), (-43, 46.5, 46), (-34, 50, 27), (-14, 50, 14)], [9.5, 8.2, 8.2, 9], 5, bone_pale)
        for k in range(7):
            x = 24 + k * 14
            wide = 36 - k * 14 * 0.27
            long = 21 - k * 1.2 + (k % 2) * 6
            s.tube([(x, wide * 0.92, 72 if k < 3 else 76), (x + 3, wide * 0.96, 70 - long)], [4.4, 0.0], 3, ("e", (0, 5)), ends=(False, None), phase=0.6)
        s.tube([(-27, 21, 89), (-46, 33, 112), (-66, 40, 124), (-86, 44.5, 130), (-104, 46, 132)], [8.4, 7.2, 5.6, 3.3, 0.0], 5, lambda span, _side: shifted(BONE_DARK, 0, span * 2), ends=(False, None))

    s.both(side)
    return s


def bones_jaw():
    s = Solid("bones_jaw", "The lower jaw of the skull, at the same place.")

    def side():
        path, radii = rounded([(-18, 50, 14), (36, 42, 8), (88, 26, 9), (120, 5, 14)], [9.5, 8, 6.5, 5])
        s.tube(path, radii, 7, lambda span, side: ("e", (-6, -6 + span % 2)) if side in (0, 1, 5, 6) else ("d", (-4, 4)))
        for k in range(6):
            # Three long teeth, and a short one behind each.
            x, long = 24 + k * 14, (21 - k * 1.2) * (0.5 if k % 2 else 1)
            w = 42 - max(0, x - 36) * 0.31
            s.tube([(x + 5, w, 13), (x + 7, w * 0.98, 13 + long * 0.9)], [2.6 if k % 2 else 3.7, 0.0], 4, ("e", (0, 5)), ends=(False, None))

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
