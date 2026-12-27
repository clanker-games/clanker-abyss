"""What the second reef has of its own: `assets/atoll.mesh`. The corals of the
atoll in the east, its lighthouse and the keeper's hut, and the amber kelp off
its shore.

The first reef is pink, orange and blue and grows in fans and forks. This one is
rose, cream and gold, and grows in petals, candles and broad blades, so one knows
by the shapes alone which of the two one is on. Built as `art_reef.py` builds.
"""

import math
import random

from art_reef import DRIFT, kelp
from colors import *
from mesh import Solid, TAU, shifted, unit

ROSE = [("u", (6, 4)), ("v", (4, 8)), ("w", (2, 6)), ("x", (4, 8))]
CREAM_C = [("c", (-8, 0)), ("d", (-10, 2)), ("e", (-6, 0)), ("8", (0, 0))]
HONEY = [("p", (0, 0)), ("q", (0, 4)), ("s", (-4, 0)), ("t", (0, 4))]
LILAC = [("2", (12, 6)), ("3", (12, 12)), ("4", (8, 6)), ("4", (6, 18))]
MINT = [("5", (-14, -4)), ("6", (-14, -14)), ("6", (-16, 2)), ("7", (-20, 0))]


def rose_coral(name, note, colors, seed):
    """Whorls of thin plates round a middle, as the petals of a rose, each with a
    pale rim that curls out."""
    s = Solid(name, note)
    dice = random.Random(seed)
    s.lathe([(-1.5, 5.0, 5.0), (2.0, 4.0, 4.0)], 7, colors[0], axis="z", ends=(False, None))
    for ring, (count, near, far, low, high) in enumerate(((3, 0.8, 3.6, 3.0, 15.0), (5, 2.6, 7.6, 2.0, 12.4), (7, 4.2, 12.6, 0.8, 8.2))):
        for k in range(count):
            a = TAU * (k + 0.5 * (ring % 2)) / count + dice.uniform(-0.14, 0.14)
            half = TAU / count * 0.62
            lift = high * dice.uniform(0.9, 1.08)
            rows = []
            for r, z in ((near, low), (blend(near, far, 0.62), blend(low, lift, 0.6)), (far, lift), (far * 1.13, lift - 0.7)):
                rows.append([(math.cos(a + half * t) * r * (1 - 0.1 * abs(t)), math.sin(a + half * t) * r * (1 - 0.1 * abs(t)), z - 1.3 * t * t * (r / 9)) for t in (-1, 0, 1)])
            for span in range(3):
                for side in range(2):
                    key = colors[3] if span == 2 else colors[1 + (span + side + k) % 2]
                    s.quad(rows[span][side], rows[span][side + 1], rows[span + 1][side + 1], rows[span + 1][side], key)
    return s


def blend(a, b, t):
    return a + (b - a) * t


def candle_coral(name, note, colors):
    """A bed of upright candles, each fluted and pale at its top."""
    s = Solid(name, note)
    s.lathe([(-1.5, 9.0, 8.0), (1.6, 8.0, 7.0), (3.0, 5.0, 4.4)], 8, colors[0], axis="z")
    spots = ((0, 0, 26, 2.3), (4.6, 1.8, 19, 2.0), (-3.8, 3.2, 21, 2.0), (1.0, -4.8, 16, 1.9), (-4.8, -2.4, 12.5, 1.8), (6.2, -3.2, 10, 1.7), (1.6, 6.4, 11.5, 1.7), (-8.0, 1.2, 7.5, 1.5))
    for n, (x, y, high, wide) in enumerate(spots):
        s.lathe(
            [(0, wide, wide, x, y), (high * 0.5, wide * 0.9, wide * 0.9, x * 1.06, y * 1.06), (high * 0.86, wide * 1.04, wide * 1.04, x * 1.1, y * 1.1), (high, wide * 0.4, wide * 0.4, x * 1.1, y * 1.1)],
            6,
            lambda span, side: colors[3] if span == 2 else colors[1 + (side + span) % 2],
            axis="z",
            phase=n,
            ends=(False, colors[3]),
        )
    return s


def elk_coral(name, note, colors, seed):
    """Broad flat blades that fork and reach out level, as an elk's antlers."""
    s = Solid(name, note)
    dice = random.Random(seed)
    s.tube([(0, 0, -1.5), (0, 0, 5)], [3.0, 2.2], 6, colors[0], ends=(False, None))
    for k in range(5):
        a = TAU * k / 5 + dice.uniform(-0.2, 0.2)
        rise = dice.uniform(0.35, 0.75)
        c, n = math.cos(a), math.sin(a)

        def on(r, side, z):
            return (c * r - n * side, n * r + c * side, z)

        long = dice.uniform(11.0, 14.5)
        z = [4.0, 4.0 + long * rise * 0.55, 4.0 + long * rise * 0.95]
        thick = 0.8
        shape = [(1.0, -1.3, z[0]), (long * 0.5, -2.6, z[1]), (long * 0.62, -5.0, z[1] + 1.8), (long * 0.72, -1.6, z[1] + 1.4), (long * 1.05, -2.8, z[2] + 1.4), (long * 0.9, 0.2, z[2] - 0.4), (long * 1.08, 3.2, z[2] + 2.0), (long * 0.68, 2.0, z[1] + 1.2), (long * 0.52, 4.9, z[1] + 2.4), (long * 0.42, 2.0, z[1] - 0.6), (1.0, 1.3, z[0])]
        middle = on(long * 0.6, 0.0, z[1] + 0.4)
        top = [on(r, side, up + thick) for r, side, up in shape]
        low = [on(r, side, up - thick) for r, side, up in shape]
        tips = (2, 4, 6, 8)
        for m in range(len(shape) - 1):
            pale = m in tips or m + 1 in tips
            s.flat((middle[0], middle[1], middle[2] + thick), top[m], top[m + 1], colors[3] if pale and m % 2 else colors[2])
            s.flat((middle[0], middle[1], middle[2] - thick), low[m + 1], low[m], colors[1])
            s.quad(top[m], low[m], low[m + 1], top[m + 1], colors[3] if pale else colors[1])
    return s


def moon_coral(name, note, colors):
    """A great low dome, cut in lobes, with a pale crown."""
    s = Solid(name, note)
    rings = [(-2.0, 16.0, 14.6), (3.0, 17.6, 16.0), (8.6, 16.2, 14.6), (13.4, 11.6, 10.4), (16.4, 5.6, 5.0), (17.2, 0, 0)]
    lobe = lambda k: 1.0 if k % 2 else 0.9
    sides = 14
    points = [[(math.cos(TAU * k / sides) * rx * lobe(k), math.sin(TAU * k / sides) * ry * lobe(k), z) for k in range(sides)] for z, rx, ry in rings]
    for span in range(len(points) - 1):
        for k in range(sides):
            a, b = points[span][k], points[span][(k + 1) % sides]
            d, c = points[span + 1][k], points[span + 1][(k + 1) % sides]
            key = colors[min(3, (0, 1, 2, 2, 3)[span] + (1 if k % 4 < 2 and span < 3 else 0))]
            if span == len(points) - 2:
                s.flat(a, b, c, key)
            else:
                s.quad(a, b, c, d, key)
    s.rough(0.25, low=-1)
    return s


def sea_plume(name, note, colors, seed):
    """Soft plumes that stand and sway: a stem with rows of thin side threads."""
    s = Solid(name, note)
    dice = random.Random(seed)
    for k in range(5):
        a = TAU * k / 5 + dice.uniform(-0.3, 0.3)
        c, n = math.cos(a), math.sin(a)
        high = dice.uniform(18, 27)
        out = dice.uniform(4.0, 7.5)
        path = [(c * 0.8, n * 0.8, -1), (c * out * 0.35, n * out * 0.35, high * 0.45), (c * out, n * out, high)]
        s.tube(path, [0.7, 0.5, 0.0], 3, colors[1])
        for m in range(1, 8):
            t = m / 8.5
            p = tuple(blend(path[0][i], path[1][i], t * 2) if t < 0.5 else blend(path[1][i], path[2][i], t * 2 - 1) for i in range(3))
            wide = 4.4 * (1.0 - abs(t - 0.45) * 1.25)
            for side in (-1, 1):
                tip = (p[0] - n * wide * side + c * 0.8, p[1] + c * wide * side + n * 0.8, p[2] + 3.4)
                s.flat(p, tip, (p[0], p[1], p[2] + 2.2), colors[3] if m % 2 else colors[2])
    return s


def glim_coral(name, note, colors, light):
    """Short stalks, each with a round lantern that gives light at its end."""
    s = Solid(name, note)
    s.lathe([(-1.2, 4.4, 4.0), (1.2, 3.8, 3.4), (2.2, 1.8, 1.6)], 7, colors[0], axis="z")
    for k in range(7):
        a = TAU * k * 0.382
        r = 0.7 + 1.15 * math.sqrt(k)
        high = 9.6 - k * 0.75
        x, y = math.cos(a) * r, math.sin(a) * r
        end = (x * 1.6, y * 1.6, high)
        s.tube([(x, y, 0.6), (x * 1.2, y * 1.2, high * 0.6), end], [0.55, 0.42, 0.34], 4, colors[1], ends=(False, False))
        size = 1.35 - k * 0.07
        s.gem((end[0], end[1], high + size * 0.8), (size, size, size * 1.15), lit(light))
    return s


def kelp_amber():
    """The kelp, in the colors of late summer."""
    made = kelp()
    s = Solid("kelp_amber", "The kelp of the east, amber, 50 tall.")
    turned = {"f": ("p", (4, -14)), "g": ("q", (8, -10)), "h": ("q", (10, 4)), "i": ("r", (12, 2))}
    for p, q, r, key, nudge in made.faces:
        k, n = turned.get(key, (key, nudge))
        s.faces.append((p, q, r, k, n))
    return s


WHITE = ("8", (0, -4))
SHADE = ("O", (-170, 12))


def lighthouse():
    s = Solid("lighthouse", "The old light on the atoll's isle, 92 tall without its top, its foot in the sand: a white tower with two red bands. Its door is to +x.")
    s.lathe([(-6, 13, 13), (2, 12.6, 12.6), (3.4, 10.4, 10.4)], 10, ("N", (0, 4)), axis="z", ends=(False, None))
    heights = [3.4, 22, 38, 56, 72, 92]
    wide = [9.6, 8.9, 8.3, 7.6, 7.0, 6.3]
    bands = [WHITE, RED, WHITE, RED, WHITE]
    for span in range(5):
        key = bands[span]
        s.lathe([(heights[span], wide[span], wide[span]), (heights[span + 1], wide[span + 1], wide[span + 1])], 10, lambda _span, side, key=key: key if side % 2 else shifted(key, 0, -5), axis="z", ends=(False, False))
    s.box((10.0, 0, 9.5), (1.6, 6.6, 12), WOOD, top=IRON)
    for z, turn in ((30, 60), (64, 0), (47, 200)):
        with s.at(rz=turn):
            s.box((9.0 - z * 0.022, 0, z), (1.4, 3.2, 5.4), ("5", (0, -20)))
    return s


def lighthouse_top():
    s = Solid("lighthouse_top", "What stands on the lighthouse, at its place: the gallery and its rail, and the lamp room with its cap.")
    s.lathe([(90, 6.4, 6.4), (92, 10.2, 10.2), (93.4, 10.2, 10.2)], 10, IRON, axis="z")
    for k in range(10):
        a = TAU * k / 10
        s.tube([(math.cos(a) * 9.7, math.sin(a) * 9.7, 93), (math.cos(a) * 9.7, math.sin(a) * 9.7, 97.6)], 0.3, 3, IRON)
    s.hoop((0, 0, 97.6), 9.7, 0.36, 10, IRON, axis="z")
    s.lathe([(93.4, 5.6, 5.6), (97.4, 5.4, 5.4)], 8, WHITE, axis="z", ends=(False, IRON))
    for k in range(4):
        a = TAU * k / 4 + TAU / 8
        s.tube([(math.cos(a) * 5.0, math.sin(a) * 5.0, 97), (math.cos(a) * 5.0, math.sin(a) * 5.0, 109)], 0.4, 3, IRON)
    s.lathe([(108.6, 7.0, 7.0), (110, 6.6, 6.6), (116, 2.2, 2.2), (118.4, 1.6, 1.6), (124, 0, 0)], 8, RED, axis="z")
    return s


def lighthouse_lamp(dark):
    name = "lighthouse_lamp" + ("_dark" if dark else "")
    s = Solid(name, "The lamp of the lighthouse, at its place on it." if not dark else "The lamp when it is off.")
    key = ("O", (-170, 8)) if dark else lit(("t", (0, 6)))
    s.lathe([(98, 2.4, 2.4), (100, 3.7, 3.7), (106, 3.7, 3.7), (108, 2.2, 2.2)], 8, key, axis="z")
    return s


def keeper_hut():
    s = Solid("keeper_hut", "The keeper's hut on the atoll's isle, 40 wide and 25 high, on short legs: a roof of palm, a porch to +x with a bench, and a line of floats. What stops a walker is `shore::HUT_PARTS`.")
    for x in (-12, 10):
        for y in (-9, 9):
            s.tube([(x, y, -4), (x, y, 4)], 0.9, 4, WOOD)
    s.box((-1, 0, 4.2), (28, 21, 1.2), DRIFT, top=("c", (-6, 2)))
    s.box((-6, 0, 10.6), (15, 17, 11.6), ("c", (-8, -10)), top=WOOD)
    # Boards a shade apart on the front, the door and a window.
    s.box((1.7, -4.4, 10.2), (0.8, 5.0, 10.2), ("5", (6, -22)))
    s.box((1.7, 4.0, 12.0), (0.8, 5.0, 4.4), lit(("s", (-4, 0))))
    # The roof: two slopes that reach out over the porch, ragged at the eaves.
    for side in (-1, 1):
        for k in range(4):
            x0, x1 = -15.5 + k * 7.4, -15.5 + (k + 1) * 7.4
            low = 13.6 - (k % 2) * 0.9
            s.quad((x0, 0, 25), (x1, 0, 25), (x1, side * 13.4, low), (x0, side * 13.4, low), ("b", (6, 4)) if k % 2 else ("c", (2, -4)))
            s.quad((x0, 0, 23.8), (x0, side * 13.0, low - 1), (x1, side * 13.0, low - 1), (x1, 0, 23.8), ("a", None))
    for y in (-9, 9):
        s.tube([(11, y, 4), (11, y, 16)], 0.6, 4, WOOD)
    s.box((7.4, 6.0, 7.0), (3.0, 7.0, 0.8), DRIFT)
    for y in (3.4, 8.6):
        s.box((7.4, y, 5.8), (2.4, 0.8, 2.2), WOOD)
    # Two steps down to the sand, and floats on a line along the eave.
    s.box((14.4, -3, 2.6), (2.8, 7, 0.9), DRIFT)
    s.box((17.0, -3, 0.8), (2.8, 7, 0.9), DRIFT)
    for k in range(5):
        y = -8 + k * 4
        s.gem((12.0, y, 14.6 - 1.5 * (1 - ((k - 2) / 2) ** 2)), (0.9, 0.9, 1.1), (ORANGE, HAZARD, RED, HAZARD, ORANGE)[k])
    return s


SOLIDS = [
    rose_coral("rose_coral", "A coral of whorled plates, as a rose, 28 wide and 15 high.", ROSE, 4),
    rose_coral("rose_coral_c", "The rose coral in cream.", CREAM_C, 11),
    candle_coral("candle_coral", "A bed of upright candles of coral, 26 tall, in honey.", HONEY),
    candle_coral("candle_coral_l", "The candles in lilac.", LILAC),
    elk_coral("elk_coral", "Broad flat antlers of coral that reach out, 30 wide and 16 high, in honey.", HONEY, 6),
    elk_coral("elk_coral_c", "The antlers in cream and rose.", [ROSE[0], CREAM_C[1], CREAM_C[2], CREAM_C[3]], 13),
    moon_coral("moon_coral", "A great low dome of coral in lobes, 35 wide and 17 high, mint.", MINT),
    moon_coral("moon_coral_r", "The dome in rose.", ROSE),
    sea_plume("sea_plume", "Soft plumes that sway, 27 tall, lilac.", LILAC, 3),
    sea_plume("sea_plume_r", "The plumes in rose.", ROSE, 8),
    glim_coral("glim_coral", "Short stalks with round lanterns that give a warm light, 10 high.", CREAM_C, ("t", (0, 2))),
    glim_coral("glim_coral_r", "The lanterns in rose.", [ROSE[0], ROSE[1], ROSE[2], ROSE[3]], ("x", (0, 6))),
    kelp_amber(),
    lighthouse(),
    lighthouse_top(),
    lighthouse_lamp(False),
    lighthouse_lamp(True),
    keeper_hut(),
]
