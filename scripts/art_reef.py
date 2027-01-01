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


def grown(s, path, radii, sides, key, start=None, ends=(False, None)):
    """As `tube`, but one can go on from another's end with no seam: `start` is
    what this gave for that one, its last ring and the way across it."""
    rings, across = ([start[0]], start[1]) if start else ([], None)
    for k in range(1 if start else 0, len(path)):
        p, a, b = path[k], path[max(k - 1, 0)], path[min(k + 1, len(path) - 1)]
        along = unit(tuple(b[n] - a[n] for n in range(3)))
        if across is None:
            across = (0.0, 1.0, 0.0) if abs(along[1]) < 0.8 else (1.0, 0.0, 0.0)
        dot = sum(across[n] * along[n] for n in range(3))
        across = unit(tuple(across[n] - along[n] * dot for n in range(3)))
        up = cross(along, across)
        if radii[k] == 0:
            rings.append([p])
            continue
        turns = [(math.cos(TAU * n / sides) * radii[k], math.sin(TAU * n / sides) * radii[k]) for n in range(sides)]
        rings.append([tuple(p[n] + across[n] * c + up[n] * t for n in range(3)) for c, t in turns])
    s.loft(rings, key, ends)
    return rings[-1], across


def branch(s, start, way, long, thick, depth, colors, dice, spread, lift=0.0, held=None, sides=4):
    """A branch that forks: each fork shorter and thinner, its end pale and blunt.
    The first fork goes on from the branch's own end, `held`, and the others come
    out of it. Each bows a little, out and then up."""
    end = tuple(start[n] + way[n] * long for n in range(3))
    key = colors[3] if depth == 0 else colors[min(2, 1 + (depth % 2))]
    on = lambda t, sag: tuple(start[n] + way[n] * long * t - (sag if n == 2 else 0) for n in range(3))
    if depth == 0:
        grown(s, [start, on(0.76, 0.1), end], [thick, thick * 0.84, 0.0], sides, key, held)
        return
    path, radii = [start, on(0.5, 0.07 * long), end], [thick, thick * 0.84, thick * 0.78]
    if depth == 1:
        del path[1], radii[1]
    held = grown(s, path, radii, 4, key, held, (False, False))
    side = unit(cross(way, (0.31, 0.77, 0.21)))
    turn = dice.uniform(0, TAU)
    up = cross(way, side)
    for k in range(2 if depth > 1 or dice.random() < 0.6 else 3):
        a = turn + TAU * k / 2 + dice.uniform(-0.4, 0.4)
        lean = spread * dice.uniform(0.75, 1.2)
        out = unit(tuple(way[n] + (side[n] * math.cos(a) + up[n] * math.sin(a)) * lean + (lift if n == 2 else 0) for n in range(3)))
        branch(s, end, out, long * dice.uniform(0.62, 0.85), thick * 0.74, depth - 1, colors, dice, spread, lift, None if k else held, 3 if k == 2 else 4)


def coral_stag(name, note, colors, seed):
    s = Solid(name, note)
    dice = random.Random(seed)
    for k in range(4):
        a = TAU * k / 4 + dice.uniform(-0.3, 0.3)
        way = unit((math.cos(a) * 0.52, math.sin(a) * 0.52, 1.0))
        branch(s, (math.cos(a) * 0.8, math.sin(a) * 0.8, -0.73), way, 6.2, 1.15, 2, colors, dice, 0.66, 0.3)
    return s


def coral_fan(name, note, colors):
    """A fan on a stem, in two planes: a dark palm, broad ribs with a leaf-shaped
    gap between each two, and a growing edge in pale lobes."""
    s = Solid(name, note)
    s.tube([(0, 0, -1), (0, 0, 1.2), (0, 0, 3.4)], [1.1, 0.75, 0.9], 5, colors[0])
    for turn, reach in ((0, 1.0), (68, 0.7)):
        with s.at(rz=turn, size=reach):
            angles = [20, 44, 66, 88, 110, 133, 158]
            lengths = [10.2, 13.3, 15.6, 16.0, 14.8, 12.3, 9.3]
            if reach < 1.0:
                angles, lengths = angles[::2], lengths[::2]

            def on(a, r, wave=0.0):
                """A place of the fan by its angle and how far from the root."""
                c, n = math.cos(math.radians(a)), math.sin(math.radians(a))
                return (c * r, c * (0.25 + 0.115 * r) + wave, 2.4 + n * r)

            inner = [on(a, r * 0.42) for a, r in zip(angles, lengths)]
            outer = [on(a, r * 0.97) for a, r in zip(angles, lengths)]
            last = len(angles) - 2
            for k in range(last + 1):
                dark, light = colors[1 if k % 2 else 0], colors[2 if k % 2 else 1]
                a, b, r, t = angles[k], angles[k + 1], lengths[k], lengths[k + 1]
                mid, far = (a + b) / 2, (r + t) / 2
                s.flat((0, 0, 2.4), inner[k], inner[k + 1], dark)
                if reach == 1.0:
                    wide = (b - a) * 0.27
                    low, high = on(mid, far * 0.5), on(mid, far * 0.88)
                    left, right = on(mid - wide, far * 0.72), on(mid + wide, far * 0.72)
                    s.flat(inner[k], inner[k + 1], low, light)
                    s.flat(outer[k + 1], outer[k], high, colors[2])
                    s.fan([left, outer[k], inner[k], low], light)
                    s.flat(left, high, outer[k], light)
                    s.fan([right, low, inner[k + 1], outer[k + 1]], light)
                    s.flat(right, outer[k + 1], high, light)
                else:
                    s.quad(inner[k], inner[k + 1], outer[k + 1], outer[k], light)
                lobe = [
                    on(a + (b - a) * 0.24, (r * 0.76 + t * 0.24) * (1.075 if 0 < k < last else 1.03), 0.2),
                    on(a + (b - a) * 0.76, (r * 0.24 + t * 0.76) * (1.075 if k < last else 1.0), 0.2),
                ]
                s.fan([outer[k], outer[k + 1], lobe[1], lobe[0]], colors[3])
    return s


def coral_tube(name, note, colors, inside):
    """Tubes that widen in steps to a soft pale lip, each hollow and dark."""
    s = Solid(name, note)
    for x, y, high, wide, lx, ly in ((0, 0, 15, 2.5, 0.6, -0.4), (4.4, 1.8, 9.5, 2.1, 1.8, 0.8), (-3.4, 3.2, 11.5, 2.0, -1.2, 1.4), (-1.8, -4.0, 7.0, 1.9, -0.6, -1.6), (3.6, -3.4, 5.0, 1.7, 1.2, -0.8)):
        on = lambda z, r, t: (z, wide * r, wide * r, x + lx * t, y + ly * t)
        s.lathe(
            [on(-1, 0.7, 0), on(high * 0.5, 0.86, 0.36), on(high * 0.84, 0.92, 0.76), on(high - 0.55, 1.13, 0.96), on(high, 0.96, 1), on(high - 0.7, 0.7, 0.97), on(high - 3.0, 0, 0.8)],
            8,
            lambda span, side: [colors[(side // 2) % 2], colors[1 + (side // 2) % 2], colors[2], colors[3], colors[3], inside][span],
            axis="z",
            phase=math.pi / 8,
            ends=(False, None),
        )
    return s


def coral_brain(name, note, colors):
    """A dome of soft folds with narrow grooves between them, that all wander the
    same way as they climb and run together in a pale crown."""
    s = Solid(name, note)
    # How wide each fold is, and how far each level has wandered, in folds.
    wide = (1.0, 1.15, 0.9, 1.1, 0.95, 1.1, 0.85, 1.05, 0.9)
    whole = sum(wide)
    at = [sum(wide[:k]) / whole for k in range(len(wide))]
    rings = []
    for z, rx, ry, wander, deep in ((-1.5, 7.4, 6.5, 0.0, 0.04), (1.3, 8.65, 7.35, 0.26, 0.065), (4.5, 8.05, 6.85, -0.18, 0.075), (6.95, 5.6, 4.8, 0.3, 0.09)):
        ring = []
        for k, fold in enumerate(wide):
            for part, r in ((0.0, 1 - deep), (0.18, 1.0), (0.82, 1.0)):
                a = TAU * (at[k] + (part * fold + wander) / whole)
                ring.append((math.cos(a) * rx * r, math.sin(a) * ry * r, z))
        rings.append(ring)
    groove = (colors[0], colors[1], shifted(colors[2], 0, -5))
    s.loft(rings, lambda span, side: colors[span + 1] if side % 3 == 1 else groove[span], ends=(colors[0], False))
    top, count = rings[-1], len(wide)
    crown = [(math.cos(TAU * (a + 0.07)) * 2.7, math.sin(TAU * (a + 0.07)) * 2.4, 8.15) for a in at]
    for k in range(count):
        after = (k + 1) % count
        g, a, b, h = top[k * 3], top[k * 3 + 1], top[k * 3 + 2], top[after * 3]
        s.flat(g, a, crown[k], groove[2])
        s.flat(a, b, crown[k], colors[3])
        s.flat(b, h, crown[k], groove[2])
        s.flat(crown[k], h, crown[after], colors[3])
        s.flat(crown[k], crown[after], (0, 0, 8.5), colors[3])
    s.rough(0.1, low=-1)
    return s


def coral_table(name, note, colors):
    """Plates on a stem, one over another, each dished, with a rim that ripples
    and a pale growing edge."""
    s = Solid(name, note)
    s.lathe([(-1.5, 3.0, 3.0), (1.5, 1.9, 1.9), (5.0, 1.7, 1.7), (8.0, 3.4, 3.2)], 7, colors[0], axis="z", ends=(None, False))
    s.lathe([(8.4, 2.0, 2.0, 3.4, 1.5), (11.2, 2.2, 2.0, 4.2, 1.9)], 6, colors[0], axis="z", ends=(False, False))
    for n, (x, y, z, wide, deep, turn, sides) in enumerate(((0, 0, 8.0, 13.5, 11.0, 0, 16), (4.5, 2.0, 12.0, 8.5, 7.5, 0.5, 12), (-7.0, -3.5, 5.2, 6.2, 5.0, 0.9, 10))):
        rings = []
        for up, out, ripple in ((-1.0, 0.34, 0.0), (0.15, 0.8, 0.4), (0.95, 1.0, 1.0), (1.5, 0.9, 0.7), (1.0, 0.45, 0.1)):
            ring = []
            for k in range(sides):
                a = turn + TAU * k / sides
                wave = ripple * (1 if k % 2 else -1)
                r = out * (1 + 0.045 * wave + 0.03 * ripple * math.sin(3 * a + n * 2))
                ring.append((x + math.cos(a) * wide * r, y + math.sin(a) * deep * r, z + up + 0.4 * wave + 0.25 * ripple * math.sin(2 * a + n)))
            rings.append(ring)
        s.loft(rings, lambda span, side: [colors[0], colors[1], colors[3], colors[2 if (side // 2) % 2 else 1]][span], ends=(None if n else colors[0], False))
        s.loft([rings[-1], [(x, y, z + 0.8)]], colors[1], ends=(False, None))
    s.rough(0.2, low=-1)
    return s


def puff(number, key):
    """A lump of smoke 1 across, so its scale is its size."""
    s = Solid(f"puff_{number}", "A lump of a vent's smoke, 1 across: its scale is its size.")
    s.ball((0, 0, 0), (0.5, 0.46, 0.44), lambda span, side: key, sides=5, levels=2, phase=number)
    s.rough(0.07, seed=number + 3)
    return s


def coral_shelf(name, note, colors):
    """Half plates climbing a stone, each with a scalloped pale edge: a wall's or
    a rock's coral."""
    s = Solid(name, note)
    s.lathe([(-2, 4.5, 4.5), (2, 4.2, 4.0, -0.2, 0), (7, 3.4, 3.4, -0.9, 0), (12, 2.3, 2.3, -1.4, 0), (15, 0, 0, -1.6, 0)], 7, "L", axis="z", phase=math.pi)
    for n, (z, long, turn) in enumerate(((2.2, 9.5, -20), (5.4, 8.5, 28), (8.6, 7.4, -12), (11.6, 5.6, 34))):
        with s.at(-0.6, 0, z, rz=turn):
            points = [(0, -0.56), (0.34, -0.76), (0.66, -0.66), (0.9, -0.34), (1.0, 0.0), (0.95, 0.34), (0.7, 0.64), (0.36, 0.72), (0, 0.56)]
            wave = lambda k: 0.0 if k in (0, 8) else 0.28 if (k + n) % 2 else -0.28
            ring = lambda out, up, share: [(x * long * (out + 0.03 * wave(k)), y * long * out, up + wave(k) * share) for k, (x, y) in enumerate(points)]
            low, mid, top, dip = ring(0.66, -1.1, 0), ring(1.02, 0.2, 1), ring(0.95, 0.95, 1), ring(0.7, 0.7, 0.4)
            s.loft([low, mid, top, dip], lambda span, _side: colors[(0, 3, 3)[span]], ends=(colors[0], colors[2]))
    s.rough(0.2, low=-1)
    return s


def coral_pillar(name, note, colors):
    """Fingers that swell and narrow as they grow, with round pale ends, and a
    young one budding from the tallest."""
    s = Solid(name, note)
    tone = lambda first: lambda span, side: colors[min(3, first + span // 2 + (side // 2) % 2)] if span + first > 1 else colors[(side // 2) % 2]
    for x, y, high, wide in ((0, 0, 22, 2.8), (4.2, 1.4, 15, 2.3), (-3.6, 2.0, 17, 2.2), (0.6, -4.0, 11, 2.2), (-4.4, -2.4, 7, 1.9)):
        on = lambda t, r: (high * t, wide * r, wide * r, x * (1 + 0.36 * t), y * (1 + 0.2 * t))
        s.lathe([(-1, wide, wide, x, y), on(0.34, 0.84), on(0.66, 1.12), on(0.86, 0.96), on(0.965, 0.58), on(1.0, 0)], 8, tone(1), axis="z", phase=math.pi / 8)
    s.tube([(1.0, -0.4, 8.0), (3.0, -2.2, 10.6), (3.6, -2.7, 13.4), (3.7, -2.8, 14.6)], [1.1, 1.35, 1.2, 0], 7, tone(2), ends=(False, None))
    s.rough(0.22, low=-0.5)
    return s


def coral_bubble(name, note, colors):
    """A mound of round lobes, each pale on its crown."""
    s = Solid(name, note)
    dice = random.Random(3)
    for k in range(9):
        a, r = TAU * k * 0.382, 1.4 + 1.55 * math.sqrt(k) * 1.1
        size = 3.0 - k * 0.17 + dice.uniform(-0.3, 0.3)
        x, y, z = math.cos(a) * r * 0.95, math.sin(a) * r * 0.96, 4.6 - k * 0.42
        wide = size * (1.0 if k < 4 else 0.9)
        on = lambda up, out: (z + size * up, wide * out, wide * out, x, y)
        s.lathe([on(-0.75, 0.66), on(-0.1, 1.0), on(0.56, 0.82), on(0.95, 0)], 8, lambda span, side, k=k: colors[1 + (k % 2 if span else 0)] if span < 2 else colors[3], axis="z", phase=a, ends=(colors[1], None))
    s.lathe([(-1.5, 5.0, 5.0), (2.0, 5.7, 5.7), (4, 3, 3)], 8, colors[0], axis="z", ends=(None, False))
    return s


def coral_bush(name, note, colors, seed):
    """Lobes like a cauliflower's: short thick branches that widen to round pale heads."""
    s = Solid(name, note)
    dice = random.Random(seed)
    for k in range(10):
        a = TAU * k * 0.382
        out = 0.28 + 0.135 * k
        way = unit((math.cos(a) * out, math.sin(a) * out, 1.0))
        long = 7.2 - k * 0.2 + dice.uniform(-0.5, 0.5)
        on = lambda t: tuple(way[n] * t for n in range(3))
        head = colors[3] if k % 3 == 0 else colors[2]
        s.tube([(way[0], way[1], -0.8), on(long - 0.7), on(long + 0.55), on(long + 1.15)], [0.95, 2.0, 1.45, 0.0], 6, lambda span, _side: (colors[1], head, shifted(head, 0, 3))[span], ends=(False, False), phase=a)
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


def sponge(name, note, colors, inside, high, wide, sides=12):
    """A cup with broad soft ribs up its side and a thick round lip, no wider than
    the cup so it throws no shadow down it."""
    s = Solid(name, note)
    rings = []
    for z, out, rib in ((-1.5, 0.62, 0), (high * 0.28, 0.94, 1), (high * 0.62, 1.04, 1), (high * 0.86, 1.0, 0.5), (high * 0.96, 0.9, 0), (high, 0.77, 0), (high - 0.8, 0.61, 0), (high * 0.35, 0.4, 0)):
        r = lambda k: wide * out * (1 - 0.06 * rib * (k % 2))
        rings.append([(r(k) * math.cos(TAU * (k + 0.5) / sides), r(k) * math.sin(TAU * (k + 0.5) / sides), z) for k in range(sides)])
    # Two sides, from groove to groove, are one rib.
    rib = lambda side: (side + 1) // 2 % 2
    s.loft(rings, lambda span, side: [colors[rib(side)], colors[1 + rib(side)], colors[1 + rib(side)], colors[3], colors[3], colors[3], inside][span], ends=(False, BLACK))
    s.rough(0.07, low=-1)
    return s


def whip(name, note, colors):
    """Long thin curls that stand and sway, blunt at their ends."""
    s = Solid(name, note)
    for k in range(5):
        a = TAU * k / 5 + 0.4
        high = 20 + (k * 7) % 11
        path = []
        for t, out, swing in ((0, 0.6, 0), (0.2, 1.5, 0), (0.42, 1.9, 0.12), (0.62, 1.5, 0.3), (0.8, 1.5, 0.3), (0.94, 2.8, 0.08), (1.0, 3.4, 0)):
            path.append((math.cos(a + swing) * out, math.sin(a + swing) * out, high * t if t else -0.8))
        s.tube(path, [0.55, 0.5, 0.44, 0.38, 0.32, 0.25, 0.0], 3, lambda span, _side: colors[(1, 1, 2, 2, 3, 3)[span]], ends=(False, None))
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
    """The same stalk from far off: the same bends, a blade of two faces where each
    of its ribbons is, lifting and hanging as they do, and no floats."""
    s = Solid("kelp_plain", "The stalk of kelp for far off.")
    s.placing = ((0.56, 0, 0, 0), (0, 0.56, 0, 0), (0, 0, 0.55, 0))
    path = [(0, 0, -2), (2.2, 0.8, 18), (-1.8, -0.8, 38), (1.8, 0.8, 58), (0, 0, 90)]
    s.tube(path, [1.25, 1.1, 0.95, 0.8, 0.0], 3, "f", ends=(False, None))
    ways = [(7.5, 0.0, 1.0), (5.0, 5.0, 0.95), (6.5, -5.0, 1.02), (3.5, 8.0, 0.9), (8.5, 2.5, 0.98)]
    for k in range(18):
        z, a = 6 + k * 4.7, k * 2.4
        t = next(n for n in range(4) if path[n + 1][2] >= z)
        p, q = path[t], path[t + 1]
        f = (z - p[2]) / (q[2] - p[2])
        x, y = p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f
        c, n = math.cos(a), math.sin(a)
        crown = max(k - 13, 0)
        rise, end, far = ways[k * 3 % 5]
        long, wide, hand = (20.0 - abs(k - 7) * 0.45) * far - crown * 1.3, 3.7 - crown * 0.2, -1 if k % 2 else 1

        def at(t, side):
            out, across = long * t, side * wide + hand * long * 0.34 * (t * t - t * 0.4)
            up = 3.6 * (rise - crown * 0.5) * t * (1 - t) + (end - crown * 0.8) * t * t
            return (x + c * out - n * across, y + n * out + c * across, z + up)

        key = "i" if k > 12 else "h" if k % 2 else "g"
        s.flat(at(0, 0), at(0.44, 1), at(0.52, -1), key)
        s.flat(at(0.44, 1), at(1, 0), at(0.52, -1), shifted(key, 0, 3))
    return s


def blades(name, note, keys, count, high, lean, wide, bend=0.35):
    """A tuft of ribbons, each narrow at its foot and broad in its middle, that
    lean out more as they rise and end in a point. Their edges go in and out in
    waves, one in where the other is out. One face thick."""
    s = Solid(name, note)
    dice = random.Random(name)
    # How high, how far out and how wide, each a part of the whole.
    parts = [(0.0, 0.0, 0.85), (0.3, bend * 0.34, 1.0), (0.58, bend, 1.05), (0.82, bend + 0.28, 0.72), (1.0, 1.0, 0.0)]
    for k in range(count):
        a = TAU * k * 0.382
        c, n = math.cos(a), math.sin(a)
        h = high * dice.uniform(0.62, 1.0)
        r = 0.4 + 0.34 * math.sqrt(k)
        out = lean * dice.uniform(0.5, 1.0)
        key = keys[k % len(keys)]
        hand = 1 if k % 2 else -1
        last = None
        for m, (up, far, w) in enumerate(parts):
            # It turns a little as it rises, and comes back to its line at its tip.
            b = a + hand * 0.5 * up * (1 - up)
            x, y, z = c * r + math.cos(b) * out * far, n * r + math.sin(b) * out * far, -0.6 + (h + 0.6) * up
            wave = wide * 0.2 * hand * (0 if m in (0, len(parts) - 1) else 1 if m % 2 else -1)
            edge = [
                (x - math.sin(a) * wide * w * side + c * wave * side, y + math.cos(a) * wide * w * side + n * wave * side, z + wave * side)
                for side in (1, -1)
            ]
            if last:
                shade = shifted(key, 0, (-3, 0, 3, 6)[m - 1])
                if w == 0:
                    s.flat(last[0], last[1], edge[0], shade)
                else:
                    s.quad(last[0], last[1], edge[1], edge[0], shade)
            last = edge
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

    def frond(left, right, a, tilt, long, wide, depth, cup):
        """A blade that widens from the edge it grows on to a notched tip, its
        sides bowed, and forks there: each of the two grows on half of its tip."""
        root = tuple((left[k] + right[k]) / 2 for k in range(3))
        c, n = math.cos(a), math.sin(a)
        way, side = (c * math.sin(tilt), n * math.sin(tilt), math.cos(tilt)), (-n, c, 0)
        # What is over it as it leans out: its middle stands that way, its edges less.
        over = (-c * math.cos(tilt), -n * math.cos(tilt), math.sin(tilt))

        def at(along, w, lift=0.0):
            return tuple(root[k] + way[k] * along + side[k] * w + over[k] * lift for k in range(3))

        key = [dark, mid, light][depth]
        if depth < 2:
            waist = [at(long * 0.5, -wide * 0.62, cup), at(long * 0.5, wide * 0.62, cup)]
            s.quad(left, right, waist[1], waist[0], key)
        else:
            waist = [left, right]
        low, notch, high = at(long, -wide), at(long * 0.9, 0.0, cup), at(long, wide)
        over_key = shifted(key, 0, 4)
        s.flat(waist[0], waist[1], notch, over_key)
        s.flat(waist[0], notch, low, over_key if depth < 2 else key)
        s.flat(waist[1], high, notch, over_key if depth < 2 else shifted(key, 0, 6))
        if depth == 2:
            for w, p, q in ((-1, low, notch), (1, notch, high)):
                s.flat(p, q, at(long * 1.42, w * wide * 0.72, cup * 0.5), shifted(light, 0, 8))
            return
        for w, p, q in ((-1, low, notch), (1, notch, high)):
            frond(p, q, a + w * 0.5, tilt + 0.1, long * 0.75, wide * 0.8, depth + 1, cup)

    for k in range(6):
        a = TAU * k / 6 + 0.2
        c, n = math.cos(a) * 0.34, math.sin(a) * 0.34
        frond((n, -c, -0.5), (-n, c, -0.5), a, 0.3 + 0.25 * (k % 2), 3.4 - 0.4 * (k % 2), 0.75, 0, 0.2)
    return s


def glow_weed():
    s = blades("glow_weed", "Bright blades of the trench with a lit bud at the tip of the tallest.", ["6", "5"], 7, 15, 5.0, 0.75)
    for x, y, z in ((0.8, 0.6, 15.6), (-3.8, 2.0, 11.8), (2.6, -3.6, 10.6)):
        s.tube([(x * 0.3, y * 0.3, 0), (x * 0.5, y * 0.5, z * 0.34), (x * 0.85, y * 0.85, z * 0.7), (x, y, z - 0.6)], [0.24, 0.2, 0.17, 0.15], 3, "5", ends=(False, False))
        with s.at(x, y, z):
            s.lathe([(-1.3, 0, 0), (-0.35, 0.86, 0.86), (0.4, 0.74, 0.74), (1.3, 0, 0)], 5, lit("7"), axis="z", phase=x)
    return s


def glow_bulb():
    s = Solid("glow_bulb", "A stalk of the deep with a hanging lit bulb, 26 tall.")
    path = [(0, 0, -1), (-0.9, 0.3, 4.5), (-1.2, 0.4, 10), (-0.7, 0.2, 15.5), (0.6, 0, 20.2), (2.7, 0, 23.6), (5.2, 0, 24.5), (7.1, 0, 23.5), (7.9, 0, 21.4)]
    s.tube(path, [1.3, 1.05, 0.9, 0.8, 0.7, 0.58, 0.48, 0.4, 0.34], 5, lambda span, _side: ("f", (30, -4 + span // 2)), ends=(False, False))
    # The cup it hangs by, and the bulb.
    for k in range(5):
        a, b = TAU * k / 5, TAU * (k + 1) / 5
        s.flat((7.9, 0, 22.8), (8 + math.cos(a) * 1.25, math.sin(a) * 1.25, 21.6), (8 + math.cos(b) * 1.25, math.sin(b) * 1.25, 21.6), ("f", (30, 2)))
    s.ball((8.0, 0, 18.6), (2.6, 2.6, 3.2), lambda span, _side: lit("7" if span < 3 else "6"), sides=7, levels=3)
    # Four broad leaves at its foot, folded along the middle, their tips down.
    for k in range(4):
        a = TAU * k / 4 + 0.4
        c, n = math.cos(a), math.sin(a)
        at = lambda r, w, z: (c * r - n * w, n * r + c * w, z)
        key = ("g", (30, -4)) if k % 2 else ("f", (30, 0))
        for side in (-1, 1):
            edge = [at(0.4, 0.3 * side, 0.2), at(2.3, 1.55 * side, 2.7), at(4.6, 1.35 * side, 3.0)]
            shade = shifted(key, 0, 3 * side)
            s.flat(edge[0], at(2.6, 0, 1.9), edge[1], shade)
            s.quad(edge[1], at(2.6, 0, 1.9), at(4.9, 0, 2.3), edge[2], shade)
            s.flat(edge[2], at(4.9, 0, 2.3), at(7, 0, 1.3), shifted(shade, 0, 3))
    return s


def lantern_stalk():
    s = Solid("lantern_stalk", "A stalk of the trench, 40 tall, with lit pods up it.")
    path = [(0, 0, -1), (0.8, 0.2, 6), (1.2, 0.4, 13), (0.4, 0.6, 20), (-0.8, 0.6, 27), (-0.4, 0.3, 34), (0.6, 0, 40)]
    s.tube(path, [1.3, 1.05, 0.95, 0.8, 0.7, 0.5, 0.3], 5, lambda span, _side: ("f", (30, -6 + span)), ends=(False, False))
    for k in range(6):
        z = 9 + k * 5.4
        a = k * 2.4
        c, n = math.cos(a), math.sin(a)
        size = 1.9 - k * 0.12
        # Its arm arches out of the stem, and a cup holds the pod.
        t = next(m for m in range(6) if path[m + 1][2] >= z)
        f = (z - path[t][2]) / (path[t + 1][2] - path[t][2])
        x, y = (path[t][m] + (path[t + 1][m] - path[t][m]) * f for m in range(2))
        s.tube([(x, y, z - 1.2), (x * 0.4 + c * 1.7, y * 0.4 + n * 1.7, z + 1.3), (c * 2.8, n * 2.8, z + 1.5), (c * 3.2, n * 3.2, z + 0.3)], [0.42, 0.3, 0.24, 0.2], 3, ("g", (30, -4)), ends=(False, False))
        with s.at(c * 3.2, n * 3.2, z - 1.2):
            s.lathe([(-size * 1.2, 0, 0), (-size * 0.35, size * 0.8, size * 0.8), (size * 0.45, size * 0.62, size * 0.62), (size * 1.2, 0, 0)], 5, lit("7" if k % 2 else "6"), axis="z", phase=a)
            s.lathe([(size * 0.82, size * 0.44, size * 0.44), (size * 1.36, 0, 0)], 4, ("g", (30, 0)), axis="z", phase=a, ends=(False, False))
    s.ball((0.6, 0, 40.6), (1.2, 1.2, 1.8), lit("7"), sides=6, levels=2)
    return s


def lichen_cap():
    s = Solid("glow_cap", "Caps of the deep that light the ground under them, 12 tall.")
    for x, y, high, wide in ((0, 0, 12, 4.8), (5.0, 2.2, 7.4, 3.4), (-4.2, 3.0, 5.4, 2.8), (1.6, -4.8, 4.2, 2.4)):
        big = wide > 4
        bow = high * 0.05
        s.tube([(x, y, -1), (x * 1.02 + bow, y * 1.02, high * 0.42), (x * 1.05, y * 1.05, high - 1.4)], [wide * 0.25, wide * 0.16, wide * 0.18], 6 if big else 5, ("O", (-20, 0)), ends=(False, False))
        # Under it the light, its rim rolled over, and a dome that rises to a low point.
        rings = [(-1.6, 0.7), (-1.2, 1.0), (-0.6, 0.97), (0.35, 0.74), (0.95, 0.4), (1.2, 0)] if big else [(-1.6, 0.7), (-1.2, 1.0), (-0.65, 0.94), (0.5, 0.6), (1.2, 0)]
        tones = [lit("7"), ("5", (0, 9)), ("5", (0, 5)), ("5", (0, 1)), ("5", (0, -2))]
        s.lathe([(high + t, wide * r, wide * r, x, y) for t, r in rings], 10 if big else 8, lambda span, _side: tones[span], axis="z", ends=(lit("7"), None))
    return s


# What grows round the cobalt, where the light stops: tall, thin and pale, each
# with an outline of its own, for an eye that has only its lamp.

WINE_C = [("u", (6, -10)), ("u", (8, 2)), ("v", (10, 0)), ("x", (8, 0))]
PLUM_C = [("1", (16, 4)), ("2", (18, 6)), ("3", (18, 6)), ("4", (14, 12))]
AMBER_C = [("p", (-10, -4)), ("q", (-12, 0)), ("r", (-10, 4)), ("t", (-6, 0))]
BONE_C = [("N", (-176, 4)), ("O", (-176, 6)), ("8", (0, -4)), "8"]


def sea_pen(name, note, colors, tip=None):
    """Quills on bare stalks: leaves in two rows up a stem that bends, a tall one
    and two young ones by it. A leaf swells as it leaves the stem, bows up as it
    goes out and narrows to a point."""
    s = Solid(name, note)
    for x, y, turn, size, pairs in ((0, 0, 0, 1.0, 8), (4.6, 3.4, 40, 0.62, 6), (-3.4, 4.2, -30, 0.46, 5)):
        tall = size == 1.0
        with s.at(x, y, 0, rz=turn, size=size):
            path = [(0, 0, -1.5), (0.3, 0, 3), (0.4, 0, 7), (0.2, 0, 15.5), (1.05, 0, 21), (2.6, 0, 26)] if tall else [(0, 0, -1.5), (0.35, 0, 5), (0.2, 0, 15.5), (2.6, 0, 26)]
            thick = [1.3, 1.36, 0.95, 0.74, 0.52, 0.0] if tall else [1.3, 1.25, 0.74, 0.0]
            s.tube(path, thick, 5 if tall else 4, lambda span, _side: colors[1 if span > (1 if tall else 0) else 2], ends=(False, None))
            for k in range(pairs):
                t = k / (pairs - 1)
                z = 7.5 + 16.0 * t
                back = 0.3 if z < 16 else 0.2 + 2.4 * ((z - 16) / 10) ** 1.6
                long = 6.6 * math.sin(math.pi * (0.2 + 0.7 * t)) + 0.8
                low, high = (back, 0, z - 0.7), (back, 0, z + 1.5)
                for side in (-1, 1):
                    end = (back - 1.6, side * long, z + 3.4 + long * 0.22)
                    under = (back - 0.25, side * long * 0.45, z - 0.3 + long * 0.04)
                    over = (back - 1.2, side * long * 0.55, z + 2.8 + long * 0.14)
                    inner = colors[1 if k % 2 else 0]
                    s.flat(low, under, high, inner)
                    outer = tip if tip and k % 2 else colors[2 if k % 2 else 3]
                    s.flat(high, under, over, outer if outer is tip else shifted(outer, 0, -4))
                    s.flat(over, under, end, outer)
    return s


def feather_star(name, note, colors):
    """A star of ten feathered arms that curl up out of a hand of a foot: it sits
    on the top of a rock. An arm is a feather: barbs cut deep to its midrib sweep
    on along it, longest at its middle, and its end curls back in."""
    s = Solid(name, note)
    s.lathe([(-0.4, 0, 0), (0.62, 1.6, 1.6), (1.4, 1.35, 1.35), (2.2, 0, 0)], 6, colors[0], axis="z")
    barbs = [1.15, 1.75, 2.05, 2.1, 1.85, 1.4]
    for k in range(10):
        a = TAU * k / 10 + (0.16 if k % 2 else 0)
        far, up = (9.8, 7.4) if k % 2 else (6.4, 12.4)
        bow = 0.16 if k % 4 < 2 else -0.16
        path = [(0.9, 1.0), (far * 0.36, up * 0.05), (far * 0.64, up * 0.16), (far * 0.86, up * 0.36), (far * 0.97, up * 0.6), (far * 0.95, up * 0.82), (far * 0.84, up * 0.95), (far * 0.66, up)]

        def at(t, w, lift=0.0):
            step = min(6, int(t))
            (r, z), (r2, z2) = path[step], path[step + 1]
            r, z, b = r + (r2 - r) * (t - step), z + (z2 - z) * (t - step), a + bow * (t / 7) ** 2
            return (math.cos(b) * r - math.sin(b) * w, math.sin(b) * r + math.cos(b) * w, z + lift)

        rib = [at(t, 0) for t in range(8)]
        for side in (-1, 1):
            for step, wide in enumerate(barbs):
                key = shifted(colors[1 + step // 2], 0, (step % 2) * 4 + side * 2 - 3 * (k % 2))
                s.flat(rib[step], rib[step + 1], at(step + 1.55, side * wide, 0.35), key)
        # Its end is a bunch of three.
        s.flat(rib[6], at(6.9, -0.8), rib[7], colors[3])
        s.flat(rib[6], rib[7], at(6.9, 0.8), colors[3])
    return s


def gorgon(name, note, colors, seed):
    """A great sea fan: one flat tree of forks, wide as it is high, that stands
    across the current. Its trunk and boughs have a back, and its ends are blunt."""
    s = Solid(name, note)
    dice = random.Random(seed)
    s.lathe([(-2, 3.6, 3.0), (1.6, 1.9, 1.5), (7, 1.2, 1.0, 0.3, 0)], 7, colors[0], axis="z", ends=(False, False))

    bow = lambda x: 1.8 * math.sin(x * 0.12)

    def cut(x, z, c, n, wide, back):
        """The corners across a bough: its two edges, and its back."""
        pair = [(x - n * wide, bow(x), z + c * wide), (x + n * wide, bow(x), z - c * wide)]
        return [*pair, (x, bow(x) + wide * 1.1, z)] if back else pair

    def reach(near, far, key):
        s.quad(near[0], near[1], far[1], far[0], key)
        if len(far) == 3:
            s.quad(near[1], near[2], far[2], far[1], key)
            s.quad(near[2], near[0], far[0], far[2], key)
        elif len(near) == 3:
            s.flat(near[1], near[2], far[1], key)
            s.flat(near[2], near[0], far[0], key)
            s.flat(near[2], far[0], far[1], key)

    def grow(near, x, z, angle, long, wide, depth):
        """One stretch in the fan's plane from the end of the last, `near`, and
        the two it forks in."""
        c, n = math.cos(angle), math.sin(angle)
        x2, z2 = x + c * long, z + n * long
        if depth == 0:
            s.quad(near[0], near[1], *cut(x2, z2, c, n, wide * 0.55, False)[::-1], colors[3])
            return
        slim = wide * 0.78
        key = colors[1 if depth > 2 else 2]
        end = cut(x2, z2, c, n, slim, depth > 2)
        # The way out from the foot draws it, so the edge comes out round.
        out = math.atan2(z2 - 4, x2)
        if depth == 4:
            bent = cut((x + x2) / 2 - n * 0.4 * math.cos(out), (z + z2) / 2 + c * 0.4 * math.cos(out), c, n, wide * 0.84, True)
            reach(near, bent, key)
            near = bent
        reach(near, end, key)
        for side in (-1, 1):
            grow(end, x2, z2, angle * 0.6 + out * 0.4 + side * (0.3 + 0.06 * depth) * dice.uniform(0.8, 1.15), long * dice.uniform(0.76, 0.93), slim, depth - 1)

    for angle, long in ((2.5, 7.6), (1.62, 8.6), (0.7, 7.4)):
        grow(cut(0.3, 6.4, math.cos(angle), math.sin(angle), 1.1, True), 0.3, 6.4, angle, long, 1.1, 4)
    return s


def glass_sponge():
    s = Solid("glass_sponge", "Glass sponges: tall pale cups with wide lips, 20 tall, in a stand of three.")
    for x, y, high, wide, lx, ly, turn in ((0, 0, 20, 3.4, 1.6, 0.6, 0.0), (5.2, 3.0, 12.5, 2.65, 2.4, 1.4, 0.5), (-3.6, 4.4, 8.5, 2.3, -1.6, 1.6, 0.9)):
        rings = []
        for t, out, wave in ((None, 0.3, 0), (0.34, 0.82, 0), (0.74, 1.05, 0), (0.92, 1.42, 0.4), (1.0, 1.65, 1), (0.9, 1.15, 0.4), (0.62, 0.6, 0)):
            ring = []
            for k in range(8):
                a, up = turn + TAU * (k + 0.5) / 8, wave * (1 if k % 2 else -1)
                r, lean = wide * out * (1 + 0.03 * up), t or 0
                ring.append((x + lx * lean + r * math.cos(a), y + ly * lean + r * math.sin(a), high * t + up * 0.35 if t else -1.5))
            rings.append(ring)
        s.loft(
            rings,
            lambda span, side: [("N", (-10, 8)) if side % 2 else ("M", (-10, 6)), BONE_C[3] if side % 2 else ("N", (-10, 6)), BONE_C[3] if side % 2 else ("O", (-10, 4)), BONE_C[3], ("O", (-10, 4)), ("M", (-10, 2))][span],
            ends=(False, "K"),
        )
    s.rough(0.12, low=-1)
    return s


def black_coral():
    s = Solid("black_coral", "A tree of black coral, 34 tall: a dark stem, and boughs like bottle brushes that hang.")
    dark = ("K", (0, 4))
    path = [(0, 0, -1.41), (1.1, 0.3, 5), (1.3, 0.4, 12), (-0.4, -0.3, 20), (0.8, 0.2, 30)]
    s.tube(path, [1.5, 1.15, 1.0, 0.75, 0.3], 5, dark, ends=(False, None))
    for k, (z, long) in enumerate(((10, 11.0), (13.5, 12.5), (17, 12.0), (20.5, 10.5), (24, 9.0), (27, 7.0), (29.5, 5.0))):
        a = k * 2.4 + 0.3
        c, n = math.cos(a), math.sin(a)
        rise = 4.2 - k * 0.2
        at = lambda r, h: (c * r, n * r, z + h)
        s.tube(
            [at(0.3, 0), at(long * 0.3, rise * 0.92), at(long * 0.59, rise * 0.86), at(long * 0.84, -rise * 0.05), at(long * 0.96, -long * 0.34), at(long * 1.0, -long * 0.62)],
            [0.3, 0.85, 1.15, 1.25, 0.85, 0.0],
            4,
            lambda span, side: AMBER_C[(1, 2, 2, 2, 3)[span]] if side % 2 else AMBER_C[(1, 1, 2, 3, 3)[span]],
            ends=(False, None),
            phase=a,
        )
    s.tube([(0.8, 0.2, 29), (1.15, 0, 31), (1.1, 0, 32.8), (0.8, 0, 35)], [0.3, 1.0, 0.85, 0.0], 4, AMBER_C[3], ends=(False, None))
    return s


def tube_anemone(name, note, tube, arm, inner):
    """A tube in the sand, a ring of long arms that fall and a tuft of short ones."""
    s = Solid(name, note)
    s.lathe([(-1.5, 2.0, 2.0), (2.6, 1.66, 1.66, 0.1, 0), (6.4, 1.5, 1.5, 0.4, 0), (7.1, 2.05, 2.05, 0.5, 0), (7.65, 1.75, 1.75, 0.5, 0)], 7, lambda span, _side: shifted(tube, 0, (-2, 0, 5, 8)[span]), axis="z", ends=(False, arm))
    for k in range(13):
        a = TAU * k / 13
        far = 9.8 if k % 2 else 7.6
        high = 10.6 if k % 2 else 12.6
        swing = 0.0 if k < 2 else 0.16 if k % 3 else -0.12

        def at(r, z, w):
            b = a + swing * (r / far) ** 2
            return (0.5 + math.cos(b) * r - math.sin(b) * w, math.sin(b) * r + math.cos(b) * w, z)

        # Up out of the tube, over in an arc, and its thin end hanging.
        line = [(1.3, 7.4, 0.5), (far * 0.3, high - 1.0, 0.48), (far * 0.58, high, 0.42), (far * 0.84, high - 1.9, 0.3), (far, high - 6.4, 0.0)]
        for m, ((r, z, w), (r2, z2, w2)) in enumerate(zip(line, line[1:])):
            shade = shifted(arm, 0, (-3, 1, 4, 8)[m])
            if w2 == 0:
                s.flat(at(r, z, -w), at(r, z, w), at(r2, z2, 0), shade)
            else:
                s.quad(at(r, z, -w), at(r, z, w), at(r2, z2, w2), at(r2, z2, -w2), shade)
    for k in range(8):
        a = TAU * k / 8 + 0.2
        out, high = (2.0, 12.2) if k % 2 else (1.0, 11.2)
        at = lambda r, z, w: (0.5 + math.cos(a) * r - math.sin(a) * w, math.sin(a) * r + math.cos(a) * w, z)
        s.quad(at(0.7, 7.5, -0.4), at(0.7, 7.5, 0.4), at(0.75 + out * 0.2, 9.8, 0.34), at(0.75 + out * 0.2, 9.8, -0.34), inner)
        s.flat(at(0.75 + out * 0.2, 9.8, -0.34), at(0.75 + out * 0.2, 9.8, 0.34), at(out, high, 0), shifted(inner, 0, 5))
    return s


def droop_coral(name, note, colors, seed):
    """Soft coral that hangs: its foot is at the roof, its origin, and it reaches
    down, a pale trunk that parts into boughs, each thick with small round bunches
    from halfway to its end."""
    s = Solid(name, note)
    dice = random.Random(seed)
    s.lathe([(1.6, 1.4, 1.4), (-0.6, 3.6, 3.3), (-3.4, 1.9, 1.8), (-8.0, 0, 0, 0.3, 0.2)], 6, colors[0], axis="z", ends=(False, None))
    for k, (long, out) in enumerate(((23.0, 1.6), (17.5, 5.6), (19.5, 5.2), (13.5, 6.4), (15.0, 4.6))):
        a = TAU * k * 0.382 + 0.4
        c, n = math.cos(a), math.sin(a)
        high = -3.0 - 1.2 * (k % 3)
        # Out from the trunk, then straight down with the weight of it.
        at = lambda t: (0.3 + c * out * min(1.0, t * 1.7), 0.2 + n * out * min(1.0, t * 1.7), high - (long + high) * t * t ** 0.25)
        s.tube([at(0.0), at(0.45 if k else 0.8), at(1.0)], [1.0, 0.75 if k else 0.6, 0.0], 3, colors[1], ends=(False, False), phase=a)
        for j, t in enumerate((0.5, 0.76, 1.0)):
            x, y, z = at(t)
            wide = (2.4, 2.8, 2.1)[j] * dice.uniform(0.88, 1.15)
            turn = a + 2.1 * j
            off = (0.9, 0.8, 0.0)[j]
            x1, y1 = x + off * math.cos(turn), y + off * math.sin(turn)
            sides = 6 if j < 2 else 5
            ring = lambda up, r, half: [(x1 + wide * r * math.cos(turn + TAU * (m + half) / sides), y1 + wide * r * math.sin(turn + TAU * (m + half) / sides), z + wide * up) for m in range(sides)]
            high_ring, low_ring = ring(0.22, 0.92, 0), ring(-0.52, 0.78, 0.5)
            body = colors[3] if (k + j) % 3 == 0 else colors[2]
            for m in range(sides):
                after = (m + 1) % sides
                s.flat(high_ring[m], high_ring[after], (x, y, z + wide * 0.75), colors[3])
                s.flat(low_ring[m], high_ring[after], high_ring[m], body)
                s.flat(low_ring[m], low_ring[after], high_ring[after], body)
                s.flat(low_ring[after], low_ring[m], (x1, y1, z - wide), body)
    return s


def net():
    s = Solid("net", "A torn trawl net, 40 wide and 18 high, hung from two bent stakes with floats on its line.")
    for x, lean, high in ((-19, -3.0, 18), (18, 4.0, 14)):
        s.tube([(x, 0, -2), (x + lean * 0.16, 0.5, high * 0.3), (x + lean * 0.5, 0.5, high * 0.68), (x + lean, 0, high)], [0.95, 0.8, 0.62, 0.42], 5, RUST, ends=(False, None))
    across, down = 11, 5
    cord = [("b", (-14, -4)), ("c", (6, -14))]

    def knot(i, j):
        """A knot of the net: it sags between the stakes and trails on the sand."""
        t, d = i / across, j / down
        top = 18 + (14 - 18) * t - 7.5 * math.sin(math.pi * t)
        return (-22 + 44 * t + 1.2 * math.sin(d * 8.8 + t * 8), 2.6 * math.sin(t * 10.4) * d + 5.0 * d * d, top * (1 - d * 0.98) + 0.2)

    def ends(i, j):
        """The two corners of a knot: every cord that comes to it takes both."""
        x, y, z = knot(i, j)
        w = 0.5 if j == 0 else 0.34
        return (x - w, y, z - w), (x + w, y, z + w)

    # A hole with a cord that hangs into it, a smaller one, and a corner gone.
    hole = {(3, 2), (4, 2), (4, 1), (3, 3), (4, 3), (5, 3), (8, 3), (8, 4), (7, 4), (0, 4), (1, 4)}
    for j in range(down + 1):
        for i in range(across + 1):
            a, b = ends(i, j)
            if i < across and not ((i, j) in hole and (i, j - 1) in hole) and not (j == down and (i, j - 1) in hole):
                c, d = ends(i + 1, j)
                s.quad(a, c, d, b, cord[0 if j == 0 else (i + j) % 2])
            if j < down and (i, j) not in hole:
                c, d = ends(i, j + 1)
                s.quad(a, b, d, c, cord[(i + j) % 2])
    for i, j, long in ((4, 2, 2.6), (8, 3, 2.2), (5, 3, 1.6)):
        a, b = ends(i, j)
        s.flat(a, b, (a[0] + 0.5, a[1] + 0.5, a[2] - long), cord[0])
    for i in range(1, across, 2):
        x, y, z = knot(i, 0)
        with s.at(x, y, z + 0.8):
            key = ORANGE if i % 4 == 1 else ("s", (-30, 0))
            s.lathe([(-1.7, 0, 0), (-1.0, 1.1, 0.95), (0.95, 1.2, 1.05), (1.7, 0, 0)], 5, lambda span, _side: shifted(key, 0, -6 if span == 1 else 0))
    return s


# Shells.


def clam_rim(lift=0.0, wave=1.4):
    """The edge of a clam's valve, four round flutes with a sharp dip between."""
    rim = []
    for k in range(17):
        a = math.radians(-100 + 200 * k / 16)
        out = (0.0, 0.74, 1.0, 0.74)[k % 4]
        r = 8.2 + 1.4 * out
        rim.append((math.cos(a) * r + 1.5, math.sin(a) * r * 1.15, 2.0 + wave * out + lift))
    return rim


def clam_valve(s, rim):
    """The outside of a valve, from its edge to its hinge: two bands of flutes."""
    hinge = (-1.6, 0, 0.4)
    belly = []
    for k, p in enumerate(rim):
        out = (0.0, 0.74, 1.0, 0.74)[k % 4]
        belly.append((0.6 + (p[0] - 1.5) * 0.66, p[1] * 0.643, -0.95 - 0.45 * out))
    shell = [("N", (-170, 6)), ("O", (-170, 6))]
    for k in range(16):
        key = shell[1 if k % 4 in (1, 2) else 0]
        s.quad(rim[k], rim[k + 1], belly[k + 1], belly[k], key)
        s.flat(belly[k], belly[k + 1], hinge, shifted(key, 0, -4))
    # Behind, to either side of its hinge.
    for k in (0, 16):
        s.flat(rim[k], belly[k], hinge, shifted(shell[1], 0, -6))


def clam(name, note, top):
    """One valve of the giant clam; the upper is the lower turned over."""
    s = Solid(name, note)
    rim = clam_rim()
    clam_valve(s, rim)
    # The mantle: a soft lip that swells along the edge, and the dark inside.
    lip = [(0.4 + (p[0] - 0.4) * 0.85, p[1] * 0.85, p[2] + 0.1) for k, p in enumerate(rim)]
    for k in range(16):
        s.quad(rim[k], rim[k + 1], lip[k + 1], lip[k], VIOLET_C[2] if k % 4 in (1, 2) else VIOLET_C[1])
        s.flat(lip[k], lip[k + 1], (0.4, 0, 0.8), VIOLET_C[1] if k % 4 in (1, 2) else VIOLET_C[0])
    for k in (0, 16):
        s.quad(rim[k], lip[k], (0.4, 0, 0.8), (-1.6, 0, 0.4), VIOLET_C[0])
    if not top:
        s.ball((3.6, 0, 2.6), 1.5, "8", sides=6, levels=2)
    return s


def clam_whole(name, note, gape):
    """Both valves of a clam, 14 across, open by `gape` degrees."""
    s = Solid(name, note)
    if not gape:
        # Shut, the flutes of one go into the dips of the other, a thread of the mantle
        # between them.
        low = clam_rim(-0.75, 2.1)
        high = [(x, y, z + 0.9) for x, y, z in low]
        with s.at(0.5, 0, 1.4, size=0.62):
            clam_valve(s, low)
            with s.at(0, 0, 4.6, size=(1, 1, -1)):
                clam_valve(s, [(x, y, 4.6 - z) for x, y, z in high])
            for k in range(16):
                s.quad(low[k], low[k + 1], high[k + 1], high[k], VIOLET_C[2] if k % 4 in (1, 2) else VIOLET_C[1])
            # Behind, to either side of the hinge, the dark flesh between them.
            for k in (0, 16):
                s.quad(low[k], high[k], (-1.6, 0, 4.2), (-1.6, 0, 0.4), shifted(VIOLET_C[0], 0, -12))
        return s
    low, top = clam("low", "", False), clam("top", "", True)
    with s.at(0.5, 0, 1.4, size=0.62):
        s.add(low)
        with s.at(-1.6, 0, 1.0, ry=-gape):
            with s.at(1.6, 0, 1.0, size=(1, 1, -1)):
                s.add(top)
        # Behind, to either side of the hinge, the dark flesh between them.
        c, n = math.cos(math.radians(gape)), math.sin(math.radians(gape))
        over = lambda x, y, z: (-1.6 + (x + 1.6) * c - (1 - z) * n, y, 1 + (x + 1.6) * n + (1 - z) * c)
        rim = clam_rim()
        for k in (0, 16):
            s.quad(rim[k], over(*rim[k]), over(-1.6, 0, 0.4), (-1.6, 0, 0.4), shifted(VIOLET_C[0], 0, -12))
    return s


def shell_spiral():
    """Wound on a cone: each step of its winding has a place on the seam and one on
    the swell under it, and the next turn begins where this one's swell ends."""
    s = Solid("shell_spiral", "A spiral shell, empty on the sand, 6 long.")
    steps, last, grows = 8, 26, 1.6
    light, dark, inner = ("e", (-8, 0)), ("d", (-14, 0)), ("w", (20, 6))

    def spot(n, far, out):
        size = grows ** ((n - last) / steps)
        a = TAU * n / steps - 1.9
        x = -3.2 + far * size
        middle = 0.44 + 1.95 * min(1.0, far * size / 4.6)
        return (x, math.cos(a) * out * size - 0.26, middle + math.sin(a) * out * size)

    seam = [spot(n, 3.2, 1.76) for n in range(last + 1)]
    swell = [spot(n, 4.45, 2.68) for n in range(last + 1)]
    foot = {n: spot(n, 5.9, 0.85) for n in range(last - steps, last + 1)}
    tip = (-3.2, 0, 0.4)
    for n in range(steps):
        s.flat(tip, seam[n], seam[n + 1], light)
    for n in range(last):
        under = (seam[n + steps], seam[n + steps + 1]) if n + steps < last else (foot[n], foot[n + 1])
        s.quad(seam[n], seam[n + 1], swell[n + 1], swell[n], light)
        s.quad(swell[n], swell[n + 1], under[1], under[0], dark)
    # The mouth, and the hollow the last turn winds round.
    s.fan([seam[last], swell[last], foot[last], foot[last - steps], swell[last - steps]], inner)
    s.fan([foot[n] for n in range(last - steps, last + 1)], shifted(inner, 0, -8))
    return s


# Stone.


# Stone that broke along planes: a block is cut from space by planes laid on the
# corners of a plain mould, so its faces are few, large and flat, and its edges
# are chipped by planes of their own.


def along(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def sliced(faces, n, d, tag):
    """What of a convex block lies under the plane `n` . p = `d`, and the face
    the cut leaves. A face is its corners in order and a tag."""
    out, rim = [], []
    for points, mark in faces:
        kept = []
        for a, b in zip(points, points[1:] + points[:1]):
            x, y = along(n, a) - d, along(n, b) - d
            if x <= 1e-6:
                kept.append(a)
            if (x < -1e-6 and y > 1e-6) or (x > 1e-6 and y < -1e-6):
                kept.append(tuple(a[k] + (b[k] - a[k]) * x / (x - y) for k in range(3)))
        on = [p for p in kept if abs(along(n, p) - d) < 1e-5]
        if len(kept) >= 3 and len(on) < len(kept):
            out.append((kept, mark))
        rim += on
    edge = []
    for p in rim:
        if all(sum((p[k] - q[k]) ** 2 for k in range(3)) > 1e-7 for q in edge):
            edge.append(p)
    if len(edge) < 3 or not out:
        return faces
    mid = tuple(sum(p[k] for p in edge) / len(edge) for k in range(3))
    u = unit(tuple(edge[0][k] - mid[k] for k in range(3)))
    v = cross(n, u)
    edge.sort(key=lambda p: math.atan2(sum((p[k] - mid[k]) * v[k] for k in range(3)), sum((p[k] - mid[k]) * u[k] for k in range(3))))
    return out + [(edge, tag)]


def facing(points):
    """The way a flat face looks."""
    a = [0.0, 0.0, 0.0]
    for p, q in zip(points[1:], points[2:]):
        c = cross(tuple(p[k] - points[0][k] for k in range(3)), tuple(q[k] - points[0][k] for k in range(3)))
        a = [a[k] + c[k] for k in range(3)]
    return unit(a)


def chipped(faces, dice, count, depth, low=-1e9, slant=0.16):
    """Edges of a block broken off, the long and the sharp ones first: none of
    those that lie under `low`, and none that a chip made."""
    for _ in range(count):
        seen, best = {}, None
        for number, (points, mark) in enumerate(faces):
            for a, b in zip(points, points[1:] + points[:1]):
                spot = frozenset(tuple(round(c, 3) for c in p) for p in (a, b))
                if spot not in seen:
                    seen[spot] = number
                    continue
                other = faces[seen[spot]]
                if "chip" in (mark, other[1]) or "foot" in (mark, other[1]) or max(a[2], b[2]) <= low:
                    continue
                n, m = facing(points), facing(other[0])
                long = math.sqrt(sum((a[k] - b[k]) ** 2 for k in range(3)))
                worth = long * (1 - along(n, m)) * dice.uniform(0.35, 1.0)
                if along(n, m) < 0.9 and long > depth * 1.5 and (best is None or worth > best[0]):
                    best = (worth, a, b, n, m)
        if best is None:
            return faces
        _, a, b, n, m = best
        t = dice.uniform(0.35, 0.65)
        way = unit(tuple(n[k] * t + m[k] * (1 - t) + dice.uniform(-slant, slant) for k in range(3)))
        faces = sliced(faces, way, max(along(way, a), along(way, b)) - depth * dice.uniform(0.7, 1.3), "chip")
    return faces


def block(points, dice, sides=7, shoulders=4, chips=5, wear=0.05, depth=None, axis=(0, 0, 1), cap=7.0, low=-1e9, extra=(), phase=0.0, steep=(-3, 12), foot=True, roof=None):
    """A block that fills the hull of `points`: `sides` planes round its axis,
    `shoulders` of them broken again higher up, a cap that leans by up to `cap`
    degrees, and chips. `wear` is how far the planes cut in, for its width.
    With `roof` the cap lies at that height over the middle, and not on top."""
    axis = unit(axis)
    u = unit(cross(axis, (0, 0, 1) if abs(axis[2]) < 0.8 else (0, 1, 0)))
    v = cross(axis, u)
    mid = tuple((min(p[k] for p in points) + max(p[k] for p in points)) / 2 for k in range(3))
    wide = max(max(along(w, p) for p in points) - min(along(w, p) for p in points) for w in (u, v)) / 2
    far = 9 * max(abs(c) for p in points for c in p) + 50
    b = [(x * far, y * far, z * far) for x, y, z in ((-1, -1, -1), (1, -1, -1), (1, 1, -1), (-1, 1, -1), (-1, -1, 1), (1, -1, 1), (1, 1, 1), (-1, 1, 1))]
    faces = [([b[k] for k in f], "side") for f in ((0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7))]

    def lay(a, lift, cut, tag):
        nonlocal faces
        a, lift = math.radians(a), math.radians(lift)
        n = tuple((u[k] * math.cos(a) + v[k] * math.sin(a)) * math.cos(lift) + axis[k] * math.sin(lift) for k in range(3))
        faces = sliced(faces, n, max(along(n, p) for p in points) - cut * wide, tag)

    turns = [phase + 360 * (k + dice.uniform(-0.22, 0.22)) / sides for k in range(sides)]
    for a in turns:
        lay(a, dice.uniform(*steep), dice.uniform(0, wear), "side")
    lay(0, -90, 0, "foot" if foot else "side")
    a, lift = math.radians(dice.uniform(0, 360)), math.radians(90 - dice.uniform(0.3, 1) * cap)
    n = tuple((u[k] * math.cos(a) + v[k] * math.sin(a)) * math.cos(lift) + axis[k] * math.sin(lift) for k in range(3))
    if roof is None:
        faces = sliced(faces, n, max(along(n, p) for p in points) - dice.uniform(0, wear) * wide, "top")
    else:
        faces = sliced(faces, n, along(n, (mid[0], mid[1], roof)), "top")
    for k in range(shoulders):
        lay(turns[(k * 2 + k // ((sides + 1) // 2)) % sides] + dice.uniform(-14, 14), dice.uniform(34, 60), dice.uniform(1.6, 3.2) * wear, "side")
    for a, lift, cut in extra:
        lay(a, lift, cut, "side")
    return chipped(faces, dice, chips, depth or wide * 0.09, low)


def laid(s, faces, key, dice, light=3, top=None, no=(), under=None):
    """A block's faces as triangles of a solid, each face in one shade, its chips
    a little lighter where they look up. Faces of the tags `no` are left out."""
    for points, tag in faces:
        if tag in no:
            continue
        up = facing(points)[2]
        plain = top if top and (tag == "top" or up > 0.9) else under if under and up < -0.7 else key
        color = shifted(plain, 0, dice.randint(-light, light) + (round(2 + 3 * max(up, 0)) if tag == "chip" else 0))
        start = max(range(len(points)), key=lambda k: min(math.dist(points[k], points[j]) for j in range(len(points)) if j != k))
        s.fan(points[start:] + points[:start], color)


def fitted(s, like, foot=True):
    """Stretched a little, so that it reaches just as far as its mould,
    and its foot no farther."""
    (a, b), (c, d) = s.bounds(), like.bounds()
    grow = [(d[n] - c[n]) / (b[n] - a[n]) for n in range(3)]
    move = [c[n] - a[n] * grow[n] for n in range(3)]
    reach = max(math.hypot(p[0], p[1]) for p in corners_of(like, high=c[2] + 2))

    def put(p):
        x, y, z = (p[n] * grow[n] + move[n] for n in range(3))
        pull = min(1.0, reach / max(math.hypot(x, y), 1e-6)) if foot and z <= c[2] + 2 else 1.0
        return x * pull, y * pull, z

    s.faces = [(*(put(p) for p in face[:3]), *face[3:]) for face in s.faces]
    return s


def nearest(p, a, b, c):
    """The place of a triangle that is nearest to `p`."""
    off = lambda u, v: tuple(u[k] - v[k] for k in range(3))
    ab, ac, ap = off(b, a), off(c, a), off(p, a)
    n = cross(ab, ac)
    size = along(n, n)
    if size > 1e-9:
        v, w = along(cross(ap, ac), n) / size, along(cross(ab, ap), n) / size
        if v >= 0 and w >= 0 and v + w <= 1:
            return tuple(a[k] + ab[k] * v + ac[k] * w for k in range(3))
    best = None
    for q, r in ((a, b), (b, c), (c, a)):
        way = off(r, q)
        t = max(0.0, min(1.0, along(off(p, q), way) / max(along(way, way), 1e-9)))
        at = tuple(q[k] + way[k] * t for k in range(3))
        if best is None or math.dist(p, at) < math.dist(p, best):
            best = at
    return best


def held(s, mould, share=0.027, over=-1e9):
    """No corner farther out of a closed mould than a share of its size: divers
    bump into the plain shape, so the broken one must not stand out of it.
    Corners under `over`, deep in the sand, stay."""
    low, high = mould.bounds()
    most = share * max(high[n] - low[n] for n in range(3))
    skin = [face[:3] for face in mould.faces]
    to = {}
    for p in corners_of(s):
        to[p] = p
        if p[2] >= over and not within(skin, p):
            at = min((nearest(p, *face) for face in skin), key=lambda q: math.dist(p, q))
            far = math.dist(p, at)
            if far > most:
                to[p] = tuple(at[k] + (p[k] - at[k]) * most / far for k in range(3))
    s.faces = [(*(to[p] for p in face[:3]), *face[3:]) for face in s.faces]
    return s


def within(skin, p):
    """Whether a place is inside a closed skin of triangles."""
    ray = (0.3141, 0.2718, 0.9091)
    hits = 0
    for a, b, c in skin:
        one, two, off = (tuple(q[k] - a[k] for k in range(3)) for q in (b, c, p))
        h = cross(ray, two)
        size = along(one, h)
        if abs(size) < 1e-12:
            continue
        q = cross(off, one)
        u, v, t = along(off, h) / size, along(ray, q) / size, along(two, q) / size
        hits += u >= 0 and v >= 0 and u + v <= 1 and t > 0
    return hits % 2 == 1


def trimmed(faces, mould, share=0.02, low=0.5, most=9):
    """A block's corners that stand out of a mould, broken off by a plane each, the
    farthest first, so that its faces stay flat."""
    (a, b) = mould.bounds()
    far = share * max(b[n] - a[n] for n in range(3))
    skin = [face[:3] for face in mould.faces]
    for _ in range(most):
        worst = None
        for p in {p for points, _ in faces for p in points if p[2] > low}:
            if not within(skin, p):
                at = min((nearest(p, *face) for face in skin), key=lambda q: math.dist(p, q))
                if math.dist(p, at) > (worst[0] if worst else far):
                    worst = (math.dist(p, at), p, at)
        if worst is None:
            break
        n = unit(tuple(worst[1][k] - worst[2][k] for k in range(3)))
        faces = sliced(faces, n, along(n, worst[2]) + far * 0.5, "chip")
    return faces


def corners_of(s, low=-1e9, high=1e9):
    return sorted({p for face in s.faces for p in face[:3] if low <= p[2] <= high})


def broken_rock(name, note, rings, sides, key, rough, blocks, phase=0.0, seed=0, light=3):
    """A rock of a few broken blocks, each cut round the plain one, moved by the
    first two numbers, as wide as the third says and as high as the fourth."""
    mould = rock(name, note, rings, sides, key, rough, phase=phase)
    s = Solid(name, note)
    dice = random.Random(f"{name}{seed}")
    for k, (x, y, wide, roof, how) in enumerate(blocks):
        # Their feet lie in the sand, one not in the plane of the other.
        points = [(p[0] * wide + x, p[1] * wide + y, max(p[2], mould.bounds()[0][2] + 0.3 * k)) for p in corners_of(mould)]
        faces = trimmed(block(points, dice, roof=roof, **{**how, "chips": 0}), mould)
        size = max(max(p[k] for p in points) - min(p[k] for p in points) for k in (0, 1)) / 2
        laid(s, chipped(faces, dice, how["chips"], size * 0.09, 0.5), key, dice, light)
    for _ in range(4):
        held(fitted(s, mould), mould)
    return s


# The blocks of each rock: how far it is moved, its width and its height, for the
# plain one's, and how it is broken (`block`).
ROCK_A = [
    (1.7, 0.9, 0.84, None, {"sides": 7, "shoulders": 4, "chips": 3, "steep": (4, 14)}),
    (-1.4, -0.8, 0.93, 5.4, {"sides": 6, "shoulders": 1, "chips": 4, "phase": 20, "cap": 10}),
]
ROCK_B = [
    (1.9, 0.9, 0.84, None, {"sides": 7, "shoulders": 3, "chips": 3, "steep": (4, 16)}),
    (-1.9, -0.9, 0.9, 3.4, {"sides": 6, "shoulders": 1, "chips": 3, "phase": 25, "cap": 8}),
]
ROCK_C = [
    (1.9, 0.5, 0.82, None, {"sides": 7, "shoulders": 4, "chips": 4, "steep": (4, 15), "cap": 16}),
    (-1.6, -0.6, 0.93, 8.6, {"sides": 6, "shoulders": 1, "chips": 4, "phase": 15, "cap": 12}),
]
BOULDER = [
    (0.9, 0.9, 0.86, None, {"sides": 7, "shoulders": 4, "chips": 4, "steep": (1, 7)}),
    (-1.1, -1.0, 0.96, 15.0, {"sides": 6, "shoulders": 1, "chips": 4, "phase": 20, "cap": 20, "steep": (8, 15)}),
]


def pebbles():
    s, mould = Solid("pebbles", "A few stones on the sand."), Solid("pebbles", "")
    dice = random.Random("pebbles")
    for k, (x, y, r, key) in enumerate(((0, 0, 2.2, "M"), (3.6, 1.4, 1.4, "N"), (-2.8, 2.6, 1.2, "M"), (1.4, -3.0, 1.0, "L"))):
        one = Solid(f"pebble{k}", "")
        one.ball((x, y, r * 0.35), (r, r * 0.8, r * 0.62), key, sides=7, levels=3)
        mould.ball((x, y, r * 0.35), (r, r * 0.8, r * 0.62), key, sides=5, levels=2)
        laid(s, block(corners_of(one), dice, sides=(7, 6, 6, 5)[k], shoulders=(4, 3, 3, 2)[k], chips=(4, 2, 2, 1)[k], wear=0.09, cap=14, steep=(-8, 18)), key, dice)
    mould.rough(0.25)
    return fitted(s, mould)


def arch(seed=12):
    path = [(-56, 0, -6), (-54, 2, 18), (-46, 5, 42), (-24, 3, 62), (4, -2, 66), (28, -4, 58), (44, 0, 40), (52, 3, 16), (56, 0, -6)]
    radii = [17, 14, 13.5, 12, 10.5, 11.5, 13.5, 15, 18]
    mould = Solid("rock_arch", "")
    mould.tube(path, radii, 7, "M")
    mould.rough(2.6, low=-4)
    s = Solid("rock_arch", "A natural arch, 130 wide and 78 high, a gap 74 wide and 52 high under it.")
    on = lambda t: (curve(path, t), curve([(r,) for r in radii], t)[0])
    ways = [0, 1.0, None, 1.16, 2.2, None, 2.36, 3.3, None, 3.44, 4.5, None, 4.62, 5.6, None, 5.76, 6.9, None, 7.04, 8]
    dice = random.Random(f"arch {seed}")
    craggy(s, [None if t is None else on(t) for t in ways], "M", dice, sides=5, step=0.12, lean=0.3, edge=0.3, twist=0.17)
    # What fell from it, at its feet.
    for x, y, z, wide, deep, high, turn in ((-57, -7.5, -6, 10, 7, 22, 15), (56, 4.5, -6, 9, 8, 15, 50)):
        laid(s, slab(x, y, z, wide, deep, high, turn, dice, sides=6, shoulders=2, chips=4, cap=24, low=0.5, steep=(0, 10)), "M", dice)
    return near_line(held(fitted(held(fitted(s, mould, False), mould, over=0), mould, False), mould, over=0), ARCH_STOPS, 4.5)


# What of the arch stops a diver, `ARCH` in src/landmarks.rs: lines, each with how wide it is.
ARCH_STOPS = [
    ((-54, 0, -4), (-50, 0, 28), 13), ((-50, 0, 28), (-34, 0, 53), 12), ((-34, 0, 53), (0, 0, 66), 11),
    ((0, 0, 66), (34, 0, 53), 11), ((34, 0, 53), (50, 0, 28), 12), ((50, 0, 28), (56, 0, -4), 13),
]


def near_line(s, stops, most):
    """Draws in the corners that stand farther than `most` out of what stops a diver:
    one who leans on a flat face of the largest arch would be in it."""
    def worn(p):
        def out(stop):
            a, b, wide = stop
            way = [b[n] - a[n] for n in range(3)]
            along = sum((p[n] - a[n]) * way[n] for n in range(3)) / sum(v * v for v in way)
            on = [a[n] + way[n] * max(0, min(1, along)) for n in range(3)]
            return math.dist(p, on) - wide, on, wide
        far, on, wide = min((out(stop) for stop in stops), key=lambda found: found[0])
        if far <= most:
            return p
        return tuple(on[n] + (p[n] - on[n]) * (wide + most) / (wide + far) for n in range(3))

    s.faces = [(*(worn(p) for p in face[:3]), *face[3:]) for face in s.faces]
    return s


def curve(path, t):
    """A place on a smooth way through places, by their number."""
    k = min(int(t), len(path) - 2)
    a, b, c, d = (path[max(0, min(len(path) - 1, k + n))] for n in (-1, 0, 1, 2))
    u = t - k
    return tuple(b[n] + 0.5 * u * (c[n] - a[n] + u * (2 * a[n] - 5 * b[n] + 4 * c[n] - d[n] + u * (3 * (b[n] - c[n]) + d[n] - a[n]))) for n in range(len(path[0])))


def reef_arch():
    path = [(0, -27, -4), (1, -26, 10), (0, -20, 25), (-1, -8, 33), (0, 8, 33.5), (1, 20, 26), (0, 26, 11), (0, 27, -4)]
    radii = [9.5, 8.4, 8, 7.2, 7, 7.8, 8.6, 10]
    mould = Solid("reef_arch", "")
    mould.tube(path, radii, 7, "M")
    mould.rough(1.4, low=-3)
    s = Solid("reef_arch", "A reef's arch, 70 long across +y, an opening 34 wide and 26 high, coral on its back.")
    on = lambda t: (curve(path, t), curve([(r,) for r in radii], t)[0])
    ways = [0, 0.9, None, 1.05, 2, None, 2.15, 2.9, 3.5, None, 3.65, 4.5, None, 4.65, 5.5, None, 5.65, 7]
    craggy(s, [None if t is None else on(t) for t in ways], "M", random.Random("reef arch 1"), sides=5, step=0.09, lean=0.2, twist=0.13)
    held(s, mould, 0.022)
    dice = random.Random(12)
    for k, (y, z) in enumerate(((-24, 32), (-14, 38), (-3, 41), (8, 41), (17, 36), (25, 28))):
        colors = (PINK, GOLD_C, VIOLET_C, ORANGE_C, BLUE_C, PINK)[k]
        x = dice.uniform(-2, 2)
        mould.ball((x, y, z - 1.4), (3.4, 3.0, 2.6), "M", sides=6, levels=2)
        with s.at(x, y, z - 1.4):
            s.lathe([(-1.4, 2.9, 2.6), (0.5, 3.4, 3.0), (1.9, 2.3, 2.0), (2.6, 0, 0)], 6, lambda span, side, c=colors: c[min(3, 1 + span + side % 2)], axis="z", phase=k, ends=(False, None))
    return fitted(s, mould)


def rock_shelf():
    """Three beds of rock, the middle one the longest, so that its edge is a step
    above and below."""
    s, mould = Solid("rock_shelf", "A shelf of rock that juts from a wall, 40 long along +x and 12 thick, its back at its origin."), Solid("rock_shelf", "")
    low = [(-4, -15, -9), (14, -14, -7), (28, -7, -4), (30, 6, -4), (16, 14, -6), (-4, 15, -9)]
    mid = [(-4, -18, 0), (20, -17, 1), (35, -9, 1), (36, 8, 1), (20, 17, 1), (-4, 18, 0)]
    top = [(-4, -16, 3), (18, -15, 3), (32, -8, 2.6), (33, 7, 2.6), (18, 15, 3), (-4, 16, 3)]
    mould.loft([low, mid, top], "M")
    mould.rough(1.0)
    dice = random.Random("shelf 2")
    how = {"wear": 0.02, "foot": False}
    drop = lambda ring, z, by: [(x if x < 0 else x * by, y * by, z) for x, y, _ in ring]
    laid(s, block([*drop(low, -9, 0.86), *drop(mid, -2, 0.86)], dice, sides=7, shoulders=0, chips=5, depth=1.3, steep=(-22, -8), phase=180, cap=2, **how), "M", dice, under="L")
    laid(s, block([*drop(mid, -3.6, 0.95), *drop(mid, 1.4, 1.0)], dice, sides=8, shoulders=0, chips=8, depth=1.5, steep=(-6, 6), phase=180, cap=2, **how), "M", dice, top="N", under="L")
    laid(s, block([*drop(top, 0, 0.9), *drop(top, 3, 0.86)], dice, sides=7, shoulders=0, chips=6, depth=1.3, steep=(0, 12), phase=170, cap=3, **how), "M", dice, top="N")
    return held(fitted(held(fitted(s, mould), mould), mould), mould)


def ember_rock():
    """Three pieces of a split rock, and between them the heat of what is inside."""
    mould = rock("ember_rock", "", [(-2, 9.6, 8.6), (3, 9, 8), (7.4, 6, 5.4, 0.6, 0), (10, 2, 2, 1, 0)], 7, ("K", (0, 3)), 0.9)
    s = Solid("ember_rock", "A rock of the vents, 18 wide and 10 high, hot in its cracks.")
    dice = random.Random("ember 5")
    points = corners_of(mould)
    splits = [0.3, 2.2, 4.4]
    for k in range(3):
        faces = block(points, dice, sides=8, shoulders=4, chips=0, steep=(2, 14), phase=12 * k, cap=12)
        for a, side in ((splits[k], 1), (splits[(k + 1) % 3], -1)):
            # The crack opens upward and ends by the middle of the rock.
            n = unit((math.sin(a) * side, -math.cos(a) * side, 0.07))
            faces = sliced(faces, n, along(n, (0.6, 0.2, 6.0)) - 0.46, "side")
        laid(s, chipped(faces, dice, 4, 0.8, low=0.5), ("K", (0, 3)), dice, no=("foot",))
    # The heat: a strip deep in each crack, from the sand up to where they meet.
    skin = [face[:3] for face in mould.faces]
    for a in splits:
        c, n = math.cos(a), math.sin(a)
        strip = []
        for z in (-0.6, 2.6, 5.2, 7.2):
            out = 0.0
            while within(skin, (0.6 + c * (out + 0.2), 0.2 + n * (out + 0.2), z + 0.01)):
                out += 0.2
            out = max(out - 0.9, 0.0)
            strip.append([(0.6 + c * out - n * w, 0.2 + n * out + c * w, z) for w in (-0.95, 0.95)])
        for (p, q), (r, u) in zip(strip, strip[1:]):
            s.quad(p, q, u, r, EMBER_HOT)
        s.flat(*strip[-1], (0.6, 0.2, 7.9), EMBER_HOT)
    return fitted(s, mould)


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
    s, mould = Solid("scrap_heap", "A heap of ship's scrap, 14 wide and 7 high, to cut up."), Solid("scrap_heap", "")
    dice = random.Random(3)
    own = random.Random("scrap")
    mould.lathe([(-1.5, 7, 6), (1.6, 5.4, 4.8), (3, 2, 2)], 7, "L", axis="z")
    laid(s, block(corners_of(mould), own, sides=7, shoulders=3, chips=0, steep=(8, 22), cap=6, low=0), "L", own)
    keys = [RUST, RUST_LIGHT, IRON, STEEL_DARK, ("i", (50, -14)), RUST]
    for k in range(9):
        a = TAU * k * 0.382
        r = 1.2 + 0.42 * k
        size, key = ((6.5, 1.1, 1.1), (4.6, 3.4, 0.5), (3.2, 2.2, 2.0))[k % 3], keys[k % 6]
        placing = dict(x=math.cos(a) * r, y=math.sin(a) * r * 0.85, z=3.8 - k * 0.26, rx=dice.uniform(-35, 35), ry=dice.uniform(-45, 45), rz=dice.uniform(0, 180))
        with mould.at(**placing):
            mould.box((0, 0, 0), size, key)
        with s.at(**placing):
            x, y, z = (v / 2 for v in size)
            if k % 3 == 0:
                # A length of angle iron, cut slantwise.
                shape = [(-y, -z), (y, -z), (y, -z + 0.34), (-y + 0.34, -z + 0.34), (-y + 0.34, z), (-y, z)]
                ends = [[(t + 0.5 * side * (p - q) * 0.6, p, q) for p, q in shape] for side, t in ((1, -x + 0.3), (-1, x - 0.3))]
                s.loft(ends, lambda _span, side: shifted(key, 0, -5 if side in (2, 3) else 0), (False, False))
                for ring in ends:
                    s.quad(ring[0], ring[1], ring[2], ring[3], shifted(key, 0, 5))
                    s.quad(ring[0], ring[3], ring[4], ring[5], shifted(key, 0, 5))
            elif k % 3 == 1:
                # A plate that was bent when it was torn off.
                rows = ((-x, 0.8, 0.9), (-x * 0.1, 1.0, -0.35), (x * 0.55, 0.9, -0.1), (x, 0.55, 0.8))
                s.loft([[(t, -y * wide, rise - z), (t + 0.3, y * wide, rise - z), (t + 0.3, y * wide, rise + z), (t, -y * wide, rise + z)] for t, wide, rise in rows], lambda span, side: shifted(key, 0, (span % 2) * 3 + (5 if side % 2 else 0)))
            else:
                # A piece of pipe with its flange.
                s.lathe([(-x, y * 0.72, z * 0.72), (x * 0.5, y * 0.72, z * 0.72), (x * 0.5, y * 1.05, z * 1.05), (x, y * 1.05, z * 1.05), (x, y * 0.5, z * 0.5), (x * 0.3, y * 0.5, z * 0.5)], 6, lambda span, _side: BLACK if span == 4 else shifted(key, 0, 5 if span in (1, 2, 3) else 0), ends=(None, BLACK))
    for m in (s, mould):
        with m.at(1.0, 0.6, 5.2, ry=30):
            m.hoop((0, 0, 0), 1.7, 0.4, 9 if m is s else 7, RUST_LIGHT, axis="z")
    return fitted(s, mould)


def craggy(s, stations, key, dice, sides=5, edge=0.34, step=0.07, lean=0.1, light=3, worn=3, turn=0.0, turns=0.25, twist=0.0, ends=(None, None)):
    """Stone along a way, of few long planes with their edges broken off: rings
    of (place, radius), and None where a ledge runs round it, over which its
    sides step in or out by up to `step`. `edge` is how much of a side its broken
    edge takes, `lean` how far a ledge tips, `turns` how uneven the sides are, and
    `twist` how much they turn and their edges change from one ledge to the next."""
    places = [st[0] for st in stations if st]
    at = [turn + TAU * (k + dice.uniform(-turns, turns)) / sides for k in range(sides)]
    half = edge * math.pi / sides
    angles, halves = [a + h for a in at for h in (-half, half)], [half] * sides
    mean = lambda: [dice.uniform(1 - step, 1 + step) for _ in range(sides)]
    wide, groups, group, rings, tips = mean(), [], 0, [], []
    across = before = None
    number = 0
    for st in stations:
        if st is None:
            wide, group = mean(), group + 1
            if twist:
                halves = [half * dice.uniform(0.45, 1.6) for _ in at]
                angles = [b + h for a, w in zip(at, halves) for b in (a + dice.uniform(-twist, twist) * TAU / sides,) for h in (-w, w)]
            continue
        p, radius = st
        a, b = places[max(number - 1, 0)], places[min(number + 1, len(places) - 1)]
        way = unit(tuple(b[n] - a[n] for n in range(3)))
        # Where it turns back into its own mouth the rings keep their sense.
        if before and along(way, before) < 0:
            way = tuple(-c for c in way)
        before = way
        if across is None:
            across = (0.0, 1.0, 0.0) if abs(way[1]) < 0.8 else (1.0, 0.0, 0.0)
        dot = along(across, way)
        across = unit(tuple(across[n] - way[n] * dot for n in range(3)))
        up = cross(way, across)
        if not tips or groups[-1] != group:
            tips.append((dice.uniform(0, TAU), dice.uniform(0.3, 1) * lean if group else 0.0))
        tip, much = tips[-1] if 0 < number < len(places) - 1 else (0.0, 0.0)
        ring = []
        for k, angle in enumerate(angles):
            r = radius * wide[k // 2] / math.cos(halves[k // 2])
            rise = radius * much * math.cos(angle - tip)
            ring.append(tuple(p[n] + (across[n] * math.cos(angle) + up[n] * math.sin(angle)) * r + way[n] * rise for n in range(3)))
        rings.append(ring if radius else [p])
        groups.append(group)
        number += 1
    shade = {}

    def color(span, side):
        spot = (groups[span], side if groups[span] == groups[min(span + 1, len(groups) - 1)] else -1)
        if spot not in shade:
            shade[spot] = dice.randint(-light, light) + (worn if side % 2 == 0 else 0)
        return shifted(key(span, side) if callable(key) else key, 0, shade[spot])

    s.loft(rings, color, ends)


def slab(x, y, z, wide, deep, high, turn, dice, **how):
    """A block of its own, half as wide and deep as said each way, standing at a place."""
    c, n = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    flat = [(wide * math.cos(t * TAU / 8), deep * math.sin(t * TAU / 8)) for t in range(8)]
    return block([(x + p * c - q * n, y + p * n + q * c, z + h) for p, q in flat for h in (0, high)], dice, **how)


def spire(seed=24):
    mould = rock("rock_spire", "", [(-6, 22, 20), (10, 19, 17), (30, 16, 15, 2, 1), (34, 18, 16, 2, 1), (56, 11, 11, -2, 3), (60, 12.5, 12, -2, 3), (80, 6, 6, 1, 4), (96, 0, 0, 2, 5)], 7, "M", 2.0)
    s = Solid("rock_spire", "A spire of the drop-off, 96 tall.")
    dice = random.Random(f"spire {seed}")
    craggy(s, [((0, 0, -6), 20), ((0, 0, 11), 18), None, ((0.6, 0.4, 14), 16.4), ((2, 1, 31), 15.4), None, ((2, 1, 34.5), 16.4), ((-2, 3, 56.5), 11.4), None, ((-2, 3, 60), 12.2), ((-0.3, 3.5, 74), 7.6), None, ((0, 3.7, 76.5), 6.6), ((1.2, 4.2, 88), 3.6), ((2, 5, 96), 0)], "M", dice, step=0.13, lean=0.26, edge=0.26)
    # A block that has split from its foot and leans there.
    faces = trimmed(slab(-11, 8, -5.5, 10, 10, 21.5, 60, dice, sides=6, shoulders=2, chips=0, cap=28, steep=(3, 12)), mould)
    laid(s, chipped(faces, dice, 3, 1.2, 0.5), "M", dice)
    return held(fitted(held(fitted(s, mould), mould), mould), mould)


def stack(seed=30):
    """Slabs, each broken round, chipped along its top and cracked once across."""
    mould = Solid("rock_stack", "")
    s = Solid("rock_stack", "Slabs of rock piled in steps, 60 wide and 40 high.")
    dice = random.Random(f"stack{seed}")
    for k, (x, y, z, wide, deep, high, turn) in enumerate(((0, 0, -5, 30, 24, 17, 4), (4, -3, 12, 23, 18, 11, 20), (-3, 2, 23, 16, 13, 9, -12), (2, 0, 32, 9, 8, 7, 30))):
        slab = Solid(f"slab{k}", "")
        for m in (mould, slab):
            with m.at(x, y, z, rz=turn):
                m.lathe([(0, wide, deep), (high * 0.7, wide * 0.97, deep * 0.97), (high, wide * 0.8, deep * 0.8)], 7, "M", axis="z")
        points = [(p[0], p[1], p[2] - (1.5 if k and p[2] < z + 0.1 else 0)) for p in corners_of(slab)]
        one = Solid(f"block{k}", "")
        faces = trimmed(block(points, dice, sides=(8, 7, 7, 6)[k], shoulders=(4, 3, 3, 2)[k], chips=0, wear=0.04, phase=turn, steep=(-3, 7), cap=4), slab, 0.02, z + 0.5 if k else 0.5, 7)
        laid(one, chipped(faces, dice, (6, 5, 4, 3)[k], (2.2, 1.9, 1.5, 1.1)[k], 0.5), "M", dice, top="N", no=("foot",) if k else ())
        s.add(held(one, slab, 0.02))
    mould.rough(1.3, low=-4)
    return fitted(s, mould)


def stalagmite(name, note, high, wide, count):
    """A cone that grew drip by drip: a lip runs round it where it stood still."""
    mould, s = Solid(name, ""), Solid(name, note)
    dice = random.Random(name)
    own = random.Random(f"{name} 2")
    for k in range(count):
        a = TAU * k * 0.382
        r = 0 if k == 0 else wide * 0.95
        h = high * (1 if k == 0 else dice.uniform(0.35, 0.65))
        w = wide * (1 if k == 0 else 0.6)
        x, y = math.cos(a) * r, math.sin(a) * r
        plain, one = Solid("", ""), Solid("", "")
        plain.lathe([(-3, w * 1.2, w * 1.2, x, y), (h * 0.12, w * 0.85, w * 0.85, x, y), (h * 0.5, w * 0.5, w * 0.5, x, y), (h * 0.55, w * 0.56, w * 0.56, x, y), (h, 0, 0, x, y)], 6, "L", axis="z")
        mould.add(plain)
        rings = [(-3, 1.2), (h * 0.12, 0.88), None, (h * 0.15, 0.78), (h * 0.34, 0.62), None, (h * 0.375, 0.68), (h * 0.53, 0.5), None, (h * 0.565, 0.56), (h * 0.78, 0.3), (h, 0)]
        if k:
            rings = [(-3, 1.2), (h * 0.14, 0.84), (h * 0.5, 0.5), None, (h * 0.555, 0.58), (h * 0.8, 0.28), (h, 0)]
        lean = own.uniform(-0.02, 0.02) * h, own.uniform(-0.02, 0.02) * h
        place = lambda z: (x + lean[0] * math.sin(math.pi * max(z, 0) / h), y + lean[1] * math.sin(math.pi * max(z, 0) / h), z)
        dark = h * 0.3
        craggy(one, [st and (place(st[0]), w * st[1]) for st in rings], lambda span, _side, n=(3 if k == 0 else 2): "L" if span < n else "M", own, sides=5 if k == 0 else 4, step=0.06, lean=0.12, turn=own.uniform(0, 1), edge=0.4)
        s.add(held(one, plain, 0.024))
    mould.rough(0.5, low=-1)
    return fitted(s, mould)


def column():
    mould = rock("cave_column", "", [(-4, 15, 14), (6, 10.5, 10), (24, 6.5, 6.5, 1, 0), (44, 5, 5, 1.5, 1), (62, 6.5, 6, 0.5, 1), (80, 10, 10, 0, 0), (90, 15, 14)], 7, "L", 1.1)
    s = Solid("cave_column", "A cave's column from floor to roof, 90 tall.")
    at = lambda z, r, x=0.0, y=0.0: ((x, y, z), r)
    craggy(s, [at(-4, 14.5), at(5, 10.6), None, at(7, 9.2, 0.2), at(16, 7.4, 0.6), at(25, 6.4, 1), None, at(27.5, 7.0, 1.1), at(43, 5.1, 1.5, 1), None, at(45.5, 5.8, 1.4, 1), at(58, 5.8, 0.8, 1), at(70, 7.6, 0.3, 0.6), None, at(72.5, 8.6, 0.2, 0.5), at(81, 10.4), at(90, 14.5)], "L", random.Random("column"), sides=6, step=0.07, lean=0.14)
    return held(fitted(s, mould), mould)


def spar(high, wide, dice, sides=6, bevels=2, low=0.0, tip=0.74, lean=0.3, waist=0.8):
    """A crystal cut by planes, as a block's faces: a prism a little wider above,
    `bevels` of its edges cut, and a point of broad faces with narrow ones between
    them, off the middle by `lean`. Tags: `side` with a number, `bevel`, `tip`,
    `cut` for the narrow ones and `foot`."""
    far = high * 4 + 20
    b = [(x * far, y * far, z * far) for x, y, z in ((-1, -1, -1), (1, -1, -1), (1, 1, -1), (-1, 1, -1), (-1, -1, 1), (1, -1, 1), (1, 1, 1), (-1, 1, 1))]
    faces = [([b[k] for k in f], "side0") for f in ((0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7))]
    flat = wide * math.cos(math.pi / sides)
    a = dice.uniform(0, TAU)
    top = (math.cos(a) * wide * lean, math.sin(a) * wide * lean, high)
    turns = [TAU * (k + dice.uniform(-0.1, 0.1)) / sides for k in range(sides)]
    broad = flat * (1 - waist) / (high * 0.75)
    for k, t in enumerate(turns):
        n = unit((math.cos(t), math.sin(t), -broad))
        faces = sliced(faces, n, along(n, (math.cos(t) * flat, math.sin(t) * flat, high * 0.75)), f"side{k}")
    faces = sliced(faces, (0, 0, -1), -low, "foot")
    for k, t in enumerate(turns):
        main = k % 2 == 0
        at = high * (tip + dice.uniform(-0.05, 0.05) if main else min(0.95, tip + 0.13 + dice.uniform(-0.03, 0.03)))
        rim = (math.cos(t) * flat, math.sin(t) * flat, at)
        n = unit((math.cos(t) * (high - at), math.sin(t) * (high - at), flat - top[0] * math.cos(t) - top[1] * math.sin(t)))
        faces = sliced(faces, n, along(n, rim), "tip" if main else "cut")
    for k in range(bevels):
        k = (k * 2 + 1) % sides
        t = turns[k] + math.pi / sides
        n = unit((math.cos(t), math.sin(t), -broad))
        faces = sliced(faces, n, along(n, (math.cos(t) * wide, math.sin(t) * wide, high * 0.75)) - wide * 0.07, "bevel")
    return faces


def cut_gem(s, faces, dark, mid, light):
    """A `spar` in its three colors: the point's broad faces are the light ones."""
    for points, tag in faces:
        if tag != "foot":
            s.fan(points, light if tag == "tip" else shifted(mid, 0, 7) if tag == "bevel" else mid if tag == "cut" or int(tag[4:]) % 2 else dark)


def crystals(name, note, dark, mid, light, count=6, high=16):
    s, mould = Solid(name, note), Solid(name, "")
    dice = random.Random(name)
    own = random.Random(f"{name} 2")
    mould.lathe([(-2, 7, 6.4), (1.6, 6, 5.4), (3.0, 3, 2.6)], 7, "L", axis="z")
    laid(s, block(corners_of(mould), own, sides=8, shoulders=4, chips=4, cap=5, low=-1, steep=(4, 14)), "L", own, no=("foot",))
    for k in range(count):
        a = TAU * k * 0.382
        lean = 0 if k == 0 else dice.uniform(18, 46)
        h = high * (1 if k == 0 else dice.uniform(0.45, 0.8))
        w = 1.7 * (1.2 if k == 0 else dice.uniform(0.7, 1.0))
        for m in (mould, s):
            with m.at(math.cos(a) * 2.4 * (k > 0), math.sin(a) * 2.4 * (k > 0), 0, rz=math.degrees(a)), m.at(ry=lean):
                if m is mould:
                    m.lathe([(0, w * 0.8, w * 0.8), (h * 0.78, w, w), (h, 0, 0)], 5, mid, axis="z")
                else:
                    cut_gem(s, spar(h, w * 1.04, own, 6, 3 if k == 0 else 1 if k < 4 else 0, low=1.0), dark, mid, light)
    # Young ones between them, at the edge of the stone.
    for k in range(5):
        a = TAU * (k + 0.5) * 0.382 + 0.5
        with s.at(math.cos(a) * 4.1, math.sin(a) * 3.7, 0.8, rz=math.degrees(a)), s.at(ry=own.uniform(10, 34)):
            s.lathe([(0, 0.62, 0.62), (own.uniform(1.9, 3.2), 0.72, 0.72), (own.uniform(3.6, 4.8), 0, 0)], 4, lambda span, side: light if span == 1 and side == 1 else (mid if side % 2 else dark), axis="z", phase=k, ends=(False, None))
    return fitted(s, mould)


# The vents.


def on_skin(skin, angle, z, off):
    """The place at a height and an angle about z, `off` out of the skin there."""
    c, n = math.cos(angle), math.sin(angle)
    most = 0.0
    for face in skin:
        # Where this face is cut at that height, and where that line meets the way out.
        ends = []
        for p, q in zip(face, (*face[1:], face[0])):
            if (p[2] - z) * (q[2] - z) < 0:
                t = (z - p[2]) / (q[2] - p[2])
                x, y = p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t
                ends.append((x * c + y * n, y * c - x * n))
        if len(ends) == 2 and ends[0][1] * ends[1][1] <= 0 and ends[0][1] != ends[1][1]:
            (a, u), (b, v) = ends
            most = max(most, a + (b - a) * u / (u - v))
    return (c * (most + off), n * (most + off), z)


def chimney(name, note, high, wide):
    mould, s = Solid(name, ""), Solid(name, note)
    rings = [(-4, wide * 1.5, wide * 1.4), (high * 0.1, wide * 1.05, wide), (high * 0.3, wide * 0.75, wide * 0.75, 1, 0), (high * 0.42, wide * 0.86, wide * 0.8, 1, 0), (high * 0.7, wide * 0.55, wide * 0.55, 0, 1), (high * 0.78, wide * 0.66, wide * 0.62, 0, 1), (high, wide * 0.42, wide * 0.42, 1, 1), (high - 2, wide * 0.24, wide * 0.24, 1, 1)]
    mould.lathe(rings, 7, "K", axis="z")
    mould.rough(wide * 0.07, low=-1)
    dice = random.Random(f"{name} 2")
    dark, grey, brown, pale = ("K", (0, 5)), ("L", (0, -4)), ("p", (-16, -14)), ("p", (-16, -8))
    # Each of its crusts hangs over the one below, rusted under its lip.
    way = [(-4, 1.45, 0, 0), (high * 0.1, 1.03, 0, 0), None, (high * 0.125, 0.94, 0.2, 0), (high * 0.3, 0.74, 1, 0), None, (high * 0.345, 0.86, 1, 0), (high * 0.43, 0.84, 1, 0), (high * 0.57, 0.68, 0.5, 0.5), (high * 0.7, 0.54, 0, 1), None, (high * 0.735, 0.66, 0, 1), (high * 0.79, 0.64, 0, 1), (high * 0.91, 0.52, 0.6, 1), (high, 0.445, 1, 1), (high - 0.3, 0.41, 1, 1), (high - 2, 0.24, 1, 1)]
    keys = [grey, brown, dark, brown, dark, dark, dark, brown, dark, dark, dark, dark, EMBER_HOT]
    craggy(s, [w and ((w[2], w[3], w[0]), w[1] * wide) for w in way], lambda span, _side: keys[span], dice, sides=4, edge=0.42, step=0.07, lean=0.1, ends=(None, EMBER_HOT))
    # Cracks that show the heat: a sliver whose middle stands a little out of the crust.
    crust = [face[:3] for face in s.faces]
    for a, z in ((0.4, 0.2), (2.6, 0.36), (4.6, 0.24)):
        r = wide * (0.9 if z < 0.3 else 0.84)
        low, top, left, right, out = (on_skin(crust, a + t / r, high * z + up, off) for t, up, off in ((0, -4, -0.2), (0, 5, -0.2), (0.9, -1, -0.15), (-0.9, -1, -0.15), (0, -0.6, 0.35)))
        for p, q in ((low, left), (left, top), (top, right), (right, low)):
            s.flat(p, q, out, EMBER_HOT)
    # A dead spout at its foot.
    if high > 30:
        craggy(s, [((-9, 7, -3), 5.2), ((-8.4, 6.6, 7), 3.7), None, ((-8.2, 6.5, 8.4), 4.1), ((-8.6, 6.8, 14.5), 2.7), ((-8.6, 6.8, 13), 1.5)], lambda span, _side: (grey, brown, dark, pale)[span], dice, sides=3, edge=0.5, step=0.05, ends=(None, BLACK))
    return fitted(s, mould)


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
        # A tube that bends as it rises and flares at its mouth, and a plume of
        # red out of it, round its middle and drawn to a point.
        bend = (-n * 0.35 * (1 if k % 2 else -1), c * 0.35 * (1 if k % 2 else -1))
        tone = CREAM if k % 2 else CREAM_DARK
        s.tube([(x, y, -1), ((x + tx) / 2 + bend[0], (y + ty) / 2 + bend[1], h * 0.52), (tx, ty, h)], [0.8, 0.74, 1.0], 5, lambda span, _side: shifted(tone, 0, span * 3), ends=(False, ("u", (12, -12))))
        s.lathe([(h - 0.5, 0, 0, tx, ty), (h + 1.2, 1.3, 1.3, tx, ty), (h + 2.3, 1.02, 1.02, tx, ty), (h + 3.4, 0, 0, tx, ty)], 5, lambda span, side: ("v", (14, -4 + span * 2)) if side % 2 else ("u", (12, 4 + span * 2)), axis="z", phase=a)
    return s


# Ore.


def ore_base():
    return broken_rock("ore_base", "The stone an ore's shards stand in.", [(-2.5, 9.6, 8.6), (1.6, 9.0, 8.0), (4.6, 6.4, 5.6, 0.5, 0), (6.0, 3.0, 2.6, 0.8, 0.4)], 7, "L", 0.7, ORE_BASE, seed=29)


ORE_BASE = [
    (1.2, 0.5, 0.84, None, {"sides": 7, "shoulders": 3, "chips": 2, "steep": (4, 14), "cap": 5}),
    (-1.1, -0.5, 0.92, 2.9, {"sides": 6, "shoulders": 1, "chips": 3, "phase": 25, "cap": 9}),
]


def shard(name, note, dark, mid, light):
    """A cut crystal with two young ones at its foot."""
    s, mould = Solid(name, note), Solid(name, "")
    mould.lathe([(-1.5, 1.4, 1.4), (0.5, 1.9, 1.9), (6.4, 2.5, 2.5), (11, 0, 0, 0.6, 0)], 5, mid, axis="z")
    dice = random.Random("shard")
    with s.at(z=-1.5):
        cut_gem(s, spar(12.5, 2.7, dice, 6, 3, tip=0.62, lean=0.24, waist=0.74), dark, mid, light)
    for a, h in ((0.5, 5.4), (2.9, 4.2)):
        with s.at(math.cos(a) * 1.55, math.sin(a) * 1.55, -1.0, rz=math.degrees(a)), s.at(ry=5):
            s.lathe([(0, 0.7, 0.7), (h * 0.7, 0.95, 0.95), (h, 0, 0, -0.2, 0)], 4, lambda span, side: light if span == 1 and side == 0 else (mid if side % 2 else dark), axis="z", ends=(False, None))
    return fitted(s, mould)


def round_shard(name, note, dark, mid, light):
    """A crystal as broad as it is high: the twenty four kites a garnet grows, and
    the six corners between them cut."""
    s, mould = Solid(name, note), Solid(name, "")
    mould.lathe([(-1.5, 1.5, 1.5), (1.4, 3.7, 3.7), (4.8, 4.0, 4.0), (7.6, 2.2, 2.2), (8.6, 0, 0)], 6, mid, axis="z")
    b = [(x * 9, y * 9, z * 9) for x, y, z in ((-1, -1, -1), (1, -1, -1), (1, 1, -1), (-1, 1, -1), (-1, -1, 1), (1, -1, 1), (1, 1, 1), (-1, 1, 1))]
    faces = [([b[k] for k in f], "") for f in ((0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7))]
    tilt = turning_of(20, 13)
    dice = random.Random("garnet")
    shades = ("mid", "light", "edge", "dark", "mid")
    k = 0
    for u in (-1, 1):
        for v in (-1, 1):
            for w in (-1, 1):
                for n in ((2 * u, v, w), (u, 2 * v, w), (u, v, 2 * w)):
                    faces = sliced(faces, unit(tilt(n)), 1 - dice.uniform(0, 0.05), shades[k % 5])
                    k += 1
    for n in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)):
        faces = sliced(faces, tilt(n), 1.06 - dice.uniform(0, 0.05), "dark" if n[2] < 0 else "edge")
    for points, tag in faces:
        s.fan(points, {"dark": dark, "mid": mid, "light": light, "edge": shifted(mid, 0, 5)}[tag])
    return fitted(s, mould, False)


def turning_of(a, b):
    """A turn about x and then about y, in degrees, as a function of a place."""
    a, b = math.radians(a), math.radians(b)

    def turned(p):
        x, y, z = p[0], p[1] * math.cos(a) - p[2] * math.sin(a), p[1] * math.sin(a) + p[2] * math.cos(a)
        return x * math.cos(b) + z * math.sin(b), y, z * math.cos(b) - x * math.sin(b)

    return turned


def banded_shard(name, note, dark, mid, light):
    """Lumps grown one on another, in bands."""
    s, mould = Solid(name, note), Solid(name, "")
    mould.lathe([(-1.5, 2.4, 2.4), (1.6, 3.9, 3.7), (3.6, 3.3, 3.2, 0.3, 0), (5.8, 3.7, 3.5, 0.5, 0.2), (8.0, 2.4, 2.3, 0.6, 0.3), (9.2, 0, 0, 0.6, 0.3)], 6, mid, axis="z", phase=0.3)
    s.lathe([(-1.5, 2.3, 2.3), (1.3, 3.7, 3.5), (3.5, 3.0, 2.9, 0.3, 0), (4.5, 3.5, 3.3, 0.4, 0.1), (6.2, 3.4, 3.2, 0.5, 0.2), (8.2, 2.0, 1.9, 0.6, 0.3), (9.2, 0, 0, 0.6, 0.3)], 9, lambda span, side: [dark, light, mid, mid, light, dark][span], axis="z", phase=0.3, ends=(False, None))
    return fitted(s, mould)


def hulk():
    """What is left of a hull's side: ribs that stand out of the floor over a keel,
    and rust that hangs from them. Its plates are `shard_hull`, four of them."""
    s = Solid("hulk", "A torn piece of a hull on the deep's floor, 46 long and 24 high: ribs on a keel, to cut up. Its plates are `shard_hull`.")
    # The keel, a beam of two flanges and a web, broken off slantwise.
    keel = [(-1.8, -1.8), (1.8, -1.8), (1.8, -0.9), (0.7, -0.5), (0.7, 1.9), (1.8, 2.2), (1.8, 3.0), (-1.8, 3.0), (-1.8, 2.2), (-0.7, 1.9), (-0.7, -0.5), (-1.8, -0.9)]
    spans = [[(x + lean * (z + 1.8), -9 + y, z) for y, z in keel] for x, lean in ((-23, 0.0), (23, -0.5))]
    s.loft(spans, lambda _span, side: RUST if side == 6 else shifted(HULL_R[1], 0, (0, 4, 6, -6, 6, -4)[side % 6]), ends=(False, False))
    for ring in spans:
        for part in ((0, 1, 2, 11), (11, 2, 3, 10), (10, 3, 4, 9), (9, 4, 5, 8), (8, 5, 6, 7)):
            s.quad(*(ring[n] for n in part), HULL_R[0])
    for k, x in enumerate((-20, -10, 0, 10, 20)):
        high = (15, 21, 24, 19, 11)[k]
        lean = (0, 1, 2, 0.6, -1)[k]
        key = (HULL_R[0], RUST, HULL_R[1])[k % 3]
        path = [(x, -9, 1.5), (x + 0.2, -3.4, 2.4), (x + 0.4, 1.7, high * 0.2 + 1.2), (x + 0.6, 4.4, high * 0.48), (x + 1.4, 5.0 - lean, high - 0.4), (x + 1.7, 5.0 - lean - 0.2, high + 0.3)]
        s.tube(path, [2.0, 1.9, 1.75, 1.5, 0.75, 0.0], 4, lambda _span, side, key=key: shifted(key, 0, (0, 3, -2, 2)[side]), ends=(False, None))
    # A stringer along them, broken at its end, a lower one, and the bilge it holds yet.
    s.tube([(-22, 4.2, 7.2), (-10, 4.5, 9.2), (0, 4.6, 10.6), (13, 4.4, 9.4), (18, 8.4, 6.0)], [0.8, 1.0, 1.0, 0.95, 0.5], 4, lambda _span, side: shifted(RUST_LIGHT, 0, -5 * (side % 2)))
    s.tube([(-21, 1.2, 3.6), (4, 1.6, 5.2), (11, 2.2, 4.6)], [0.7, 0.8, 0.5], 3, RUST)
    for k in range(4):
        x = -20 + 10 * k
        key = (HULL_R[2], HULL_R[0], ("M", (-20, 0)), HULL_R[1])[k]
        near, mid, far = (x, -7.2, 1.6), (x + 0.1, -3.4, 2.5), (x + 0.3, 0.4 + k % 2, 4.4)
        s.quad(near, (x + 10, -7.2, 1.6), (x + 10.1, -3.4, 2.5), mid, key)
        s.quad(mid, (x + 10.1, -3.4, 2.5), (x + 10.3, 0.4, 4.0), (x + 4.8, -0.9 + k % 2 * 0.8, 3.5), shifted(key, 0, 4))
        s.flat(mid, (x + 4.8, -0.9 + k % 2 * 0.8, 3.5), far, shifted(key, 0, 4))
    for x, z, long in ((-15.6, 8.0, 5.0), (-5, 9.6, 7.4), (-2.0, 10.0, 4.6), (5, 9.9, 6.8), (8.4, 9.6, 4.0)):
        key = ("q", (-26, -4))
        ring = [(x - 1.1, 4.4, z), (x + 0.1, 3.8, z), (x + 1.2, 4.5, z), (x, 5.2, z)]
        low = [(x - 0.5, 4.6, z - long * 0.55), (x + 0.1, 4.3, z - long * 0.55), (x + 0.5, 4.7, z - long * 0.55), (x, 5.0, z - long * 0.55)]
        s.loft([ring, low, [(x, 4.8, z - long)]], lambda _span, side, key=key: key if side % 2 else ("p", (-20, 2)), ends=(False, False))
    return s


def shard_hull():
    """Two strakes, lapped, torn along the top, with a stiffener behind."""
    s, mould = Solid("shard_hull", "A plate of a torn hull, 11 wide and 12 high, bent, its paint half gone."), Solid("shard_hull", "")
    for y in (0, -0.9):
        for p, q, r in (((-5.4, 0, -1.4), (5.6, -0.2, -1.2), (0.4, 0.9, -1.8)), ((-5.8, 0.6, 4.6), (0.2, 1.9, 4.8), (5.4, 0.8, 4.4)), ((-4.6, 0, 10.2), (0.8, 0.8, 11.6), (4.4, -0.8, 8.4))):
            mould.flat(*((v[0], v[1] + y, v[2]) for v in (p, q, r)), RUST)
    back = lambda p: (p[0], p[1] - 0.6, p[2])
    low = [[(-5.4, 0.0, -1.4), (-2.2, 0.55, -1.0), (0.9, 0.85, -1.8), (5.6, -0.2, -1.2)], [(-5.8, 0.6, 4.9), (-2.0, 1.6, 5.1), (1.4, 1.7, 5.1), (5.4, 0.8, 4.7)]]
    top = [[(-5.6, 0.25, 4.2), (-2.0, 1.2, 4.3), (1.4, 1.3, 4.3), (5.3, 0.45, 3.9)], [(-5.0, 0.0, 9.6), (-1.9, 0.55, 8.9), (1.2, 0.75, 10.2), (4.5, -0.7, 8.4)]]
    # Red lead under, a band of white, bare and rusted steel: a ship's, not a stone's.
    keys = [[RED, ("u", (12, 4)), ("u", (12, 0))], [CREAM_DARK, STEEL, ("N", (-170, 10))]]
    for row, (a, b) in enumerate((low, top)):
        for k in range(3):
            s.quad(a[k], a[k + 1], b[k + 1], b[k], keys[row][k])
            s.quad(back(a[k]), back(a[k + 1]), back(b[k + 1]), back(b[k]), HULL_R[(row + k) % 2])
        rim = [*a, *reversed(b)]
        for k in range(8):
            p, q = rim[k], rim[(k + 1) % 8]
            s.quad(p, q, back(q), back(p), RUST_LIGHT)
    for a, b, tip in ((top[1][0], top[1][1], (-3.9, 0.0, 10.9)), (top[1][1], top[1][2], (0.7, 0.8, 11.6)), (top[1][2], top[1][3], (2.2, 0.5, 10.4))):
        for p, q in ((a, b), (b, back(b)), (back(b), back(a)), (back(a), a)):
            s.flat(p, q, tip, RUST_LIGHT if q != b else STEEL)
    for x in (-3.4, 2.9):
        ring = lambda z, y: [(x - 0.5, y, z), (x + 0.5, y, z), (x, y - 0.9, z)]
        s.loft([ring(-0.9, -0.4), ring(4.2, 0.35), ring(8.2, -0.25)], HULL_R[1])
    return fitted(s, mould)


def nugget(name, note, dark, mid, light):
    s, mould = Solid(name, note), Solid(name, "")
    mould.ball((0, 0, 1.3), (1.9, 1.5, 1.4), mid, sides=5, levels=2)
    mould.rough(0.25, low=0.1)
    dice = random.Random("nugget 2")
    faces = block(corners_of(mould), dice, sides=6, shoulders=4, chips=3, wear=0.06, depth=0.32, cap=16, steep=(-24, 14))
    for k, (points, tag) in enumerate(faces):
        s.fan(points, light if tag == "chip" else [dark, mid, light, mid][k % 4])
    return fitted(s, mould, False)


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


def torn(s, outer, inner, tips, keys, back=-1):
    """The torn edge of a plate of some thickness: between each corner of two
    rings and the next a tooth, whose point stands `tips` past them along x and
    is bent to the inside."""
    for k in range(len(outer) - 1):
        p, q, r, t = outer[k], outer[k + 1], inner[k], inner[k + 1]
        lean = 0.25 + (k * 3 % 5) * 0.12
        tip = tuple((p[n] * (1 - lean) + q[n] * lean) * 0.55 + (r[n] * (1 - lean) + t[n] * lean) * 0.45 for n in range(3))
        tip = (tip[0] + back * tips[k], tip[1], tip[2])
        s.flat(p, q, tip, keys[k % len(keys)])
        s.flat(r, t, tip, shifted(keys[k % len(keys)], 0, -4))
        s.flat(p, r, tip, RUST_LIGHT)
        s.flat(q, t, tip, RUST_LIGHT)


def split(ring, at):
    """A ring with more corners: a new one on each side that `at` names."""
    out = []
    for k, p in enumerate(ring):
        out.append(p)
        if k in at:
            q = ring[k + 1]
            out.append(tuple((p[n] + q[n]) / 2 for n in range(3)))
    return out


def hull_ring(x, half, keel, deck):
    """`ship_ring` with one more corner a side, where the strakes meet."""
    low = deck * 0.3 + keel * 0.7
    side = [(half, deck), (half * 0.995, deck * 0.55 + low * 0.45), (half * 0.965, low), (half * 0.6, keel)]
    return [(x, y, z) for y, z in side] + [(x, -y, z) for y, z in reversed(side)]


def strakes(plates, spans):
    """Plates as large as `ship_ring`'s on the rings of `hull_ring`: one reaches
    over more than a span, and its two strakes differ by a shade."""
    return lambda span, side: shifted(plates(spans[span], (0, 0, 1, 2, 3, 4, 4)[side]), 0, 3 if side in (1, 5) else 0)


def wreck_bow():
    s = Solid("wreck_bow", "A freighter's bow, 120 long, torn off at x -50 and open there to swim in; its origin is on its keel.")
    dice = random.Random(8)
    outer = [hull_ring(*r) for r in ((-50, 38, 0, 62), (-14, 36, 0, 63), (4, 32, 0.3, 64.3), (22, 26, 1, 66), (36, 19.7, 3, 68.4), (50, 12, 6, 71), (70, 2, 26, 76))]
    plates = wreck_key(dice)
    s.loft(outer, strakes(plates, (0, 1, 1, 2, 2, 3)), ends=(False, None), closed=False)
    inner = [[(x, y * 0.93, max(z, 2.5)) for x, y, z in r] for r in (outer[0], outer[3])]
    s.loft(inner, ("K", (0, 2)), ends=(False, "K"), closed=False)
    torn(s, split(outer[0], (1, 3)), split(inner[0], (1, 3)), (7, 12, 8, 13, 9, 14, 10, 15, 11), HULL_R[:3])
    # The deck, open behind, its edge torn, and a hatch with its coaming in it.
    deck = ("M", (-30, -8))
    s.quad((-34, 35, 61), (-34, -35, 61), (22, -25, 65), (22, 25, 65), deck)
    for y, wide, reach in ((27, 7, 8), (8, 9, 12), (-14, 8, 5), (-29, 5, 10)):
        s.flat((-34, y + wide, 61), (-34, y - wide, 61), (-34 - reach, y - 2, 59.5), ("M", (-30, -14)))
    s.quad((22, 25, 65), (22, -25, 65), (50, -11.5, 70), (50, 11.5, 70), ("M", (-30, -4)))
    s.flat((50, 11.5, 70), (50, -11.5, 70), (69, 0, 75.5), deck)
    up = lambda x: 61 + (x + 34) / 14
    frame = lambda g, h: [(x, y, up(x) + h) for x, y in ((-20 - g, -13 - g), (8 + g, -13 - g), (8 + g, 13 + g), (-20 - g, 13 + g))]
    s.loft([frame(1.6, -0.5), frame(1.6, 3.2), frame(0, 3.2), frame(0, 0.3)], lambda span, _side: (HULL_R[0], RUST_LIGHT, IRON)[span], ends=(False, BLACK))
    # A frame inside, which shows in the mouth.
    s.tube([(-38, 34.5, 58), (-38, 33, 20), (-38, 21, 5), (-38, -21, 5), (-38, -33, 20), (-38, -34.5, 58)], 1.7, 4, HULL_R[1], ends=(False, False))
    for side in (-1, 1):
        # The hawse, and the rail on its posts.
        with s.at(44, side * 15.0, 58, rz=side * -28, size=(1, side, 1)):
            s.lathe([(-1.5, 3.4, 3.6), (1.3, 3.4, 3.6), (1.5, 1.9, 2.1), (0.2, 1.7, 1.9)], 6, lambda span, _side: BLACK if span == 2 else IRON, axis="y", ends=(False, BLACK))
        rail = [(-30, side * 34, 70), (4, side * 31, 71.8), (27, side * 23.4, 74), (40, side * 17, 75)]
        s.tube(rail, 0.7, 3, RUST)
        for x, y, z in (rail[0], rail[2]):
            s.quad((x - 0.6, y, z - 9.5), (x + 0.6, y, z - 9.5), (x + 0.5, y, z), (x - 0.5, y, z), RUST)
    # The windlass.
    s.box((28, 0, 67.4), (9, 15, 3.4), RUST)
    s.lathe([(-6.6, 2.7, 2.7, 28, 69.6), (6.6, 2.7, 2.7, 28, 69.6)], 6, RUST_LIGHT, axis="y", ends=(IRON, IRON))
    return s


def wreck_mid():
    s = Solid("wreck_mid", "A freighter's middle, 90 long, its plates gone on one side so that a diver swims in between the ribs.")
    dice = random.Random(4)
    for k in range(6):
        x = -42 + k * 16.8
        s.tube([(x, 38, 62), (x, 37, 22), (x, 24, 3), (x, 0, 2), (x, -24, 3), (x, -37, 22), (x, -38, 46 + (k * 11) % 17)], [1.7, 1.7, 1.7, 1.7, 1.7, 1.7, 1.2], 4, HULL_R[k % 3])
    # Port side whole, the bottom, and a few plates to starboard.
    for k in range(5):
        a, b = -42 + k * 16.8, -42 + (k + 1) * 16.8
        s.quad((a, 38.5, 62), (b, 38.5, 62), (b, 37.5, 22), (a, 37.5, 22), wreck_plate_key(dice))
        s.quad((a, 37.5, 22), (b, 37.5, 22), (b, 24, 1), (a, 24, 1), wreck_plate_key(dice))
        s.quad((a, 24, 1), (b, 24, 1), (b, -24, 1), (a, -24, 1), wreck_plate_key(dice))
        if k in (0, 1, 3):
            key = wreck_plate_key(dice)
            s.quad((a, -37.5, 22), (b, -37.5, 22), (b, -24, 1), (a, -24, 1), key)
            if k == 1:
                # What is left of the plate over it.
                s.flat((a, -37.5, 22), (b, -37.5, 22), (a, -37.9, 33), key)
                s.flat((a + 8.4, -37.5, 22), (b, -37.5, 22), (b, -37.8, 27), key)
        if k in (0, 3):
            key = wreck_plate_key(dice)
            s.quad((a, -38.5, 46), (b, -38.5, 44), (b, -37.5, 22), (a, -37.5, 22), key)
            # Its upper edge is torn in two long teeth, bent out.
            s.flat((a, -38.5, 46), (a + 8, -38.5, 45), (a + 2.5, -38.3, 54), shifted(key, 0, 3))
            s.flat((a + 8, -38.5, 45), (b, -38.5, 44), (b - 3, -38.3, 50), shifted(key, 0, 3))
    # Stringers along the ribs, one broken where the side is open.
    s.tube([(-44, 36.4, 42), (44, 36.4, 42)], 1.1, 3, RUST)
    s.tube([(-43, -36.2, 34), (-8, -36.4, 34.4), (3, -35.0, 29)], [1.1, 1.1, 0.5], 3, RUST)
    # A deck half fallen in.
    s.quad((-42, 37, 60), (10, 37, 60), (6, 2, 56), (-42, -4, 58), ("M", (-30, -8)))
    s.quad((10, 37, 60), (42, 37, 60), (36, 8, 38), (6, 2, 56), ("L", (-20, 2)))
    for p, q, tip in (((-42, -4, 58), (-20, -1.2, 57.1), (-33, -10, 54)), ((-20, -1.2, 57.1), (6, 2, 56), (-6, -5, 51)), ((6, 2, 56), (36, 8, 38), (22, -1, 40))):
        s.flat(p, q, tip, ("M", (-30, -14)))
    s.box((-14, 14, 8), (18, 14, 12), ("g", (30, -6)), top=("g", (30, 0)))
    s.box((18, 6, 7), (14, 12, 10), RUST_LIGHT)
    return s


def wreck_stern():
    s = Solid("wreck_stern", "A freighter's stern, 100 long, with its rudder, screw and bridge, torn open at x 45.")
    dice = random.Random(6)
    outer = [hull_ring(*r) for r in ((45, 38, 0, 62), (10, 37, 2, 62), (-8, 34.6, 7, 62.8), (-24, 31, 16, 64), (-44, 22, 38, 67))]
    plates = wreck_key(dice)
    s.loft(outer, strakes(plates, (0, 1, 1, 2)), ends=(False, None), closed=False)
    # A lining, as thick as the frames, and the torn edge.
    inner = [[(x, y * 0.95, max(z, 1.8)) for x, y, z in r] for r in outer[:2]]
    s.loft(inner, HULL_R[3], ends=(False, False), closed=False)
    torn(s, outer[0], inner[0], (6, 11, 8, 13, 10, 7, 12), HULL_R[:3], back=1)
    deck = [((36, 37.8, 62), (36, -37.8, 62))] + [(ring[0], ring[-1]) for ring in outer[1:]]
    for k, ((a, b), (c, d)) in enumerate(zip(deck, deck[1:])):
        s.quad(a, b, d, c, ("M", (-30, -8 if k < 3 else -4)))
    # The house and the bridge on it, each with a deck that stands out over it.
    white, top = CREAM_DARK, ("O", (-170, 4))
    s.box((2, 0, 75), (34, 46, 26), white)
    s.box((2.4, 0, 89), (37, 48.5, 2), shifted(white, 0, 4), top=top)
    s.box((4, 0, 97), (22, 40, 14), white, taper=(0.85, 0.95))
    s.box((4, 0, 105), (22, 41, 2), shifted(white, 0, 4), top=top)
    for y in (-14, -5, 4, 13):
        s.quad((14.5, y - 3.3, 96), (14.5, y + 3.3, 96), (13.8, y + 3.3, 102), (13.8, y - 3.3, 102), BLACK)
    for y in (-15, 0, 15):
        s.quad((19.2, y - 3.5, 74.5), (19.2, y + 3.5, 74.5), (19.2, y + 3.5, 81.5), (19.2, y - 3.5, 81.5), BLACK)
    for side in (-1, 1):
        for x in (-5, 9):
            s.fan([(x + 2.3 * math.cos(TAU * t / 6), side * 23.3, 79 + 2.3 * math.sin(TAU * t / 6)) for t in range(6)], BLACK)
    s.lathe([(90, 6, 5, -14, 0), (104, 5.4, 4.5, -16.3, 0), (109, 5.2, 4.3, -17.2, 0), (114, 5, 4, -18, 0), (112.5, 4, 3.1, -17.8, 0)], 8, lambda span, side: IRON if span == 3 else RUST if side % 3 == 0 and span != 1 else CREAM_DARK if span == 1 else RED, axis="z", ends=(False, BLACK))
    # The rudder, a blade thick at its stock, and the screw.
    s.loft([[(-32, y, 4), (-36.5, y * 1.7, 4.4), (-46, y * 0.5, 6), (-48, y * 0.5, 34), (-38, y * 1.7, 32.3), (-36, y, 32)] for y in (-1.4, 1.4)], HULL_R[0])
    s.tube([(-10, 0, 9), (-26, 0, 12.3)], 2.4, 6, IRON, ends=(False, None))
    s.lathe([(-34, 0, 0, 0, 13.4), (-31.5, 2.2, 2.2, 0, 13.3), (-26.5, 2.5, 2.5, 0, 12.4)], 6, ("q", (-6, 0)))
    for k in range(4):
        with s.at(-29, 0, 13, rx=90 * k + 20):
            s.quad((1, -1.5, 1.5), (-1, 1.5, 1.5), (-2.4, 4.6, 7.5), (1.9, -3.6, 7.8), ("q", (-6, 0)))
            s.quad((1.9, -3.6, 7.8), (-2.4, 4.6, 7.5), (-2.2, 3.4, 12), (1.0, -1.6, 12.4), ("q", (-6, 5)))
    return s


def container(name, note, key, light, opened):
    s = Solid(name, note)
    s.box((0, 0, 9.6), (46, 19, 19), key, top=light)
    # Its walls are folded: each fold stands out with slanted sides.
    fold, sunk = shifted(key, 0, -5), shifted(key, 0, -11)
    for x in range(-18, 19, 6):
        for side in (-1, 1):
            y, out = side * 9.5, side * 10.2
            near = [(x - 2.0, y, 1.0), (x + 2.0, y, 1.0), (x + 2.0, y, 18.2), (x - 2.0, y, 18.2)]
            far = [(x - 1.1, out, 1.7), (x + 1.1, out, 1.7), (x + 1.1, out, 17.5), (x - 1.1, out, 17.5)]
            s.loft([near, far], lambda _span, edge: fold if edge % 2 else sunk, ends=(False, fold))
    for x in (-16, -8, 0, 8, 16) if not opened else (-15, -5, 5, 15):
        near, far = ([(x - a, -b, z), (x + a, -b, z), (x + a, b, z), (x - a, b, z)] for a, b, z in ((1.5, 8.6, 19.1), (0.8, 8.0, 19.55)))
        s.loft([near, far], lambda _span, edge: light if edge == 1 else shifted(light, 0, -5), ends=(False, light))
    # Its ends: a frame of posts and rails with the wall set back in it.
    frame = shifted(key, 0, -10)
    for side in (-1, 1):
        ring = lambda x, y, low, high: [(side * x, -y, low), (side * x, y, low), (side * x, y, high), (side * x, -y, high)]
        rings = [ring(22.4, 10.2, -0.4, 19.6), ring(24.4, 10.2, -0.4, 19.6), ring(24.4, 8.6, 1.4, 18), ring(24.05, 8.6, 1.4, 18)]
        mouth = opened and side == 1
        s.loft(rings, lambda span, _side: shifted(frame, 0, 4) if span == 1 else frame, ends=(False, BLACK if mouth else shifted(key, 0, -3)))
        if mouth:
            continue
        # The rods that bar its doors, each with its handle.
        for y in (-5.6, -2.0, 2.0, 5.6) if side == 1 else (-4.4, 4.4):
            s.tube([(side * 24.15, y, 1.5), (side * 24.15, y, 17.9)], 0.4, 3, STEEL_LIGHT if side == 1 else frame, ends=(False, False))
        if side == 1:
            for y in (-3.8, 3.8):
                s.quad((24.5, y - 1.9, 6.6), (24.5, y + 1.9, 6.9), (24.5, y + 1.9, 7.8), (24.5, y - 1.9, 7.5), IRON)
            s.quad((24.15, -0.25, 1.4), (24.15, 0.25, 1.4), (24.15, 0.25, 18), (24.15, -0.25, 18), BLACK)
    if opened:
        for side in (-1, 1):
            s.prism([(24.4, side * 9.4), (24.4, side * 8.4), (32.6, side * 15.6), (32.0, side * 16.6)], 0.8, 18.4, key, axis="z")
            # The door's inner face is ribbed, its outer one barred.
            for t in (0.3, 0.7):
                x, y = 24.4 + 7.6 * t, side * (9.4 + 7.2 * t)
                s.tube([(x - 0.15, y + side * 0.3, 1.2), (x - 0.15, y + side * 0.3, 18)], 0.42, 3, STEEL_LIGHT, ends=(False, False))
        for x, y, z, size, turn in ((21.0, 2.6, 3.6, (6, 6.4, 5.4), 8), (20.6, -4.6, 2.9, (5, 4.6, 4), -14)):
            with s.at(x + 1.2, y, z, rz=turn):
                s.box((0, 0, 0), size, WOOD, top=("b", (-8, 2)))
    return s


def wreck_plate():
    """Two strakes that lap, their edges torn, on the ribs that held them."""
    s, mould = Solid("wreck_plate", "A torn hull plate lying on the sand, 40 across."), Solid("wreck_plate", "")
    points = [(-20, -8, 0.4), (-8, -15, 2.0), (9, -13, 4.2), (20, -4, 3.0), (15, 10, 0.8), (-3, 14, 1.8), (-17, 8, 3.0)]
    for k in range(7):
        p, q = points[k], points[(k + 1) % 7]
        mould.flat(p, q, (0, 0, 3.4), "K")
        mould.flat((p[0], p[1], p[2] - 1), (q[0], q[1], q[2] - 1), (0, 0, 2.4), "K")
    mould.tube([(-14, 4, 2.6), (0, 4, 4.6), (14, 4, 3.2)], 0.9, 4, RUST)
    sheets = (
        ([(-20, -8, 0.4), (-13.5, -9.6, 1.6), (-8, -15, 2.0), (1, -12.2, 3.6), (9, -13, 4.2), (13, -8, 3.9), (20, -4, 3.0), (18.5, 1.2, 2.6)], [(-16.8, 1.0, 2.9), (-9, 0.6, 3.4), (-4, 0.4, 3.7), (2, 0.4, 3.9), (8, 0.6, 3.8), (11, 0.8, 3.6), (15, 1.1, 3.0), (18.5, 1.2, 2.6)], 0),
        ([(-18.4, -1.2, 2.0), (-10, -1.2, 2.6), (-4, -1.2, 3.0), (3, -1.2, 3.1), (9, -1.2, 2.9), (16, -0.6, 2.2)], [(-17, 8, 3.0), (-9.5, 8.6, 1.8), (-3, 14, 1.8), (4, 10.4, 1.9), (9, 12.4, 1.2), (15, 10, 0.8)], 1),
    )
    for near, far, n in sheets:
        under = lambda ring: [(x, y, z - 0.8) for x, y, z in ring]
        bare = ("M", (-20, 0))
        keys = [bare, bare, bare, HULL_R[0], HULL_R[0], bare, bare] if n == 0 else [HULL_R[1], HULL_R[1], bare, bare, HULL_R[0]]
        last = len(near) - 1
        for k in range(last):
            s.quad(near[k], near[k + 1], far[k + 1], far[k], keys[k])
            s.quad(*(under([near[k], near[k + 1], far[k + 1], far[k]])), "K")
            s.quad(near[k], near[k + 1], *reversed(under([near[k], near[k + 1]])), RUST_LIGHT)
            s.quad(far[k], far[k + 1], *reversed(under([far[k], far[k + 1]])), RUST_LIGHT)
        s.quad(near[0], far[0], *reversed(under([near[0], far[0]])), RUST_LIGHT)
        if near[last] != far[last]:
            s.quad(near[last], far[last], *reversed(under([near[last], far[last]])), RUST_LIGHT)
    for y, ends in ((-5, (-14, 14)), (4.5, (-15, 13))):
        rise = lambda x: 4.3 - (x / 14) ** 2 * 1.5
        s.tube([(x, y, rise(x)) for x in (ends[0], -5, 4, ends[1])], [0.8, 0.95, 0.95, 0.6], 4, lambda _span, side: shifted(RUST, 0, 4 * (side % 2)))
    return fitted(s, mould)


def wreck_mast():
    s = Solid("wreck_mast", "A ship's mast with its crow's nest, fallen, 90 long, along +x.")
    # Steps of the mast, each socketed in the one before.
    s.tube([(0, 0, 2.25), (26, 0.6, 4), (27, 0.6, 4.05), (30, 0.7, 4.3), (31, 0.7, 4.35), (62, 0.55, 7), (64, 0.5, 7.2), (88, 0, 9)], [2.6, 2.25, 2.75, 2.75, 2.05, 1.6, 1.15, 0.8], 7, lambda span, _side: RUST_LIGHT if span in (1, 2, 3) else shifted(HULL_R[1], 0, 3 if span > 3 else 0))
    s.soft_box((58, 0.8, 7), (3, 16, 2), HULL_R[0], cut=0.55, axis="y")
    # The nest: a tub, open, with a rim.
    s.lathe([(66, 4.0, 4.0, 0, 8), (71.1, 4.6, 4.6, 0, 8), (71.2, 5.1, 5.1, 0, 8), (72, 5.1, 5.1, 0, 8), (72, 4.3, 4.3, 0, 8), (67, 3.6, 3.6, 0, 8)], 8, lambda span, side: (shifted(RUST, 0, 4 * (side % 2)), RUST_LIGHT, RUST_LIGHT, RUST_LIGHT, IRON)[span], ends=(None, IRON))
    for y in (-7, 7):
        s.tube([(58, y, 7), (36, y * 0.64, 4.8), (12, y * 0.2, 3.6)], 0.4, 3, IRON)
    return s


def barrel():
    s = Solid("barrel", "A steel drum, 8 wide and 11 high, leaning in the sand.")
    sides = 11
    with s.at(0, 0, -1.2, rx=9, ry=-7):
        rings = [(0, 3.7), (3.3, 3.7), (3.6, 4.0), (4.0, 3.86), (7.6, 3.86), (8.0, 4.0), (8.3, 3.7), (11.4, 3.7), (11.5, 3.9), (12, 3.9), (12, 3.45), (11.5, 3.4)]
        rust = lambda span, side: (span // 2 * 3 + side * 2) % 9 == 0
        s.lathe([(t, r, r) for t, r in rings], sides, lambda span, side: IRON if span > 8 else RUST_LIGHT if span in (7, 8) else shifted(HAZARD, 0, 0 if span == 3 else 3) if span in (2, 3, 4) else RUST if rust(span, side) else RUST_LIGHT, axis="z", ends=(IRON, IRON))
        s.lathe([(11.5, 0.75, 0.75, 1.9, 0), (12.3, 0.7, 0.7, 1.9, 0)], 6, STEEL, axis="z", ends=(False, None))
    mould = Solid("barrel", "")
    with mould.at(0, 0, -1.2, rx=9, ry=-7):
        mould.lathe([(0, 3.7, 3.7), (3.6, 4.0, 4.0), (8.0, 4.0, 4.0), (12, 3.7, 3.7)], 9, RUST, axis="z")
        mould.lathe([(12, 0.7, 0.7, 1.8, 0), (12.4, 0.7, 0.7, 1.8, 0)], 5, STEEL, axis="z")
    return fitted(s, mould)


def ship_crate():
    s = Solid("crate", "A wooden crate from a wreck, 12 wide and 10 high, one board gone.")
    dark, plank, pale = ("a", (-8, -10)), ("b", (-8, -2)), ("a", (-8, 0))
    dice = random.Random("crate")

    def board(center, size, key, end=0.0):
        """A plank, its outer face a little narrower, so that its edges show."""
        x, y, z = center
        a, b, c = (v / 2 for v in size)
        near = [(x - a, y - b, z - c), (x - a, y + b, z - c), (x - a, y + b, z + c), (x - a, y - b, z + c)]
        far = [(x + a, y - b + 0.1, z - c + 0.22), (x + a, y + b - 0.1 - end, z - c + 0.22), (x + a, y + b - 0.1, z + c - 0.22), (x + a, y - b + 0.1 + end, z + c - 0.22)]
        s.loft([near, far], lambda _span, side: shifted(key, 0, 4 if side == 2 else -4), ends=(False, key))

    with s.at(0, 0, -0.6, rx=3, ry=4):
        s.box((0, 0, 5.2), (10.8, 10.8, 10.2), dark)
        for side in range(4):
            with s.at(rz=90 * side):
                for k, z in enumerate((1.8, 5.2, 8.6)):
                    if (side, k) != (1, 1):
                        board((5.7, 0, z), (0.6, 11.4, 3.0), shifted(WOOD if k % 2 else plank, 0, dice.randint(-2, 2)), end=dice.choice((0, 0.35)))
                    else:
                        # What is left of the one that is gone.
                        near = [(5.4, -5.6, 3.8), (5.4, -2.2, 4.1), (5.4, -3.3, 5.4), (5.4, -2.7, 6.6), (5.4, -5.6, 6.6)]
                        s.loft([near, [(5.95, y, z) for _, y, z in near]], plank, ends=(False, plank))
                # The post at the corner, and a brace across the boards.
                s.loft([[(5.5, 4.4, z), (6.45, 4.4, z), (6.45, 5.6, z), (5.6, 6.45, z), (4.4, 6.45, z), (4.4, 5.5, z)] for z in (-0.1, 10.5)], lambda _span, edge: shifted(pale, 0, (-3, 0, 4, 0, -3, 0)[edge]), ends=(False, pale))
                if side != 1:
                    low, high = (-4.3, 0.9), (4.3, 9.3)
                    w = 0.75
                    near = [(5.95, low[0] - w, low[1] + w), (5.95, low[0] + w, low[1] - w), (5.95, high[0] + w, high[1] - w), (5.95, high[0] - w, high[1] + w)]
                    s.loft([near, [(6.4, p[1] * 0.985, p[2]) for p in near]], lambda _span, edge: shifted(pale, 0, 3 if edge == 3 else -4), ends=(False, shifted(pale, 0, 2)))
        for k in range(4):
            with s.at(rz=0, ry=-90):
                board((10.5, -4.35 + k * 2.9, 0), (0.6, 2.66, 11.6), shifted(WOOD if k % 2 else plank, 0, dice.randint(-2, 2)))
    return s


def ship_anchor():
    s = Solid("anchor", "A ship's anchor, 24 wide and 20 high, one fluke deep in the sand.")
    with s.at(0, 0, 1.5, rx=16, ry=0, rz=0):
        # The shank, square with its edges cut, its eye and its ring.
        shank = lambda z, r: [(x * r, y * r, z) for x, y in ((1, -0.45), (1, 0.45), (0.45, 1), (-0.45, 1), (-1, 0.45), (-1, -0.45), (-0.45, -1), (0.45, -1))]
        s.loft([shank(0, 1.45), shank(12.4, 1.0), shank(13.0, 1.3), shank(15.0, 1.3), shank(15.5, 1.0), shank(17, 1.05)], lambda span, side: shifted(RUST, 0, (4 if side % 2 else 0) + (3 if span in (1, 2, 3) else 0)), ends=(False, None))
        s.lathe([(-5.5, 0.55, 0.55, 0, 14), (-5.3, 0.8, 0.8, 0, 14), (5.3, 0.8, 0.8, 0, 14), (5.5, 0.55, 0.55, 0, 14)], 6, IRON, axis="y")
        s.hoop((0, 0, 18.8), 1.9, 0.48, 9, RUST_LIGHT, axis="y")
        # The arms in one bow, and a palm on each with a ridge down its back.
        s.tube([(-11, 0, 7.5), (-9.8, 0, 4.6), (-7.2, 0, 1.9), (-3.6, 0, 0.1), (0, 0, -0.3), (3.6, 0, 0.1), (7.2, 0, 1.9), (9.8, 0, 4.6), (11, 0, 7.5)], [0.5, 1.15, 1.5, 1.7, 1.85, 1.7, 1.5, 1.15, 0.5], 6, lambda _span, side: shifted(RUST, 0, 3 * (side % 2)))
        for side in (-1, 1):
            tip, back = (side * 12, 0, 9.8), (side * 9.5, 0, 3.7)
            face = [tip, (side * 9.5, 3.1, 8.0), (side * 6.9, 2.5, 6.2), (side * 6.9, -2.5, 6.2), (side * 9.5, -3.1, 8.0)]
            s.fan(face, shifted(RUST_LIGHT, 0, 4))
            for k in range(5):
                s.flat(face[k], face[(k + 1) % 5], back, shifted(RUST_LIGHT, 0, (0, -4, -7, -4, 0)[k]))
    return s


def light_bar(tone, width, key):
    """The light through the waves: a flat stroke, bright side up."""
    s = Solid(f"light_{tone}_{width}", f"A stroke of the light the waves throw on {tone}, 10 long, flat: the game lays a net of them.")
    w = (0.12, 0.26, 0.42)[width]
    s.fan([(-5.2, 0, 0), (-2.6, -w, 0), (2.2, -w * 0.9, 0), (5.2, 0, 0), (2.8, w, 0), (-1.8, w * 0.8, 0)], key)
    return s


def cay_palm():
    s = Solid("cay_palm", "A palm of the sand cay, 44 tall, leaning along +x, its foot in the sand.")
    # The trunk, in lengths that each flare to a ring where a frond once was.
    line = [(0, 0, -4), (0.7, 0, 4), (2.2, 0, 12), (4.6, 0, 21), (7.6, 0, 28.5), (10.8, 0, 34), (14.5, 0, 38.5)]
    thick = [2.4, 1.85, 1.6, 1.45, 1.32, 1.22, 1.1]
    path, radii = [line[0]], [thick[0]]
    for p, q, r in zip(line, line[1:], thick[1:]):
        path += [q, tuple(q[n] + (q[n] - p[n]) * 0.03 for n in range(3))]
        radii += [r * 1.1, r * 0.92]
    s.tube(path[:-1], radii[:-1], 6, lambda span, _side: shifted(DRIFT, 0, -14) if span % 2 else (DRIFT, WOOD)[span // 2 % 2], ends=(False, None))
    hx, hz = 14.5, 38.5
    for k in range(3):
        a = TAU * k / 3 - 1.9
        s.ball((hx + math.cos(a) * 1.5, math.sin(a) * 1.5, hz - 1.6), 1.35, ("b", (0, -6)), sides=5, levels=2, phase=a)
    for k in range(8):
        a = TAU * k / 8 + (0.2 if k % 2 else 0)
        c, n = math.cos(a), math.sin(a)
        far, up, drop = (17, 5.5, -3) if k % 2 else (15, 2.5, -9)
        # Its rib goes up, over and down. Each side of it is three leaflets that hang a
        # little, run on past one another and end in points.
        rib = [(0, 0), (0.28, up * 0.85), (0.56, up * 0.92), (0.8, up * 0.5 + drop * 0.42), (1, drop)]
        at = lambda t, w, z: (hx + c * far * t - n * w, n * far * t + c * w, hz + z)
        for side, dark, light in ((1, "g", "h"), (-1, "h", "i")):
            barb = lambda t, w, z: at(t, w * side, z)
            points = [at(t, 0, z) for t, z in rib]
            tips = [barb(0.43, 2.9, up * 0.95 - 1.7), barb(0.71, 2.6, rib[2][1] * 0.72 + rib[3][1] * 0.28 - 1.9), barb(0.89, 1.25, rib[3][1] * 0.55 + drop * 0.45 - 0.5)]
            dips = [barb(0.36, 1.5, up * 0.9 - 0.8), barb(0.64, 1.3, (rib[2][1] * 2 + rib[3][1]) / 3 - 0.9)]
            s.flat(points[0], points[1], tips[0], light)
            s.quad(points[1], points[2], tips[1], dips[0], light)
            s.flat(points[1], dips[0], tips[0], shifted(light, 0, -4))
            s.quad(points[2], points[3], tips[2], dips[1], dark)
            s.flat(points[2], dips[1], tips[1], shifted(dark, 0, 3))
            s.flat(points[3], points[4], tips[2], dark)
    return s


# What the light falls on, and the color it makes of it.
LIGHTS = (("sand", ("e", (4, 7))), ("rock", ("O", (0, 5))), ("weed", ("i", (0, 6))))

DRIFT = ("c", (-6, -4))


def cay_camp():
    s = Solid("cay_camp", "What lies on the sand cay: a pole with a pennant, a long bleached log, stones and a half buried crate, 60 wide.")
    dice = random.Random("camp")
    s.tube([(0, 0, -3), (0.2, 0, 11), (0.6, 0, 25)], [0.72, 0.62, 0.48], 6, lambda _span, side: shifted(WOOD, 0, 3 * (side % 2)))
    # The pennant waves, and its end is cut in two tails.
    top = [(0.6, 0, 24.6), (4.4, 1.5, 23.6), (8.2, 0.7, 22.8), (12, 2.2, 22.1)]
    low = [(0.6, 0, 18.4), (4.4, 1.3, 19.2), (8.2, 0.5, 19.9), (11.6, 2.1, 19.4)]
    for k in range(2):
        s.quad(top[k], top[k + 1], low[k + 1], low[k], shifted(ORANGE, 0, -4 * (k % 2)))
    notch = (9.6, 1.1, 21.2)
    s.quad(top[2], top[3], notch, (8.2, 0.6, 21.3), ORANGE)
    s.quad((8.2, 0.6, 21.3), notch, low[3], low[2], ORANGE)
    # The log, split at one end, with a limb and the stub of another.
    s.tube([(-26, -8, 0.6), (-21, -10.4, 1.3), (-12, -13, 1.6), (-4, -14.1, 1.5), (3, -14, 1.2), (4, -14, 1.3)], [0.5, 1.45, 1.9, 1.75, 1.5, 1.05], 7, lambda _span, side: shifted(DRIFT, 0, (0, 4, 0, -4, 2, -2, 3)[side]), ends=(None, WOOD))
    s.tube([(-10, -13.4, 2), (-8.2, -15.4, 4.6), (-7, -17, 6.4)], [0.95, 0.6, 0.25], 5, DRIFT, ends=(False, None))
    s.tube([(-18, -11.2, 2), (-18.8, -10.0, 4.2)], [0.8, 0.5], 5, DRIFT, ends=(False, WOOD))
    with s.at(11, 5, 0.4, rx=14, ry=-10, rz=24):
        s.box((0, 0, 0.3), (7.6, 5.6, 4.6), ("a", (-8, -6)))
        for k in range(3):
            s.box((0, -2 + 2 * k, 2.75), (8, 1.8, 0.5), shifted(DRIFT, 0, -4 * (k % 2)))
        for side in (-1, 1):
            for z in (-1.0, 1.35):
                s.box((0, side * 2.85, z), (7.9, 0.4, 2.1), WOOD)
        s.box((0, 0, 0.6), (1.2, 6.3, 5.4), IRON)
    for x, y, r, h in ((-14, 10, 4.6, 3.4), (-20, 7, 2.8, 2.2), (-10.5, 14, 2.2, 1.6), (22, -9, 3.8, 2.8)):
        points = [(x + r * f * math.cos(TAU * t / 9 + r), y + r * f * 0.86 * math.sin(TAU * t / 9 + r), z) for t in range(9) for f, z in ((1, -1.5), (0.84, h * 0.5))] + [(x + 0.4, y, h)]
        laid(s, block(points, dice, sides=6, shoulders=3 if r > 2.5 else 2, chips=2 if r > 2.5 else 0, cap=14, steep=(2, 14)), ("N", (0, 0)), dice, no=("foot",))
    return s


def pipe():
    s = Solid("wreck_pipe", "Ship's pipes with a valve wheel, bent.")
    # The bent one has a flange at its end and one before the bend.
    s.tube([(-13.6, 0, 1.9), (-4.4, 0, 1.9), (-1.7, 0, 2.7), (-0.2, 0.05, 4.7), (0, 0.6, 7), (0, 2, 13)], [1.45, 1.5, 1.5, 1.5, 1.45, 1.4], 7, lambda _span, side: shifted(RUST_LIGHT, 0, 3 * (side % 2)), ends=(False, BLACK))
    for x, r in ((-14, 1.85), (-4.7, 1.85)):
        s.lathe([(x, r, r, 0, 2.1), (x + 0.8, r, r, 0, 2.1)], 7, RUST, ends=(BLACK if x < -10 else None, None))
    s.tube([(-13, 4, 1.35), (4.8, 3.3, 1.35), (12, 3, 1.35)], [1.1, 1.1, 1.05], 7, lambda _span, side: shifted(IRON, 0, 4 * (side % 2)), ends=(BLACK, BLACK))
    s.lathe([(4.0, 1.55, 1.25, 3.33, 1.45), (5.0, 1.55, 1.25, 3.29, 1.45)], 7, STEEL_DARK)
    s.hoop((-8, 0, 4.4), 1.72, 0.33, 9, RED, axis="z")
    for k in range(3):
        a = TAU * k / 3 + 0.4
        c, n = math.cos(a), math.sin(a)
        s.quad((-8 - n * 0.3, c * 0.3, 4.5), (-8 + n * 0.3, -c * 0.3, 4.5), (-8 + c * 1.8 + n * 0.2, n * 1.8 - c * 0.2, 4.4), (-8 + c * 1.8 - n * 0.2, n * 1.8 + c * 0.2, 4.4), RED)
    s.lathe([(1.8, 1.0, 1.0, -8, 0), (3.1, 0.7, 0.7, -8, 0), (3.2, 0.42, 0.42, -8, 0), (4.7, 0.42, 0.42, -8, 0)], 5, IRON, axis="z", ends=(False, None))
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
    sponge("sponge_vase", "A tall sponge, 19 tall.", GOLD_C, GOLD_C[0], 19, 4.3),
    sponge("sponge", "A sponge, 12 wide and 16 high.", GOLD_C, GOLD_C[0], 16, 5.8),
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
    broken_rock("rock_a", "A rock, 24 wide and 14 high.", [(-3, 12.6, 10.6), (1.5, 12, 10), (6.5, 10.4, 8.6, 1, -1), (11, 6.4, 5.2, 2, 0), (13.4, 2.4, 2, 2, 1)], 7, "M", 0.9, ROCK_A, seed=15),
    broken_rock("rock_b", "A low slab, 28 wide and 8 high.", [(-3, 14.4, 9.6), (1, 14, 9), (5, 12.4, 8, -1, 1), (7.8, 7, 5, -2, 0)], 7, "M", 0.8, ROCK_B, seed=76),
    broken_rock("rock_c", "A split rock, 26 wide and 18 high.", [(-3, 13, 9), (4, 12, 8.6), (9, 12.6, 9, 1, 0), (15, 8, 5, 3, 0), (18, 3, 2, 4, 0)], 6, "M", 1.4, ROCK_C, phase=0.4, seed=181),
    broken_rock("boulder", "A tall dark stone of the deep, 34 high.", [(-3, 10, 10), (4, 9.6, 9.2), (14, 8.4, 7.6, 1, 1), (25, 5.6, 5.4, -1, 2), (31, 2.6, 2.4, -0.4, 2.6), (34, 0, 0, 0, 3)], 7, "L", 0.9, BOULDER, seed=45),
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
