"""The mesh toolkit: low-poly solids written as the engine's `*.mesh` text.

`scripts/models.py` and any other script that writes a mesh file build on it.
A solid faces +x with +y to its right hand and z up, its origin where it turns.
Shapes are closed where they can be: `box`, `prism`, `loft`, `lathe`, `tube`
and `gem`; `flat` and `fan` are one face thick, for fins and leaves, which the
engine draws from both sides. `at` moves, turns and scales what is made inside
it, and `both` makes a thing and its mirror across the middle.

A color is a palette key, `"r"`, or a key and a nudge, `("r", (hue, light))`,
or, where a shape has many faces, a function of (span, side) that gives one.
A key that ends in `*`, `"7*"`, gives light: its triangles are marked `shine`.
The others are marked by what they are made of: `gloss.py`.
"""

import math
import os
import random
from contextlib import contextmanager

from gloss import gloss_of

MAX_CORNERS = 256
MAX_TRIANGLES = 512
TAU = math.tau

IDENTITY = ((1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 1, 0))


def times(m, n):
    """The placing that does `n` first and then `m`."""
    out = []
    for row in m:
        out.append(
            tuple(
                sum(row[k] * n[k][c] for k in range(3)) + (row[3] if c == 3 else 0)
                for c in range(4)
            )
        )
    return tuple(out)


def placed(m, p):
    return tuple(m[r][0] * p[0] + m[r][1] * p[1] + m[r][2] * p[2] + m[r][3] for r in range(3))


def turning(rx=0.0, ry=0.0, rz=0.0):
    """Turns in degrees about x, then y, then z. A turn about y by more than 0
    dips +x; one about z goes from +x to +y, clockwise seen from above."""
    a, b, c = (math.radians(v) for v in (rx, ry, rz))
    x = ((1, 0, 0, 0), (0, math.cos(a), -math.sin(a), 0), (0, math.sin(a), math.cos(a), 0))
    y = ((math.cos(b), 0, math.sin(b), 0), (0, 1, 0, 0), (-math.sin(b), 0, math.cos(b), 0))
    z = ((math.cos(c), -math.sin(c), 0, 0), (math.sin(c), math.cos(c), 0, 0), (0, 0, 1, 0))
    return times(z, times(y, x))


def num(v):
    text = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if text in ("-0", "") else text


def color_of(key, span=0, side=0):
    """A key and its nudge, whatever way the color was given."""
    if callable(key):
        key = key(span, side)
    if isinstance(key, tuple):
        return key[0], key[1]
    return key, None


def shifted(key, hue=0, light=0):
    """A color with a further nudge."""
    k, nudge = color_of(key)
    h, l = nudge or (0, 0)
    return (k, (((h + hue + 180) % 360) - 180, max(-100, min(100, l + light))))


class Solid:
    def __init__(self, name, note):
        self.name = name
        self.note = note
        self.faces = []
        # For each face, the name, the key and the nudge to take its gloss from, where
        # they are not its own.
        self.was = None
        self.placing = IDENTITY
        self.dice = random.Random(name)

    # Placing.

    @contextmanager
    def at(self, x=0.0, y=0.0, z=0.0, rx=0.0, ry=0.0, rz=0.0, size=1.0):
        before = self.placing
        sx, sy, sz = size if isinstance(size, tuple) else (size, size, size)
        self.placing = times(before, ((1, 0, 0, x), (0, 1, 0, y), (0, 0, 1, z)))
        self.placing = times(self.placing, turning(rx, ry, rz))
        self.placing = times(self.placing, ((sx, 0, 0, 0), (0, sy, 0, 0), (0, 0, sz, 0)))
        try:
            yield self
        finally:
            self.placing = before

    def both(self, make):
        """Make a thing, and its mirror across the solid's middle."""
        make()
        with self.at(size=(1, -1, 1)):
            make()

    # Faces.

    def flat(self, p, q, r, key, span=0, side=0):
        k, nudge = color_of(key, span, side)
        self.faces.append((placed(self.placing, p), placed(self.placing, q), placed(self.placing, r), k, nudge))

    def quad(self, p, q, r, t, key, span=0, side=0):
        """Four corners in order round, cut along the shorter middle line."""
        near = lambda a, b: sum((a[n] - b[n]) ** 2 for n in range(3))
        if near(p, r) <= near(q, t) + 1e-6:
            self.flat(p, q, r, key, span, side)
            self.flat(p, r, t, key, span, side)
        else:
            self.flat(p, q, t, key, span, side)
            self.flat(q, r, t, key, span, side)

    def fan(self, points, key, span=0):
        """A polygon that bulges everywhere, one face thick."""
        for k in range(1, len(points) - 1):
            self.flat(points[0], points[k], points[k + 1], key, span, k)

    # Shapes.

    def loft(self, rings, key, ends=(None, None), closed=True):
        """Rings of as many corners each, joined side by side. A ring of one
        corner is a point. `ends` are the colors of the two lids, or None for
        the ring's own color, or False for no lid."""
        for span in range(len(rings) - 1):
            near, far = rings[span], rings[span + 1]
            sides = max(len(near), len(far))
            for side in range(sides if closed else sides - 1):
                after = (side + 1) % sides
                if len(near) == 1 and len(far) == 1:
                    continue
                if len(near) == 1:
                    self.flat(near[0], far[side], far[after], key, span, side)
                elif len(far) == 1:
                    self.flat(near[side], near[after], far[0], key, span, side)
                else:
                    self.quad(near[side], near[after], far[after], far[side], key, span, side)
        for which, ring, span in ((0, rings[0], 0), (1, rings[-1], len(rings) - 2)):
            if len(ring) > 2 and ends[which] is not False:
                self.fan(ring, ends[which] or key, span)

    def lathe(self, rings, sides, key, axis="x", phase=0.0, ends=(None, None)):
        """Rings round an axis: (t, ra, rb) or (t, ra, rb, da, db), how far
        along, the two radii, and how far the middle is off the axis. No radius
        is a point."""

        def place(t, a, b):
            return {"x": (t, a, b), "y": (a, t, b), "z": (a, b, t)}[axis]

        made = []
        for ring in rings:
            t, ra, rb = ring[:3]
            da, db = ring[3:5] if len(ring) > 3 else (0.0, 0.0)
            if ra == 0 and rb == 0:
                made.append([place(t, da, db)])
                continue
            made.append(
                [
                    place(t, da + ra * math.cos(phase + TAU * k / sides), db + rb * math.sin(phase + TAU * k / sides))
                    for k in range(sides)
                ]
            )
        self.loft(made, key, ends)

    def box(self, center, size, key, top=None, bottom=None, taper=(1.0, 1.0), lean=(0.0, 0.0)):
        """A box, `size` its whole width each way. `taper` scales its top and
        `lean` moves it. `top` and `bottom` color those two sides apart."""
        x, y, z = center
        a, b, c = size[0] / 2, size[1] / 2, size[2] / 2
        low = [(x - a, y - b, z - c), (x + a, y - b, z - c), (x + a, y + b, z - c), (x - a, y + b, z - c)]
        ta, tb = a * taper[0], b * taper[1]
        lx, ly = x + lean[0], y + lean[1]
        high = [(lx - ta, ly - tb, z + c), (lx + ta, ly - tb, z + c), (lx + ta, ly + tb, z + c), (lx - ta, ly + tb, z + c)]
        self.loft([low, high], key, (bottom or key, top or key))

    def soft_box(self, center, size, key, cut=None, axis="x", ends=(None, None)):
        """A box with the four edges along `axis` cut."""
        x, y, z = center
        spans = {"x": (1, 2, 0), "y": (0, 2, 1), "z": (0, 1, 2)}[axis]
        w, h, d = size[spans[0]] / 2, size[spans[1]] / 2, size[spans[2]] / 2
        cut = min(w, h) * 0.4 if cut is None else cut
        shape = cut_rect(w, h, cut)
        mid = (x, y, z)

        def put(p, t):
            out = [0, 0, 0]
            out[spans[0]] = mid[spans[0]] + p[0]
            out[spans[1]] = mid[spans[1]] + p[1]
            out[spans[2]] = mid[spans[2]] + t
            return tuple(out)

        self.loft([[put(p, -d) for p in shape], [put(p, d) for p in shape]], key, ends)

    def prism(self, shape, low, high, key, axis="y", ends=(None, None)):
        """A flat shape that bulges everywhere, given thickness along an axis.
        For y the shape is (x, z), for z it is (x, y), for x it is (y, z)."""

        def put(p, t):
            return {"y": (p[0], t, p[1]), "z": (p[0], p[1], t), "x": (t, p[0], p[1])}[axis]

        self.loft([[put(p, low) for p in shape], [put(p, high) for p in shape]], key, ends)

    def tube(self, path, radius, sides, key, ends=(None, None), phase=0.0):
        """A pipe along places. `radius` is one, or one for each place; a
        radius of 0 is a point."""
        radii = radius if isinstance(radius, (list, tuple)) else [radius] * len(path)
        rings = []
        across = None
        for k, p in enumerate(path):
            a, b = path[max(k - 1, 0)], path[min(k + 1, len(path) - 1)]
            along = unit(tuple(b[n] - a[n] for n in range(3)))
            if across is None:
                across = (0.0, 1.0, 0.0) if abs(along[1]) < 0.8 else (1.0, 0.0, 0.0)
            dot = sum(across[n] * along[n] for n in range(3))
            across = unit(tuple(across[n] - along[n] * dot for n in range(3)))
            up = cross(along, across)
            if radii[k] == 0:
                rings.append([p])
                continue
            ring = []
            for side in range(sides):
                angle = phase + TAU * side / sides
                c, s = math.cos(angle) * radii[k], math.sin(angle) * radii[k]
                ring.append(tuple(p[n] + across[n] * c + up[n] * s for n in range(3)))
            rings.append(ring)
        self.loft(rings, key, ends)

    def gem(self, center, size, key):
        """Eight faces round a middle: an eye, a lamp, a pebble."""
        x, y, z = center
        a, b, c = size if isinstance(size, tuple) else (size, size, size)
        ring = [(x + a, y, z), (x, y + b, z), (x - a, y, z), (x, y - b, z)]
        self.loft([[(x, y, z - c)], ring, [(x, y, z + c)]], key)

    def ball(self, center, size, key, sides=6, levels=3, phase=0.0):
        """A round thing: rings between two points."""
        a, b, c = size if isinstance(size, tuple) else (size, size, size)
        rings = [(-c, 0, 0)]
        for level in range(1, levels + 1):
            angle = math.pi * level / (levels + 1)
            rings.append((-c * math.cos(angle), a * math.sin(angle), b * math.sin(angle)))
        rings.append((c, 0, 0))
        with self.at(*center):
            self.lathe(rings, sides, key, axis="z", phase=phase)

    def hoop(self, center, radius, thick, sides, key, axis="x", start=0.0, end=1.0):
        """A ring of square bar about an axis, or a part of one."""
        whole = end - start >= 0.999
        count = max(2, round(sides * (end - start)))
        rings = []
        for k in range(count if whole else count + 1):
            angle = TAU * (start + (end - start) * k / count)
            c, s = math.cos(angle), math.sin(angle)
            ring = []
            for r, t in ((radius - thick, -thick), (radius + thick, -thick), (radius + thick, thick), (radius - thick, thick)):
                p = {"x": (t, r * c, r * s), "y": (r * c, t, r * s), "z": (r * c, r * s, t)}[axis]
                ring.append(tuple(center[n] + p[n] for n in range(3)))
            rings.append(ring)
        if whole:
            rings.append(rings[0])
            self.loft(rings, key, (False, False))
        else:
            self.loft(rings, key)

    # Finish.

    def rough(self, amount, seed=0, low=None):
        """Move every corner a little, the same corner the same way: stone and
        coral. Corners under `low` stay."""
        shift = {}

        def moved(p):
            spot = tuple(round(v, 2) for v in p)
            if low is not None and p[2] <= low:
                return p
            if spot not in shift:
                dice = random.Random(f"{self.name}{seed}{spot}")
                shift[spot] = tuple(p[n] + dice.uniform(-amount, amount) for n in range(3))
            return shift[spot]

        self.faces = [(moved(p), moved(q), moved(r), k, n) for p, q, r, k, n in self.faces]

    def mottle(self, light=3, hue=0, keys=None):
        """Give each face a small nudge of its own, for things that grew."""
        out = []
        for p, q, r, k, nudge in self.faces:
            if keys and k not in keys:
                out.append((p, q, r, k, nudge))
                continue
            h, l = nudge or (0, 0)
            h += self.dice.randint(-hue, hue) if hue else 0
            l += self.dice.randint(-light, light)
            out.append((p, q, r, k, (max(-180, min(180, h)), max(-100, min(100, l)))))
        self.faces = out

    def add(self, other):
        """All of another solid, placed as this one is placing."""
        for p, q, r, k, n in other.faces:
            self.faces.append(tuple(placed(self.placing, v) for v in (p, q, r)) + (k, n))

    def built(self):
        """The corners, each once, and the triangles that have an area."""
        corners, index, triangles = [], {}, []
        self.kept = []
        for at, (p, q, r, k, n) in enumerate(self.faces):
            ids = []
            for v in (p, q, r):
                spot = tuple(num(c) for c in v)
                if spot not in index:
                    index[spot] = len(corners)
                    corners.append(spot)
                ids.append(index[spot])
            if len(set(ids)) < 3:
                continue
            a, b, c = (tuple(float(t) for t in corners[i]) for i in ids)
            area = cross(tuple(b[m] - a[m] for m in range(3)), tuple(c[m] - a[m] for m in range(3)))
            if sum(t * t for t in area) < 1e-6:
                continue
            triangles.append((*ids, k, n))
            self.kept.append(at)
        used = sorted({i for t in triangles for i in t[:3]})
        again = {old: new for new, old in enumerate(used)}
        corners = [corners[i] for i in used]
        triangles = [(again[a], again[b], again[c], k, n) for a, b, c, k, n in triangles]
        if len(corners) > MAX_CORNERS or len(triangles) > MAX_TRIANGLES:
            raise SystemExit(f"{self.name}: {len(corners)} corners and {len(triangles)} triangles, over the engine's most")
        return corners, triangles

    def bounds(self):
        points = [v for face in self.faces for v in face[:3]]
        return [min(p[n] for p in points) for n in range(3)], [max(p[n] for p in points) for n in range(3)]

    def text(self, file):
        corners, triangles = self.built()
        lines = [f"# {self.note}", f"solid {self.name}"]
        lines += [f"corner c{i} {x} {y} {z}" for i, (x, y, z) in enumerate(corners)]
        for at, (a, b, c, key, nudge) in zip(self.kept, triangles):
            line = f"triangle c{a} c{b} c{c} {key.rstrip('*')}"
            if nudge and nudge != (0, 0):
                line += f" nudge {nudge[0]} {nudge[1]}"
            if key.endswith("*"):
                line += " shine"
            elif gloss := gloss_of(file, *(self.was[at] if self.was else (self.name, key, nudge))):
                line += f" {gloss}"
            lines.append(line)
        return "\n".join(lines) + "\n"


def unit(v):
    length = math.sqrt(sum(c * c for c in v)) or 1.0
    return tuple(c / length for c in v)


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def cut_rect(w, h, cut):
    """The eight corners of a rectangle of half sizes with its corners cut."""
    return [(w, -h + cut), (w, h - cut), (w - cut, h), (-w + cut, h), (-w, h - cut), (-w, -h + cut), (-w + cut, -h), (w - cut, -h)]


def section(x, shape, dy=0.0, dz=0.0):
    """A shape of (y, z) stood across +x at `x`: a ring for a hull's loft."""
    return [(x, y + dy, z + dz) for y, z in shape]


ASSETS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
SRC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src")


def write(file, title, script, solids):
    """Write solids as a mesh file of the assets folder."""
    names = [solid.name for solid in solids]
    twice = {name for name in names if names.count(name) > 1}
    if twice:
        raise SystemExit(f"{file}: named twice: {sorted(twice)}")
    head = f"# {title}, written by `python scripts/{script}`.\n# Change that script, not this file.\n\n"
    path = os.path.join(ASSETS, file)
    with open(path, "w", newline="\n") as out:
        out.write(head + "\n".join(solid.text(file) for solid in solids))
    faces = sum(len(solid.built()[1]) for solid in solids)
    print(f"assets/{file}: {len(solids)} solids, {faces} triangles")
