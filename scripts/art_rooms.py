"""What stands in the rooms of a sub or a base: `assets/rooms.mesh`.

Each stands on its floor with its origin in its middle and its front to +x,
and comes twice: as it is with the lamps on, and `NAME_dark`, on the emergency
lamps. `draw_stand` in `src/craft/interior.rs` places them.
"""

import math

import art_gear
from colors import *
from mesh import Solid, TAU, color_of, cut_rect

EIGHTH = TAU / 16

DOWN = {"8": "N", "O": "M", "N": "L", "M": "L", "L": "K", "K": "K", "t": "q", "s": "q", "r": "p", "q": "p", "p": "p", "e": "b", "d": "b", "c": "a", "b": "a", "a": "a", "x": "v", "w": "u", "v": "u", "u": "u", "i": "g", "h": "f", "g": "f", "f": "f", "7": "K", "6": "K", "5": "K"}


def darkened(solid):
    """The same with no power: every color down its ramp, what was lit out."""
    out = Solid(f"{solid.name}_dark", f"`{solid.name}` with no power.")
    for p, q, r, key, nudge in solid.faces:
        out.was = (out.was or []) + [(solid.name, key, nudge)]
        key = key.rstrip("*")
        hue, light = nudge or (0, 0)
        hue = 0 if abs(hue) == 170 else hue
        out.faces.append((p, q, r, DOWN.get(key, key), (hue if key not in "567" else 0, max(-30, min(light, 0) - 7))))
    return out


# A lit pane that faces up, which the room's lamps make lighter.
FACING_UP = lit(("6", (0, 12)))


def screen(s, x, y, z, wide, high, key=SCREEN, lean=0.0):
    """A lit pane facing +x, with a line or two of what it shows."""
    s.quad((x + lean, y - wide / 2, z), (x + lean, y + wide / 2, z), (x, y + wide / 2, z + high), (x, y - wide / 2, z + high), lit(key))
    # Lit as the pane is, so that no lamp of the room makes the two alike.
    dark = lit(("5", (0, -25))) if key != "5" else lit("7")
    for k in range(2):
        f = 0.28 + k * 0.34
        px = x + lean * (1 - f) + 0.06
        s.quad((px, y - wide * 0.36, z + high * f), (px, y + wide * (0.1 + 0.2 * k), z + high * f), (px, y + wide * (0.1 + 0.2 * k), z + high * (f + 0.12)), (px, y - wide * 0.36, z + high * (f + 0.12)), dark)


# Shapes with their edges eased, for what is seen from an arm's length.


def inset(shape, cut, still=None):
    """A shape that bulges everywhere, each side moved in by `cut`, but those
    that `still(p, q)` names."""
    count = len(shape)
    area = sum(shape[k][0] * shape[(k + 1) % count][1] - shape[(k + 1) % count][0] * shape[k][1] for k in range(count))
    sides = []
    for k in range(count):
        p, q = shape[k], shape[(k + 1) % count]
        dx, dy = q[0] - p[0], q[1] - p[1]
        long = math.hypot(dx, dy) * (1 if area > 0 else -1)
        by = 0.0 if still and still(p, q) else cut
        sides.append((p[0] - dy / long * by, p[1] + dx / long * by, dx, dy))
    out = []
    for k in range(count):
        (ax, ay, adx, ady), (bx, by, bdx, bdy) = sides[k - 1], sides[k]
        t = ((bx - ax) * bdy - (by - ay) * bdx) / (adx * bdy - ady * bdx)
        out.append((ax + adx * t, ay + ady * t))
    return out


def on_floor(p, q):
    return p[1] == 0 and q[1] == 0


def cheek(s, shape, near, far, key, cut=0.25, axis="y", both=False, still=on_floor, face=None):
    """A prism whose edges at its `far` end are eased, or those of both ends.
    What is at its near end is open when it is not eased."""
    way = 1 if far > near else -1

    def put(p, t):
        return {"y": (p[0], t, p[1]), "z": (p[0], p[1], t), "x": (t, p[0], p[1])}[axis]

    small = inset(shape, cut, still)
    steps = [(small, near), (shape, near + way * cut)] if both else [(shape, near)]
    steps += [(shape, far - way * cut), (small, far)]
    s.loft([[put(p, t) for p in ring] for ring, t in steps], key, ((face or key) if both else False, face or key))


def slab(s, center, size, key, cut=0.2, corner=0.0, axis="z", end=1, top=None, back=False, edge=None):
    """A box whose edges round one end along `axis` are eased, or round both for
    an `end` of 0, its four long edges cut by `corner`. `top` colors its end and
    `edge` what is eased; the other end is open unless `back`."""
    spans = {"x": (1, 2, 0), "y": (0, 2, 1), "z": (0, 1, 2)}[axis]
    w, h, d = (size[n] / 2 for n in spans)

    def ring(c, t):
        a, b = w - c, h - c
        shape = cut_rect(a, b, corner - c * 0.586) if corner else [(-a, -b), (a, -b), (a, b), (-a, b)]
        out = []
        for p in shape:
            spot = list(center)
            for n, v in zip(spans, (*p, t)):
                spot[n] += v
            out.append(tuple(spot))
        return out

    way = end or 1
    steps = [(cut, -d), (0, cut - d)] if end == 0 else [(0, -d)]
    steps += [(0, d - cut), (cut, d)]
    last = len(steps) - 2
    tone = (lambda span, _side: edge if span == last or (end == 0 and span == 0) else key) if edge else key
    s.loft([ring(c, t * way) for c, t in steps], tone, ((top or key) if back or end == 0 else False, top or key))


def cap(s, center, size, key, top=None, taper=0.72):
    """A key or a knob: a box that narrows to its top, open below."""
    x, y, z = center
    a, b, c = (v / 2 for v in size)
    rings = [[(x + i * a * f, y + j * b * f, z + h) for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for f, h in ((1, -c), (taper, c))]
    s.loft(rings, key, (False, top or key))


def cushion(s, center, size, key, corner=0.8, full=0.62, flat=False):
    """A pillow: a box with cut corners, fullest at its middle. A `flat` one
    lies on something and has no underside."""
    x, y, z = center
    a, b, c = (v / 2 for v in size)
    steps = [(0.94 if flat else full, -c), (1.0, -c * 0.1), (0.9, c * 0.62), (full, c)]
    s.loft([[(x + p, y + q, z + t) for p, q in cut_rect(a * f, b * f, corner * f)] for f, t in steps], key, (False if flat else None, None))


def torus(s, center, radius, thick, sides, bar, key, axis="x", start=0.0, end=1.0, turn=0.5):
    """A ring of round bar about an axis, or a part of one."""
    whole = end - start >= 0.999
    rings = []
    count = max(2, round(sides * (end - start)))
    for k in range(count + 1):
        a = TAU * (start + (end - start) * (k % sides if whole else k) / count)
        ring = []
        for n in range(bar):
            b = TAU * (n + turn) / bar
            r, t = radius + thick * math.cos(b), thick * math.sin(b)
            c, v = r * math.cos(a), r * math.sin(a)
            p = {"x": (t, c, v), "y": (c, t, v), "z": (c, v, t)}[axis]
            ring.append(tuple(center[m] + p[m] for m in range(3)))
        rings.append(ring)
    s.loft(rings, key, (False, False) if whole else (None, None))


def bezel(s, wide, high, key=IRON, rim=0.25, deep=0.2):
    """A sloped frame round a pane of `pane`, at the same place."""

    def ring(out, x):
        a = wide / 2 + out
        return [(x, -a, -out), (x, a, -out), (x, a, high + out), (x, -a, high + out)]

    s.loft([ring(rim, -0.1), ring(rim * 0.8, deep), ring(0, 0.0)], key, (False, False))


def pane(s, wide, high, key=SCREEN, shows="rows", mark=None, frame=IRON, rim=0.25, deep=0.2):
    """A lit pane that faces +x in a frame, its foot's middle at the origin, and
    what it `shows`: rows, bars, a wave, or a sonar. Lean it with `at`."""
    a = wide / 2
    s.quad((0, -a, 0), (0, a, 0), (0, a, high), (0, -a, high), lit(key))
    if frame:
        bezel(s, wide, high, frame, rim, deep)
    mark = mark or (lit(("5", (0, -25))) if key != "5" else lit("7"))

    def patch(y, z, w, h):
        s.quad((0.06, y, z), (0.06, y + w, z), (0.06, y + w, z + h), (0.06, y, z + h), mark)

    if shows == "rows":
        for k, long in enumerate((0.46, 0.7, 0.3, 0.58)):
            patch(-wide * 0.37, high * (0.14 + 0.2 * k), wide * long, high * 0.09)
    elif shows == "bars":
        for k, tall in enumerate((0.3, 0.52, 0.42, 0.68)):
            patch(wide * (-0.38 + 0.2 * k), high * 0.14, wide * 0.13, high * tall)
    elif shows == "wave":
        ups = (0.3, 0.36, 0.72, 0.24, 0.5, 0.42, 0.62)
        points = [(wide * (-0.4 + 0.8 * k / 6), high * up) for k, up in enumerate(ups)]
        t = min(wide, high) * 0.045
        # As wide where it is steep: each bend has the middle of its two ways.
        ways = [math.atan2(w - z, v - y) for (y, z), (v, w) in zip(points, points[1:])]
        ways = [(before, after) for before, after in zip(ways[:1] + ways, ways + ways[-1:])]
        edge = lambda k, by: (0.06, points[k][0] - math.sin(sum(ways[k]) / 2) * by / math.cos((ways[k][1] - ways[k][0]) / 2), points[k][1] + math.cos(sum(ways[k]) / 2) * by / math.cos((ways[k][1] - ways[k][0]) / 2))
        for k in range(len(points) - 1):
            s.quad(edge(k, -t), edge(k + 1, -t), edge(k + 1, t), edge(k, t), mark)
    elif shows == "sonar":
        r, mid = min(wide, high) * 0.42, high / 2
        ring = lambda f: [(0.06, r * f * math.cos(TAU * k / 8), mid + r * f * math.sin(TAU * k / 8)) for k in range(8)]
        s.loft([ring(1.0), ring(0.88)], mark, (False, False))
        s.fan([(0.06, 0, mid), *ring(0.88)[1:3]], mark)
        patch(-r * 0.5, mid - r * 0.5, r * 0.24, r * 0.24)


def console():
    s = Solid("in_console", "A console, 12 long and 6 deep: a sloped desk under three screens.")
    side = [(-3, 0), (1.6, 0), (2.2, 1.2), (2.2, 6.6), (-3, 8.4)]
    s.prism([(-2.9, 0.3), (1.2, 0.3), (1.9, 1.5), (1.9, 6.6), (-2.9, 8.2)], -5.3, 5.3, STEEL, ends=(False, False))
    for way in (-1, 1):
        cheek(s, side, way * 5.1, way * 6, CREAM, 0.25)
        s.fan([(x, way * 5.1, z) for x, z in side], CREAM)
    s.prism([(-1.4, 7.9), (2.75, 6.4), (3.0, 6.55), (3.0, 6.85), (2.75, 7.1), (-1.4, 8.7)], -5.7, 5.7, STEEL_DARK)
    # The locker under it, with slits for air.
    slab(s, (2.05, 0, 3.6), (0.4, 7.6, 3.6), IRON, 0.18, axis="x")
    for k in range(2):
        s.quad((2.28, -2.8, 2.6 + k * 0.85), (2.28, 2.8, 2.6 + k * 0.85), (2.5, 2.8, 2.95 + k * 0.85), (2.5, -2.8, 2.95 + k * 0.85), STEEL_DARK)
    s.prism([(-3, 8.2), (-1.6, 8.2), (-2.14, 15.5), (-2.5, 16.2), (-3, 16.2)], -6, 6, IRON)
    with s.at(-1.64, 0, 9.4, ry=-4.4):
        for y, wide, key, shows in ((-3.6, 4.0, "5", "sonar"), (0.9, 4.0, SCREEN, "wave"), (4.5, 2.2, HAZARD, "bars")):
            with s.at(y=y):
                pane(s, wide, 5.4, key, shows, frame=STEEL_DARK, rim=0.22)
    # What is pressed, along the slope of the desk.
    with s.at(-1.4, 0, 8.7, ry=21.1):
        for y, key in ((-4.6, RED), (-3.4, HAZARD), (-2.2, LAMP), (0.6, LAMP), (1.8, HAZARD), (4.0, LAMP)):
            cap(s, (3.3, y, 0.25), (0.9, 0.9, 0.6), key)
        cap(s, (1.5, -2.9, 0.1), (1.5, 4.4, 0.35), IRON, taper=0.9)
        cap(s, (1.3, 2.9, 0.1), (1.9, 1.0, 0.35), IRON, taper=0.85)
        s.tube([(1.5, 2.9, 0.2), (1.0, 2.9, 1.5)], [0.2, 0.16], 4, STEEL_LIGHT, ends=(False, False))
        s.ball((0.95, 2.9, 1.7), 0.42, BLACK, sides=5, levels=2)
    return s


def helm():
    s = Solid("in_helm", "The large sub's helm, 20 long and 6 deep, low under the window; its wheel is `in_yoke`.")
    s.prism([(-3, 0), (1.0, 0), (2.0, 1.4), (2.6, 6.2), (-3, 7.8)], -8.6, 8.6, STEEL, ends=(False, False))
    s.prism([(-3, 7.6), (2.7, 5.95), (2.9, 6.1), (2.9, 6.5), (2.65, 6.79), (-3, 8.8)], -9.8, 9.8, IRON)
    # Panels under it, to each side of the knees.
    for y in (-5.4, 5.4):
        with s.at(2.1, y, 1.9, ry=7.1):
            slab(s, (0.02, 0, 1.9), (0.3, 4.4, 3.2), STEEL_DARK, 0.14, axis="x")
    for side in (-1, 1):
        cheek(s, [(-3, 0), (4.4, 0), (4.4, 5.0), (4.0, 5.88), (-3, 7.6)], side * 8.4, side * 10, CREAM, 0.25, both=True)
        # The levers, each out of a slot.
        with s.at(2.4, side * 7.4, 6.9, ry=19.6):
            cap(s, (-0.1, 0, 0.05), (2.0, 1.3, 0.5), STEEL_DARK, taper=0.8)
        s.tube([(2.5, side * 7.4, 6.6), (3.1, side * 7.4, 8.1), (3.72, side * 7.4, 9.3)], [0.36, 0.3, 0.26], 5, STEEL_LIGHT, ends=(False, False))
        with s.at(3.8, side * 7.4, 9.8):
            s.lathe([(-0.7, 0.36, 0.36), (0, 0.6, 0.6), (0.7, 0.36, 0.36)], 6, RED, axis="y")
    # Three panes that lie on the slope.
    for y, wide, key, shows in ((-6.0, 3.0, SCREEN, "bars"), (0, 5.2, FACING_UP, "sonar"), (6.0, 3.0, SCREEN, "wave")):
        with s.at(1.7, y * 0.86, 7.2, ry=-70.4):
            pane(s, wide, 4.3, key, shows, mark=LAMP, frame=STEEL_DARK, rim=0.26, deep=0.16)
    return s


def yoke():
    s = Solid("in_yoke", "The large sub's wheel, a yoke that the game turns about x, its column behind it.")
    s.tube([(-4.4, 0, 0), (-0.3, 0, 0)], [0.5, 0.45], 7, STEEL_LIGHT)
    torus(s, (0, 0, 0), 2.7, 0.35, 16, 5, BLACK, turn=0.0)
    # Two spokes that widen to the hub, and one below.
    for a in (0, 180, 270):
        with s.at(rx=a):
            s.loft([[(x, 2.5, z) for x, z in ((-0.2, -0.22), (0.2, -0.22), (0.2, 0.22), (-0.2, 0.22))], [(x, 0.5, z) for x, z in ((-0.3, -0.42), (0.3, -0.42), (0.3, 0.42), (-0.3, 0.42))]], HAZARD, (False, False))
    s.lathe([(-0.5, 0.6, 0.6), (0.3, 0.85, 0.85), (0.6, 0.6, 0.6)], 8, IRON, phase=EIGHTH, ends=(None, STEEL_LIGHT))
    return s


def chart():
    s = Solid("in_chart", "The chart table, 16 a side: a lit sea under glass, its floor in steps.")
    s.lathe([(0, 6.4, 6.4), (0.6, 6.4, 6.4), (1.0, 6.0, 6.0), (1.4, 3.9, 3.9), (2.2, 3.3, 3.3), (4.2, 3.3, 3.3), (5.0, 4.2, 4.2)], 12, lambda span, _side: STEEL_DARK if span < 3 else CREAM, axis="z", phase=TAU / 24, ends=(False, False))
    shape = [(8, -4.6), (8, 4.6), (4.6, 8), (-4.6, 8), (-8, 4.6), (-8, -4.6), (-4.6, -8), (4.6, -8)]
    sized = lambda f, z: [(x * f, y * f, z) for x, y in shape]
    s.loft([sized(0.9, 4.8), sized(1.0, 5.3), sized(1.0, 6.2)], STEEL, ends=(IRON, False))
    s.loft([sized(1.0, 6.2), sized(1.02, 6.2), sized(1.02, 7.05), sized(0.98, 7.4), sized(0.9, 7.4), sized(0.87, 6.9)], HAZARD, ends=(False, "5"))

    def step(points, low, high, slope, side, top):
        """A step of the sea's floor, its edge a slope."""
        small = inset(points, slope)
        s.loft([[(x, y, low) for x, y in points], [(x, y, high) for x, y in small]], side, ends=(False, top))

    # The slope, the shelf and what of it is nearly dry, then a seamount, in light.
    step([(6.7, -0.2), (6.7, 4.0), (3.85, 6.75), (-3.85, 6.75), (-6.7, 4.0), (-6.7, 1.2), (-4.6, 1.5), (-1.6, 1.9), (1.8, 0.6), (4.2, -0.5)], 6.9, 7.7, 0.35, "5", "6")
    step([(5.9, 2.3), (5.9, 3.9), (3.5, 6.1), (-3.5, 6.1), (-5.0, 4.8), (-4.0, 4.1), (-0.6, 4.0), (1.6, 3.0), (4.0, 1.9)], 7.7, 8.15, 0.25, "6", "7")
    step([(5.0, 3.5), (3.2, 5.5), (-0.2, 5.6), (0.6, 4.7), (2.6, 3.7), (4.2, 3.0)], 8.15, 8.5, 0.2, ("6", (0, 8)), ("7", (0, 7)))
    s.lathe([(6.9, 2.3, 2.1, -2.8, -3.5), (7.5, 1.6, 1.5, -2.9, -3.3), (8.2, 1.0, 0.9, -2.7, -3.3), (8.7, 0.5, 0.45, -2.8, -3.2), (8.9, 0, 0, -2.8, -3.2)], 8, lambda span, _side: ("5", "6", "6", "7")[span], axis="z")
    s.lathe([(6.9, 1.1, 1.0, 3.6, -3.6), (7.3, 0.6, 0.5, 3.5, -3.7), (7.55, 0, 0, 3.5, -3.7)], 6, "5", axis="z")
    return s


def workbench():
    s = Solid("in_workbench", "A workbench, 24 long and 6 deep: a press and a screen on its top, with a vise; what is under it and its tools are `in_workbench_2`.")
    slab(s, (0, 0, 7.0), (6.4, 24, 1.2), STEEL, 0.22, corner=0.5, top=STEEL_LIGHT, back=True)
    with s.at(-2.5, 8.4, 7.9):
        pane(s, 4.4, 2.7, SCREEN, "wave", frame=IRON, rim=0.2)
    # The press: two posts on feet, the head over them, the chuck and its bit.
    for y in (0.8, 5.4):
        slab(s, (-1.2, y, 10.4), (1.6, 0.9, 5.8), HAZARD, 0.1, corner=0.22)
    slab(s, (-0.6, 3.1, 13.8), (3.6, 5.8, 1.6), HAZARD, 0.35, corner=0.5, back=True)
    s.lathe([(8.9, 0.2, 0.2, 0, 3.1), (9.8, 0.3, 0.3, 0, 3.1)], 5, STEEL_LIGHT, axis="z", ends=(None, False))
    s.lathe([(9.8, 0.5, 0.5, 0, 3.1), (11.0, 1.25, 1.25, 0, 3.1), (13.0, 1.25, 1.25, 0, 3.1)], 8, lambda span, _side: STEEL if span < 1 else STEEL_DARK, axis="z", ends=(LAMP, False))
    # The crank that brings it down.
    s.tube([(-0.6, 6.0, 13.8), (-0.6, 6.5, 13.8)], 0.3, 6, STEEL_LIGHT, ends=(False, None))
    s.tube([(-0.6, 6.35, 13.8), (0.7, 6.35, 13.0)], 0.16, 4, STEEL_LIGHT, ends=(False, False))
    s.gem((0.8, 6.35, 12.95), 0.38, RED)
    slab(s, (0, 3.1, 7.9), (3.4, 3.4, 0.6), IRON, 0.18, top="6")
    # A vise: its base, two jaws and the bar that closes them.
    slab(s, (1.7, -8.6, 7.9), (2.2, 1.6, 0.6), STEEL_DARK, 0.15)
    for x, wide in ((0.95, 0.6), (2.3, 0.7)):
        cap(s, (x, -8.6, 8.6), (wide, 1.8, 1.2), IRON, taper=0.8)
    s.tube([(0.9, -8.6, 8.4), (3.0, -8.6, 8.4)], 0.2, 5, STEEL_LIGHT, ends=(False, None))
    s.tube([(2.85, -8.6, 7.85), (2.85, -8.6, 9.0)], 0.1, 4, STEEL_LIGHT)
    # What is being made.
    cap(s, (1.8, -5.0, 7.85), (1.5, 3.1, 0.5), ("q", (-18, 0)), taper=0.86)
    return s


def workbench_2():
    s = Solid("in_workbench_2", "What is under `in_workbench` and its board of tools, at the same place.")
    for y in (-11, 11):
        cheek(s, [(y - 0.7, 0), (y + 0.7, 0), (y + 0.7, 6.4), (y - 0.7, 6.4)], -2.8, 2.8, IRON, 0.3, axis="x")
    for y in (-6.6, 5.6):
        s.box((-0.2, y, 3.9), (5.2, 6.4, 5.0), ORANGE)
        for z, high in ((2.72, 2.2), (5.1, 2.2)):
            slab(s, (2.45, y, z), (0.5, 5.9, high), ("r", (-20, 5)), 0.14, axis="x")
            # A handle on its two feet.
            s.tube([(2.6, y - 1.5, z + 0.3), (2.95, y - 1.3, z + 0.3), (2.95, y + 1.3, z + 0.3), (2.6, y + 1.5, z + 0.3)], 0.2, 3, STEEL_LIGHT, ends=(False, False))
    # The board and its rail.
    slab(s, (-2.9, 0, 9.2), (0.5, 22, 3.2), CREAM_DARK, 0.15, axis="x", back=True)
    s.box((-2.5, -5.4, 10.45), (0.45, 9.4, 0.3), IRON)
    # A driver, a spanner, a file, a wrench and a mallet.
    s.lathe([(8.7, 0.2, 0.2, -2.4, -9), (9.1, 0.34, 0.34, -2.4, -9), (9.8, 0.24, 0.24, -2.4, -9), (10.4, 0.12, 0.12, -2.4, -9)], 6, lambda span, _side: RED if span < 2 else STEEL_LIGHT, axis="z")
    s.box((-2.4, -7.2, 9.1), (0.22, 0.45, 2.4), STEEL_LIGHT)
    torus(s, (-2.4, -7.2, 7.95 + 0.25), 0.42, 0.18, 7, 3, STEEL_LIGHT, start=-0.12, end=0.62)
    s.prism([(-5.65, 9.3), (-5.15, 9.3), (-5.2, 10.4), (-5.6, 10.4)], -2.58, -2.22, HAZARD, axis="x")
    s.prism([(-5.58, 8.3), (-5.22, 8.3), (-5.22, 9.3), (-5.58, 9.3)], -2.5, -2.3, STEEL_LIGHT, axis="x")
    s.box((-2.4, -3.6, 9.3), (0.24, 0.42, 2.0), STEEL)
    s.prism([(-4.0, 7.9), (-3.3, 7.7), (-3.1, 8.3), (-3.5, 8.6), (-4.0, 8.5)], -2.58, -2.22, STEEL, axis="x")
    s.box((-2.4, -1.8, 9.6), (0.24, 0.3, 1.8), WOOD)
    s.box((-2.35, -1.8, 8.5), (0.6, 1.2, 0.8), BLACK, taper=(0.9, 0.85))
    return s


def suits():
    s = Solid("in_suits", "A rack for suits, 14 long and 6 deep, three helmets on it and a box of masks in it; what hangs in it is `in_suits_2`.")
    s.box((-2.6, 0, 8.4), (0.7, 13.9, 16.8), CREAM_DARK)
    slab(s, (-0.4, 0, 0.5), (5.0, 14, 1.0), IRON, 0.2)
    slab(s, (-0.2, 0, 12.9), (4.6, 14, 0.6), STEEL, 0.18, top=STEEL_LIGHT, back=True)
    for y in (-6.8, 6.8):
        s.box((-0.4, y, 6.8), (5.0, 0.5, 12.0), STEEL)
    # The bar they hang from.
    s.tube([(-0.1, -6.6, 11.72), (-0.1, 6.6, 11.72)], 0.18, 4, STEEL_LIGHT, ends=(False, False))
    for y, light in ((-4.6, "L"), (-1.0, "O"), (2.6, ("w", (24, 0)))):
        # A collar, the helmet, and a pane round its front in a rim.
        s.lathe([(13.2, 0.95, 0.95, 0.1, y), (13.6, 0.85, 0.85, 0.1, y)], 5, STEEL_DARK, axis="z", ends=(False, False))
        with s.at(0.2, y, 14.6):
            s.lathe([(-1.1, 0.8, 0.8), (-0.55, 1.22, 1.18), (0.3, 1.3, 1.25), (0.95, 0.9, 0.88), (1.4, 0, 0)], 8, light, axis="z", phase=EIGHTH)
            round_it = lambda r, z: [(r * math.cos(a), r * 0.97 * math.sin(a), z) for a in (-0.95, -0.4, 0.4, 0.95)]
            rim = [round_it(1.35, -0.72), round_it(1.5, -0.5), round_it(1.5, 0.46), round_it(1.33, 0.72)]
            s.loft(rim, lambda span, _side: "6" if span == 1 else STEEL_DARK, ends=(False, False), closed=False)
            # Its two ends go back into the helmet.
            for end in (0, -1):
                for low, high in zip(rim, rim[1:]):
                    s.flat(low[end], high[end], (0, 0, 0), STEEL_DARK)
    # The box of masks and its lid.
    slab(s, (0, 5.4, 3.7), (2.6, 1.76, 5.6), ORANGE, 0.15)
    s.box((0, 5.4, 6.7), (2.8, 1.92, 0.6), STEEL_LIGHT, taper=(0.86, 0.8))
    return s


def suits_2():
    s = Solid("in_suits_2", "The three suits that hang in `in_suits`, at the same place.")
    for y, main, light in ((-4.6, "K", "L"), (-1.0, "N", "O"), (2.6, ("v", (28, -2)), ("w", (24, 0)))):
        # Shoulders, a chest, the waist and the hips, a little empty.
        s.lathe([(11.6, 0.5, 0.6, 0, y), (11.0, 0.95, 1.5, 0, y), (9.3, 1.0, 1.35, 0.1, y), (7.9, 0.75, 1.0, 0.05, y), (6.5, 1.0, 1.25, 0, y)], 7, lambda span, _side: light if span == 0 else main, axis="z", ends=(light, None), phase=TAU / 28)
        for side in (-1, 1):
            s.tube([(0, y + side * 1.2, 11.0), (0.1, y + side * 1.66, 8.7), (0.6, y + side * 1.5, 6.1)], [0.52, 0.54, 0.36], 4, light, ends=(False, None), phase=0.4)
            s.tube([(0, y + side * 0.6, 7.0), (0.15, y + side * 0.64, 4.0), (0.3, y + side * 0.6, 1.5)], [0.68, 0.6, 0.48], 4, main, ends=(False, None), phase=TAU / 8)
    return s


def bunk():
    s = Solid("in_bunk", "Two bunks, 28 long and 10 deep, one over the other, with a ladder at its front; the beds on them are `in_bunk_2`.")
    for way in (-1, 1):
        cheek(s, [(-4.8, 0), (4.8, 0), (4.8, 17.8), (3.8, 18.8), (-4.8, 18.8)], way * 13.35, way * 14.05, CREAM_DARK, 0.2, both=True)
    s.box((-4.7, 0, 9.4), (0.5, 27, 18.8), CREAM)
    for z in (2.8, 11.6):
        s.box((0, 0, z), (9.4, 27, 1.0), STEEL_DARK)
        slab(s, (4.5, 0, z + 1.0), (0.5, 27, 1.8), HAZARD, 0.16, axis="x")
        # A shelf at the head, and the lamp to read by in its shade.
        slab(s, (-4.0, -10.4, z + 5.0), (1.0, 3.6, 0.3), ("q", (-22, -12)), 0.1, axis="x")
        slab(s, (-4.25, -10.4, z + 5.6), (0.6, 2.4, 1.0), LAMP, 0.14, axis="x", back=True)
        s.prism([(-4.5, z + 6.15), (-3.55, z + 6.15), (-3.55, z + 6.3), (-4.5, z + 6.75)], -11.9, -8.9, STEEL)
    for y in (8.8, 12.2):
        s.tube([(5.2, y, 0.5), (5.2, y, 17.1), (4.5, y, 17.5)], 0.3, 6, STEEL_LIGHT, phase=TAU / 12)
    for z in (3, 6.2, 9.4, 12.6, 15.8):
        s.prism([(4.95, z - 0.2), (5.45, z - 0.2), (5.5, z), (5.4, z + 0.28), (5.0, z + 0.28), (4.9, z)], 8.8, 12.2, STEEL_LIGHT, ends=(False, False))
    return s


def bunk_2():
    s = Solid("in_bunk_2", "The beds of `in_bunk`, made, at the same place.")
    for z, blanket in ((2.8, ("5", (40, -14))), (11.6, ("v", (20, -6)))):
        slab(s, (0.0, 0, z + 1.3), (8.4, 26, 1.6), CREAM, 0.4, corner=0.6, axis="z")
        # The blanket, tucked at its foot, thick at its edge, its top turned down.
        edge = [(-4.3, z + 1.0), (4.3, z + 1.0), (4.4, z + 1.9), (3.9, z + 2.42), (0.9, z + 2.55), (-2.0, z + 2.4), (-3.9, z + 2.45), (-4.4, z + 1.9)]
        slimmer = lambda f, low: [(x * f, max(z + 1.0, zz - low)) for x, zz in edge]
        rings = [([(x, zz) for x, zz in slimmer(0.985, 0.18)], -5.4), (edge, -5.0), ([(x, zz + 0.06) for x, zz in edge], 4.0), (edge, 12.2), (slimmer(0.97, 0.45), 12.7)]
        s.loft([[(x, y, zz) for x, zz in ring] for ring, y in rings], blanket)
        fold = [(-4.5, z + 1.4), (-4.55, z + 2.0), (-4.0, z + 2.65), (0.9, z + 2.78), (4.0, z + 2.65), (4.55, z + 2.0), (4.5, z + 1.4)]
        s.loft([[(x, y, zz) for x, zz in fold] for y in (-6.1, -4.2)], shifted(blanket, 0, 16), closed=False, ends=(False, False))
        s.loft([[(x, -6.1, zz) for x, zz in fold], [(x * 0.9, -6.0, zz - 0.45) for x, zz in fold]], shifted(blanket, 0, 16), closed=False, ends=(False, False))
        s.loft([[(x, -4.2, zz) for x, zz in fold], [(x * 0.93, -4.1, zz - 0.35) for x, zz in fold]], shifted(blanket, 0, 10), closed=False, ends=(False, False))
        cushion(s, (0.0, -10.2, z + 2.75), (6.2, 4.2, 1.5), "8", corner=1.0, flat=True)
    return s


def core():
    s = Solid("in_core", "The power room's column, 16 a side and 22 high: the two ends of a cage, its glass drawn by the game; its bars are `in_core_2`.")
    # 12 sides as wide as 8 were.
    far = 8.4 * math.cos(EIGHTH) / math.cos(TAU / 24)
    f = far / 8.4
    for z, up in ((0, 1), (22, -1)):
        rings = [(0, 8.4), (1.5, 8.4), (1.9, 8.0), (2.4, 8.0), (3.0, 7.0), (3.4, 6.4)]
        s.lathe([(z + up * t, r * f, r * f) for t, r in rings], 12, lambda span, _side: IRON if span == 0 else STEEL_DARK if span == 1 else HAZARD, axis="z", phase=TAU / 24, ends=(None, HAZARD))
        # What the glass stands in.
        s.lathe([(z + up * 3.3, 5.3, 5.3), (z + up * 3.65, 5.0, 5.0)], 12, IRON, axis="z", phase=TAU / 24, ends=(False, None))
    return s


def core_2():
    s = Solid("in_core_2", "The bars, the hoops and the pipes of `in_core`'s cage, at the same place.")
    for k in range(4):
        with s.at(rz=90 * k + 45):
            cheek(s, [(5.6, 3), (8.0, 1.6), (7.2, 11), (8.0, 20.4), (5.6, 19)], -0.8, 0.8, STEEL, 0.25, both=True, still=None)
            s.tube([(6.6, 2.1, 2.4), (7.2, 2.2, 4.4), (7.2, 2.2, 17.6), (6.6, 2.1, 19.6)], 0.36, 5, STEEL_LIGHT, ends=(False, False))
    for z in (7.4, 14.6):
        torus(s, (0, 0, z), 6.4, 0.5, 12, 4, STEEL_DARK, axis="z")
    return s


def engine():
    s = Solid("in_engine", "An engine, 44 long along y and 14 deep, its front to +x: its tappets are the game's, and its pipes are `in_engine_2`.")
    slab(s, (0, 0, 1.8), (14, 44, 3.6), IRON, 0.45, corner=0.9)
    shape = [(4.8, 5.3), (4.8, 10.6), (2.6, 12.7), (-3.4, 12.7), (-5.6, 10.6), (-5.6, 5.3), (-3.6, 3.3), (2.8, 3.3)]
    s.loft([[(x, y, z) for x, z in ring] for ring, y in ((inset(shape, 0.5), -19), (shape, -18.5), (shape, 18.5), (inset(shape, 0.5), 19))], STEEL, ends=(STEEL_DARK, STEEL_DARK))
    slab(s, (-0.4, 0, 12.9), (6.0, 36, 1.0), ORANGE, 0.25)
    # A port for each of its tappets, a dial of yellow in it, and ribs between.
    for k in range(5):
        y = -15 + k * 7.5
        s.lathe([(4.6, 1.9, 1.9, y, 8.2), (5.4, 1.9, 1.9, y, 8.2), (5.75, 1.5, 1.5, y, 8.2), (5.5, 1.15, 1.15, y, 8.2)], 8, lambda span, _side: STEEL_LIGHT if span == 2 else STEEL_DARK, ends=(False, HAZARD), phase=EIGHTH)
    with s.at(5.9, -20.4, 0):
        slab(s, (-0.7, 0, 8.4), (1.4, 3.0, 5.0), CREAM, 0.2, axis="x", back=True)
        with s.at(0.05, 0, 8.6):
            pane(s, 2.0, 1.6, SCREEN, None, frame=IRON, rim=0.22, deep=0.05)
    return s


def engine_2():
    s = Solid("in_engine_2", "The pipes, the flywheel and the funnel of `in_engine`, at the same place.")
    copper = ("q", (-18, 0))
    for k in range(5):
        y = -15 + k * 7.5
        s.tube([(4.0, y + 3, 11.5), (5.6, y + 3, 11.5), (6.4, y + 3, 10.6), (6.6, y + 3, 4.2)], 0.55, 5, copper, ends=(False, False))
    s.tube([(6.6, -18, 4.2), (6.6, 19, 4.2)], 0.8, 6, copper, phase=TAU / 12)
    # The flywheel: its rim, its dished face and its hub.
    s.lathe([(19, 4.2, 4.2, -0.4, 8.0), (19.5, 4.6, 4.6, -0.4, 8.0), (21.6, 4.6, 4.6, -0.4, 8.0), (22, 4.2, 4.2, -0.4, 8.0), (22, 3.5, 3.5, -0.4, 8.0), (21.4, 3.2, 3.2, -0.4, 8.0)], 12, lambda span, _side: STEEL if span > 2 else IRON, axis="y", ends=(False, STEEL_LIGHT))
    s.lathe([(21.4, 1.5, 1.5, -0.4, 8.0), (22.8, 1.1, 1.1, -0.4, 8.0), (23.2, 0.8, 0.8, -0.4, 8.0)], 8, HAZARD, axis="y", ends=(False, None))
    # The funnel, by way of an elbow, and the flange it stands on.
    s.tube([(-2, -18, 12), (-2, -18, 15.6), (-2.5, -18, 18.0), (-5, -18, 21.6)], 2.2, 8, STEEL_LIGHT)
    s.tube([(-2, -18, 13.0), (-2, -18, 14.0)], 2.65, 8, IRON)
    return s


def pump():
    s = Solid("in_pump", "A bilge pump, 16 long and 12 deep: a drum, a motor and pipes to floor and ceiling.")
    slab(s, (0, 0, 1.4), (11.4, 15.6, 2.8), IRON, 0.4)
    s.prism([(-3.2, 2.6), (3.2, 2.6), (2.4, 4.6), (-2.4, 4.6)], -5.0, 0.8, STEEL_DARK)
    far = 4.0 * math.cos(EIGHTH)
    green, dark = ("h", (40, -6)), ("g", (40, -6))
    s.lathe([(-6.6, 2.7, 2.7, 0, 6.6), (-5.6, far, far, 0, 6.6), (1.4, far, far, 0, 6.6), (2.4, 2.7, 2.7, 0, 6.6)], 12, lambda span, _side: green if span == 1 else dark, axis="y")
    s.lathe([(2.4, 1.0, 1.0, 0, 6.6), (3.4, 2.6, 2.6, 0, 6.6), (6.7, 2.6, 2.6, 0, 6.6), (7.2, 2.0, 2.0, 0, 6.6)], 10, lambda span, side: STEEL if span != 1 or side % 2 else STEEL_LIGHT, axis="y", ends=(False, STEEL_DARK), phase=TAU / 20)
    # Up to the ceiling, and down to the floor by an elbow.
    s.tube([(-0.6, -3, 9.6), (-0.6, -3, 21.8)], 1.4, 8, STEEL_LIGHT, ends=(False, None), phase=EIGHTH)
    s.lathe([(10.3, 2.0, 2.0, -0.6, -3), (11.1, 2.0, 2.0, -0.6, -3)], 8, IRON, axis="z", phase=EIGHTH)
    s.tube([(3.2, -3, 6.4), (5.4, -3, 5.3), (5.4, -3, 0)], 1.25, 7, STEEL_LIGHT, ends=(False, False))
    # The wheel that shuts it, round the pipe.
    torus(s, (0.9, -3, 14.4), 2.75, 0.4, 10, 4, RED, axis="x", turn=0.5)
    s.box((0.9, -3, 14.4), (0.4, 5.2, 0.5), RED)
    s.tube([(-0.6, -3, 14.4), (1.5, -3, 14.4)], [0.75, 0.6], 6, STEEL_DARK, ends=(False, STEEL_LIGHT))
    s.tube([(1.2, 5.2, 8.3), (3.3, 5.2, 8.6)], 0.5, 5, STEEL_DARK, ends=(False, False))
    s.lathe([(3.2, 1.3, 1.3, 5.2, 8.6), (3.9, 1.3, 1.3, 5.2, 8.6)], 10, CREAM, ends=(None, "8"))
    s.flat((3.96, 5.0, 8.2), (3.96, 5.5, 8.5), (3.96, 4.6, 9.4), RED)
    return s


# The deep teal of a blanket and a sign.
TEAL_DARK = ("5", (0, -6))


def medbay():
    s = Solid("in_medbay", "The medbay, 28 long and 10 deep: a scanning arch, and a cabinet with a screen; the bed under the arch is `in_medbay_2`.")
    s.box((-4.7, 0, 7.0), (0.5, 27.6, 14.0), CREAM_DARK)
    # The arch that goes over a diver, lit under.
    for x in (-4.0, 4.2):
        slab(s, (x, -3.2, 6.2), (0.9, 2.6, 12.4), HAZARD if x > 0 else STEEL, 0.25, axis="x", end=0 if x > 0 else 1)
    cheek(s, [(-4.5, 12.0), (4.7, 12.0), (4.7, 12.7), (3.8, 13.6), (-3.6, 13.6), (-4.5, 12.7)], -4.8, -1.6, HAZARD, 0.25, both=True, still=None)
    s.box((0.1, -3.2, 11.9), (6.4, 1.6, 0.3), LAMP)
    # The cabinet: its top, two doors and a grip on each.
    slab(s, (-0.6, 10.2, 5.4), (7.6, 6.6, 9.2), CREAM, 0.2, axis="x")
    slab(s, (-0.5, 10.2, 10.1), (7.9, 6.8, 0.6), STEEL_LIGHT, 0.18, back=True)
    s.box((-0.8, 10.2, 0.4), (7.2, 6.3, 0.8), IRON)
    for z, high in ((6.9, 5.2), (2.5, 2.9)):
        slab(s, (3.3, 10.2, z), (0.4, 5.9, high), CREAM_DARK, 0.15, axis="x")
        s.tube([(3.4, 11.9, z + high / 2 - 0.75), (3.8, 11.7, z + high / 2 - 0.75), (3.8, 10.3, z + high / 2 - 0.75), (3.4, 10.1, z + high / 2 - 0.75)] if high < 4 else [(3.4, 12.6, 6.2), (3.8, 12.6, 6.4), (3.8, 12.6, 7.6), (3.4, 12.6, 7.8)], 0.16, 3, STEEL, ends=(False, False))
    # Its screen on a foot, and three bottles by it.
    s.box((-3.0, 10.2, 12.4), (1.0, 5.6, 3.6), IRON)
    with s.at(-2.45, 10.2, 11.0):
        pane(s, 4.8, 2.8, SCREEN, "wave", frame=STEEL_DARK, rim=0.2, deep=0.15)
    for y, key in ((8.6, RED), (10.0, ORANGE), (11.4, TEAL_DARK)):
        s.lathe([(10.4, 0.5, 0.5, 1.6, y), (11.5, 0.5, 0.5, 1.6, y), (11.85, 0.24, 0.24, 1.6, y), (12.5, 0.24, 0.24, 1.6, y)], 5, lambda span, _side, key=key: CREAM if span == 2 else key, axis="z", ends=(False, CREAM))
    return s


def medbay_2():
    s = Solid("in_medbay_2", "The bed of `in_medbay` and the plus on its cabinet, at the same place.")
    a, b = 0.55, 1.75
    plus = [(a, a), (a, b), (-a, b), (-a, a), (-b, a), (-b, -a), (-a, -a), (-a, -b), (a, -b), (a, -a), (b, -a), (b, a)]
    s.loft([[(x, 9.9 + y, 6.9 + z) for y, z in plus] for x in (3.4, 3.66)], TEAL_DARK, ends=(False, False))
    s.quad((3.66, 9.9 - a, 6.9 - b), (3.66, 9.9 + a, 6.9 - b), (3.66, 9.9 + a, 6.9 + b), (3.66, 9.9 - a, 6.9 + b), TEAL_DARK)
    for way in (-1, 1):
        s.quad((3.66, 9.9 + way * a, 6.9 - a), (3.66, 9.9 + way * b, 6.9 - a), (3.66, 9.9 + way * b, 6.9 + a), (3.66, 9.9 + way * a, 6.9 + a), TEAL_DARK)
    for y in (-10.0, 1.6):
        slab(s, (0, y, 0.35), (5.6, 2.4, 0.7), IRON, 0.2)
        slab(s, (0, y, 2.1), (3.6, 1.5, 3.0), STEEL_DARK, 0.1, corner=0.3)
    cheek(s, [(-4.0, 4.0), (-3.6, 3.6), (3.6, 3.6), (4.0, 4.0), (4.0, 4.8), (3.6, 5.2), (-3.6, 5.2), (-4.0, 4.8)], -13.5, 5.1, CREAM, 0.3, both=True, still=None)
    # A rail to hold at its side.
    s.tube([(4.0, 0.2, 4.4), (4.3, 0.2, 6.3), (4.3, 3.8, 6.3), (4.0, 3.8, 4.4)], 0.17, 5, STEEL_LIGHT, ends=(False, False))
    # The blanket lies over the edge, its top turned down.
    over = [(-4.12, 4.5), (-4.12, 5.05), (-3.6, 5.75), (0.2, 5.95), (3.6, 5.75), (4.12, 5.05), (4.12, 4.5)]
    low = lambda d, f=1.0: [(x * f, max(z - d, 4.5)) for x, z in over]
    for ring, after, y, v, key in ((low(0.35), low(0), -8.4, -8.1, "7"), (low(0), low(0), -8.1, -6.6, "7"), (low(0), low(0.18, 0.99), -6.6, -6.5, "7"), (low(0.18, 0.99), low(0.12, 0.99), -6.5, 3.6, TEAL_DARK), (low(0.12, 0.99), low(0.5, 0.98), 3.6, 4.1, TEAL_DARK)):
        s.loft([[(x, y, z) for x, z in ring], [(x, v, z) for x, z in after]], lambda _span, side, key=key: key if side in (0, 1, 4, 5) or key == "7" else "6", closed=False, ends=(False, False))
    cushion(s, (0, -11.2, 5.75), (5.4, 3.4, 1.3), "8", corner=0.8, flat=True)
    return s


def rig():
    s = Solid("in_rig", "The rig of a suit bay: a footplate, two bars to hold at (1.6, 5.2, 9) to each side, and a screen on its mast, 10 behind, which is `in_rig_2`. Its arms are drawn by the game.")
    s.lathe([(0, 6.6, 6.6), (0.3, 6.4, 6.4)], 24, lambda span, side: HAZARD if side // 2 % 2 == 0 else BLACK, axis="z", ends=(False, STEEL_DARK))
    s.lathe([(0.34, 4.9, 4.9), (0.34, 4.6, 4.6)], 12, HAZARD, axis="z", ends=(False, False))
    # Where the feet go: two soles.
    for side in (-1, 1):
        sole = [(-1.5, 1.05), (-0.9, 0.9), (0.6, 0.8), (1.7, 0.85), (2.2, 1.3), (2.1, 1.9), (1.3, 2.2), (-0.8, 2.05), (-1.5, 1.75)]
        s.fan([(x, side * y, 0.46) for x, y in sole], CREAM)
    for y in (-5.2, 5.2):
        s.lathe([(0, 1.0, 1.0, 1.6, y), (0.6, 0.75, 0.75, 1.6, y)], 8, IRON, axis="z", ends=(False, IRON))
        s.tube([(1.6, y, 0.5), (1.6, y, 8.1)], 0.34, 6, STEEL_LIGHT, ends=(False, False))
        # The grip, in rings, and a round end.
        s.lathe([(7.9, 0.62, 0.62, 1.6, y), (8.15, 0.5, 0.5, 1.6, y), (9.75, 0.5, 0.5, 1.6, y), (9.95, 0.62, 0.62, 1.6, y), (10.2, 0.36, 0.36, 1.6, y)], 8, lambda span, _side: BLACK if span == 1 else HAZARD, axis="z", ends=(HAZARD, HAZARD))
    with s.at(-8.4, 0, 13.6):
        pane(s, 2.2, 1.8, SCREEN, "rows", frame=STEEL_DARK, rim=0.22, deep=0.15)
    return s


def rig_2():
    s = Solid("in_rig_2", "The mast of `in_rig`, at the same place.")
    s.box((-10.2, 0, 0.4), (2.6, 5.4, 0.8), IRON)
    slab(s, (-10.2, 0, 9.8), (2.6, 5.4, 18.0), CREAM, 0.3, corner=0.45, top=STEEL)
    # The rail its arms ride on, toothed down its middle.
    for y in (-1.15, 1.15):
        slab(s, (-8.8, y, 9.0), (0.6, 0.45, 16.0), IRON, 0.1, axis="x")
    s.quad((-8.83, -1.0, 1.0), (-8.83, 1.0, 1.0), (-8.83, 1.0, 17.0), (-8.83, -1.0, 17.0), IRON)
    for z in (1.5, 3.0, 4.5, 6.0, 7.5, 9.0, 10.5, 12.0):
        s.prism([(-8.88, z - 0.3), (-8.5, z - 0.12), (-8.5, z + 0.12), (-8.88, z + 0.3)], -0.85, 0.85, HAZARD if z % 3 == 0 else STEEL_DARK, ends=(False, False))
    # The beam, its caps, and the two joints.
    cheek(s, [(-10.1, 14.1), (-8.1, 14.1), (-7.9, 14.4), (-7.9, 15.6), (-8.2, 15.9), (-10.1, 15.9)], -5.3, 5.3, lambda _span, side: STEEL_LIGHT if side == 4 else HAZARD, 0.25, both=True, still=None, face=HAZARD)
    for y in (-4.6, 4.6):
        s.ball((-8.0, y, 15.0), (1.3, 1.2, 1.2), STEEL, sides=8, levels=2)
        s.tube([(-8.5, y, 15.0), (-7.7, y, 15.0)], 1.35, 8, STEEL_DARK, ends=(False, None), phase=EIGHTH)
    # A cable from its foot, clipped to its side.
    s.tube([(-10.4, 2.6, 0.9), (-10.4, 3.0, 2.6), (-10.4, 2.95, 10.5), (-9.4, 3.6, 14.3)], 0.22, 5, BLACK, ends=(False, False))
    for z in (4.0, 8.6):
        s.box((-10.4, 2.9, z), (0.8, 0.7, 0.4), STEEL)
    return s


def rig_ring():
    s = Solid("in_rig_ring", "The ring of light over the footplate of `in_rig`, on an arm from its mast. Its origin is the footplate's.")
    cheek(s, [(-10.6, 18.2), (-4.6, 18.6), (-4.6, 19.4), (-6.2, 19.66), (-10.6, 20.4)], -1.2, 1.2, STEEL, 0.25, both=True, still=None)

    def round_it(rings, key):
        at = lambda r, z: [(r * math.cos(TAU * k / 20), r * math.sin(TAU * k / 20), z) for k in range(20)]
        made = [at(r, z) for r, z in rings]
        s.loft([*made, made[0]], key, (False, False))

    round_it([(4.4, 18.5), (5.6, 18.5), (5.6, 19.2), (5.2, 19.6), (4.4, 19.6)], CREAM)
    round_it([(4.6, 18.45), (4.6, 18.1), (5.2, 18.1), (5.2, 18.45)], LAMP)
    return s


def uplink():
    s = Solid("in_uplink", "A base's uplink, 13 long and 6 deep: a desk with a screen; the drum of the cable beside it, which goes up through the roof, is `in_uplink_2`.")
    side = [(-3, 0), (1.6, 0), (2.2, 1.2), (2.2, 6.4), (-3, 8.0)]
    s.prism([(-2.9, 0.3), (1.2, 0.3), (1.9, 1.5), (1.9, 6.4), (-2.9, 7.8)], -5.7, -0.1, STEEL, ends=(False, False))
    cheek(s, side, -5.6, -6.4, CREAM, 0.22)
    cheek(s, side, -0.2, 0.6, CREAM, 0.22)
    for y in (-5.6, -0.2):
        s.fan([(x, y, z) for x, z in side], CREAM)
    s.prism([(-1.4, 7.5), (2.75, 6.1), (3.0, 6.25), (3.0, 6.55), (2.75, 6.8), (-1.4, 8.3)], -6.0, 0.4, STEEL_DARK)
    slab(s, (2.0, -2.9, 3.5), (0.4, 4.0, 3.4), IRON, 0.16, axis="x")
    for k in range(3):
        s.quad((2.18, -4.4, 2.5 + k * 0.8), (2.18, -1.4, 2.5 + k * 0.8), (2.4, -1.4, 2.85 + k * 0.8), (2.4, -4.4, 2.85 + k * 0.8), STEEL_DARK)
    s.prism([(-3, 7.8), (-1.6, 7.8), (-2.14, 15.8), (-2.5, 16.4), (-3, 16.4)], -6.4, 0.6, IRON)
    with s.at(-1.62, -2.9, 9.0, ry=-4.0):
        pane(s, 5.6, 6.2, SCREEN, "sonar", frame=STEEL_DARK, rim=0.3, deep=0.25)
    with s.at(-1.4, 0, 8.3, ry=20):
        for y, key in ((-4.8, LAMP), (-3.6, HAZARD), (-1.0, RED)):
            cap(s, (3.3, y, 0.25), (0.9, 0.9, 0.6), key)
        slab(s, (1.5, -3.2, 0.1), (1.5, 4.0, 0.35), IRON, 0.12)
        # A dial to turn.
        s.lathe([(0, 0.55, 0.55, 1.6, -0.5), (0.45, 0.42, 0.42, 1.6, -0.5)], 8, BLACK, axis="z", ends=(False, STEEL_LIGHT))
    return s


def uplink_2():
    s = Solid("in_uplink_2", "The drum of `in_uplink` and its cable, at the same place.")
    for y in (1.3, 6.1):
        cheek(s, [(-2.8, 0), (2.4, 0), (0.75, 7.1), (0.3, 7.7), (-0.5, 7.7), (-0.95, 7.1)], y - 0.35, y + 0.35, HAZARD, 0.12, both=True)
    with s.at(-0.1, 3.7, 7.0, rz=90):
        s.lathe([(2.0, 0.7, 0.7), (2.8, 0.6, 0.6)], 8, IRON, ends=(False, None))
        s.lathe([(-2.0, 0.7, 0.7), (-2.8, 0.6, 0.6)], 8, IRON, ends=(False, None))
        for way in (-1, 1):
            s.lathe([(way * 1.5, 3.6, 3.6), (way * 1.85, 3.6, 3.6), (way * 2.0, 3.3, 3.3)], 12, STEEL_LIGHT, ends=(STEEL, STEEL))
        # Turns of the cable, side by side.
        for k in range(3):
            x = -1.5 + k
            s.lathe([(x, 2.55, 2.55), (x + 0.5, 2.9, 2.9), (x + 1.0, 2.55, 2.55)], 10, BLACK if k % 2 else RUBBER, ends=(False, False))
    s.tube([(-1.9, 3.7, 4.6), (-2.5, 3.7, 6.6), (-2.05, 3.7, 21.8)], 0.42, 6, BLACK, ends=(False, False))
    s.lathe([(19.6, 1.05, 1.05, -1.7, 3.7), (21.9, 1.3, 1.3, -1.7, 3.7)], 8, HAZARD, axis="z")
    return s


def hatch():
    s = Solid("in_hatch", "The large sub's top hatch from inside: over who climbs to it, at y 3.65, a round lid with its wheel in a collar; its ladder is `in_hatch_2`.")
    # The collar in the ceiling, its bolts, the lid and its wheel.
    s.lathe([(22, 7.4, 7.1, 0, 3.65), (20.9, 7.4, 7.1, 0, 3.65), (20.3, 6.8, 6.6, 0, 3.65), (20.3, 5.4, 5.3, 0, 3.65), (21.4, 5.2, 5.1, 0, 3.65)], 16, lambda span, _side: (CREAM, HAZARD, STEEL_DARK, IRON, STEEL)[span], axis="z", ends=(False, STEEL))
    for k in range(8):
        a = TAU * (k + 0.5) / 8
        with s.at(6.1 * math.cos(a), 3.65 + 5.95 * math.sin(a), 20.1, rz=math.degrees(a), rx=180):
            cap(s, (0, 0, 0), (0.7, 0.7, 0.4), STEEL_LIGHT)
    torus(s, (0, 3.65, 20.2), 2.2, 0.28, 12, 4, RED, axis="z")
    for turn in (0, 90):
        with s.at(0, 3.65, 20.3, rz=turn):
            s.box((0, 0, 0), (4.1, 0.34, 0.34), RED)
    s.lathe([(19.9, 0.45, 0.45, 0, 3.65), (20.1, 0.65, 0.65, 0, 3.65), (21.2, 0.65, 0.65, 0, 3.65)], 6, STEEL_LIGHT, axis="z", ends=(None, False))
    # A lamp to each side, that says where the way out is.
    for x in (-7.3, 7.3):
        slab(s, (x, 3.65, 20.6), (0.7, 5.0, 1.1), lit("7"), 0.15, axis="x", end=-1 if x > 0 else 1, back=True)
    return s


def hatch_2():
    s = Solid("in_hatch_2", "The ladder of `in_hatch`, 22 high, its rungs at x 0, y 0.35 from the floor's 2.2 up, 3 apart, at the same place.")
    # Where one stands to climb.
    ring = lambda r, z: [(r * math.cos(TAU * k / 12), 3.65 + r * math.sin(TAU * k / 12), z) for k in range(12)]
    s.loft([ring(3.92, -0.26), ring(3.92, 0.24), ring(3.74, 0.38), ring(3.28, 0.38)], HAZARD, ends=(False, False))
    # The rails and the rungs, where a climber's hands and feet take them.
    for x in (-2.3, 2.3):
        s.tube([(x, 0.35, 0.4), (x, 0.35, 21.6)], 0.4, 7, STEEL_LIGHT)
        slab(s, (x, 0.35, 0.3), (1.6, 1.6, 0.6), IRON, 0.18)
    for k in range(7):
        z, key = 2.2 + 3 * k, HAZARD if k in (0, 6) else STEEL
        s.prism([(0.05, z - 0.1), (0.2, z - 0.23), (0.5, z - 0.23), (0.65, z - 0.1), (0.65, z + 0.13), (0.55, z + 0.22), (0.15, z + 0.22), (0.05, z + 0.13)], -2.2, 2.2, key, axis="x", ends=(False, False))
    return s


# What stands aboard and on the boat too: only the dark ones are made here.
SHARED = [art_gear.bench(), art_gear.locker()] + [solid for solid in art_gear.SOLIDS if solid.name.startswith("crate_")]

MADE = [console(), helm(), yoke(), chart(), workbench(), workbench_2(), suits(), suits_2(), bunk(), bunk_2(), core(), core_2(), engine(), engine_2(), pump(), medbay(), medbay_2(), rig(), rig_2(), rig_ring(), uplink(), uplink_2(), hatch(), hatch_2()]
SOLIDS = [one for solid in MADE for one in (solid, darkened(solid))] + [darkened(solid) for solid in SHARED]
