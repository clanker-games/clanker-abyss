"""Writes assets/models.mesh: every low-poly solid of the game but the seabed.

Run it from the game's folder: `python scripts/models.py`. Each solid faces +x
with its origin where it turns, z up, as the engine's scenes have it. A solid
is a few shapes: a lathe (rings of corners along an axis, joined by faces), a
gem (eight faces round a middle) and flat triangles for fins, which show from
both sides. Keys are the palette's, and a nudge gives a material another hue.
"""

import math
import os

OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "models.mesh")


def num(v):
    text = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if text in ("-0", "") else text


class Solid:
    def __init__(self, name, note):
        self.name = name
        self.note = note
        self.corners = []
        self.triangles = []

    def corner(self, x, y, z):
        self.corners.append((x, y, z))
        return len(self.corners) - 1

    def tri(self, a, b, c, key, nudge=None):
        self.triangles.append((a, b, c, key, nudge))

    def flat(self, p, q, r, key, nudge=None):
        """A triangle of three places, one face thick."""
        self.tri(self.corner(*p), self.corner(*q), self.corner(*r), key, nudge)

    def lathe(self, rings, sides, key, axis="x", at=(0, 0, 0), phase=0.0):
        """Rings along an axis, each (t, ra, rb) or (t, ra, rb, da, db): how far
        along, its two radii, and how far its middle is off the axis. A ring of
        no radius is a point. `key` is a key, or a function of the span between
        two rings and the side, which gives a key or a key and a nudge."""

        def place(t, a, b):
            if axis == "x":
                return (at[0] + t, at[1] + a, at[2] + b)
            return (at[0] + a, at[1] + b, at[2] + t)

        made = []
        for ring in rings:
            t, ra, rb = ring[0], ring[1], ring[2]
            da, db = (ring[3], ring[4]) if len(ring) > 3 else (0.0, 0.0)
            if ra == 0 and rb == 0:
                made.append([self.corner(*place(t, da, db))])
                continue
            ids = []
            for side in range(sides):
                angle = phase + math.tau * side / sides
                ids.append(
                    self.corner(*place(t, da + ra * math.cos(angle), db + rb * math.sin(angle)))
                )
            made.append(ids)
        for span in range(len(made) - 1):
            near, far = made[span], made[span + 1]
            for side in range(sides):
                picked = key(span, side) if callable(key) else key
                k, nudge = picked if isinstance(picked, tuple) else (picked, None)
                after = (side + 1) % sides
                if len(near) == 1 and len(far) == 1:
                    continue
                if len(near) == 1:
                    self.tri(near[0], far[side], far[after], k, nudge)
                elif len(far) == 1:
                    self.tri(near[side], near[after], far[0], k, nudge)
                else:
                    self.tri(near[side], near[after], far[after], k, nudge)
                    self.tri(near[side], far[after], far[side], k, nudge)

    def gem(self, at, rx, ry, rz, key, nudge=None):
        """Eight faces round a middle: an eye, a lamp, a cockpit."""
        x, y, z = at
        east, west = self.corner(x + rx, y, z), self.corner(x - rx, y, z)
        south, north = self.corner(x, y + ry, z), self.corner(x, y - ry, z)
        top, bottom = self.corner(x, y, z + rz), self.corner(x, y, z - rz)
        for a in (east, west):
            for b in (south, north):
                for c in (top, bottom):
                    self.tri(a, b, c, key, nudge)

    def text(self):
        lines = [f"# {self.note}", f"solid {self.name}"]
        for index, (x, y, z) in enumerate(self.corners):
            lines.append(f"corner c{index} {num(x)} {num(y)} {num(z)}")
        for a, b, c, key, nudge in self.triangles:
            line = f"triangle c{a} c{b} c{c} {key}"
            if nudge:
                line += f" nudge {nudge[0]} {nudge[1]}"
            lines.append(line)
        return "\n".join(lines) + "\n"


def both(solid, p, q, r, key, nudge=None):
    """A flat triangle and its mirror across the solid's middle."""
    solid.flat(p, q, r, key, nudge)
    flip = lambda v: (v[0], -v[1], v[2])
    solid.flat(flip(p), flip(q), flip(r), key, nudge)


def sub():
    s = Solid("sub", "The player's sub: a hull of six sides, a glass cockpit, two pods, fins and lamps.")

    def hull(span, side):
        if span == 4:
            return "M"
        if side in (3, 4, 5) and span in (1, 2, 3):
            return "q"
        return "r"

    s.lathe(
        [(17, 0, 0), (12, 3.6, 3.4), (5, 6.5, 6.0), (-6, 6.2, 5.8), (-13, 3.4, 3.4), (-16, 1.6, 1.6), (-16.6, 0, 0)],
        6,
        hull,
    )
    s.gem((7.5, 0, 5.0), 5.5, 3.4, 3.2, "6")
    s.flat((-2, 0, 5.4), (-9, 0, 5.4), (-8.5, 0, 11), "q")
    for side in (-1, 1):
        s.lathe(
            [(2.5, 0, 0), (0, 2.2, 2.2), (-9, 2.2, 2.2), (-11, 1.2, 1.2), (-11.4, 0, 0)],
            5,
            lambda span, _side: "N" if span == 0 else "M",
            at=(-1, side * 9.0, -1.0),
        )
        s.lathe([(9, 0, 0), (8, 1.3, 1.3), (-2, 1.3, 1.3), (-2.6, 0, 0)], 4, "K", at=(0, side * 3.4, -5.6))
        s.gem((13.2, side * 2.6, -1.4), 1.2, 1.1, 1.1, "7")
    both(s, (-1, 5.6, -0.6), (-9, 5.6, -0.6), (-5, 8.2, -1.0), "q")
    both(s, (-12, 2.5, 0), (-17, 2.0, 0), (-18, 7.5, 0), "q")
    s.flat((-12, 0, 2.5), (-17, 0, 2.0), (-18, 0, 7.0), "q")
    s.flat((-12, 0, -2.5), (-17, 0, -2.0), (-18, 0, -6.0), "q")
    return s


def prop():
    s = Solid("sub_prop", "The sub's propeller, three blades that the game spins about x.")
    for blade in range(3):
        angle = math.tau * blade / 3
        a, b = angle - 0.3, angle + 0.3
        s.flat(
            (0, 0, 0),
            (0.9, 5.2 * math.cos(a), 5.2 * math.sin(a)),
            (-0.9, 5.2 * math.cos(b), 5.2 * math.sin(b)),
            "N",
        )
    return s


def torpedo():
    s = Solid("torpedo", "A torpedo: four sides, a red nose and two fins.")
    s.lathe(
        [(6, 0, 0), (3.5, 1.4, 1.4), (-4, 1.4, 1.4), (-5.5, 0.7, 0.7), (-6, 0, 0)],
        4,
        lambda span, _side: "w" if span == 0 else "N",
        phase=math.pi / 4,
    )
    s.flat((-3, 0, 0), (-6.5, 2.8, 0), (-6.5, -2.8, 0), "M")
    s.flat((-3, 0, 0), (-6.5, 0, 2.8), (-6.5, 0, -2.8), "M")
    return s


def tail(name, note, back, high, notch, key, nudge):
    s = Solid(name, note)
    s.flat((0, 0, 0), (-back, 0, high), (-notch, 0, 0), key, nudge)
    s.flat((0, 0, 0), (-notch, 0, 0), (-back, 0, -high), key, nudge)
    return s


RED = (72, 0)
BLUE = (-88, 2)


def snapper():
    s = Solid("snapper", "A snapper of the shallows: a body of four sides, a fin, teeth and bright eyes.")
    s.lathe(
        [(8, 0, 0), (4.5, 1.6, 2.6), (0, 2.2, 3.6), (-5, 1.2, 2.0), (-8, 0.4, 0.8), (-8.5, 0, 0)],
        4,
        lambda _span, side: ("4", RED) if side >= 2 else ("3", RED),
    )
    s.flat((2, 0, 3.3), (-4, 0, 2.1), (-3.5, 0, 6.2), "2", RED)
    both(s, (7.6, 0.5, 0), (5, 1.4, -0.6), (6.2, 1.0, -2.4), "8")
    for side in (-1, 1):
        s.gem((5.2, side * 1.5, 1.2), 0.8, 0.6, 0.8, "7")
    return s


def lancer():
    s = Solid("lancer", "A lancer of the slope: long, with a bone lance, swept fins and a tall back fin.")

    def skin(span, side):
        if span < 2:
            return "8"
        return ("4", BLUE) if side >= 2 else ("3", BLUE)

    s.lathe(
        [(26, 0, 0), (12, 0.7, 0.7), (8, 1.8, 2.4), (0, 2.6, 3.6), (-10, 1.8, 2.6), (-17, 0.5, 1.0), (-18, 0, 0)],
        4,
        skin,
    )
    both(s, (2, 2.4, 0), (-6, 2.1, 0), (-9, 9.5, -1.2), "2", BLUE)
    s.flat((0, 0, 3.4), (-8, 0, 2.7), (-10, 0, 8.5), "2", BLUE)
    for side in (-1, 1):
        s.gem((7.4, side * 1.7, 0.9), 0.9, 0.6, 0.9, "7")
    return s


def maw():
    s = Solid("maw", "A maw of the trench: a mouth of teeth, a lure, small bright eyes and wide fins.")

    def skin(span, side):
        if span == 0:
            return "9"
        return "2" if side in (3, 4, 5) else "3"

    rim = (20, 9.0, 7.0)
    s.lathe(
        [(11, 0, 0), rim, (10, 12, 10), (-6, 10, 8.5), (-20, 5, 5), (-30, 1.5, 2.5), (-31, 0, 0)],
        6,
        skin,
    )
    points = [
        (rim[0], rim[1] * math.cos(math.tau * k / 6), rim[2] * math.sin(math.tau * k / 6))
        for k in range(6)
    ]
    for k in range(6):
        p, q = points[k], points[(k + 1) % 6]
        for start in (0.0, 0.5):
            a = tuple(p[n] + (q[n] - p[n]) * start for n in range(3))
            b = tuple(p[n] + (q[n] - p[n]) * (start + 0.5) for n in range(3))
            mid = tuple((a[n] + b[n]) / 2 for n in range(3))
            tip = (mid[0] + 1.5, mid[1] * 0.55, mid[2] * 0.55)
            s.flat(a, b, tip, "8")
    for side in (-1, 1):
        s.gem((14, side * 10.2, 5.2), 1.6, 1.2, 1.6, "6")
    s.flat((6, 0, 9.4), (9, 0, 9.4), (19, 0, 17), "2")
    s.gem((19.6, 0, 17.2), 2.2, 2.2, 2.2, "7")
    both(s, (2, 10, -2), (-10, 9, -2), (-13, 21, -6), "2")
    for x in (4, -4, -12):
        s.flat((x, 0, 9.2), (x - 6, 0, 8.4), (x - 5, 0, 13.5), "2")
    return s


def rock(name, note, rings, sides, key, seed):
    s = Solid(name, note)

    def shade(span, side):
        light = ((span * 7 + side * 13 + seed) % 5 - 2) * 3
        return (key, (0, light))

    s.lathe(rings, sides, shade, axis="z", phase=seed * 0.37)
    return s


def kelp():
    s = Solid("kelp", "A stalk of kelp: two ribbons that cross, one face thick.")
    levels = [(0, 2.4, 0.0), (12, 3.2, 2.2), (24, 3.2, -2.2), (36, 2.6, 1.6)]
    tip = (48, 0.6)
    for plane in range(2):
        def at(off, z):
            return (off, 0, z) if plane == 0 else (0, off, z)

        for level in range(len(levels)):
            z, half, off = levels[level]
            key = "h" if (level + plane) % 2 == 0 else "g"
            if level + 1 < len(levels):
                nz, nhalf, noff = levels[level + 1]
                s.flat(at(off - half, z), at(off + half, z), at(noff + nhalf, nz), key)
                s.flat(at(off - half, z), at(noff + nhalf, nz), at(noff - nhalf, nz), key)
            else:
                s.flat(at(off - half, z), at(off + half, z), at(tip[1], tip[0]), key)
    return s


def coral_fan(name, note, nudge):
    s = Solid(name, note)
    for plane, reach in ((0, 13.0), (1, 8.0)):
        def at(off, z):
            return (off, 0, z) if plane == 0 else (0, off, z)

        angles = [math.radians(a) for a in (25, 55, 90, 125, 155)]
        for k in range(len(angles) - 1):
            a, b = angles[k], angles[k + 1]
            far = reach * (1.0 if k % 2 == 0 else 0.82)
            s.flat(
                at(0, 0),
                at(far * math.cos(a), far * math.sin(a)),
                at(far * math.cos(b), far * math.sin(b)),
                "w" if (k + plane) % 2 == 0 else "v",
                nudge,
            )
    return s


def coral_tube():
    s = Solid("coral_tube", "Three tubes of coral, each of five sides with a dark mouth.")
    nudge = (-62, 0)
    for x, y, high, wide in ((0, 0, 13, 2.6), (4.5, 2.0, 8, 2.2), (-3.0, 3.6, 10, 2.0)):
        s.lathe(
            [(-1, 0, 0), (0, wide * 0.75, wide * 0.75), (high, wide, wide), (high - 2.5, 0, 0)],
            5,
            lambda span, _side: ("u", nudge) if span == 2 else ("w", nudge),
            axis="z",
            at=(x, y, 0),
        )
    return s


def coral_brain():
    s = Solid("coral_brain", "A dome of coral, six sides.")
    s.lathe(
        [(-1, 0, 0), (0, 8, 7), (3.5, 7, 6), (6, 4, 3.5), (7.2, 0, 0)],
        6,
        lambda span, side: ("w" if (span + side) % 2 == 0 else "v", (38, 4)),
        axis="z",
    )
    return s


def glow_weed():
    s = Solid("glow_weed", "Bright blades of the trench, one face thick.")
    for blade in range(5):
        angle = math.tau * blade / 5 + 0.3
        lean = 3.5 + blade % 2 * 2.0
        high = 10 + (blade * 7) % 6
        c, n = math.cos(angle), math.sin(angle)
        s.flat(
            (c * 0.6 - n * 0.9, n * 0.6 + c * 0.9, 0),
            (c * 0.6 + n * 0.9, n * 0.6 - c * 0.9, 0),
            (c * lean, n * lean, high),
            "6" if blade % 2 == 0 else "5",
        )
    return s


def shard(name, note, key, other, nudge):
    s = Solid(name, note)
    s.lathe(
        [(-1, 0, 0), (0, 1.8, 1.8), (6, 2.4, 2.4), (10.5, 0, 0)],
        4,
        lambda span, side: (key if (span + side) % 2 == 0 else other, nudge),
        axis="z",
    )
    return s


def dome():
    s = Solid("dock_dome", "The dock's dome of glass, eight sides.")
    s.lathe(
        [(-0.5, 0, 0), (0, 18, 18), (7, 16.5, 16.5), (13, 11, 11), (16, 0, 0)],
        8,
        lambda span, side: "7" if span == 3 else ("6" if (span + side) % 2 == 0 else "5"),
        axis="z",
    )
    return s


def minnow():
    s = Solid("minnow", "A small fish of a school, one face thick.")
    s.flat((3, 0, 0), (-1, 0, 1.5), (-1, 0, -1.5), "O")
    s.flat((-1, 0, 0), (-3.2, 0, 1.5), (-3.2, 0, -1.5), "N")
    return s


def simple_gem(name, note, key):
    s = Solid(name, note)
    s.gem((0, 0, 0), 1, 1, 1, key)
    return s


SOLIDS = [
    sub(),
    prop(),
    torpedo(),
    snapper(),
    tail("snapper_tail", "A snapper's tail, which the game wags.", 5, 4, 3.4, "2", RED),
    lancer(),
    tail("lancer_tail", "A lancer's tail.", 8, 7.5, 3.5, "2", BLUE),
    maw(),
    tail("maw_tail", "A maw's tail.", 13, 11, 5.5, "2", None),
    rock(
        "rock_a",
        "A rock of six sides.",
        [(-2, 0, 0), (0, 12, 10), (5, 10, 9, 1, -1), (10, 6, 5, 2, 0), (13, 0, 0, 2, 1)],
        6,
        "M",
        1,
    ),
    rock(
        "rock_b",
        "A low slab of rock, five sides.",
        [(-2, 0, 0), (0, 14, 9), (4, 12, 8, -1, 1), (7, 6, 4, -2, 0), (8.5, 0, 0, -2, 1)],
        5,
        "M",
        4,
    ),
    rock(
        "boulder",
        "A tall dark stone of the deep.",
        [(-2, 0, 0), (0, 9, 9), (12, 8, 7, 1, 1), (24, 5, 5, -1, 2), (32, 0, 0, 0, 3)],
        6,
        "L",
        2,
    ),
    kelp(),
    coral_fan("coral_fan", "A fan of pink coral: two fans that cross, one face thick.", None),
    coral_fan("coral_fan_o", "The same fan in orange.", (32, 2)),
    coral_tube(),
    coral_brain(),
    glow_weed(),
    rock(
        "ore_base",
        "The stone an ore's shards stand in.",
        [(-2, 0, 0), (0, 9, 8), (4, 7, 6, 0.5, 0), (6.5, 0, 0, 1, 0.5)],
        6,
        "L",
        3,
    ),
    shard("shard_copper", "A shard of copper ore.", "r", "q", (-16, 0)),
    shard("shard_cobalt", "A shard of cobalt ore.", "6", "5", (46, -6)),
    shard("shard_lumen", "A shard of lumen, the trench's ore.", "7", "6", None),
    dome(),
    minnow(),
    simple_gem("blast", "A torpedo's blast, which the game grows.", "t"),
    simple_gem("blast_core", "The middle of a blast.", "8"),
    simple_gem("bubble", "A bubble.", "7"),
]


def main():
    head = (
        "# Abyss Miner's solids but the seabed, written by `python scripts/models.py`.\n"
        "# Change that script, not this file.\n\n"
    )
    with open(OUT, "w", newline="\n") as out:
        out.write(head + "\n".join(solid.text() for solid in SOLIDS))
    faces = sum(len(solid.triangles) for solid in SOLIDS)
    print(f"{os.path.normpath(OUT)}: {len(SOLIDS)} solids, {faces} triangles")


if __name__ == "__main__":
    main()
