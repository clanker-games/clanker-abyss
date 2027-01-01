"""What stands on the seabed: `assets/reef.mesh`. Corals, plants, rock, the
caves' stone, the vents, the ore and the pieces of wrecked ships.

Each stands with its origin on the floor and reaches a little under it, so it
sits on a slope. Coral is built of a few big shapes with a pale edge, so it
reads through murk; stone is one key with a small nudge a face.
"""

import math
import random

from colors import *
from mesh import Solid, TAU, shifted, unit, cross


def coral(hue=0, light=0):
    """Dark, middle, light and pale of the coral ramp, turned."""
    return [(key, (hue, light)) for key in "uvwx"]


PINK = coral()
ORANGE_C = coral(30, 2)
VIOLET_C = coral(-66, 0)
GOLD_C = [("p", (4, 0)), ("q", (4, 0)), ("r", (2, 0)), ("s", None)]
BLUE_C = [("5", (32, -4)), ("5", (30, 2)), ("6", (30, -4)), ("7", (24, -4))]
LIME_C = [("g", (-30, 0)), ("h", (-40, 0)), ("i", (-46, 4)), ("e", (14, 0))]


def rock(name, note, rings, sides, key, rough=0.8, light=3, phase=0.0):
    s = Solid(name, note)
    s.lathe(rings, sides, key, axis="z", phase=phase)
    s.rough(rough, low=-1.0)
    s.mottle(light)
    return s


def branch(s, start, way, long, thick, depth, colors, dice, spread, lift=0.0):
    """A branch that forks: each fork shorter and thinner, its end pale."""
    end = tuple(start[n] + way[n] * long for n in range(3))
    key = colors[3] if depth == 0 else colors[min(2, 1 + (depth % 2))]
    s.tube([start, end], [thick, thick * (0.0 if depth == 0 else 0.78)], 4, key, ends=(False, None))
    if depth == 0:
        return
    side = unit(cross(way, (0.31, 0.77, 0.21)))
    turn = dice.uniform(0, TAU)
    up = cross(way, side)
    for k in range(2 if depth > 1 or dice.random() < 0.6 else 3):
        a = turn + TAU * k / 2 + dice.uniform(-0.4, 0.4)
        lean = spread * dice.uniform(0.75, 1.2)
        out = unit(tuple(way[n] + (side[n] * math.cos(a) + up[n] * math.sin(a)) * lean + (lift if n == 2 else 0) for n in range(3)))
        branch(s, end, out, long * dice.uniform(0.62, 0.85), thick * 0.74, depth - 1, colors, dice, spread, lift)


def coral_stag(name, note, colors, seed):
    s = Solid(name, note)
    dice = random.Random(seed)
    for k in range(4):
        a = TAU * k / 4 + dice.uniform(-0.3, 0.3)
        way = unit((math.cos(a) * 0.52, math.sin(a) * 0.52, 1.0))
        branch(s, (math.cos(a) * 0.8, math.sin(a) * 0.8, -0.8), way, 6.2, 1.15, 2, colors, dice, 0.66, 0.3)
    return s


def coral_fan(name, note, colors):
    """A fan on a stem: a lattice of ribs and webs, in two planes."""
    s = Solid(name, note)
    s.tube([(0, 0, -1), (0, 0, 3.2)], [1.1, 0.8], 4, colors[0])
    for turn, reach in ((0, 1.0), (68, 0.68)):
        with s.at(rz=turn, size=reach):
            angles = [20, 48, 74, 98, 124, 158]
            lengths = [10.5, 14.0, 16.0, 15.2, 13.2, 9.6]
            root = (0, 0, 2.4)
            inner, outer = [], []
            for a, r in zip(angles, lengths):
                c, n = math.cos(math.radians(a)), math.sin(math.radians(a))
                bend = math.cos(math.radians(a)) * 0.9
                inner.append((c * r * 0.5, bend, 2.4 + n * r * 0.5))
                outer.append((c * r, bend * 2.2, 2.4 + n * r))
            for k in range(5):
                s.flat(root, inner[k], inner[k + 1], colors[1 if k % 2 else 0])
                s.quad(inner[k], inner[k + 1], outer[k + 1], outer[k], colors[2 if k % 2 else 1])
                m = tuple((outer[k][n] + outer[k + 1][n]) / 2 for n in range(3))
                s.flat(outer[k], outer[k + 1], (m[0] * 1.09, m[1] * 1.1, 2.4 + (m[2] - 2.4) * 1.11), colors[3])
    return s


def coral_tube(name, note, colors, inside):
    s = Solid(name, note)
    for x, y, high, wide, lx, ly in ((0, 0, 15, 2.5, 0.6, -0.4), (4.4, 1.8, 9.5, 2.1, 1.8, 0.8), (-3.4, 3.2, 11.5, 2.0, -1.2, 1.4), (-1.8, -4.0, 7.0, 1.9, -0.6, -1.6), (3.6, -3.4, 5.0, 1.7, 1.2, -0.8)):
        s.lathe(
            [(-1, wide * 0.7, wide * 0.7, x, y), (high * 0.55, wide * 0.82, wide * 0.82, x + lx * 0.5, y + ly * 0.5), (high, wide * 1.12, wide * 1.12, x + lx, y + ly), (high - 0.4, wide * 0.78, wide * 0.78, x + lx, y + ly), (high - 2.6, wide * 0.5, wide * 0.5, x + lx, y + ly)],
            6,
            lambda span, side: [colors[1] if side % 2 else colors[0], colors[2] if side % 2 else colors[1], colors[3], inside][span],
            axis="z",
            ends=(False, inside),
        )
    return s


def coral_brain(name, note, colors):
    s = Solid(name, note)
    rings = [(-1.5, 7.4, 6.6), (1.2, 8.6, 7.6), (4.4, 7.8, 6.8), (7.0, 5.0, 4.4), (8.2, 1.8, 1.6)]
    s.lathe(rings, 10, lambda span, side: colors[1] if (side + span // 2) % 2 else colors[2 if span < 2 else 3], axis="z")
    s.rough(0.35, low=-1)
    return s


def coral_table(name, note, colors):
    """Plates on a stem, one over another."""
    s = Solid(name, note)
    s.lathe([(-1.5, 3.0, 3.0), (3.5, 1.7, 1.7), (8.0, 2.6, 2.6)], 6, colors[0], axis="z")
    for x, y, z, wide, deep, turn in ((0, 0, 8.0, 13.5, 11.0, 0), (4.5, 2.0, 12.0, 8.5, 7.5, 0.5), (-7.0, -3.5, 5.2, 6.2, 5.0, 0.9)):
        s.lathe([(z - 1.0, wide * 0.35, deep * 0.35, x, y), (z + 0.7, wide, deep, x, y), (z + 1.5, wide * 0.94, deep * 0.94, x, y), (z + 0.9, wide * 0.4, deep * 0.4, x, y)], 9, lambda span, side: [colors[0], colors[3], colors[2] if side % 2 else colors[1]][span], axis="z", phase=turn, ends=(None, colors[1]))
    s.rough(0.5, low=-1)
    return s


def puff(number, key):
    """A lump of smoke 1 across, so its scale is its size."""
    s = Solid(f"puff_{number}", "A lump of a vent's smoke, 1 across: its scale is its size.")
    s.ball((0, 0, 0), (0.5, 0.46, 0.44), lambda span, side: key, sides=5, levels=2, phase=number)
    s.rough(0.07, seed=number + 3)
    return s


def coral_shelf(name, note, colors):
    """Half plates climbing a stone: a wall's or a rock's coral."""
    s = Solid(name, note)
    s.lathe([(-2, 4.5, 4.5), (5, 3.6, 3.6, -0.6, 0), (12, 2.4, 2.4, -1.4, 0), (15, 0, 0, -1.6, 0)], 6, "L", axis="z")
    for z, long, turn in ((2.2, 9.5, -20), (5.4, 8.5, 28), (8.6, 7.4, -12), (11.6, 5.6, 34)):
        with s.at(-0.6, 0, z, rz=turn):
            points = [(0, -long * 0.55), (long * 0.5, -long * 0.75), (long * 0.95, -long * 0.32), (long, long * 0.25), (long * 0.62, long * 0.72), (0, long * 0.55)]
            low = [(x * 0.7, y * 0.7, -1.1) for x, y in points]
            mid = [(x, y, 0.5) for x, y in points]
            top = [(x * 0.9, y * 0.9, 1.0) for x, y in points]
            s.loft([low, mid, top], lambda span, _side: colors[0] if span == 0 else colors[3], ends=(colors[0], colors[2]))
    s.rough(0.3, low=-1)
    return s


def coral_pillar(name, note, colors):
    s = Solid(name, note)
    for x, y, high, wide in ((0, 0, 22, 2.8), (4.2, 1.4, 15, 2.3), (-3.6, 2.0, 17, 2.2), (0.6, -4.0, 11, 2.2), (-4.4, -2.4, 7, 1.9)):
        s.lathe(
            [(-1, wide, wide, x, y), (high * 0.35, wide * 0.86, wide * 0.86, x * 1.1, y * 1.1), (high * 0.7, wide * 1.1, wide * 1.1, x * 1.2, y * 1.2), (high * 0.93, wide * 0.8, wide * 0.8, x * 1.25, y * 1.25), (high, 0, 0, x * 1.25, y * 1.25)],
            6,
            lambda span, side: colors[min(3, 1 + span // 2 + (side % 2))] if span else colors[side % 2],
            axis="z",
        )
    s.rough(0.35, low=-0.5)
    return s


def coral_bubble(name, note, colors):
    s = Solid(name, note)
    dice = random.Random(3)
    for k in range(9):
        a, r = TAU * k * 0.382, 1.4 + 1.55 * math.sqrt(k) * 1.1
        size = 3.0 - k * 0.17 + dice.uniform(-0.3, 0.3)
        s.ball((math.cos(a) * r * 0.95, math.sin(a) * r, 4.6 - k * 0.42), (size, size, size), lambda span, side, k=k: colors[2 if (k + span) % 2 else 1] if span < 2 else colors[3], sides=6, levels=2)
    s.lathe([(-1.5, 5.0, 5.0), (2.5, 5.6, 5.6), (4, 3, 3)], 6, colors[0], axis="z")
    return s


def coral_bush(name, note, colors, seed):
    """Lobes like a cauliflower's: short thick branches with round pale ends."""
    s = Solid(name, note)
    dice = random.Random(seed)
    for k in range(10):
        a = TAU * k * 0.382
        out = 0.25 + 0.12 * k
        way = unit((math.cos(a) * out, math.sin(a) * out, 1.0))
        long = 6.8 - k * 0.22 + dice.uniform(-0.5, 0.5)
        end = tuple(way[n] * long for n in range(3))
        s.tube([(way[0], way[1], -0.8), end], [1.0, 1.35], 4, colors[1], ends=(False, False))
        s.gem((end[0], end[1], end[2]), (1.9, 1.9, 1.5), colors[3] if k % 3 == 0 else colors[2])
    return s


def bulb(s, foot, way, size, sides, key, phase=0.0):
    """A round tip: two rings, the upper turned half a side on the lower, a
    point at its top and a small flat underside, along `way` from `foot`.
    Gives its top, which is where a stem that comes in by the foot can end."""
    way = unit(way)
    across = unit(cross(way, (0.0, 0.0, 1.0) if abs(way[2]) < 0.9 else (1.0, 0.0, 0.0)))
    up = cross(way, across)

    def spot(along, out, angle):
        c, n = size * out * math.cos(angle), size * out * math.sin(angle)
        return tuple(foot[k] + way[k] * size * along + across[k] * c + up[k] * n for k in range(3))

    low = [spot(0.2, 0.74, phase + TAU * k / sides) for k in range(sides)]
    high = [spot(1.08, 1.04, phase + TAU * (k + 0.5) / sides) for k in range(sides)]
    top = spot(1.95, 0.0, 0.0)
    under, over = shifted(key, 0, -3), shifted(key, 0, 3)
    s.fan(low[::-1], under)
    for k in range(sides):
        after = (k + 1) % sides
        s.flat(low[k], low[after], high[k], under)
        s.flat(low[after], high[after], high[k], key)
        s.flat(high[k], high[after], top, over)
    return top


def anemone(name, note, base, arm, tip):
    """A round column with a rolled lip, and arms that curl out over it, each
    with a round tip. Four arms in the middle lean, five round them bend, and
    at the rim are six that curl, by turns over and down, and out and up. All swing a little
    to one side. They share one root inside, and each ends inside its tip."""
    s = Solid(name, note)
    s.lathe(
        [(-1, 2.95, 2.95), (2.2, 2.42, 2.42), (2.95, 3.0, 3.0), (3.5, 2.7, 2.7)],
        8,
        lambda span, _side: shifted(base, 0, 4) if span == 2 else base,
        axis="z",
        ends=(False, shifted(arm, 0, -4)),
    )
    dice = random.Random(5)

    def curled(a, swing, places, thick, size, sides):
        """An arm by way of (out, up) places, swinging round by `swing` in all.
        The last place is where its tip begins."""
        path = []
        for n, (out, up) in enumerate(places):
            b = a - swing * (1 - ((n + 1) / len(places)) ** 1.5)
            path.append((math.cos(b) * out, math.sin(b) * out, up))
        end, before = path.pop(), path[-1]
        top = bulb(s, end, tuple(end[n] - before[n] for n in range(3)), size, sides, tip, phase=a)
        tone = lambda span, _side: shifted(arm, 0, (-4, 0, 3, 6)[span + 4 - len(places)])
        s.tube([(0.0, 0.0, -0.6), *path, top], [0.0, *thick, 0.0], 3, tone, ends=(False, False), phase=a)

    for k in range(15):
        up = dice.uniform(-0.2, 0.2)
        if k < 4:
            a, out = TAU * k / 4 + 1.43, 1.3 + 0.55 * (k % 2)
            curled(a, 0.3, [(out * 0.62, 5.0), (out, 6.7 - 0.5 * (k % 2) + up)], [0.44], 0.68, 3)
        elif k < 9:
            a, out = TAU * k / 5 + 0.63, 3.0 + 0.5 * (k % 2)
            curled(a, 0.5, [(out * 0.6, 4.9), (out * 0.95, 5.65 + up), (out * 1.18, 6.15 + up)], [0.48, 0.4], 0.72, 4)
        elif k % 2:
            a = TAU * k / 6 + dice.uniform(-0.1, 0.1)
            curled(a, 0.6, [(2.5, 4.6), (4.1, 5.6 + up), (5.1, 5.2 + up), (5.4, 4.6 + up)], [0.48, 0.43, 0.35], 0.74, 4)
        else:
            a = TAU * k / 6 + dice.uniform(-0.1, 0.1)
            curled(a, 0.6, [(2.6, 4.4), (4.2, 4.7 + up), (5.2, 5.2 + up), (5.5, 5.75 + up)], [0.48, 0.43, 0.35], 0.74, 4)
    return s


def sponge(name, note, colors, inside, high, wide, sides=9):
    s = Solid(name, note)
    s.lathe(
        [(-1.5, wide * 0.62, wide * 0.62), (high * 0.35, wide * 0.95, wide * 0.95), (high * 0.8, wide, wide), (high, wide * 0.84, wide * 0.84), (high - 1.0, wide * 0.6, wide * 0.6), (high * 0.35, wide * 0.4, wide * 0.4)],
        sides,
        lambda span, side: [colors[1] if side % 2 else colors[0], colors[2] if side % 2 else colors[1], colors[2] if side % 2 else colors[1], colors[3], inside][span],
        axis="z",
        ends=(False, BLACK),
    )
    s.rough(0.3, low=-1)
    return s


def whip(name, note, colors):
    """Long thin curls that stand and sway."""
    s = Solid(name, note)
    for k in range(5):
        a = TAU * k / 5 + 0.4
        c, n = math.cos(a), math.sin(a)
        high = 20 + (k * 7) % 11
        s.tube([(c * 0.6, n * 0.6, -0.8), (c * 1.8, n * 1.8, high * 0.4), (c * 1.2, n * 1.2, high * 0.75), (c * 3.4, n * 3.4, high)], [0.55, 0.45, 0.35, 0.0], 3, lambda span, _side: colors[span + 1])
    return s


# Plants.


def kelp():
    s = Solid("kelp", "A stalk of kelp, 50 tall: a stem, blades that lift off it by turns, and floats at their roots.")
    s.placing = ((0.56, 0, 0, 0), (0, 0.56, 0, 0), (0, 0, 0.55, 0))
    path = [(0, 0, -2), (2.2, 0.8, 18), (-1.8, -0.8, 38), (1.8, 0.8, 58), (-0.8, 0, 76), (0, 0, 90)]
    s.tube(path, [1.25, 1.05, 0.9, 0.75, 0.55, 0.0], 5, "f", ends=(False, None))
    # How a blade goes, by turns: over and down, held out, hanging, lifting.
    ways = [(7.5, 0.0, 1.0), (5.0, 5.0, 0.95), (6.5, -5.0, 1.02), (3.5, 8.0, 0.9), (8.5, 2.5, 0.98)]
    for k in range(18):
        z = 6 + k * 4.7
        t = next(n for n in range(5) if path[n + 1][2] >= z)
        p, q = path[t], path[t + 1]
        f = (z - p[2]) / (q[2] - p[2])
        x, y = p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f
        a = k * 2.4
        crown = max(k - 13, 0)
        rise, end, far = ways[k * 3 % 5]
        long = (20.0 - abs(k - 7) * 0.45) * far - crown * 1.3
        key = "i" if k > 12 else "h" if k % 2 else "g"
        ribbon(s, (x, y, z), a, long, 3.3 - crown * 0.2, rise - crown * 0.5, end - crown * 0.8, key, -1 if k % 2 else 1)
        if k % 5 in (0, 2) and k < 17:
            c, n = math.cos(a), math.sin(a)
            bulb(s, (x + c * 0.7, y + n * 0.7, z - 1.3), (c * 0.5, n * 0.5, 1.0), 1.5, 4, ("c", (16, 0)))
    return s


def ribbon(s, root, a, long, wide, rise, end, key, hand):
    """A long ruffled blade off a stem: it lifts by `rise`, ends at `end` and
    curls to one `hand`. Each edge goes up and down in waves, and is up where
    the other is down. One face thick."""
    c, n = math.cos(a), math.sin(a)
    steps = [(0.14, -0.55, 0.4), (0.27, 0.9, -0.7), (0.42, -1.05, -0.8), (0.56, 0.95, 0.9), (0.70, -0.8, 0.9), (0.82, 0.55, -0.7), (0.92, -0.28, -0.3)]
    points = [root]
    for t, side, wave in [*steps, (1.0, 0.0, 0.0)]:
        out = long * t
        across = side * wide + hand * long * 0.34 * (t * t - t * 0.4)
        up = 3.6 * rise * t * (1 - t) + end * t * t + wave
        points.append((root[0] + c * out - n * across, root[1] + n * out + c * across, root[2] + up))
    for k in range(len(points) - 2):
        p, q, r = points[k : k + 3] if k % 2 else (points[k + 1], points[k], points[k + 2])
        s.flat(p, q, r, shifted(key, 0, (0, -2, 3, 4, 0, 2, 6)[k]))


def kelp_plain():
    """The same stalk from far off: its blades, each one face, and no floats."""
    s = Solid("kelp_plain", "The stalk of kelp for far off.")
    s.placing = ((0.56, 0, 0, 0), (0, 0.56, 0, 0), (0, 0, 0.55, 0))
    s.tube([(0, 0, -2), (0.4, 0, 45), (0, 0, 90)], [1.1, 0.9, 0.0], 3, "f", ends=(False, None))
    for k in range(18):
        z, a = 6 + k * 4.7, k * 2.4
        c, n = math.cos(a), math.sin(a)
        long, wide = 19 - abs(k - 7) * 0.7, 4.4
        x, y, up = c * long * 0.6, n * long * 0.6, z + 4.6
        s.flat((0, 0, z), (x - n * wide, y + c * wide, up), (c * long, n * long, z + 3.0), "i" if k > 12 else "h" if k % 2 else "g")
        s.flat((0, 0, z), (c * long, n * long, z + 3.0), (x + n * wide, y - c * wide, up), "i" if k > 12 else "h" if k % 2 else "g")
    return s


def blades(name, note, keys, count, high, lean, wide, bend=0.35):
    """A tuft of blades, each of two joined triangles, one face thick."""
    s = Solid(name, note)
    dice = random.Random(name)
    for k in range(count):
        a = TAU * k * 0.382
        c, n = math.cos(a), math.sin(a)
        h = high * dice.uniform(0.62, 1.0)
        r = 0.4 + 0.34 * math.sqrt(k)
        out = lean * dice.uniform(0.5, 1.0)
        key = keys[k % len(keys)]
        x, y = c * r, n * r
        mid = (x + c * out * bend, y + n * out * bend, h * 0.55)
        s.quad((x - n * wide, y + c * wide, -0.6), (x + n * wide, y - c * wide, -0.6), (mid[0] + n * wide * 0.9, mid[1] - c * wide * 0.9, mid[2]), (mid[0] - n * wide * 0.9, mid[1] + c * wide * 0.9, mid[2]), key)
        s.flat((mid[0] - n * wide * 0.9, mid[1] + c * wide * 0.9, mid[2]), (mid[0] + n * wide * 0.9, mid[1] - c * wide * 0.9, mid[2]), (x + c * out, y + n * out, h), shifted(key, 0, 5))
    return s


def grass(name, note, keys, inner, rim, young, high, lean, wide, hang, seed):
    """A tuft of blades, each narrowing to a long point: `inner` ones stand and
    lean out at the top, `rim` ones come over in an arc whose tip falls by `hang`
    of its height, and `young` short ones grow round the foot. `seed` is one with which no blade
    goes through another."""
    s = Solid(name, note)
    dice = random.Random(f"{name}{seed}")
    # How high, how far out and how wide, each a part of the whole.
    stands = [(0.0, 0.0, 0.8), (0.34, 0.08, 1.0), (0.7, 0.4, 0.74), (1.0, 1.0, 0.0)]
    arches = [(0.0, 0.0, 0.8), (0.44 - hang, 0.09, 1.0), (0.76, 0.33, 0.84), (0.95 + hang / 2, 0.66, 0.5), (1.0 - hang, 1.0, 0.0)]
    short = [(0.0, 0.0, 0.7), (0.55, 0.25, 0.75), (1.0, 1.0, 0.0)]
    for k in range(inner + rim + young):
        a = TAU * k * 0.382 + dice.uniform(-0.2, 0.2)
        r = high * 0.02 + 0.25 + 0.27 * math.sqrt(k)
        if k < inner:
            parts, h, out = stands, 1.0 if k == 1 else dice.uniform(0.74, 0.95), dice.uniform(0.6, 1.0)
        elif k < inner + rim:
            parts, h, out = arches, dice.uniform(0.66, 0.88) - hang * 1.7, dice.uniform(0.88, 1.0)
        else:
            parts, h, out = short, dice.uniform(0.34, 0.46), dice.uniform(0.5, 0.65)
        key = keys[k % len(keys)]
        twist = dice.uniform(0.1, 0.5) * (1 if k % 2 else -1)
        edges = []
        for n, (up, far, w) in enumerate(parts):
            b = a + twist * far
            x = math.cos(a) * r + math.cos(b) * lean * out * far
            y = math.sin(a) * r + math.sin(b) * lean * out * far
            z = -0.6 + (h * high + 0.6) * up
            across = (-math.sin(b) * wide * w, math.cos(b) * wide * w)
            edges.append([(x + across[0], y + across[1], z), (x - across[0], y - across[1], z)])
        for n in range(len(edges) - 1):
            (p, q), (u, v) = edges[n], edges[n + 1]
            shade = shifted(key, 0, 3 * n - 2)
            if n == len(edges) - 2:
                s.flat(p, q, u, shade)
            else:
                s.quad(p, q, v, u, shade)
    return s


def weed_red():
    s = Solid("weed_red", "A red weed: forked fronds, flat and broad at the tips.")
    dark, mid, light = ("u", (4, -8)), ("u", (8, 2)), ("v", (8, 0))

    def frond(root, a, tilt, long, wide, depth):
        """A blade that widens to a notched tip, and forks."""
        c, n = math.cos(a), math.sin(a)
        end = (root[0] + c * math.sin(tilt) * long, root[1] + n * math.sin(tilt) * long, root[2] + math.cos(tilt) * long)
        side = (-n, c, 0)

        def at(p, w, lift=0.0):
            return tuple(p[k] + side[k] * w + (lift if k == 2 else 0) for k in range(3))

        slim, broad = wide * 0.45, wide
        s.quad(at(root, -slim), at(root, slim), at(end, broad), at(end, -broad), [dark, mid, light][depth])
        if depth == 2:
            s.flat(at(end, -broad), at(end, 0.0), at(end, -broad * 0.8, long * 0.4), light)
            s.flat(at(end, 0.0), at(end, broad), at(end, broad * 0.8, long * 0.4), light)
            return
        for way in (-1, 1):
            frond(at(end, way * broad * 0.5), a + way * 0.5, tilt + 0.1, long * 0.75, wide * 0.8, depth + 1)

    for k in range(6):
        frond((0, 0, -0.5), TAU * k / 6 + 0.2, 0.3 + 0.25 * (k % 2), 3.4 - 0.4 * (k % 2), 0.75, 0)
    return s


def glow_weed():
    s = blades("glow_weed", "Bright blades of the trench with a lit bud at the tip of the tallest.", ["6", "5"], 7, 15, 5.0, 0.75)
    for x, y, z in ((0.8, 0.6, 15.6), (-3.8, 2.0, 11.8), (2.6, -3.6, 10.6)):
        s.tube([(x * 0.3, y * 0.3, 0), (x * 0.8, y * 0.8, z * 0.6), (x, y, z)], [0.2, 0.18, 0.15], 3, "5")
        s.gem((x, y, z), (0.9, 0.9, 1.3), lit("7"))
    return s


def glow_bulb():
    s = Solid("glow_bulb", "A stalk of the deep with a hanging lit bulb, 26 tall.")
    s.tube([(0, 0, -1), (-1.2, 0.4, 10), (0.4, 0, 20), (4.6, 0, 24.6), (7.6, 0, 22)], [1.3, 0.9, 0.7, 0.5, 0.3], 5, ("f", (30, -4)))
    s.ball((8.0, 0, 18.6), (2.6, 2.6, 3.2), lambda span, side: lit("7" if span < 2 else "6"), sides=6, levels=2)
    for k in range(4):
        a = TAU * k / 4 + 0.4
        c, n = math.cos(a), math.sin(a)
        s.fan([(0, 0, 0), (c * 3 - n * 1.6, n * 3 + c * 1.6, 2.6), (c * 7, n * 7, 1.6), (c * 3 + n * 1.6, n * 3 - c * 1.6, 2.6)], ("g", (30, -4)) if k % 2 else ("f", (30, 0)))
    return s


def lantern_stalk():
    s = Solid("lantern_stalk", "A stalk of the trench, 40 tall, with lit pods up it.")
    path = [(0, 0, -1), (1.2, 0.4, 13), (-0.8, 0.6, 27), (0.6, 0, 40)]
    s.tube(path, [1.3, 0.9, 0.7, 0.3], 5, ("f", (30, -6)))
    for k in range(6):
        z = 9 + k * 5.4
        a = k * 2.4
        c, n = math.cos(a), math.sin(a)
        size = 1.9 - k * 0.12
        s.tube([(0, 0, z - 1), (c * 2.2, n * 2.2, z + 1.6), (c * 3.2, n * 3.2, z + 0.6)], 0.25, 3, ("g", (30, -4)))
        s.gem((c * 3.2, n * 3.2, z - 1.2), (size * 0.8, size * 0.8, size * 1.2), lit("7" if k % 2 else "6"))
    s.gem((0.6, 0, 40.6), (1.2, 1.2, 1.8), lit("7"))
    return s


def lichen_cap():
    s = Solid("glow_cap", "Caps of the deep that light the ground under them, 12 tall.")
    for x, y, high, wide in ((0, 0, 12, 4.8), (5.0, 2.2, 7.4, 3.4), (-4.2, 3.0, 5.4, 2.8), (1.6, -4.8, 4.2, 2.4)):
        s.tube([(x, y, -1), (x * 1.05, y * 1.05, high - 1.4)], [wide * 0.24, wide * 0.16], 5, ("O", (-20, 0)))
        s.lathe([(high - 1.6, wide * 0.7, wide * 0.7, x, y), (high - 1.2, wide, wide, x, y), (high + 0.4, wide * 0.7, wide * 0.7, x, y), (high + 1.2, 0, 0, x, y)], 8, lambda span, side: lit("7") if span == 0 else ("5" if side % 2 else ("5", (0, 6))), axis="z", ends=(lit("7"), None))
    return s


# What grows round the cobalt, where the light stops: tall, thin and pale, each
# with an outline of its own, for an eye that has only its lamp.

WINE_C = [("u", (6, -10)), ("u", (8, 2)), ("v", (10, 0)), ("x", (8, 0))]
PLUM_C = [("1", (16, 4)), ("2", (18, 6)), ("3", (18, 6)), ("4", (14, 12))]
AMBER_C = [("p", (-10, -4)), ("q", (-12, 0)), ("r", (-10, 4)), ("t", (-6, 0))]
BONE_C = [("N", (-176, 4)), ("O", (-176, 6)), ("8", (0, -4)), "8"]


def sea_pen(name, note, colors, tip=None):
    """Quills on bare stalks: leaves in two rows up a stem that bends, a tall one
    and two young ones by it."""
    s = Solid(name, note)
    for x, y, turn, size, pairs in ((0, 0, 0, 1.0, 8), (4.6, 3.4, 40, 0.62, 6), (-3.4, 4.2, -30, 0.46, 5)):
        with s.at(x, y, 0, rz=turn, size=size):
            path = [(0, 0, -1.5), (0.4, 0, 7), (0.2, 0, 16), (2.6, 0, 26)]
            s.tube(path, [1.3, 0.95, 0.7, 0.0], 4, lambda span, _side: colors[1 if span else 2], ends=(False, None))
            for k in range(pairs):
                t = k / (pairs - 1)
                z = 7.5 + 16.0 * t
                back = 0.3 if z < 16 else 0.2 + 2.4 * ((z - 16) / 10) ** 1.6
                long = 6.6 * math.sin(math.pi * (0.2 + 0.7 * t)) + 0.8
                for side in (-1, 1):
                    end = (back - 1.6, side * long, z + 3.4 + long * 0.22)
                    low, high = (back, 0, z - 1.0), (back, 0, z + 1.4)
                    mid = (back - 0.5, side * long * 0.62, z + 0.6)
                    s.flat(low, mid, high, colors[1 if k % 2 else 0])
                    s.flat(high, mid, end, tip if tip and k % 2 else colors[2 if k % 2 else 3])
    return s


def feather_star(name, note, colors):
    """A star of ten feathered arms that curl up out of a hand of a foot: it sits
    on the top of a rock."""
    s = Solid(name, note)
    s.gem((0, 0, 0.9), (1.7, 1.7, 1.3), colors[0])
    for k in range(10):
        a = TAU * k / 10 + (0.16 if k % 2 else 0)
        c, n = math.cos(a), math.sin(a)
        far, up = (9.8, 7.4) if k % 2 else (6.4, 12.4)
        # Out, up, and the end curled back in, each stretch a barb to either side.
        path = [(0.8, 0.9), (far * 0.52, up * 0.12), (far * 0.86, up * 0.4), (far, up * 0.76), (far * 0.78, up)]
        at = lambda r, z, w: (c * r - n * w, n * r + c * w, z)
        for step in range(4):
            (r, z), (r2, z2) = path[step], path[step + 1]
            wide = (1.5, 2.3, 2.1, 1.3)[step]
            key = colors[1 + (step + k) % 2] if step < 3 else colors[3]
            for side in (-1, 1):
                s.flat(at(r, z, 0), at(r2, z2, 0), at(r2 * 0.72 + r * 0.28, z2 * 0.72 + z * 0.28 + 0.5, side * wide), key)
    return s


def gorgon(name, note, colors, seed):
    """A great sea fan: one flat tree of forks, wide as it is high, that stands
    across the current."""
    s = Solid(name, note)
    dice = random.Random(seed)
    s.lathe([(-2, 3.6, 3.0), (1.6, 1.9, 1.5), (7, 1.2, 1.0, 0.3, 0)], 5, colors[0], axis="z", ends=(False, False))

    bow = lambda x: 1.8 * math.sin(x * 0.12)

    def grow(near, x, z, angle, long, wide, depth):
        """One stretch in the fan's plane from the end of the last, `near`, and
        the two it forks in."""
        c, n = math.cos(angle), math.sin(angle)
        x2, z2 = x + c * long, z + n * long
        if depth == 0:
            s.flat(near[0], near[1], (x2, bow(x2), z2), colors[3])
            return
        slim = wide * 0.78
        end = [(x2 - n * slim, bow(x2), z2 + c * slim), (x2 + n * slim, bow(x2), z2 - c * slim)]
        s.quad(near[0], near[1], end[1], end[0], colors[1 if depth > 2 else 2])
        # The way out from the foot draws it, so the edge comes out round.
        out = math.atan2(z2 - 4, x2)
        for side in (-1, 1):
            grow(end, x2, z2, angle * 0.6 + out * 0.4 + side * (0.3 + 0.06 * depth) * dice.uniform(0.8, 1.15), long * dice.uniform(0.76, 0.93), slim, depth - 1)

    for angle, long in ((2.5, 7.6), (1.62, 8.6), (0.7, 7.4)):
        c, n = math.cos(angle) * 1.1, math.sin(angle) * 1.1
        grow([(0.3 - n, 0, 6.4 + c), (0.3 + n, 0, 6.4 - c)], 0.3, 6.4, angle, long, 1.1, 4)
    return s


def glass_sponge():
    s = Solid("glass_sponge", "Glass sponges: tall pale cups with wide lips, 20 tall, in a stand of three.")
    for x, y, high, wide, lx, ly, turn in ((0, 0, 20, 3.4, 1.6, 0.6, 0.0), (5.2, 3.0, 12.5, 2.8, 2.4, 1.4, 0.5), (-3.6, 4.4, 8.5, 2.3, -1.6, 1.6, 0.9)):
        s.lathe(
            [(-1.5, wide * 0.3, wide * 0.3, x, y), (high * 0.34, wide * 0.85, wide * 0.85, x + lx * 0.3, y + ly * 0.3), (high * 0.76, wide * 1.12, wide * 1.12, x + lx * 0.8, y + ly * 0.8), (high, wide * 1.7, wide * 1.7, x + lx, y + ly), (high * 0.66, wide * 0.7, wide * 0.7, x + lx * 0.7, y + ly * 0.7)],
            6,
            lambda span, side: [("N", (-10, 8)) if side % 2 else ("M", (-10, 6)), BONE_C[3] if side % 2 else ("N", (-10, 6)), BONE_C[3] if side % 2 else ("O", (-10, 4)), ("M", (-10, 2))][span],
            axis="z",
            phase=turn,
            ends=(False, "K"),
        )
    s.rough(0.18, low=-1)
    return s


def black_coral():
    s = Solid("black_coral", "A tree of black coral, 34 tall: a dark stem, and boughs like bottle brushes that hang.")
    dark = ("K", (0, 4))
    path = [(0, 0, -1.5), (1.4, 0.4, 11), (-0.6, -0.4, 21), (0.8, 0.2, 30)]
    s.tube(path, [1.5, 1.05, 0.75, 0.3], 4, dark, ends=(False, None))
    for k, (z, long) in enumerate(((10, 11.0), (13.5, 12.5), (17, 12.0), (20.5, 10.5), (24, 9.0), (27, 7.0), (29.5, 5.0))):
        a = k * 2.4 + 0.3
        c, n = math.cos(a), math.sin(a)
        rise = 4.2 - k * 0.2
        at = lambda r, h: (c * r, n * r, z + h)
        s.tube([at(0.3, 0), at(long * 0.4, rise), at(long * 0.8, rise * 0.3), at(long * 1.02, -long * 0.62)], [0.3, 0.95, 1.2, 0.0], 3, lambda span, side: AMBER_C[1] if span == 0 else AMBER_C[3 if span == 2 and side else 2], ends=(False, None), phase=a)
    s.tube([(0.8, 0.2, 29), (1.2, 0, 31.5), (0.8, 0, 35)], [0.3, 1.0, 0.0], 3, AMBER_C[3], ends=(False, None))
    return s


def tube_anemone(name, note, tube, arm, inner):
    """A tube in the sand, a ring of long arms that fall and a tuft of short ones."""
    s = Solid(name, note)
    s.lathe([(-1.5, 2.0, 2.0), (6.6, 1.5, 1.5, 0.4, 0), (7.6, 2.1, 2.1, 0.5, 0)], 6, tube, axis="z", ends=(False, arm))
    for k in range(13):
        a = TAU * k / 13
        c, n = math.cos(a), math.sin(a)
        far = 9.8 if k % 2 else 7.6
        high = 10.6 if k % 2 else 12.6
        at = lambda r, z, w: (0.5 + c * r - n * w, n * r + c * w, z)
        s.quad(at(1.5, 7.4, -0.45), at(1.5, 7.4, 0.45), at(far * 0.6, high, 0.4), at(far * 0.6, high, -0.4), arm)
        s.flat(at(far * 0.6, high, -0.4), at(far * 0.6, high, 0.4), at(far, high - 6.4, 0), shifted(arm, 0, 8))
    for k in range(7):
        a = TAU * k / 7 + 0.2
        c, n = math.cos(a), math.sin(a)
        s.flat((0.5 + c * 0.7 - n * 0.5, n * 0.7 + c * 0.5, 7.5), (0.5 + c * 0.7 + n * 0.5, n * 0.7 - c * 0.5, 7.5), (0.5 + c * 1.9, n * 1.9, 12.2), inner)
    return s


def droop_coral(name, note, colors, seed):
    """Soft coral that hangs: its foot is at the roof, its origin, and it reaches
    down, a pale trunk that parts into boughs, each thick with small bunches from
    halfway to its end."""
    s = Solid(name, note)
    dice = random.Random(seed)
    s.lathe([(1.6, 1.4, 1.4), (-0.6, 3.6, 3.3), (-3.4, 1.9, 1.8), (-8.0, 1.5, 1.4, 0.3, 0.2)], 5, colors[0], axis="z", ends=(False, None))
    for k, (long, out) in enumerate(((23.0, 1.6), (17.5, 5.6), (19.5, 5.2), (13.5, 6.4), (15.0, 4.6))):
        a = TAU * k * 0.382 + 0.4
        c, n = math.cos(a), math.sin(a)
        high = -3.0 - 1.2 * (k % 3)
        # Out from the trunk, then straight down with the weight of it.
        at = lambda t: (0.3 + c * out * min(1.0, t * 1.7), 0.2 + n * out * min(1.0, t * 1.7), high - (long + high) * t * t ** 0.25)
        s.tube([at(0.0), at(0.5), at(0.95)], [1.0, 0.7, 0.3], 3, colors[1], ends=(False, False), phase=a)
        for j, t in enumerate((0.5, 0.76, 1.0)):
            x, y, z = at(t)
            wide = (2.4, 2.8, 2.1)[j] * dice.uniform(0.88, 1.15)
            turn = a + 2.1 * j
            off = (0.9, 0.8, 0.0)[j]
            s.lathe(
                [(z + wide * 0.75, 0, 0, x, y), (z + wide * 0.1, wide, wide, x + off * math.cos(turn), y + off * math.sin(turn)), (z - wide, wide * 0.3, wide * 0.3, x + off * math.cos(turn), y + off * math.sin(turn))],
                5,
                lambda span, side, j=j: colors[3] if (span + side + j) % 3 == 0 else colors[2],
                axis="z",
                phase=turn,
                ends=(None, colors[2]),
            )
    return s


def net():
    s = Solid("net", "A torn trawl net, 40 wide and 18 high, hung from two bent stakes with floats on its line.")
    for x, lean, high in ((-19, -3.0, 18), (18, 4.0, 14)):
        s.tube([(x, 0, -2), (x + lean * 0.4, 0.6, high * 0.55), (x + lean, 0, high)], [0.9, 0.7, 0.45], 4, RUST, ends=(False, None))
    across, down = 8, 4
    cord = [("b", (-14, -4)), ("c", (6, -14))]

    def knot(i, j):
        """A knot of the net: it sags between the stakes and trails on the sand."""
        t, d = i / across, j / down
        top = 18 + (14 - 18) * t - 7.5 * math.sin(math.pi * t)
        return (-22 + 44 * t + 1.2 * math.sin(j * 2.2 + i), 2.6 * math.sin(i * 1.3) * d + 5.0 * d * d, top * (1 - d * 0.98) + 0.2)

    torn = {(2, 2), (3, 2), (3, 1), (5, 3), (6, 3), (6, 2), (0, 3)}
    for j in range(down + 1):
        for i in range(across + 1):
            p = knot(i, j)
            wide = 0.55 if j == 0 else 0.34
            if i < across and not ((i, j) in torn and (i, j - 1) in torn):
                q = knot(i + 1, j)
                s.quad((p[0], p[1], p[2] - wide), (q[0], q[1], q[2] - wide), (q[0], q[1], q[2] + wide), (p[0], p[1], p[2] + wide), cord[0 if j == 0 else (i + j) % 2])
            if j < down and (i, j) not in torn:
                q = knot(i, j + 1)
                s.quad((p[0] - wide, p[1], p[2]), (p[0] + wide, p[1], p[2]), (q[0] + wide, q[1], q[2]), (q[0] - wide, q[1], q[2]), cord[(i + j) % 2])
    for i in (1, 3, 5, 7):
        x, y, z = knot(i, 0)
        s.gem((x, y, z + 0.8), (1.7, 1.2, 1.2), ORANGE if i % 4 == 1 else ("s", (-30, 0)))
    return s


# Shells.


def clam(name, note, top):
    """One valve of the giant clam; the upper is the lower turned over."""
    s = Solid(name, note)
    count = 9
    rim, mid = [], []
    for k in range(count):
        a = math.radians(-100 + 200 * k / (count - 1))
        r = 9.6 if k % 2 else 8.2
        rim.append((math.cos(a) * r + 1.5, math.sin(a) * r * 1.15, 3.4 if k % 2 else 2.0))
        mid.append((math.cos(a) * r * 0.66 + 0.6, math.sin(a) * r * 0.74, -1.4 if k % 2 else -1.0))
    hinge = (-1.6, 0, 0.4)
    shell = [("N", (-170, 6)), ("O", (-170, 6))]
    for k in range(count - 1):
        s.quad(rim[k], rim[k + 1], mid[k + 1], mid[k], shell[k % 2])
        s.flat(mid[k], mid[k + 1], hinge, shell[(k + 1) % 2])
        inner = [tuple(v * 0.86 if n < 2 else v + 0.1 for n, v in enumerate(p)) for p in (rim[k], rim[k + 1])]
        s.quad(rim[k], rim[k + 1], inner[1], inner[0], VIOLET_C[2] if k % 2 else VIOLET_C[1])
        s.flat(inner[0], inner[1], (0.4, 0, 0.8), VIOLET_C[1] if k % 2 else VIOLET_C[0])
    if not top:
        s.gem((3.6, 0, 2.6), 1.5, "8")
    return s


def clam_whole(name, note, gape):
    """Both valves of a clam, 14 across, open by `gape` degrees."""
    s = Solid(name, note)
    low, top = clam("low", "", False), clam("top", "", True)
    with s.at(0.5, 0, 1.4, size=0.62):
        s.add(low) if gape else s.add(top)
        with s.at(-1.6, 0, 1.0, ry=-gape):
            with s.at(1.6, 0, 1.0 if gape else 3.6, size=(1, 1, -1)):
                s.add(top)
    return s


def shell_spiral():
    s = Solid("shell_spiral", "A spiral shell, empty on the sand, 6 long.")
    s.lathe([(-3.2, 0, 0, 0, 0.4), (-1.5, 0.9, 0.9, 0, 0.8), (0.0, 1.7, 1.7, 0, 1.4), (1.5, 2.2, 2.2, 0, 1.8), (2.7, 1.4, 1.4, 0, 1.4)], 6, lambda span, side: ("e", (-8, 0)) if span % 2 else ("d", (-14, 0)), ends=(None, ("w", (20, 6))))
    return s


# Stone.


def pebbles():
    s = Solid("pebbles", "A few stones on the sand.")
    for x, y, r, key in ((0, 0, 2.2, "M"), (3.6, 1.4, 1.4, "N"), (-2.8, 2.6, 1.2, "M"), (1.4, -3.0, 1.0, "L")):
        s.ball((x, y, r * 0.35), (r, r * 0.8, r * 0.62), key, sides=5, levels=2)
    s.rough(0.25)
    s.mottle(3)
    return s


def arch():
    s = Solid("rock_arch", "A natural arch, 130 wide and 78 high, a gap 74 wide and 52 high under it.")
    path = [(-56, 0, -6), (-54, 2, 18), (-46, 5, 42), (-24, 3, 62), (4, -2, 66), (28, -4, 58), (44, 0, 40), (52, 3, 16), (56, 0, -6)]
    s.tube(path, [17, 14, 13.5, 12, 10.5, 11.5, 13.5, 15, 18], 7, "M")
    s.rough(2.6, low=-4)
    s.mottle(3)
    return s


def reef_arch():
    s = Solid("reef_arch", "A reef's arch, 70 long across +y, an opening 34 wide and 26 high, coral on its back.")
    path = [(0, -27, -4), (1, -26, 10), (0, -20, 25), (-1, -8, 33), (0, 8, 33.5), (1, 20, 26), (0, 26, 11), (0, 27, -4)]
    s.tube(path, [9.5, 8.4, 8, 7.2, 7, 7.8, 8.6, 10], 7, "M")
    s.rough(1.4, low=-3)
    s.mottle(3)
    dice = random.Random(12)
    for k, (y, z) in enumerate(((-24, 32), (-14, 38), (-3, 41), (8, 41), (17, 36), (25, 28))):
        colors = (PINK, GOLD_C, VIOLET_C, ORANGE_C, BLUE_C, PINK)[k]
        s.ball((dice.uniform(-2, 2), y, z - 1.4), (3.4, 3.0, 2.6), lambda span, side, c=colors: c[1 + (span + side) % 3], sides=6, levels=2)
    return s


def rock_shelf():
    s = Solid("rock_shelf", "A shelf of rock that juts from a wall, 40 long along +x and 12 thick, its back at its origin.")
    low = [(-4, -15, -9), (14, -14, -7), (28, -7, -4), (30, 6, -4), (16, 14, -6), (-4, 15, -9)]
    mid = [(-4, -18, 0), (20, -17, 1), (35, -9, 1), (36, 8, 1), (20, 17, 1), (-4, 18, 0)]
    top = [(-4, -16, 3), (18, -15, 3), (32, -8, 2.6), (33, 7, 2.6), (18, 15, 3), (-4, 16, 3)]
    s.loft([low, mid, top], "M", ends=("L", "N"))
    s.rough(1.0)
    s.mottle(3)
    return s


def ember_rock():
    s = rock("ember_rock", "A rock of the vents, 18 wide and 10 high, hot in its cracks.", [(-2, 9.6, 8.6), (3, 9, 8), (7.4, 6, 5.4, 0.6, 0), (10, 2, 2, 1, 0)], 7, ("K", (0, 3)), 0.9)
    for a, z in ((0.3, 2.0), (1.9, 3.0), (3.4, 1.6), (5.0, 2.6)):
        c, n = math.cos(a), math.sin(a)
        s.quad((c * 9.4 - n * 1.6, n * 8.6 + c * 1.6, z - 1.4), (c * 9.7, n * 8.8, z), (c * 8.4, n * 7.6, z + 4.0), (c * 9.3 - n * 0.6, n * 8.5 + c * 0.6, z + 0.8), EMBER_HOT)
    return s


def ribs():
    s = Solid("ribs", "The rib cage of something vast, 150 long along +x and 60 high, half sunk in the trench's floor.")
    bone = lambda span, side: "e" if (span + side) % 2 else ("d", (0, 6))
    spine = [(-75, 0, 14), (-45, 0, 40), (-10, 0, 54), (28, 0, 50), (58, 0, 34), (76, 0, 16)]
    s.tube(spine, [2.0, 4.2, 5.0, 4.8, 4.0, 2.2], 5, bone)
    for k in range(7):
        x = -52 + k * 17.5
        t = next(n for n in range(5) if spine[n + 1][0] >= x)
        p, q = spine[t], spine[t + 1]
        z = p[2] + (q[2] - p[2]) * (x - p[0]) / (q[0] - p[0])
        wide = 20 + 13 * math.sin(math.pi * (k + 0.8) / 7.6)
        for side in (-1, 1):
            if (k, side) == (4, 1):
                s.tube([(x, 0, z), (x - 1, wide * 0.62, z * 0.92), (x - 3, wide * 0.92, z * 0.66)], [2.6, 2.3, 1.4], 4, bone)
                continue
            s.tube([(x, 0, z), (x - 1, side * wide * 0.68, z * 0.94), (x - 3, side * wide, z * 0.5), (x - 6, side * wide * 0.8, -3)], [2.6, 2.4, 2.0, 1.0], 4, bone)
    return s


def scrap_heap():
    s = Solid("scrap_heap", "A heap of ship's scrap, 14 wide and 7 high, to cut up.")
    dice = random.Random(3)
    s.lathe([(-1.5, 7, 6), (1.6, 5.4, 4.8), (3, 2, 2)], 7, "L", axis="z")
    keys = [RUST, RUST_LIGHT, IRON, STEEL_DARK, ("i", (50, -14)), RUST]
    for k in range(9):
        a = TAU * k * 0.382
        r = 1.2 + 0.42 * k
        with s.at(math.cos(a) * r, math.sin(a) * r * 0.85, 3.8 - k * 0.26, rx=dice.uniform(-35, 35), ry=dice.uniform(-45, 45), rz=dice.uniform(0, 180)):
            s.box((0, 0, 0), ((6.5, 1.1, 1.1), (4.6, 3.4, 0.5), (3.2, 2.2, 2.0))[k % 3], keys[k % 6])
    with s.at(1.0, 0.6, 5.2, ry=30):
        s.hoop((0, 0, 0), 1.7, 0.4, 7, RUST_LIGHT, axis="z")
    return s


def spire():
    return rock("rock_spire", "A spire of the drop-off, 96 tall.", [(-6, 22, 20), (10, 19, 17), (30, 16, 15, 2, 1), (34, 18, 16, 2, 1), (56, 11, 11, -2, 3), (60, 12.5, 12, -2, 3), (80, 6, 6, 1, 4), (96, 0, 0, 2, 5)], 7, "M", 2.0)


def stack():
    s = Solid("rock_stack", "Slabs of rock piled in steps, 60 wide and 40 high.")
    for x, y, z, wide, deep, high, turn in ((0, 0, -5, 30, 24, 17, 4), (4, -3, 12, 23, 18, 11, 20), (-3, 2, 23, 16, 13, 9, -12), (2, 0, 32, 9, 8, 7, 30)):
        with s.at(x, y, z, rz=turn):
            s.lathe([(0, wide, deep), (high * 0.7, wide * 0.97, deep * 0.97), (high, wide * 0.8, deep * 0.8)], 7, "M", axis="z", ends=(None, "N"))
    s.rough(1.3, low=-4)
    s.mottle(3)
    return s


def stalagmite(name, note, high, wide, count):
    s = Solid(name, note)
    dice = random.Random(name)
    for k in range(count):
        a = TAU * k * 0.382
        r = 0 if k == 0 else wide * 0.95
        h = high * (1 if k == 0 else dice.uniform(0.35, 0.65))
        w = wide * (1 if k == 0 else 0.6)
        x, y = math.cos(a) * r, math.sin(a) * r
        s.lathe([(-3, w * 1.2, w * 1.2, x, y), (h * 0.12, w * 0.85, w * 0.85, x, y), (h * 0.5, w * 0.5, w * 0.5, x, y), (h * 0.55, w * 0.56, w * 0.56, x, y), (h, 0, 0, x, y)], 6, lambda span, _side: "L" if span < 2 else "M", axis="z")
    s.rough(0.5, low=-1)
    s.mottle(3)
    return s


def column():
    return rock("cave_column", "A cave's column from floor to roof, 90 tall.", [(-4, 15, 14), (6, 10.5, 10), (24, 6.5, 6.5, 1, 0), (44, 5, 5, 1.5, 1), (62, 6.5, 6, 0.5, 1), (80, 10, 10, 0, 0), (90, 15, 14)], 7, "L", 1.1)


def crystals(name, note, dark, mid, light, count=6, high=16):
    s = Solid(name, note)
    dice = random.Random(name)
    s.lathe([(-2, 7, 6.4), (1.6, 6, 5.4), (3.0, 3, 2.6)], 7, "L", axis="z")
    for k in range(count):
        a = TAU * k * 0.382
        lean = 0 if k == 0 else dice.uniform(18, 46)
        h = high * (1 if k == 0 else dice.uniform(0.45, 0.8))
        w = 1.7 * (1.2 if k == 0 else dice.uniform(0.7, 1.0))
        with s.at(math.cos(a) * 2.4 * (k > 0), math.sin(a) * 2.4 * (k > 0), 0, rz=math.degrees(a)):
            with s.at(ry=lean):
                s.lathe([(0, w * 0.8, w * 0.8), (h * 0.78, w, w), (h, 0, 0)], 5, lambda span, side: light if span == 1 and side % 2 else (mid if side % 2 else dark), axis="z")
    return s


# The vents.


def chimney(name, note, high, wide):
    s = Solid(name, note)
    rings = [(-4, wide * 1.5, wide * 1.4), (high * 0.1, wide * 1.05, wide), (high * 0.3, wide * 0.75, wide * 0.75, 1, 0), (high * 0.42, wide * 0.86, wide * 0.8, 1, 0), (high * 0.7, wide * 0.55, wide * 0.55, 0, 1), (high * 0.78, wide * 0.66, wide * 0.62, 0, 1), (high, wide * 0.42, wide * 0.42, 1, 1), (high - 2, wide * 0.24, wide * 0.24, 1, 1)]
    s.lathe(rings, 7, lambda span, side: EMBER_HOT if span == 6 else {0: ("L", (0, -4)), 2: ("p", (-16, -14)), 4: ("p", (-16, -10))}.get(span, ("K", (0, 4 + side % 2 * 3))), axis="z", ends=(None, EMBER_HOT))
    s.rough(wide * 0.07, low=-1)
    # Cracks that show the heat.
    for a, z in ((0.4, 0.2), (2.6, 0.36), (4.6, 0.24)):
        c, n = math.cos(a), math.sin(a)
        r = wide * 0.93
        s.flat((c * r * 1.02 - n * 0.7, n * r * 1.02 + c * 0.7, high * z - 4), (c * r * 1.02 + n * 0.7, n * r * 1.02 - c * 0.7, high * z - 4), (c * r * 0.98, n * r * 0.98, high * z + 5), EMBER_HOT)
    return s


EMBER_HOT = lit(("s", (-24, 0)))


def tube_worms():
    s = Solid("tube_worms", "Worms of the vents: white tubes with red plumes, 15 tall.")
    dice = random.Random(5)
    for k in range(9):
        a = TAU * k * 0.382
        r = 1.5 * math.sqrt(k)
        c, n = math.cos(a), math.sin(a)
        h = 13 - k * 0.8 + dice.uniform(-1, 1)
        x, y = c * r, n * r
        tx, ty = x + c * r * 0.5, y + n * r * 0.5
        s.tube([(x, y, -1), (tx, ty, h)], [0.8, 0.95], 5, CREAM if k % 2 else CREAM_DARK)
        s.lathe([(h - 0.2, 0.5, 0.5, tx, ty), (h + 1.6, 1.3, 1.3, tx, ty), (h + 3.4, 0, 0, tx, ty)], 5, lambda _span, side: ("v", (14, -4)) if side % 2 else ("u", (12, 4)), axis="z")
    return s


# Ore.


def ore_base():
    return rock("ore_base", "The stone an ore's shards stand in.", [(-2.5, 9.6, 8.6), (1.6, 9.0, 8.0), (4.6, 6.4, 5.6, 0.5, 0), (6.0, 3.0, 2.6, 0.8, 0.4)], 7, "L", 0.7)


def shard(name, note, dark, mid, light):
    s = Solid(name, note)
    s.lathe([(-1.5, 1.4, 1.4), (0.5, 1.9, 1.9), (6.4, 2.5, 2.5), (11, 0, 0, 0.6, 0)], 5, lambda span, side: light if span == 2 and side % 2 == 0 else (mid if side % 2 else dark), axis="z")
    return s


def round_shard(name, note, dark, mid, light):
    """A crystal as broad as it is high, all facets, like a cut stone."""
    s = Solid(name, note)
    s.lathe([(-1.5, 1.5, 1.5), (1.4, 3.7, 3.7), (4.8, 4.0, 4.0), (7.6, 2.2, 2.2), (8.6, 0, 0)], 6, lambda span, side: light if (span, side % 3) in ((2, 0), (1, 2)) else (mid if (span + side) % 2 else dark), axis="z")
    return s


def banded_shard(name, note, dark, mid, light):
    """Lumps grown one on another, in bands."""
    s = Solid(name, note)
    s.lathe([(-1.5, 2.4, 2.4), (1.6, 3.9, 3.7), (3.6, 3.3, 3.2, 0.3, 0), (5.8, 3.7, 3.5, 0.5, 0.2), (8.0, 2.4, 2.3, 0.6, 0.3), (9.2, 0, 0, 0.6, 0.3)], 6, lambda span, side: [dark, light, mid, light, dark][span], axis="z", phase=0.3)
    return s


def hulk():
    """What is left of a hull's side: ribs that stand out of the floor over a keel,
    and rust that hangs from them. Its plates are `shard_hull`, four of them."""
    s = Solid("hulk", "A torn piece of a hull on the deep's floor, 46 long and 24 high: ribs on a keel, to cut up. Its plates are `shard_hull`.")
    s.box((0, -9, 0.6), (46, 3.6, 4.8), HULL_R[1], top=RUST)
    for k, x in enumerate((-20, -10, 0, 10, 20)):
        high = (15, 21, 24, 19, 11)[k]
        lean = (0, 1, 2, 0.6, -1)[k]
        path = [(x, -9, 1.5), (x + 0.3, -1.5, 3.2), (x + 0.6, 4.4, high * 0.48), (x + 1.4, 5.0 - lean, high)]
        s.tube(path, [2.0, 1.8, 1.5, 0.7], 4, (HULL_R[0], RUST, HULL_R[1])[k % 3], ends=(False, None))
    # A stringer along them, broken at its end, and the bilge it holds yet.
    s.tube([(-22, 4.2, 7.2), (0, 4.6, 10.6), (13, 4.4, 9.4), (18, 8.4, 6.0)], 1.0, 3, RUST_LIGHT)
    for k in range(4):
        x = -20 + 10 * k
        s.quad((x, -7.2, 1.6), (x + 10, -7.2, 1.6), (x + 10.3, 0.4, 4.0), (x + 0.3, 0.4 + k % 2, 4.4), (HULL_R[2], HULL_R[0], ("M", (-20, 0)), HULL_R[1])[k])
    for x, z, long in ((-15.6, 8.0, 5.0), (-5, 9.6, 7.4), (-2.0, 10.0, 4.6), (5, 9.9, 6.8), (8.4, 9.6, 4.0)):
        s.flat((x - 1.2, 4.4, z), (x + 1.2, 4.4, z), (x, 4.8, z - long), ("q", (-26, -4)))
        s.flat((x, 3.8, z), (x, 5.2, z), (x, 4.8, z - long * 0.8), ("p", (-20, 2)))
    return s


def shard_hull():
    s = Solid("shard_hull", "A plate of a torn hull, 11 wide and 12 high, bent, its paint half gone.")
    low = [(-5.4, 0.0, -1.4), (0.4, 0.9, -1.8), (5.6, -0.2, -1.2)]
    mid = [(-5.8, 0.6, 4.6), (0.2, 1.9, 4.8), (5.4, 0.8, 4.4)]
    top = [(-4.6, 0.0, 10.2), (0.8, 0.8, 11.6), (4.4, -0.8, 8.4)]
    # Red lead under, a band of white, bare and rusted steel: a ship's, not a stone's.
    keys = [[RED, ("u", (12, 4))], [CREAM_DARK, STEEL]]
    back = lambda p: (p[0], p[1] - 0.9, p[2])
    for row, (a, b) in enumerate(((low, mid), (mid, top))):
        for k in range(2):
            s.quad(a[k], a[k + 1], b[k + 1], b[k], keys[row][k])
            s.quad(back(a[k]), back(a[k + 1]), back(b[k + 1]), back(b[k]), HULL_R[(row + k) % 2])
    rim = [*low, mid[2], top[2], top[1], top[0], mid[0]]
    for k in range(8):
        p, q = rim[k], rim[(k + 1) % 8]
        s.quad(p, q, back(q), back(p), RUST_LIGHT)
    return s


def nugget(name, note, dark, mid, light):
    s = Solid(name, note)
    s.ball((0, 0, 1.3), (1.9, 1.5, 1.4), lambda span, side: [dark, mid, light][(span + side) % 3], sides=5, levels=2)
    s.rough(0.25, low=0.1)
    return s


# Wrecked ships: a freighter 90 wide, in pieces that fit together or lie apart.

HULL_R = [("p", (-14, -6)), ("a", (-20, 0)), ("b", (-22, -10)), ("L", (0, 2))]


def wreck_plate_key(dice, clean=("M", (-20, 0))):
    """The color of one plate: painted steel, or one of the rusts."""
    draw = dice.random()
    return HULL_R[0] if draw < 0.22 else HULL_R[1] if draw < 0.5 else HULL_R[2] if draw < 0.62 else clean


def wreck_key(dice):
    """The colors of a hull's plates, one a plate."""
    drawn = {}

    def key(span, side):
        if (span, side) not in drawn:
            drawn[(span, side)] = wreck_plate_key(dice)
        return drawn[(span, side)]

    return key


def ship_ring(x, half, keel, deck):
    return [(x, half, deck), (x, half * 0.97, deck * 0.3 + keel * 0.7), (x, half * 0.6, keel), (x, -half * 0.6, keel), (x, -half * 0.97, deck * 0.3 + keel * 0.7), (x, -half, deck)]


def wreck_bow():
    s = Solid("wreck_bow", "A freighter's bow, 120 long, torn off at x -50 and open there to swim in; its origin is on its keel.")
    dice = random.Random(8)
    outer = [ship_ring(-50, 38, 0, 62), ship_ring(-14, 36, 0, 63), ship_ring(22, 26, 1, 66), ship_ring(50, 12, 6, 71), ship_ring(70, 2, 26, 76)]
    s.loft(outer, wreck_key(dice), ends=(False, None), closed=False)
    inner = [[(x, y * 0.93, max(z, 2.5)) for x, y, z in r] for r in outer[:3]]
    s.loft(inner, ("K", (0, 2)), ends=(False, "K"), closed=False)
    # The deck, open behind, and the torn edge.
    s.quad((-34, 35, 61), (-34, -35, 61), (22, -25, 65), (22, 25, 65), ("M", (-30, -8)))
    s.quad((22, 25, 65), (22, -25, 65), (50, -11.5, 70), (50, 11.5, 70), ("M", (-30, -4)))
    s.flat((50, 11.5, 70), (50, -11.5, 70), (69, 0, 75.5), ("M", (-30, -8)))
    for k, (y, z) in enumerate(((38, 62), (37.5, 44), (36.5, 24), (30, 6), (-30, 6), (-36.5, 24), (-37.5, 44), (-38, 62))):
        reach = 7 + (k * 5) % 9
        s.flat((-50, y, z), (-50, y * 0.95, z - 10 if z > 12 else z), (-50 - reach, y * 0.97, z - 4), HULL_R[k % 3])
    for side in (-1, 1):
        s.box((44, side * 15.5, 58), (7, 2, 7), IRON)
        s.tube([(-30, side * 34, 62), (-30, side * 34, 70), (10, side * 30, 72), (40, side * 17, 75)], 0.7, 3, RUST)
    s.box((28, 0, 69), (9, 15, 6), RUST_LIGHT)
    return s


def wreck_mid():
    s = Solid("wreck_mid", "A freighter's middle, 90 long, its plates gone on one side so that a diver swims in between the ribs.")
    dice = random.Random(4)
    for k in range(6):
        x = -42 + k * 16.8
        s.tube([(x, 38, 62), (x, 37, 22), (x, 24, 3), (x, 0, 2), (x, -24, 3), (x, -37, 22), (x, -38, 46 + (k * 11) % 17)], 1.7, 4, HULL_R[k % 3])
    # Port side whole, the bottom, and a few plates to starboard.
    for k in range(5):
        a, b = -42 + k * 16.8, -42 + (k + 1) * 16.8
        s.quad((a, 38.5, 62), (b, 38.5, 62), (b, 37.5, 22), (a, 37.5, 22), wreck_plate_key(dice))
        s.quad((a, 37.5, 22), (b, 37.5, 22), (b, 24, 1), (a, 24, 1), wreck_plate_key(dice))
        s.quad((a, 24, 1), (b, 24, 1), (b, -24, 1), (a, -24, 1), wreck_plate_key(dice))
        if k in (0, 1, 3):
            s.quad((a, -37.5, 22), (b, -37.5, 22), (b, -24, 1), (a, -24, 1), wreck_plate_key(dice))
        if k in (0, 3):
            s.quad((a, -38.5, 46), (b, -38.5, 44), (b, -37.5, 22), (a, -37.5, 22), wreck_plate_key(dice))
    # A deck half fallen in.
    s.quad((-42, 37, 60), (10, 37, 60), (6, 2, 56), (-42, -4, 58), ("M", (-30, -8)))
    s.quad((10, 37, 60), (42, 37, 60), (36, 8, 38), (6, 2, 56), ("L", (-20, 2)))
    s.box((-14, 14, 8), (18, 14, 12), ("g", (30, -6)))
    s.box((18, 6, 7), (14, 12, 10), RUST_LIGHT)
    return s


def wreck_stern():
    s = Solid("wreck_stern", "A freighter's stern, 100 long, with its rudder, screw and bridge, torn open at x 45.")
    dice = random.Random(6)
    outer = [ship_ring(45, 38, 0, 62), ship_ring(10, 37, 2, 62), ship_ring(-24, 31, 16, 64), ship_ring(-44, 22, 38, 67)]
    s.loft(outer, wreck_key(dice), ends=(False, None), closed=False)
    s.quad((36, 36, 61), (36, -36, 61), (-24, -30, 63), (-24, 30, 63), ("M", (-30, -8)))
    s.quad((-24, 30, 63), (-24, -30, 63), (-44, -21, 66), (-44, 21, 66), ("M", (-30, -4)))
    s.box((2, 0, 76), (34, 46, 28), CREAM_DARK, top=("O", (-170, 4)))
    s.box((4, 0, 98), (22, 40, 16), CREAM_DARK, top=("O", (-170, 4)), taper=(0.85, 0.95))
    for y in (-14, -5, 4, 13):
        s.box((15.0, y, 99), (1.6, 6.5, 6), BLACK)
    for y in (-15, 0, 15):
        s.box((19.2, y, 78), (1.0, 7, 7), BLACK)
    s.lathe([(90, 6, 5, -14, 0), (114, 5, 4, -18, 0)], 8, lambda _span, side: RED if side % 3 else RUST, axis="z", ends=(None, BLACK))
    s.prism([(-32, 4), (-46, 6), (-48, 34), (-36, 32)], -1.6, 1.6, HULL_R[0])
    s.tube([(-10, 0, 9), (-29, 0, 13)], 2.4, 5, IRON)
    for k in range(4):
        with s.at(-29, 0, 13, rx=90 * k + 20):
            s.quad((1, -1.5, 1.5), (-1, 1.5, 1.5), (-2.5, 5, 11), (2, -4, 12), ("q", (-6, 0)))
    for k, (y, z) in enumerate(((38, 62), (37, 40), (34, 18), (-34, 18), (-37, 40), (-38, 62))):
        s.flat((45, y, z), (45, y * 0.96, z - 12), (45 + 6 + (k * 5) % 8, y * 0.97, z - 5), HULL_R[k % 3])
    return s


def container(name, note, key, light, opened):
    s = Solid(name, note)
    s.box((0, 0, 9.6), (48, 19, 19), key, top=light)
    for x in range(-20, 21, 8):
        for side in (-1, 1):
            s.box((x, side * 9.8, 9.6), (3.2, 0.9, 16.4), shifted(key, 0, -5))
    for x in (-23.4, 23.4):
        s.box((x, 0, 9.6), (2.0, 20.4, 20), shifted(key, 0, -10))
    if opened:
        s.quad((24.5, -8.6, 1.4), (24.5, 8.6, 1.4), (24.5, 8.6, 18), (24.5, -8.6, 18), BLACK)
        for side in (-1, 1):
            s.prism([(24.4, side * 9.4), (24.4, side * 8.4), (32.6, side * 15.6), (32.0, side * 16.6)], 0.8, 18.4, key, axis="z")
        s.box((22.0, 2.0, 4.0), (6, 7, 6), WOOD)
    return s


def wreck_plate():
    s = Solid("wreck_plate", "A torn hull plate lying on the sand, 40 across.")
    points = [(-20, -8, 0.4), (-8, -15, 2.0), (9, -13, 4.2), (20, -4, 3.0), (15, 10, 0.8), (-3, 14, 1.8), (-17, 8, 3.0)]
    mid = (0, 0, 3.4)
    for k in range(7):
        p, q = points[k], points[(k + 1) % 7]
        s.flat(p, q, mid, HULL_R[k % 3] if k % 2 else ("M", (-20, 0)))
        s.flat((p[0], p[1], p[2] - 1), (q[0], q[1], q[2] - 1), (0, 0, 2.4), "K")
    for y in (-5, 4):
        s.tube([(-14, y, 2.6), (0, y, 4.6), (14, y, 3.2)], 0.9, 4, RUST)
    return s


def wreck_mast():
    s = Solid("wreck_mast", "A ship's mast with its crow's nest, fallen, 90 long, along +x.")
    s.tube([(0, 0, 2), (40, 1, 5), (88, 0, 9)], [2.6, 2.0, 1.0], 6, HULL_R[1])
    s.box((58, 0.8, 7), (3, 16, 2), HULL_R[0])
    s.lathe([(66, 4.5, 4.5, 0, 8), (72, 5.5, 5.5, 0, 8)], 6, RUST)
    for y in (-7, 7):
        s.tube([(58, y, 7), (12, y * 0.2, 3.6)], 0.4, 3, IRON)
    return s


def barrel():
    s = Solid("barrel", "A steel drum, 8 wide and 11 high, leaning in the sand.")
    with s.at(0, 0, -1.2, rx=9, ry=-7):
        s.lathe([(0, 3.7, 3.7), (3.4, 3.7, 3.7), (3.6, 4.0, 4.0), (8.0, 4.0, 4.0), (8.2, 3.7, 3.7), (12, 3.7, 3.7)], 9, lambda span, side: RUST if (span * 3 + side) % 5 == 0 else (HAZARD if span == 2 else RUST_LIGHT), axis="z", ends=(IRON, IRON))
        s.lathe([(12, 0.7, 0.7, 1.8, 0), (12.4, 0.7, 0.7, 1.8, 0)], 5, STEEL, axis="z")
    return s


def ship_crate():
    s = Solid("crate", "A wooden crate from a wreck, 12 wide and 10 high, one board gone.")
    with s.at(0, 0, -0.6, rx=3, ry=4):
        s.box((0, 0, 5.2), (11, 11, 10.2), ("a", (-8, -10)))
        for side in range(4):
            with s.at(rz=90 * side):
                for k, z in enumerate((1.8, 5.2, 8.6)):
                    if (side, k) != (1, 1):
                        s.box((5.7, 0, z), (0.6, 11.4, 2.9), WOOD if k % 2 else ("b", (-8, -2)))
                s.box((6.0, 5.2, 5.2), (0.9, 1.6, 10.6), ("a", (-8, 0)))
        for k in range(4):
            s.box((0, -4.35 + k * 2.9, 10.5), (11.6, 2.6, 0.6), WOOD if k % 2 else ("b", (-8, -2)))
    return s


def ship_anchor():
    s = Solid("anchor", "A ship's anchor, 24 wide and 20 high, one fluke deep in the sand.")
    with s.at(0, 0, 1.5, rx=16, ry=0, rz=0):
        s.tube([(0, 0, 0), (0, 0, 17)], [1.5, 1.1], 5, RUST)
        s.box((0, 0, 14.0), (1.4, 11, 1.4), IRON)
        s.hoop((0, 0, 18.8), 1.9, 0.5, 6, RUST_LIGHT, axis="y")
        s.tube([(-11, 0, 7.5), (-7.6, 0, 2.2), (0, 0, -0.6), (7.6, 0, 2.2), (11, 0, 7.5)], [0.5, 1.5, 1.8, 1.5, 0.5], 5, RUST)
        for side in (-1, 1):
            s.prism([(side * 12, 9.8), (side * 7.4, 6.6), (side * 9.2, 3.8)], -2.4, 2.4, RUST_LIGHT)
    return s


def light_bar(tone, width, key):
    """The light through the waves: a flat stroke, bright side up."""
    s = Solid(f"light_{tone}_{width}", f"A stroke of the light the waves throw on {tone}, 10 long, flat: the game lays a net of them.")
    w = (0.12, 0.26, 0.42)[width]
    s.fan([(-5.2, 0, 0), (-2.6, -w, 0), (2.2, -w * 0.9, 0), (5.2, 0, 0), (2.8, w, 0), (-1.8, w * 0.8, 0)], key)
    return s


def cay_palm():
    s = Solid("cay_palm", "A palm of the sand cay, 44 tall, leaning along +x, its foot in the sand.")
    trunk = [(0, 0, -4), (1.5, 0, 9), (4.5, 0, 21), (9, 0, 31), (14.5, 0, 38.5)]
    s.tube(trunk, [2.4, 1.7, 1.45, 1.25, 1.1], 5, lambda span, _side: (DRIFT, WOOD)[span % 2])
    hx, hz = 14.5, 38.5
    for k in range(3):
        a = TAU * k / 3 + 0.5
        s.gem((hx + math.cos(a) * 1.5, math.sin(a) * 1.5, hz - 1.6), 1.3, ("b", (0, -6)))
    for k in range(8):
        a = TAU * k / 8 + (0.2 if k % 2 else 0)
        c, n = math.cos(a), math.sin(a)
        far, up, drop = (17, 5.5, -3) if k % 2 else (15, 2.5, -9)
        w = 2.7
        root, mid, tip = (hx, 0, hz), (hx + c * far * 0.5, n * far * 0.5, hz + up), (hx + c * far, n * far, hz + drop)
        for side, dark, light in ((1, "g", "h"), (-1, "h", "i")):
            edge = (mid[0] - n * w * side, mid[1] + c * w * side, mid[2] - 1.6)
            s.flat(root, mid, edge, light)
            s.flat(mid, tip, edge, dark)
    return s


# What the light falls on, and the color it makes of it.
LIGHTS = (("sand", ("e", (4, 7))), ("rock", ("O", (0, 5))), ("weed", ("i", (0, 6))))

DRIFT = ("c", (-6, -4))


def cay_camp():
    s = Solid("cay_camp", "What lies on the sand cay: a pole with a pennant, a long bleached log, stones and a half buried crate, 60 wide.")
    s.tube([(0, 0, -3), (0.6, 0, 25)], [0.7, 0.5], 4, WOOD)
    s.flat((0.6, 0, 24.6), (0.6, 0, 18.4), (12, 2.2, 20.6), ORANGE)
    s.tube([(-26, -8, 0.6), (-12, -13, 1.6), (4, -14, 1.2)], [1.2, 1.9, 1.5], 5, DRIFT)
    s.tube([(-10, -13.4, 2), (-7, -17, 6.4)], [0.9, 0.3], 4, DRIFT)
    with s.at(11, 5, 0.4, rx=14, ry=-10, rz=24):
        s.box((0, 0, 0.5), (8, 6, 5), WOOD, top=DRIFT)
        s.box((0, 0, 0.6), (1.2, 6.3, 5.4), IRON)
    for x, y, r, h in ((-14, 10, 4.6, 3.4), (-20, 7, 2.8, 2.2), (-10.5, 14, 2.2, 1.6), (22, -9, 3.8, 2.8)):
        s.lathe([(-1.5, r, r * 0.86, x, y), (h * 0.55, r * 0.8, r * 0.72, x, y), (h, 0, 0, x + 0.4, y)], 6, ("N", (0, 0)), axis="z", phase=r)
    return s


def pipe():
    s = Solid("wreck_pipe", "Ship's pipes with a valve wheel, bent.")
    s.tube([(-14, 0, 1.6), (-4, 0, 1.6), (0, 0, 5), (0, 2, 13)], 1.5, 6, RUST_LIGHT)
    s.tube([(-13, 4, 1.2), (12, 3, 1.2)], 1.1, 6, IRON)
    s.hoop((-8, 0, 4.4), 2.0, 0.35, 6, RED, axis="z")
    s.box((-8, 0, 3.4), (0.8, 0.8, 2.4), IRON)
    return s


SOLIDS = [
    coral_fan("coral_fan", "A sea fan in pink, 17 tall.", PINK),
    coral_fan("coral_fan_o", "The sea fan in orange.", ORANGE_C),
    coral_fan("coral_fan_v", "The sea fan in violet.", VIOLET_C),
    coral_stag("coral_stag", "A stag coral, all forks, in gold.", GOLD_C, 2),
    coral_stag("coral_stag_b", "Another stag coral, in blue.", BLUE_C, 5),
    coral_stag("coral_stag_p", "Another stag coral, in pink.", PINK, 9),
    coral_tube("coral_tube", "Five tubes of coral with dark mouths, violet.", VIOLET_C, "1"),
    coral_tube("coral_tube_o", "The tubes in orange.", ORANGE_C, ("u", (20, -12))),
    coral_brain("coral_brain", "A dome of grooved coral.", ORANGE_C),
    coral_brain("coral_brain_g", "The dome in green.", LIME_C),
    puff(0, "K"),
    puff(1, "L"),
    puff(2, ("L", (0, 8))),
    coral_table("coral_table", "A table coral: three plates on a stem, 27 wide.", BLUE_C),
    coral_table("coral_table_p", "The table coral in pink.", PINK),
    coral_shelf("coral_shelf", "Shelves of coral climbing a stone.", ORANGE_C),
    coral_shelf("coral_shelf_v", "The shelves in violet.", VIOLET_C),
    coral_pillar("coral_pillar", "Fingers of coral, 22 tall.", GOLD_C),
    coral_pillar("coral_pillar_p", "The fingers in pink.", PINK),
    coral_bubble("coral_bubble", "A mound of round coral.", LIME_C),
    coral_bush("coral_bush", "A bush of blunt coral.", PINK, 4),
    coral_bush("coral_bush_v", "The bush in violet.", VIOLET_C, 7),
    anemone("anemone", "An anemone with lit tips.", VIOLET_C[0], ("i", (20, 4)), VIOLET_C[3]),
    anemone("anemone_o", "An anemone in orange.", ORANGE_C[0], ORANGE_C[2], ("e", None)),
    sponge("sponge_barrel", "A barrel sponge, 14 tall.", ORANGE_C, ORANGE_C[0], 14, 6.6),
    sponge("sponge_vase", "A tall sponge, 19 tall.", GOLD_C, GOLD_C[0], 19, 4.4, 7),
    sponge("sponge", "A sponge, 12 wide and 16 high.", GOLD_C, GOLD_C[0], 16, 5.8, 8),
    whip("sea_whip", "Whips of coral, 30 tall, that sway.", PINK),
    kelp(),
    kelp_plain(),
    grass("sea_grass", "A tuft of sea grass, 7 tall.", ["h", "i", "g"], 6, 6, 4, 7.5, 2.95, 0.42, 0.1, 281),
    grass("sea_grass_tall", "Tall sea grass, 16 tall.", ["g", "h", ("h", (-14, 0))], 5, 5, 4, 16, 3.9, 0.52, 0.0, 211),
    blades("weed_ribbon", "Broad ribbons of brown weed, 22 tall.", [("h", (-48, -8)), ("g", (-52, 0)), ("h", (-40, -2))], 8, 22, 6.0, 1.3),
    weed_red(),
    glow_weed(),
    glow_bulb(),
    lantern_stalk(),
    lichen_cap(),
    sea_pen("sea_pen", "Sea pens, quills that stand in the sand, 27 tall, in amber.", AMBER_C),
    sea_pen("sea_pen_v", "The sea pens in plum.", PLUM_C),
    sea_pen("sea_pen_lit", "The sea pens with lit edges, pale.", [("5", (30, -20)), ("5", (30, -12)), ("5", (24, 2)), ("6", (20, -6))], lit(("6", (16, 4)))),
    feather_star("feather_star", "A feather star, 20 wide and 11 high, on top of a rock, wine red.", WINE_C),
    feather_star("feather_star_g", "The feather star in gold.", AMBER_C),
    gorgon("gorgon", "A great sea fan, 40 wide and 38 high, wine red.", WINE_C, 3),
    gorgon("gorgon_v", "The great sea fan in plum.", PLUM_C, 8),
    glass_sponge(),
    black_coral(),
    tube_anemone("tube_anemone", "A tube anemone, 20 wide and 13 high: long plum arms and a pale tuft.", ("a", (-16, 0)), PLUM_C[2], ("i", (-20, 14))),
    tube_anemone("tube_anemone_o", "The tube anemone in rust and white.", ("a", (-16, 0)), ("q", (-22, 2)), ("e", (0, -6))),
    droop_coral("droop_coral", "Soft coral that hangs from a roof, its origin at its foot, 24 long, rose.", [("x", (-16, 0)), ("x", (-6, 4)), ("v", (-6, 0)), ("w", (-8, 2))], 4),
    droop_coral("droop_coral_w", "The hanging soft coral in white and plum.", [BONE_C[0], BONE_C[1], PLUM_C[1], PLUM_C[2]], 9),
    net(),
    clam_whole("clam", "A giant clam open, its pearl in it, 14 across, open to +x.", 38),
    clam_whole("clam_shut", "The clam shut.", 0),
    clam("clam_low", "The giant clam's lower shell with its pearl, 21 across, open to +x.", False),
    clam("clam_top", "The giant clam's upper shell: draw it turned over about x, tipped open about y.", True),
    shell_spiral(),
    rock("rock_a", "A rock, 24 wide and 14 high.", [(-3, 12.6, 10.6), (1.5, 12, 10), (6.5, 10.4, 8.6, 1, -1), (11, 6.4, 5.2, 2, 0), (13.4, 2.4, 2, 2, 1)], 7, "M", 0.9),
    rock("rock_b", "A low slab, 28 wide and 8 high.", [(-3, 14.4, 9.6), (1, 14, 9), (5, 12.4, 8, -1, 1), (7.8, 7, 5, -2, 0)], 7, "M", 0.8),
    rock("rock_c", "A split rock, 26 wide and 18 high.", [(-3, 13, 9), (4, 12, 8.6), (9, 12.6, 9, 1, 0), (15, 8, 5, 3, 0), (18, 3, 2, 4, 0)], 6, "M", 1.4, phase=0.4),
    rock("boulder", "A tall dark stone of the deep, 34 high.", [(-3, 10, 10), (4, 9.6, 9.2), (14, 8.4, 7.6, 1, 1), (25, 5.6, 5.4, -1, 2), (31, 2.6, 2.4, -0.4, 2.6), (34, 0, 0, 0, 3)], 7, "L", 0.9),
    pebbles(),
    arch(),
    reef_arch(),
    rock_shelf(),
    ember_rock(),
    ribs(),
    scrap_heap(),
    spire(),
    stack(),
    stalagmite("stalagmite", "Cave stone that stands, 26 tall. Turned over it hangs from a roof.", 26, 5.0, 4),
    stalagmite("stalagmite_tall", "Taller cave stone, 52 tall.", 52, 8.0, 3),
    column(),
    crystals("crystal_blue", "Crystals of the caves, blue, 16 tall.", ("5", (46, -10)), ("5", (46, 0)), lit(("6", (46, 0))), 7, 16),
    crystals("crystal_rose", "Crystals of the caves, rose, 16 tall.", ("2", (30, 0)), ("3", (30, 0)), lit(("4", (30, 6))), 6, 16),
    crystals("crystal_lit", "Crystals of the trench, lit, 20 tall.", "5", lit("6"), lit("7"), 7, 20),
    chimney("vent", "A vent's chimney, 46 tall: its mouth is at (1, 1, 45).", 46, 11),
    chimney("vent_small", "A small vent, 20 tall: its mouth is at (1, 1, 19).", 20, 6.5),
    tube_worms(),
    ore_base(),
    shard("shard_copper", "A shard of copper ore.", ("q", (-18, -6)), ("r", (-18, 0)), ("s", (-18, 2))),
    shard("shard_cobalt", "A shard of cobalt ore.", ("5", (46, -10)), ("5", (46, 2)), ("6", (46, 0))),
    shard("shard_lumen", "A shard of lumen, the trench's ore.", "5", lit("6"), lit("7")),
    shard("shard_iron", "A shard of iron ore.", ("p", (-16, -6)), ("q", (-24, -4)), ("N", None)),
    shard("shard_quartz", "A shard of silica, for glass.", ("O", (-20, 0)), ("O", (-10, 12)), "8"),
    shard("shard_sulfur", "A shard of sulfur, from the vents.", ("q", (10, 0)), ("s", (8, -6)), ("t", (10, 0))),
    round_shard("shard_garnet", "A crystal of garnet, the shallows' red stone.", ("u", (16, -10)), ("u", (17, 0)), ("v", (15, 0))),
    banded_shard("shard_jade", "Lumps of jade in bands, from round the cobalt.", ("g", (-6, -4)), ("h", (-14, 0)), ("i", (-22, 16))),
    hulk(),
    shard_hull(),
    shard("shard_ember", "A shard of ember, the vents' ore.", ("u", (16, -8)), ("r", (-30, 0)), lit(("s", (-20, 4)))),
    nugget("ore_copper", "A loose piece of copper ore.", ("q", (-18, -6)), ("r", (-18, 0)), ("s", (-18, 2))),
    nugget("ore_cobalt", "A loose piece of cobalt ore.", ("5", (46, -10)), ("5", (46, 2)), ("6", (46, 0))),
    nugget("ore_lumen", "A loose piece of lumen.", "5", lit("6"), lit("7")),
    nugget("ore_iron", "A loose piece of iron ore.", ("p", (-16, -6)), ("L", None), ("N", None)),
    nugget("ore_quartz", "A loose piece of silica.", ("O", (-20, 0)), ("O", (-10, 12)), "8"),
    nugget("ore_sulfur", "A loose piece of sulfur.", ("q", (10, 0)), ("s", (8, -6)), ("t", (10, 0))),
    nugget("ore_garnet", "A loose piece of garnet.", ("u", (16, -10)), ("u", (17, 0)), ("v", (15, 0))),
    nugget("ore_jade", "A loose piece of jade.", ("g", (-6, -4)), ("h", (-14, 0)), ("i", (-22, 16))),
    nugget("ore_ember", "A loose piece of ember.", ("u", (16, -8)), lit(("r", (-30, 0))), lit(("s", (-20, 4)))),
    *(light_bar(tone, width, key) for tone, key in LIGHTS for width in range(3)),
    cay_palm(),
    cay_camp(),
    wreck_bow(),
    wreck_mid(),
    wreck_stern(),
    container("container", "A shipping container, 48 long, shut.", ("i", (50, -14)), ("i", (50, -4)), False),
    container("container_open", "A container with its doors open.", RUST_LIGHT, ORANGE, True),
    wreck_plate(),
    wreck_mast(),
    barrel(),
    ship_crate(),
    ship_anchor(),
    pipe(),
]
