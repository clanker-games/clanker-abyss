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
    """Whorls of thin plates round a middle, as the petals of a rose. The plates of
    a whorl are one at the foot and part halfway out, each a round lobe with a
    pale rim that curls out."""
    s = Solid(name, note)
    dice = random.Random(seed)
    s.lathe([(-1.5, 5.0, 5.0), (2.0, 4.0, 4.0)], 8, colors[0], axis="z", ends=(False, None))
    for ring, (count, near, far, low, high) in enumerate(((3, 0.8, 3.6, 3.0, 15.0), (5, 2.6, 7.6, 2.0, 12.4), (7, 4.2, 12.6, 0.8, 8.2))):
        petals = [(TAU * (k + 0.5 * (ring % 2)) / count + dice.uniform(-0.14, 0.14), high * dice.uniform(0.9, 1.08)) for k in range(count)]
        put = lambda a, r, z: (math.cos(a) * r, math.sin(a) * r, z)
        # Where each petal meets the one before it: at the foot, halfway and at the notch.
        seams = []
        for k in range(count):
            (a, lift), (b, before) = petals[k], petals[k - 1]
            b -= TAU if k == 0 else 0
            m, z = (a + b) / 2, (lift + before) / 2
            seams.append([put(m, near, low), put(m, blend(near, far, 0.5), blend(low, z, 0.38)), put(m, far * 0.84, z * 0.76)])
        for k, (a, lift) in enumerate(petals):
            left, right = seams[k], seams[(k + 1) % count]
            half = TAU / count * 0.5
            foot, middle = put(a, near, low), put(a, blend(near, far, 0.6), blend(low, lift, 0.5))
            lobe = lambda t, out, up: put(a + half * t, far * out * (1 - 0.1 * t * t), lift + up - 1.3 * t * t * (far / 9) + (0.3 if t in (-0.42, 0.42) else 0))
            rim = [lobe(t, 1.0, 0.0) for t in (-0.8, -0.42, 0.0, 0.42, 0.8)]
            curl = [lobe(t, 1.13, -0.7) for t in (-0.74, -0.4, 0.0, 0.4, 0.74)]
            dark, light = colors[1 + k % 2], colors[2 - k % 2]
            s.quad(left[0], foot, middle, left[1], colors[1])
            s.quad(foot, right[0], right[1], middle, colors[1])
            s.flat(left[1], rim[0], left[2], dark)
            s.fan([left[1], middle, rim[1], rim[0]], dark)
            s.flat(middle, rim[2], rim[1], colors[2])
            s.flat(middle, rim[3], rim[2], colors[2])
            s.fan([right[1], rim[4], rim[3], middle], light)
            s.flat(right[1], right[2], rim[4], light)
            s.flat(left[2], rim[0], curl[0], colors[3])
            for m in range(4):
                s.quad(rim[m], rim[m + 1], curl[m + 1], curl[m], colors[3])
            s.flat(rim[4], right[2], curl[4], colors[3])
    return s


def blend(a, b, t):
    return a + (b - a) * t


def candle_coral(name, note, colors):
    """A bed of upright candles, each fluted, a little thicker at the top, with a
    round pale end."""
    s = Solid(name, note)
    s.lathe([(-1.5, 9.0, 8.0), (1.6, 8.2, 7.2), (3.0, 0, 0)], 10, colors[0], axis="z")
    spots = ((0, 0, 26, 2.3), (4.6, 1.8, 19, 2.0), (-3.8, 3.2, 21, 2.0), (1.0, -4.8, 16, 1.9), (-4.8, -2.4, 12.5, 1.8), (6.2, -3.2, 10, 1.7), (1.6, 6.4, 11.5, 1.7), (-8.0, 1.2, 7.5, 1.5))
    for n, (x, y, high, wide) in enumerate(spots):
        on = lambda t, r: (high * t, wide * r, wide * r, x * (1 + 0.1 * t), y * (1 + 0.1 * t))
        end = [on(0.935, 0.9), on(0.982, 0.52)] if n < 4 else [on(0.945, 0.74)]
        s.lathe(
            [on(0, 0.94), on(0.86, 1.05), *end, on(1.0, 0)],
            8,
            lambda span, side: colors[3] if span else colors[1 + side % 2],
            axis="z",
            phase=n,
            ends=(False, None),
        )
    return s


def elk_coral(name, note, colors, seed):
    """Broad flat blades that fork and reach out level, as an elk's antlers, with
    round pale ends to their fingers."""
    s = Solid(name, note)
    dice = random.Random(seed)
    s.tube([(0, 0, -1.5), (0, 0, 2), (0, 0, 5)], [3.0, 2.2, 2.6], 8, colors[0], ends=(False, None))
    for k in range(5):
        a = TAU * k / 5 + dice.uniform(-0.2, 0.2)
        rise = dice.uniform(0.35, 0.75)
        c, n = math.cos(a), math.sin(a)

        def on(r, side, z):
            return (c * r - n * side, n * r + c * side, z)

        long = dice.uniform(11.0, 14.5)
        z = [4.0, 4.0 + long * rise * 0.55, 4.0 + long * rise * 0.95]
        thick = 0.8
        # Each place of the outline: how far out, how far to the side, how high, and whether it is a finger's end.
        shape = [
            (1.0, -1.3, z[0], 0), (long * 0.36, -2.0, z[1] - 1.0, 0),
            (long * 0.52, -4.4, z[1] + 1.3, 1), (long * 0.60, -5.1, z[1] + 1.9, 1), (long * 0.69, -4.3, z[1] + 1.9, 1),
            (long * 0.72, -1.9, z[1] + 1.3, 0),
            (long * 0.97, -3.7, z[2] + 1.1, 1), (long * 1.05, -2.9, z[2] + 1.4, 1), (long * 1.03, -1.6, z[2] + 1.0, 1),
            (long * 0.86, 0.2, z[2] - 0.5, 0),
            (long * 1.05, 2.0, z[2] + 1.5, 1), (long * 1.08, 3.2, z[2] + 2.0, 1), (long * 0.98, 4.0, z[2] + 1.6, 1),
            (long * 0.70, 2.0, z[1] + 1.2, 0),
            (long * 0.62, 4.5, z[1] + 2.2, 1), (long * 0.53, 5.0, z[1] + 2.4, 1), (long * 0.44, 4.1, z[1] + 1.6, 1),
            (long * 0.34, 1.8, z[1] - 1.0, 0), (1.0, 1.3, z[0], 0),
        ]
        middle = on(long * 0.6, 0.0, z[1] + 0.4)
        top = [on(r, side, up + thick) for r, side, up, _ in shape]
        low = [on(r, side, up - thick) for r, side, up, _ in shape]
        for m in range(len(shape) - 1):
            pale = shape[m][3] + shape[m + 1][3]
            s.flat((middle[0], middle[1], middle[2] + thick), top[m], top[m + 1], colors[3] if pale == 2 else colors[2])
            s.flat((middle[0], middle[1], middle[2] - thick), low[m + 1], low[m], colors[1])
            s.quad(top[m], low[m], low[m + 1], top[m + 1], colors[3] if pale else colors[1])
    return s


def moon_coral(name, note, colors):
    """A great low dome, cut by narrow grooves in round lobes, some broad and some
    narrow, that run together in a pale crown."""
    s = Solid(name, note)
    # How wide each lobe is, and how far each level's grooves have wandered.
    wide = (1.2, 0.85, 1.15, 0.9, 1.25, 0.8, 1.0)
    whole = sum(wide)
    made = []
    for z, rx, ry, wander, deep in ((-2.0, 16.0, 14.7, 0.0, 0.06), (2.6, 17.3, 15.8, 0.07, 0.1), (8.0, 16.3, 14.9, -0.05, 0.1), (12.9, 12.0, 11.0, 0.08, 0.08), (16.1, 6.0, 5.5, 0.02, 0.03)):
        ring = []
        for k, lobe in enumerate(wide):
            for part, r in ((0.0, 0.965 - deep), (0.13, 0.965), (0.5, 1.0), (0.87, 0.965)):
                a = TAU * (sum(wide[:k]) + part * lobe + wander) / whole
                ring.append((math.cos(a) * rx * r, math.sin(a) * ry * r, z))
        made.append(ring)

    def tone(span, side):
        groove = side % 4 in (0, 3)
        return shifted(colors[max(0, min(3, span) - groove)], 0, 0 if groove or side // 4 % 3 else 4)

    s.loft([*made, [(0, 0, 17.2)]], lambda span, side: colors[3] if span == 4 else tone(span, side), ends=(colors[0], None))
    s.rough(0.15, low=-1)
    return s


def sea_plume(name, note, colors, seed):
    """Soft plumes that stand and sway: a stem with rows of side threads, each a
    small feather that bends up to its point."""
    s = Solid(name, note)
    dice = random.Random(seed)
    for k in range(5):
        a = TAU * k / 5 + dice.uniform(-0.3, 0.3)
        c, n = math.cos(a), math.sin(a)
        high = dice.uniform(18, 27)
        out = dice.uniform(4.0, 7.5)
        path = [(c * 0.8, n * 0.8, -1), (c * out * 0.35, n * out * 0.35, high * 0.45), (c * out, n * out, high)]
        s.tube(path, [0.7, 0.5, 0.0], 3, colors[1], ends=(False, None))
        stem = lambda t: tuple(blend(path[0][i], path[1][i], t * 2) if t < 0.5 else blend(path[1][i], path[2][i], t * 2 - 1) for i in range(3))
        for m in range(1, 8):
            t = m / 8.5
            p, over = stem(t), stem(t + 0.055)
            wide = 4.4 * (1.0 - abs(t - 0.45) * 1.25)
            on = lambda across, ahead, up: (p[0] - n * across + c * ahead, p[1] + c * across + n * ahead, p[2] + up)
            for side in (-1, 1):
                bend, tip = on(wide * side * 0.66, 0.4, 0.9), on(wide * side, 0.9, 3.4)
                s.quad(p, bend, tip, over, colors[3] if m % 2 else colors[2])
    return s


def glim_coral(name, note, colors, light):
    """Short stalks, each with a round lantern that gives light at its end."""
    s = Solid(name, note)
    s.lathe([(-1.2, 4.4, 4.0), (1.0, 3.9, 3.5), (2.2, 1.9, 1.7)], 9, colors[0], axis="z")
    for k in range(7):
        a = TAU * k * 0.382
        r = 0.7 + 1.15 * math.sqrt(k)
        high = 9.6 - k * 0.75
        x, y = math.cos(a) * r, math.sin(a) * r
        end = (x * 1.64, y * 1.64, high)
        s.tube([(x, y, 0.6), (x * 1.1, y * 1.1, high * 0.5), end], [0.6, 0.42, 0.5], 4, colors[1], ends=(False, False))
        size = 1.35 - k * 0.07
        s.ball((end[0], end[1], high + size * 0.8), (size, size, size * 1.15), lit(light), sides=6, levels=2, phase=a)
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
