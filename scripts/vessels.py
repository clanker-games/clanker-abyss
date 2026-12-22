"""Writes assets/vessels.mesh: the outsides of the crafts and the bases.

Run it from the game's folder: `python scripts/vessels.py`. Each solid faces +x
with its origin where the craft's frame has its own, z up. A craft's outside is
three solids laid over each other: what is never painted, `NAME`, what takes
the paint, `NAME_paint_COLOR`, and what takes the trim, `NAME_trim_COLOR`, one
of each for every paint of `src/craft/look.rs`, since a solid's colors are the
file's. The sizes are the plan's in `src/craft/grampus.rs`: keep them.
"""

import math
import os

OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "vessels.mesh")

# The corners a solid may have.
MOST = 256

# Each paint: the palette's key, and a nudge of hue and light or None.
PAINTS = {
    "yellow": ("r", None),
    "white": ("8", None),
    "coral": ("w", None),
    "green": ("h", None),
    "violet": ("3", None),
    "teal": ("5", None),
    "slate": ("M", None),
}


def num(v):
    text = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if text in ("-0", "") else text


class Solid:
    """One solid. Its faces name a part: `paint`, `trim`, or a palette's key."""

    def __init__(self):
        self.faces = []

    def tri(self, a, b, c, part):
        self.faces.append(((a, b, c), part))

    def quad(self, a, b, c, d, part):
        self.tri(a, b, c, part)
        self.tri(a, c, d, part)

    def lathe(self, rings, sides, part, at=(0, 0, 0), phase=0.0, axis="x"):
        """Rings along an axis, each (t, ra, rb): how far along, and its two
        radii. A ring of no radius is a point. `part` is a part, or a function
        of the span between two rings and the side."""

        def place(t, a, b):
            if axis == "x":
                return (at[0] + t, at[1] + a, at[2] + b)
            return (at[0] + a, at[1] + b, at[2] + t)

        made = []
        for t, ra, rb in rings:
            made.append(
                [
                    place(
                        t,
                        ra * math.cos(phase + math.tau * side / sides),
                        rb * math.sin(phase + math.tau * side / sides),
                    )
                    for side in range(sides)
                ]
            )
        for span in range(len(rings) - 1):
            near, far = made[span], made[span + 1]
            for side in range(sides):
                after = (side + 1) % sides
                key = part(span, side) if callable(part) else part
                if key is None:
                    continue
                if rings[span][1] > 0:
                    self.tri(near[side], near[after], far[after], key)
                if rings[span + 1][1] > 0:
                    self.tri(near[side], far[after], far[side], key)

    def box(self, low, high, part, top=None):
        x0, y0, z0 = low
        x1, y1, z1 = high
        self.wedge([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, part, top)

    def wedge(self, outline, z0, z1, part, top=None, shrink=1.0, back=0.0):
        """An upright prism over an outline, its top scaled about the
        outline's middle and moved back."""
        mx = sum(p[0] for p in outline) / len(outline)
        my = sum(p[1] for p in outline) / len(outline)
        up = [
            (mx + (x - mx) * shrink - back, my + (y - my) * shrink, z1) for x, y in outline
        ]
        down = [(x, y, z0) for x, y in outline]
        count = len(outline)
        for i in range(count):
            j = (i + 1) % count
            self.quad(down[i], down[j], up[j], up[i], part)
        for i in range(1, count - 1):
            self.tri(up[0], up[i], up[i + 1], top or part)
            self.tri(down[0], down[i], down[i + 1], part)

    def gem(self, at, rx, ry, rz, part):
        x, y, z = at
        for a in ((x + rx, y, z), (x - rx, y, z)):
            for b in ((x, y + ry, z), (x, y - ry, z)):
                for c in ((x, y, z + rz), (x, y, z - rz)):
                    self.tri(a, b, c, part)

    def fin(self, points, thick, part):
        """A flat plate through four places in order, `thick` across y or z by
        whichever it is flat in, as a slab of six sides."""
        flat_y = max(p[1] for p in points) - min(p[1] for p in points) < 0.01
        off = (0, thick / 2, 0) if flat_y else (0, 0, thick / 2)
        one = [tuple(p[i] + off[i] for i in range(3)) for p in points]
        two = [tuple(p[i] - off[i] for i in range(3)) for p in points]
        self.quad(*one, part)
        self.quad(*two, part)
        for i in range(4):
            j = (i + 1) % 4
            self.quad(one[i], one[j], two[j], two[i], part)

    def text(self, name, note, wanted, key=None, nudge=None):
        """The faces whose part `wanted` keeps, as a solid of the file; more
        than one, `NAME_2` and on, where it has more corners than one holds."""
        places, corners, triangles, done = {}, [], [], []

        def close():
            lines = [f"# {note}", f"solid {name}" + (f"_{len(done) + 1}" if done else "")]
            lines += [f"corner c{i} {x} {y} {z}" for i, (x, y, z) in enumerate(corners)]
            done.append("\n".join(lines + triangles) + "\n")

        for face, part in self.faces:
            if not wanted(part):
                continue
            if len(corners) > MOST - 3:
                close()
                places, corners, triangles = {}, [], []
            ids = []
            for corner in face:
                shown = tuple(num(v) for v in corner)
                if shown not in places:
                    places[shown] = len(corners)
                    corners.append(shown)
                ids.append(places[shown])
            if len(set(ids)) < 3:
                continue
            line = "triangle " + " ".join(f"c{i}" for i in ids) + f" {key or part}"
            if key and nudge:
                line += f" nudge {nudge[0]} {nudge[1]}"
            triangles.append(line)
        close()
        return "\n".join(done)


def painted(name, note, solid):
    """A craft's three kinds of solid."""
    out = [solid.text(name, note, lambda part: part not in ("paint", "trim"))]
    for coat in ("paint", "trim"):
        for paint, (key, nudge) in PAINTS.items():
            out.append(
                solid.text(
                    f"{name}_{coat}_{paint}",
                    f"The {name}'s {coat}, {paint}.",
                    lambda part, coat=coat: part == coat,
                    key,
                    nudge,
                )
            )
    return out


GRAMPUS_RINGS = [
    (180, 0, 0),
    (175, 11, 10),
    (164, 22, 20),
    (150, 30, 28),
    (126, 35, 34),
    (96, 36, 36),
    (20, 36, 36),
    (-60, 36, 36),
    (-110, 35, 35),
    (-142, 30, 30),
    (-164, 18, 18),
    (-176, 9, 9),
    (-178, 0, 0),
]


def grampus():
    s = Solid()
    sides = 12

    def skin(span, side):
        # Sides run from +y round by the top, +z at a quarter of them.
        if span <= 2 and side in (0, 1, 2, 3, 4, 5):
            return "6"
        if span >= 10:
            return "L"
        if side in (0, 5):
            return "trim"
        if side in (6, 11):
            return "N"
        if side in (7, 8, 9, 10):
            return "L"
        return "paint"

    s.lathe(GRAMPUS_RINGS, sides, skin)
    # Ribs round the hull, where the plates meet.
    for x in (110, 56, 2, -52, -100):
        s.lathe([(1.5, 36.2, 36.2), (1.0, 37.2, 37.2), (-1.0, 37.2, 37.2), (-1.5, 36.2, 36.2)], sides, "M", at=(x, 0, 0))
    # Frames over the bow's glass.
    for side in range(0, 7):
        angle = math.tau * side / sides
        for (x0, a0, b0), (x1, a1, b1) in zip(GRAMPUS_RINGS[1:4], GRAMPUS_RINGS[2:4]):
            c, t = math.cos(angle), math.sin(angle)
            p = (x0, a0 * c * 1.02, b0 * t * 1.02)
            q = (x1, a1 * c * 1.02, b1 * t * 1.02)
            wide = (0.0, -t * 0.9, c * 0.9)
            s.quad(
                tuple(p[i] - wide[i] for i in range(3)),
                tuple(p[i] + wide[i] for i in range(3)),
                tuple(q[i] + wide[i] for i in range(3)),
                tuple(q[i] - wide[i] for i in range(3)),
                "M",
            )
    s.lathe([(1.4, 30.4, 28.4), (1.4, 31.4, 29.4), (-1.6, 32.0, 30.0), (-1.6, 30.6, 28.6)], sides, "M", at=(150, 0, 0))
    # Side windows, each a pane a little proud of the plates.
    for x0, x1, y, z0, z1 in (
        (80, 96, -1, 10, 18),
        (80, 104, 1, 10, 18),
        (20, 34, -1, 10, 18),
        (12, 32, 1, 12, 19),
        (96, 108, 1, -17, -8),
        (-6, 24, -1, -16, -8),
        (-6, 24, 1, -16, -8),
        (-72, -56, -1, -16, -9),
    ):
        # The hull's plate at that height leans; set the pane by its own radius.
        near = math.sqrt(max(36.0**2 - min(abs(z0), abs(z1)) ** 2, 0)) * 0.985
        far = math.sqrt(max(36.0**2 - max(abs(z0), abs(z1)) ** 2, 0)) * 0.985
        low, high = (near, far) if z0 >= 0 else (far, near)
        for grow, part, out in ((1.2, "K", 0.6), (0.0, "7", 1.0)):
            s.quad(
                (x0 - grow, y * (low + out), z0 - grow),
                (x1 + grow, y * (low + out), z0 - grow),
                (x1 + grow, y * (high + out), z1 + grow),
                (x0 - grow, y * (high + out), z1 + grow),
                part,
            )
    # The sail, with its planes, a mast and a lamp.
    sail = [(74, 0), (62, 8), (28, 8), (16, 0), (28, -8), (62, -8)]
    s.wedge(sail, 32, 54, "paint", "trim", shrink=0.8, back=4)
    s.fin([(56, 6, 46), (40, 6, 46), (36, 27, 46), (46, 27, 46)], 1.6, "trim")
    s.fin([(56, -6, 46), (40, -6, 46), (36, -27, 46), (46, -27, 46)], 1.6, "trim")
    s.box((38, -1, 52), (40, 1, 72), "M")
    s.box((30, -0.8, 52), (31.6, 0.8, 63), "M")
    s.gem((39, 0, 73.5), 1.8, 1.8, 1.8, "7")
    # Two nacelles on the stern, each on a stub.
    for side in (-1, 1):
        s.lathe(
            [(34, 0, 0), (30, 7, 7), (16, 10, 10), (-26, 10, 10), (-36, 7, 7), (-37, 0, 0)],
            8,
            lambda span, _side: ("N", "paint", "trim", "paint", "K")[span],
            at=(-128, side * 45, -4),
            phase=math.pi / 8,
        )
        s.fin([(-108, side * 30, -4), (-150, side * 26, -4), (-144, side * 38, -4), (-116, side * 38, -4)], 5, "L")
    # The stern's cross of fins.
    s.fin([(-134, 0, 26), (-160, 0, 14), (-176, 0, 46), (-160, 0, 46)], 2.4, "trim")
    s.fin([(-134, 0, -26), (-160, 0, -14), (-174, 0, -40), (-160, 0, -40)], 2.4, "trim")
    # Bow planes, and lamps under the chin.
    for side in (-1, 1):
        s.fin([(122, side * 33, -8), (100, side * 33, -8), (98, side * 52, -10), (108, side * 52, -10)], 2.2, "trim")
        s.box((140, side * 16 - 4, -31), (150, side * 16 + 4, -24), "K")
        s.gem((151, side * 16, -27.5), 1.6, 3.2, 2.6, "7")
    # The keel: the bay's doors, and the dive hatch's ring.
    s.box((-18, -17, -37.4), (46, 17, -34), "K")
    for x in (-19, 46):
        s.box((x - 1, -18, -38), (x + 1, 18, -34), "trim")
    s.lathe([(1.6, 9, 9), (1.6, 11, 11), (-2.4, 11, 11), (-2.4, 0, 0)], 8, "trim", at=(84, 0, -35), axis="z")
    s.lathe([(0, 8, 8), (-2.8, 8, 8), (-2.8, 0, 0)], 8, "7", at=(84, 0, -35), axis="z")
    return s


def screw(blades, reach, chord, hub):
    """A propeller that the game spins about x."""
    s = Solid()
    s.lathe([(hub, 0, 0), (0, hub, hub), (-hub, hub * 0.7, hub * 0.7), (-hub, 0, 0)], 6, "K")
    for blade in range(blades):
        angle = math.tau * blade / blades
        a, b = angle - chord, angle + chord
        near = hub * 0.6
        p = [
            (0.12 * reach, near * math.cos(a), near * math.sin(a)),
            (0.12 * reach, reach * math.cos(a), reach * math.sin(a)),
            (-0.12 * reach, reach * math.cos(b), reach * math.sin(b)),
            (-0.12 * reach, near * math.cos(b), near * math.sin(b)),
        ]
        s.quad(*p, "O")
    return s


def pike():
    """The small sub, the size and shape the game began with: 34 long."""
    s = Solid()
    rings = [(17, 0, 0), (14.6, 2.6, 2.4), (10, 5.2, 4.8), (3, 6.8, 6.3), (-6, 6.4, 6.0), (-12, 4.0, 4.0), (-16, 1.8, 1.8), (-16.6, 0, 0)]

    def hull(span, side):
        if span >= 5:
            return "L"
        if side in (4, 7):
            return "N"
        if side in (5, 6):
            return "L"
        if side in (0, 3):
            return "trim"
        return "paint"

    s.lathe(rings, 8, hull)
    # The canopy: glass on a frame.
    s.lathe(
        [(7.4, 0, 0), (5.6, 2.6, 2.0), (0.5, 3.6, 3.4), (-4.5, 3.0, 2.4), (-7.0, 0, 0)],
        8,
        lambda span, side: "K" if span == 3 or side in (4, 5, 6, 7) else "6",
        at=(5.0, 0, 5.0),
    )
    s.lathe([(0.5, 3.75, 3.55), (-0.5, 3.75, 3.55)], 8, "K", at=(5.4, 0, 5.0))
    s.fin([(-4, 0, 5.6), (-11, 0, 4.0), (-13, 0, 11), (-9.5, 0, 11)], 0.7, "trim")
    for side in (-1, 1):
        s.lathe(
            [(3.4, 0, 0), (1.2, 2.0, 2.0), (-8, 2.3, 2.3), (-10.6, 1.3, 1.3), (-11, 0, 0)],
            6,
            lambda span, _side: ("N", "paint", "L", "K")[span],
            at=(-1, side * 9.4, -1.0),
        )
        s.fin([(0, side * 5.8, -0.8), (-8, side * 5.6, -0.8), (-7, side * 8.4, -1), (-1.5, side * 8.4, -1)], 1.0, "N")
        s.box((-9, side * 3.6 - 0.6, -8.2), (8, side * 3.6 + 0.6, -7.0), "K")
        s.box((4, side * 3.6 - 0.5, -7.2), (5, side * 3.6 + 0.5, -4.4), "K")
        s.box((-6, side * 3.6 - 0.5, -7.2), (-5, side * 3.6 + 0.5, -4.4), "K")
        s.gem((14.6, side * 2.9, -1.8), 1.1, 1.2, 1.2, "7")
    # The cutter under the nose.
    s.lathe([(5, 0, 0), (4, 0.6, 0.6), (0, 1.1, 1.1), (-4, 1.1, 1.1), (-4.4, 0, 0)], 5, lambda span, _s: "7" if span == 0 else "K", at=(11, 0, -4.8))
    return s


def main():
    parts = [
        "# Abyss Miner's crafts and bases from outside, written by\n# `python scripts/vessels.py`. Change the script, not this file.\n"
    ]
    parts += painted("grampus", "The large sub, 360 long, but its paint and trim.", grampus())
    parts += painted("pike", "The small sub, 34 long, but its paint and trim.", pike())
    keep = lambda part: True
    parts.append(screw(5, 9.4, 0.42, 2.6).text("grampus_screw", "A screw of the large sub's, one a nacelle.", keep))
    parts.append(screw(4, 5.4, 0.34, 1.2).text("pike_screw", "The small sub's screw.", keep))
    with open(OUT, "w", encoding="utf-8", newline="\n") as file:
        file.write("\n".join(parts))
    print(f"assets/vessels.mesh: {sum(p.count('triangle c') for p in parts)} triangles, {len(parts) - 1} solids")


if __name__ == "__main__":
    main()
