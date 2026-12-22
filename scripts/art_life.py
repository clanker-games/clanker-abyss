"""The creatures: `assets/life.mesh`. `src/beasts.rs` puts their parts
together and moves them.

One family: a dark back, a flank of the creature's own color and a pale belly,
fins one face thick with a darker root, eyes that catch the light. What hunts
is long, with a mouth that shows; what does not is round. The deeper it lives,
the more of it glows.
"""

import math

from colors import AMBER, BLACK, LAMP, lit
from mesh import Solid, TAU, shifted

EYE = "7"


def flesh(hue, light=0):
    """Dark to light, the four colors of a creature: the flesh ramp turned."""
    return [("1", (hue, light + 4)), ("2", (hue, light)), ("3", (hue, light)), ("4", (hue, light + 2))]


CRIMSON = flesh(78, 0)
AZURE = flesh(-72, -2)
PLUM = flesh(0, 0)
EMBER = flesh(98, 0)
MOSS = flesh(-165, -8)
SAND = [("a", (-8, -14)), ("a", (-6, 0)), ("c", (-6, 0)), ("e", None)]
ABYSS = [("K", (0, -8)), ("K", (10, 0)), ("L", (14, 0)), ("M", (20, 4))]
PALE = ("e", (0, 4))
TOOTH = "8"


def ring(x, wide, high, dz=0.0, low=None):
    """Eight corners round a body: 0 starboard, 2 the back, 4 port, 6 the
    belly. `low` is the belly's own depth."""
    low = high if low is None else low
    a = 0.72
    return [
        (x, wide, dz),
        (x, wide * a, dz + high * a),
        (x, 0, dz + high),
        (x, -wide * a, dz + high * a),
        (x, -wide, dz),
        (x, -wide * a, dz - low * a),
        (x, 0, dz - low),
        (x, wide * a, dz - low * a),
    ]


def skin(colors, belly=PALE, stripes=()):
    """The back dark, the flank the color, the belly pale; a span in `stripes`
    has a darker flank."""

    def key(span, side):
        if side in (1, 2):
            return colors[0] if span in stripes else colors[1]
        if side in (0, 3):
            return colors[1] if span in stripes else colors[2]
        if side in (4, 7):
            return colors[2] if span in stripes else colors[3]
        return belly

    return key


def eyes(s, x, y, z, size, color=EYE, socket=None):
    for side in (-1, 1):
        if socket:
            s.gem((x, side * (y - size * 0.25), z), (size * 1.5, size * 0.6, size * 1.4), socket)
        s.gem((x + size * 0.2, side * y, z + size * 0.1), (size, size * 0.6, size), color)


def fin_fan(s, root_a, root_b, tips, inner, outer):
    """A fin of rays: from a root of two places to a row of tips."""
    count = len(tips)
    for k in range(count - 1):
        a = tuple(root_a[n] + (root_b[n] - root_a[n]) * k / (count - 1) for n in range(3))
        b = tuple(root_a[n] + (root_b[n] - root_a[n]) * (k + 1) / (count - 1) for n in range(3))
        ma = tuple(a[n] + (tips[k][n] - a[n]) * 0.45 for n in range(3))
        mb = tuple(b[n] + (tips[k + 1][n] - b[n]) * 0.45 for n in range(3))
        s.quad(a, b, mb, ma, inner)
        s.quad(ma, mb, tips[k + 1], tips[k], outer)


def tail(name, note, back, high, notch, colors, low=None):
    """A tail fin that the game wags about its origin, where it joins."""
    low = high if low is None else low
    s = Solid(name, note)
    root = back * 0.22
    s.loft([[(1.0, 0.45, 0), (1.0, 0, root), (1.0, -0.45, 0), (1.0, 0, -root)], [(-back * 0.3, 0, 0)]], colors[1])
    for sign, reach in ((1, high), (-1, low)):
        s.quad((0, 0, 0), (-back * 0.35, 0, sign * reach * 0.42), (-back * 0.62, 0, sign * reach * 0.4), (-notch * 0.8, 0, 0), colors[1])
        s.quad((-back * 0.35, 0, sign * reach * 0.42), (-back, 0, sign * reach), (-back * 0.86, 0, sign * reach * 0.55), (-back * 0.62, 0, sign * reach * 0.4), colors[2])
        s.flat((-notch * 0.8, 0, 0), (-back * 0.62, 0, sign * reach * 0.4), (-back * 0.86, 0, sign * reach * 0.42), colors[2])
    return s


def side_fin(name, note, long, wide, colors, sweep=0.5):
    """A fin at a creature's side, for +y: it runs out along +y from its
    origin and the game flaps it about x. Mirror it with a turn."""
    s = Solid(name, note)
    s.quad((long * 0.0, 0, 0), (-wide, 0, 0), (-wide * 0.95 - long * sweep * 0.5, long * 0.55, 0), (-long * sweep * 0.4, long * 0.55, 0), colors[1])
    s.quad((-long * sweep * 0.4, long * 0.55, 0), (-wide * 0.95 - long * sweep * 0.5, long * 0.55, 0), (-wide * 0.6 - long * sweep, long, 0), (-long * sweep, long, 0), colors[2])
    return s


# The snapper: a deep-bodied biter of the shallows, 17 long.


def snapper():
    s = Solid("snapper", "A snapper of the shallows: deep and short, with an underbite.")
    c = CRIMSON
    s.loft(
        [ring(6.8, 0.8, 0.7, 0.9, 0.3), ring(4.6, 1.7, 2.1, 0.7, 1.2), ring(1.5, 2.2, 3.4, 0.4, 2.4), ring(-2.0, 1.8, 3.0, 0.3, 2.3), ring(-5.5, 0.9, 1.6, 0.3, 1.2), ring(-8.0, 0.4, 0.9, 0.2, 0.8)],
        skin(c, stripes=(1, 3)),
        ends=(c[3], None),
    )
    fin_fan(s, (2.6, 0, 3.6), (-4.6, 0, 2.2), [(1.0, 0, 6.4), (-1.6, 0, 6.8), (-3.8, 0, 5.4), (-6.2, 0, 4.0)], c[1], c[2])
    fin_fan(s, (-1.0, 0, -2.0), (-4.8, 0, -1.2), [(-2.6, 0, -4.4), (-4.4, 0, -4.2), (-6.2, 0, -2.8)], c[1], c[2])
    for side in (-1, 1):
        for x in (6.4, 5.4, 4.5):
            s.flat((x + 0.45, side * 0.9, 0.7), (x - 0.45, side * 1.15, 0.6), (x, side * 0.85, -0.5), TOOTH)
    eyes(s, 4.4, 1.75, 1.7, 0.75, EYE, BLACK)
    return s


def snapper_jaw():
    s = Solid("snapper_jaw", "A snapper's lower jaw, which the game opens about y; it hinges at (3.6, 0, 0).")
    c = CRIMSON
    s.loft([[(0, 1.4, 0.2), (0, 0, -1.6), (0, -1.4, 0.2)], [(2.8, 1.0, 0.1), (2.8, 0, -1.2), (2.8, -1.0, 0.1)], [(4.6, 0, 0.6)]], lambda span, side: c[3] if side == 2 else PALE)
    for side in (-1, 1):
        for x in (3.8, 2.8, 1.8):
            s.flat((x + 0.4, side * (0.5 + (3.8 - x) * 0.25), 0.2), (x - 0.4, side * (0.65 + (3.8 - x) * 0.25), 0.2), (x + 0.1, side * (0.5 + (3.8 - x) * 0.2), 1.5), TOOTH)
    return s


# The lancer: a long rusher of the slope, 44 long.


def lancer():
    s = Solid("lancer", "A lancer of the slope: long and lean, with a bone lance and a back fin like a sail.")
    c = AZURE
    s.lathe([(26, 0, 0), (17, 0.45, 0.4), (10.5, 0.9, 0.8)], 5, lambda span, side: TOOTH if span == 0 else ("e", None))
    s.loft(
        [ring(11.0, 0.9, 0.8, 0), ring(8.5, 1.7, 2.1, 0.1, 1.5), ring(3.5, 2.5, 3.5, 0.2, 2.6), ring(-3, 2.5, 3.5, 0.2, 2.8), ring(-9.5, 1.7, 2.4, 0.1, 2.0), ring(-15, 0.75, 1.1, 0, 1.0), ring(-17.6, 0.45, 0.8, 0)],
        skin(c, stripes=(2, 4)),
        ends=(c[1], None),
    )
    # The sail, its rays rising to the first third.
    fin_fan(s, (4.5, 0, 3.5), (-9.5, 0, 2.4), [(3.0, 0, 7.6), (0.2, 0, 10.4), (-3.4, 0, 9.2), (-7.4, 0, 7.4), (-11.6, 0, 5.2)], c[1], c[2])
    fin_fan(s, (-8.0, 0, -2.0), (-13.0, 0, -1.2), [(-11.0, 0, -5.8), (-13.4, 0, -4.6), (-15.6, 0, -2.6)], c[1], c[2])
    eyes(s, 7.6, 1.75, 0.95, 0.95, EYE, BLACK)
    for side in (-1, 1):
        for k in range(3):
            x = 4.6 - k * 1.1
            s.flat((x, side * 2.55, 1.4), (x - 0.5, side * 2.6, 1.2), (x - 0.5, side * 2.5, -1.0), c[0])
    return s


# The maw: a mouth of the trench with a body behind it, 52 long.


def maw():
    s = Solid("maw", "A maw of the trench: a barrel of a body, a lure on a stalk and lights down its flanks.")
    c = PLUM
    s.loft(
        [ring(15.5, 8.4, 7.2, 1.5, 1.0), ring(9.5, 11.2, 10.4, 0.6, 7.6), ring(0, 11.0, 10.4, 0, 9.2), ring(-11, 7.8, 7.8, 0, 7.2), ring(-21, 4.0, 4.6, 0, 4.2), ring(-29, 1.5, 2.4, 0, 2.2), ring(-30.4, 1.0, 1.8, 0, 1.6)],
        skin(c, belly=("4", (0, 12)), stripes=(2, 4)),
        ends=(BLACK, None),
    )
    # The upper jaw's teeth, hung round its rim.
    rim = ring(15.6, 8.2, 7.0, 1.5, 1.0)
    path = [rim[0], rim[1], rim[2], rim[3], rim[4]]
    for k in range(4):
        p, q = path[k], path[k + 1]
        for a, b in ((0.04, 0.44), (0.54, 0.94)):
            u = tuple(p[n] + (q[n] - p[n]) * a for n in range(3))
            v = tuple(p[n] + (q[n] - p[n]) * b for n in range(3))
            m = tuple((u[n] + v[n]) / 2 for n in range(3))
            s.flat(u, v, (m[0] + 2.2, m[1] * 0.72, m[2] - (4.4 if k in (1, 2) else 3.2)), TOOTH)
    eyes(s, 12.0, 9.6, 6.4, 1.7, "6", BLACK)
    # The lure.
    s.tube([(8.0, 0, 10.6), (9.5, 0, 16.0), (15.0, 0, 19.6), (20.5, 0, 18.4)], [0.8, 0.55, 0.4, 0.25], 4, c[1])
    s.gem((21.4, 0, 17.4), (1.7, 1.7, 2.1), LAMP)
    for x, high in ((3, 15.4), (-4, 14.6), (-11, 12.0), (-17, 9.6)):
        base = 10.2 - max(0, -x) * 0.26
        s.flat((x + 2.4, 0, base), (x - 3.4, 0, base - 1.2), (x - 4.4, 0, high), c[0])
    # Lights down its flanks.
    for side in (-1, 1):
        for k in range(5):
            x = 4 - k * 6.4
            y = [11.35, 10.0, 7.4, 4.8, 2.3][k]
            s.gem((x, side * y, -0.6), (0.9, 0.35, 0.7), lit("6"))
    return s


def maw_jaw():
    s = Solid("maw_jaw", "A maw's lower jaw, which the game opens about y; it hinges at (9, 0, -4).")
    c = PLUM
    back = [(0, 9.6, 1.0), (0, 6.6, -3.6), (0, 0, -5.2), (0, -6.6, -3.6), (0, -9.6, 1.0)]
    mid = [(6.5, 8.6, 1.4), (6.5, 5.8, -2.4), (6.5, 0, -3.6), (6.5, -5.8, -2.4), (6.5, -8.6, 1.4)]
    front = [(11.0, 5.0, 2.2), (11.0, 3.2, 0.0), (11.0, 0, -0.8), (11.0, -3.2, 0.0), (11.0, -5.0, 2.2)]
    s.loft([back, mid, front], lambda span, side: BLACK if side == 4 else (c[2] if side in (0, 3) else ("4", (0, 12))), ends=(BLACK, c[3]))
    edge = [(1.0, 9.4, 1.0), (6.5, 8.5, 1.4), (11.0, 4.8, 2.2), (11.2, 0, 2.2), (11.0, -4.8, 2.2), (6.5, -8.5, 1.4), (1.0, -9.4, 1.0)]
    for k in range(6):
        p, q = edge[k], edge[k + 1]
        for a, b in ((0.08, 0.46), (0.54, 0.92)):
            u = tuple(p[n] + (q[n] - p[n]) * a for n in range(3))
            v = tuple(p[n] + (q[n] - p[n]) * b for n in range(3))
            m = tuple((u[n] + v[n]) / 2 for n in range(3))
            s.flat(u, v, (m[0] + 0.3, m[1] * 0.9, m[2] + 4.0), TOOTH)
    return s


# The coiler: an eel of the caves, a head and a chain of links.


def coiler_head():
    s = Solid("coiler_head", "A coiler's head, an eel of the caves; its neck is at its origin.")
    c = MOSS
    s.loft([ring(8.6, 0.7, 0.5, 0.8, 0.3), ring(6.0, 1.7, 1.5, 0.6, 0.6), ring(2.5, 2.4, 2.5, 0.3, 1.2), ring(-1.5, 2.3, 2.6, 0, 2.2)], skin(c, belly=("c", (30, 0)), stripes=(1,)), ends=(c[3], None))
    eyes(s, 4.4, 1.8, 1.6, 0.6, AMBER, BLACK)
    fin_fan(s, (1.5, 0, 2.6), (-1.5, 0, 2.6), [(-0.4, 0, 5.0), (-1.8, 0, 5.2), (-3.0, 0, 4.2)], c[1], c[2])
    for side in (-1, 1):
        for x in (7.4, 6.2, 5.0):
            s.flat((x + 0.35, side * 1.1, 0.5), (x - 0.35, side * 1.3, 0.4), (x + 0.1, side * 1.0, -0.8), TOOTH)
    return s


def coiler_jaw():
    s = Solid("coiler_jaw", "A coiler's lower jaw; it hinges at (1.5, 0, -0.8).")
    c = MOSS
    s.loft([[(0, 1.9, 0.3), (0, 0, -1.7), (0, -1.9, 0.3)], [(4.0, 1.3, 0.2), (4.0, 0, -1.1), (4.0, -1.3, 0.2)], [(6.8, 0, 0.5)]], lambda span, side: BLACK if side == 2 else ("c", (30, 0)))
    for side in (-1, 1):
        for x in (5.4, 4.2):
            s.flat((x + 0.35, side * 0.7, 0.3), (x - 0.35, side * 0.9, 0.3), (x + 0.1, side * 0.7, 1.5), TOOTH)
    return s


def coiler_link():
    s = Solid("coiler_link", "A link of a coiler's body, 6 long, its front at its origin; the game sizes each smaller toward the tail.")
    c = MOSS
    s.loft([ring(0.8, 2.0, 2.3, 0, 2.0), ring(-3, 2.3, 2.6, 0, 2.2), ring(-6.8, 2.0, 2.3, 0, 2.0)], skin(c, belly=("c", (30, 0)), stripes=(1,)))
    s.quad((0.6, 0, 2.3), (-6.4, 0, 2.3), (-7.4, 0, 4.4), (-0.6, 0, 4.6), c[2])
    for side in (-1, 1):
        s.gem((-3, side * 2.3, 0.4), (0.7, 0.25, 0.5), AMBER)
    return s


def coiler_tip():
    s = Solid("coiler_tip", "The end of a coiler's tail, 9 long.")
    c = MOSS
    s.loft([ring(0.6, 1.9, 2.2, 0, 1.9), ring(-4, 1.1, 1.4, 0, 1.2), [(-9, 0, 0)]], skin(c, belly=("c", (30, 0))))
    s.quad((0.4, 0, 2.2), (-5, 0, 1.2), (-9.6, 0, 2.6), (-0.6, 0, 4.2), c[2])
    s.flat((-2, 0, -1.6), (-9.6, 0, 2.6), (-7.0, 0, -2.4), c[2])
    return s


# The clamper: a crab of the wrecks, that walks.


def clamper():
    s = Solid("clamper", "A clamper, a crab of the wrecks: its shell, eyes and lights, its origin in its middle, 6 over the ground.")
    c = EMBER
    s.lathe([(-2.4, 4.4, 5.0), (-0.6, 7.4, 9.0), (1.6, 6.6, 8.2), (3.8, 3.6, 4.8, -0.6, 0), (4.6, 1.2, 1.8, -0.8, 0)], 8, lambda span, side: PALE if span == 0 else (c[1] if (span + side) % 3 == 0 else c[2] if span < 3 else c[3]), axis="z", phase=TAU / 16)
    for side in (-1, 1):
        s.tube([(6.2, side * 2.2, 1.2), (7.6, side * 2.6, 3.8)], 0.4, 4, c[1])
        s.gem((7.8, side * 2.7, 4.4), 0.9, EYE)
        for k in range(3):
            s.flat((4 - k * 4, side * 8.2, 0.4), (2 - k * 4, side * 8.6, 0.4), (2.2 - k * 4.2, side * 11.4, 1.0), c[0])
    s.box((6.6, 0, -0.8), (1.6, 3.4, 1.4), c[0])
    return s


def clamper_leg():
    s = Solid("clamper_leg", "A clamper's leg for +y, from its hip at its origin, out and down to the ground at (0, 9, -5).")
    c = EMBER
    s.tube([(0, 0, 0), (0, 4.8, 3.2), (0, 9.0, -5.0)], [1.0, 0.95, 0.15], 4, lambda span, _side: c[2] if span == 0 else c[1])
    return s


def clamper_claw():
    s = Solid("clamper_claw", "A clamper's claw arm, from its shoulder at its origin, reaching ahead.")
    c = EMBER
    s.tube([(0, 0, 0), (3.4, 2.4, 0.8), (6.4, 1.0, 0.4)], [1.0, 1.2, 1.0], 5, c[1])
    s.prism([(6.0, 0.4), (8.6, 2.8), (12.6, 2.0), (15.0, -0.2), (11.4, 0.4), (8.0, -0.2)], -1.1, 1.3, c[2], axis="z")
    s.prism([(7.2, -0.6), (11.2, -0.2), (14.0, -1.2), (10.0, -2.6), (7.2, -1.8)], -0.8, 0.9, c[3], axis="z")
    for x in (10.6, 12.2):
        s.flat((x, 0.35, 0.1), (x + 1.2, 0.2, 0.1), (x + 0.6, -0.5, 0.1), TOOTH)
    return s


# The emberwing: a ray of the vents.


def emberwing():
    s = Solid("emberwing", "An emberwing, a ray of the vents: its body and tail, lit from under.")
    c = ABYSS
    s.loft([ring(14, 1.6, 0.6, 0, 0.5), ring(9, 5.0, 2.0, 0, 1.2), ring(1, 5.6, 2.8, 0, 1.6), ring(-8, 3.4, 1.8, 0, 1.2), ring(-13, 1.0, 0.8, 0, 0.6)], lambda span, side: ORANGE_GLOW if side in (5, 6) and span in (1, 2) else skin(c, belly=c[2])(span, side), ends=(BLACK, None))
    s.tube([(-12.5, 0, 0), (-22, 0, 0.8), (-34, 0, 0)], [0.8, 0.4, 0.0], 4, c[1])
    for side in (-1, 1):
        s.quad((13.2, side * 1.4, 0), (10, side * 4.4, 0), (15.6, side * 4.6, -0.6), (17.6, side * 3.0, -0.6), c[2])
        s.gem((9.0, side * 4.2, 1.2), 0.7, AMBER)
        for k in range(3):
            s.quad((7 - k * 4, side * 1.0, 2.75 - abs(k - 1) * 0.2), (5.6 - k * 4, side * 1.0, 2.8 - abs(k - 1) * 0.2), (4.6 - k * 4, side * 3.6, 2.1), (6.0 - k * 4, side * 3.6, 2.0), ORANGE_GLOW)
    return s


ORANGE_GLOW = lit(("s", (-22, -4)))


def emberwing_wing():
    s = Solid("emberwing_wing", "An emberwing's inner wing for +y, from its root at its origin to its joint at (0, 9, 0).")
    c = ABYSS
    s.quad((9, 0, 0.8), (-8, 0, 0.8), (-7, 9, 0.3), (5.5, 9, 0.3), c[1])
    s.quad((9, 0, -0.6), (-8, 0, -0.6), (-7, 9, 0.2), (5.5, 9, 0.2), c[2])
    s.quad((9, 0, 0.8), (9, 0, -0.6), (5.5, 9, 0.2), (5.5, 9, 0.3), ORANGE_GLOW)
    s.quad((3, 1, 0.95), (1, 1, 0.95), (0.4, 8.6, 0.5), (1.6, 8.6, 0.5), ORANGE_GLOW)
    return s


def emberwing_tip():
    s = Solid("emberwing_tip", "An emberwing's outer wing for +y, from the joint.")
    c = ABYSS
    s.quad((5.5, 0, 0.1), (-7, 0, 0.1), (-8.6, 6, 0), (0.5, 6.4, 0), c[1])
    s.flat((0.5, 6.4, 0), (-8.6, 6, 0), (-9.5, 12.5, 0), c[2])
    s.quad((5.5, 0, 0.14), (4.3, 0, 0.14), (-0.4, 6.3, 0.05), (0.6, 6.5, 0.05), ORANGE_GLOW)
    return s


# The skate: a calm ray of the reef, 40 across.

SKATE = [("a", (-4, -4)), ("b", (-6, 0)), ("c", (-6, 0)), ("d", None)]


def skate():
    s = Solid("skate", "A skate, a calm ray of the sand: its body and tail.")
    c = SKATE
    s.loft([ring(11, 0.6, 0.4, 0, 0.3), ring(7.5, 3.4, 1.5, 0, 0.8), ring(0, 3.8, 2.1, 0, 1.1), ring(-7, 2.4, 1.3, 0, 0.8), ring(-10.5, 0.8, 0.6, 0, 0.4)], skin(c), ends=(c[1], None))
    s.tube([(-10, 0, 0), (-18, 0, 0.6), (-28, 0, 0)], [0.6, 0.35, 0.0], 4, c[1])
    s.flat((-17, 0, 0.6), (-20.5, 0, 0.5), (-20, 0, 2.6), c[0])
    for side in (-1, 1):
        s.gem((6.6, side * 1.9, 1.5), 0.6, AMBER)
        for x, y in ((3.4, 1.4), (0.4, 1.7), (-2.8, 1.4)):
            s.gem((x, side * y, 1.62 - abs(x) * 0.02), (0.6, 0.5, 0.3), c[3])
    return s


def skate_wing():
    s = Solid("skate_wing", "A skate's inner wing for +y, from its root at its origin to its joint at (0, 8, 0).")
    c = SKATE
    s.quad((8.6, 0, 0.5), (-8, 0, 0.5), (-6.5, 8, 0.2), (3.4, 8, 0.2), c[1])
    s.quad((8.6, 0, -0.5), (-8, 0, -0.5), (-6.5, 8, 0.1), (3.4, 8, 0.1), PALE)
    s.flat((8.6, 0, 0.5), (8.6, 0, -0.5), (3.4, 8, 0.15), c[2])
    for x, y in ((3.0, 2.0), (-2.0, 3.0), (0.6, 5.4)):
        s.gem((x, y, 0.45 - y * 0.03), (0.9, 0.7, 0.16), c[3])
    return s


def skate_tip():
    s = Solid("skate_tip", "A skate's outer wing for +y, from the joint.")
    c = SKATE
    s.flat((3.4, 0, 0.1), (-6.5, 0, 0.1), (-4.6, 8.5, 0), c[2])
    return s


# The cinder: armored and low, of the vents, 26 long.


def cinder():
    s = Solid("cinder", "A cinder of the vents: a low back of plates with the heat showing between them; its origin is 4 over the ground.")
    c = ABYSS
    plates = [(9.5, 4.6, 3.2), (4.2, 6.4, 4.8), (-1.8, 6.8, 5.2), (-7.4, 5.4, 4.2), (-12.0, 3.2, 2.8)]
    for k, (x, wide, high) in enumerate(plates):
        front, back = ring(x + 3.4, wide * 0.84, high * 0.84, -0.6, 2.2), ring(x - 2.9, wide, high, -0.6, 2.4)
        s.loft([front, back], lambda _span, side, k=k: (c[1] if k % 2 else ("K", (0, 4))) if side in (1, 2) else c[2] if side in (0, 3) else ("u", (14, -8)), ends=(EMBER_LINE, EMBER_LINE))
        s.flat((x + 1.0, 0, high * 0.86 - 0.6), (x - 2.8, 0, high - 0.8), (x - 3.4, 0, high + 1.8), c[3])
        for side in (-1, 1):
            s.flat((x + 0.8, side * wide * 0.92, -0.4), (x - 2.6, side * wide, -0.4), (x - 3.4, side * (wide + 2.4), -1.4), c[0])
    s.loft([ring(15.6, 1.8, 1.0, -1.0, 0.8), ring(12.6, 3.4, 2.3, -0.8, 1.6)], c[1], ends=(EMBER_LINE, None))
    eyes(s, 13.6, 2.9, 0.6, 0.7, AMBER, BLACK)
    s.tube([(-14.5, 0, -0.4), (-18, 0, 0.6), (-21, 0, 3.4)], [1.6, 1.0, 0.0], 5, c[2])
    return s


EMBER_LINE = lit(("s", (-24, -2)))


def cinder_leg():
    s = Solid("cinder_leg", "A cinder's leg for +y, from its hip at its origin, to the ground at (0, 5, -3.4).")
    s.tube([(0, 0, 0), (0, 3.0, 1.2), (0, 5.0, -3.4)], [1.0, 0.9, 0.3], 4, lambda span, _side: ABYSS[2] if span == 0 else ABYSS[1])
    return s


def cinder_jaw():
    s = Solid("cinder_jaw", "A cinder's side jaw for +y, at (15, 1.6, -1.2): it opens about z.")
    s.prism([(0, -0.6), (0.4, 1.4), (3.4, 1.2), (5.0, -0.8), (2.6, 0.0)], -0.6, 0.6, ("e", (0, -8)), axis="z")
    return s


# The warden: the old one of the trench, 210 long, a head and a chain of links.


def warden_head():
    s = Solid("warden_head", "The warden's head, the great serpent of the trench: 60 long, horned, its neck at its origin.")
    c = ABYSS
    s.loft(
        [ring(58, 5, 3, 7, 1.5), ring(46, 11, 8, 6, 3), ring(28, 16, 15, 4, 6), ring(10, 17, 18, 1, 12), ring(-6, 14, 15, 0, 13)],
        skin(c, belly=("5", (20, -18)), stripes=(1, 3)),
        ends=(c[3], None),
    )
    for side in (-1, 1):
        # Horns swept back, and a crest of three on the brow.
        s.tube([(22, side * 12, 15), (8, side * 21, 25), (-14, side * 25, 29)], [3.0, 2.0, 0.0], 5, ("e", (0, -10)))
        s.tube([(6, side * 15, 8), (-8, side * 24, 10), (-24, side * 27, 8)], [2.6, 1.6, 0.0], 5, ("e", (0, -10)))
        for k, x in enumerate((36, 32, 28)):
            s.gem((x, side * (13.2 + k * 0.9), 10 - k * 2.2), (1.9, 1.0, 1.5), lit("7" if k == 0 else "6"))
        for k in range(6):
            x = 54 - k * 5.4
            y = 7.0 + k * 1.7
            s.flat((x + 2.0, side * y, 4.6), (x - 2.0, side * (y + 1.2), 4.2), (x + 0.6, side * (y - 0.4), -3.0 - (k % 2) * 2.2), TOOTH)
    for x, high in ((24, 27), (12, 29), (0, 26)):
        s.flat((x + 5, 0, 18), (x - 5, 0, 17), (x - 7, 0, high), "5")
    return s


def warden_jaw():
    s = Solid("warden_jaw", "The warden's lower jaw; it hinges at (14, 0, -6).")
    c = ABYSS
    s.loft(
        [
            [(0, 14, 2), (0, 9, -5), (0, -9, -5), (0, -14, 2)],
            [(18, 12, 2.5), (18, 7, -4), (18, -7, -4), (18, -12, 2.5)],
            [(34, 8, 4), (34, 4.5, -1), (34, -4.5, -1), (34, -8, 4)],
            [(42, 3, 6), (42, 1.8, 3.6), (42, -1.8, 3.6), (42, -3, 6)],
        ],
        lambda span, side: ("5", (20, -18)) if side == 3 else (c[1] if side in (0, 2) else c[2]),
        ends=(BLACK, c[2]),
    )
    for side in (-1, 1):
        for k in range(5):
            x = 38 - k * 6.4
            y = 5.4 + k * 1.6
            s.flat((x + 1.8, side * y, 4.4 - k * 0.4), (x - 1.8, side * (y + 0.9), 4.2 - k * 0.4), (x, side * (y - 0.4), 10.4 - (k % 2) * 2), TOOTH)
    return s


def warden_link():
    s = Solid("warden_link", "A link of the warden's body, 26 long, its front at its origin; the game sizes each smaller toward the tail.")
    c = ABYSS
    s.loft([ring(3, 13, 14, 0, 12), ring(-12, 14.5, 15.5, 0, 13), ring(-28, 12, 13, 0, 11.5)], skin(c, belly=("5", (20, -18)), stripes=(1,)))
    # A plate over the back and a fin off it, and lights along the side.
    s.prism([(1, 13.5), (-22, 14.0), (-25, 17.0), (-8, 18.5)], -5, 5, c[2])
    s.quad((-4, 0, 18), (-20, 0, 17), (-30, 0, 25), (-16, 0, 29), "5")
    for side in (-1, 1):
        s.quad((-3, side * 13.5, 1), (-14, side * 14.4, 1), (-24, side * 24, -4), (-15, side * 25, -4), c[1])
        for x in (-4, -12, -20):
            s.gem((x, side * (14.0 if x == -12 else 13.4), 4.4), (1.8, 0.7, 1.2), lit("6"))
    return s


def warden_tail():
    s = Solid("warden_tail", "The end of the warden's tail, with its fluke.")
    c = ABYSS
    s.loft([ring(2, 11, 12, 0, 10), ring(-18, 6, 7, 0, 6), ring(-38, 2, 3, 0, 2.6)], skin(c, belly=("5", (20, -18)), stripes=(1,)))
    for sign in (1, -1):
        s.quad((-34, 0, sign * 2), (-48, 0, sign * 14), (-66, 0, sign * 26), (-50, 0, sign * 3), "5")
        s.flat((-34, 0, sign * 2), (-50, 0, sign * 3), (-46, 0, 0), c[2])
    return s


# What does no harm.


def fish(name, note, colors, belly, long, high, stripes=(), fins=None, slim=0.32):
    """A small fish: a closed body, a tail and fins in one solid."""
    s = Solid(name, note)
    h = high
    s.loft(
        [[(long * 0.5, 0, 0)], *[[(x * long, w * long * slim, 0), (x * long, 0, u * h), (x * long, -w * long * slim, 0), (x * long, 0, -l * h)] for x, w, u, l in ((0.25, 0.3, 0.7, 0.55), (0.0, 0.42, 1.0, 0.9), (-0.25, 0.22, 0.5, 0.45))], [(-0.42 * long, 0, 0)]],
        lambda span, side: (colors[0] if span in stripes else (colors[2] if side in (0, 1) else belly)),
    )
    f = fins or colors[1]
    s.flat((-0.36 * long, 0, 0), (-0.68 * long, 0, h * 0.75), (-0.56 * long, 0, 0), f)
    s.flat((-0.36 * long, 0, 0), (-0.68 * long, 0, -h * 0.75), (-0.56 * long, 0, 0), f)
    s.flat((0.12 * long, 0, h * 0.85), (-0.2 * long, 0, h * 0.55), (-0.26 * long, 0, h * 1.35), f)
    s.flat((0.0, 0, -h * 0.8), (-0.2 * long, 0, -h * 0.5), (-0.22 * long, 0, -h * 1.2), f)
    for side in (-1, 1):
        s.gem((0.3 * long, side * 0.26 * long * slim, h * 0.2), (0.05 * long, 0.03 * long, 0.05 * long), BLACK)
    return s


def puffer():
    s = Solid("fish_puff", "A puffer: a ball of spines with a small tail.")
    s.ball((0, 0, 0), (2.4, 2.1, 2.0), lambda span, _side: PALE if span < 2 else ("d", (-4, 0)), sides=7, levels=3)
    for k in range(10):
        a, b = TAU * k / 10, 0.7 if k % 2 else -0.3
        c = math.cos(b)
        p = (2.3 * math.cos(a) * c, 2.0 * math.sin(a) * c, 2.0 * math.sin(b))
        s.gem(tuple(v * 1.12 for v in p), (0.22, 0.22, 0.22), ("a", (-8, 0)))
    s.flat((-2.0, 0, 0), (-4.2, 0, 1.3), (-4.2, 0, -1.3), ("b", (-6, 0)))
    for side in (-1, 1):
        s.gem((1.6, side * 1.35, 0.7), 0.42, BLACK)
        s.flat((0, side * 2.0, 0), (-1.2, side * 3.2, 0.5), (-1.0, side * 3.0, -0.8), ("b", (-6, 0)))
    s.box((2.4, 0, -0.1), (0.5, 0.8, 0.5), ("w", None))
    return s


def jelly(name, note, bell, rim, core):
    s = Solid(name, note)
    s.lathe([(4.2, 0, 0), (3.6, 2.0, 2.0), (1.8, 3.6, 3.6), (0, 4.2, 4.2), (0.6, 2.6, 2.6)], 8, lambda span, side: rim if span == 2 else (bell if (span + side) % 2 else shifted(bell, 0, 6)), axis="z", ends=(None, core))
    s.gem((0, 0, 1.4), (1.3, 1.3, 1.8), core)
    return s


def jelly_arms(name, note, key, other):
    s = Solid(name, note)
    for k in range(6):
        a = TAU * k / 6
        c, n = math.cos(a), math.sin(a)
        r = 3.4 if k % 2 else 1.4
        long = 9 + (k * 5) % 4
        prev = (c * r, n * r, 0.4)
        for step in range(1, 4):
            z = -long * step / 3
            sway = 0.7 if step % 2 else -0.4
            at = (c * (r + sway), n * (r + sway), z)
            wide = 0.5 * (1 - step / 3.4)
            s.quad((prev[0] - n * 0.5, prev[1] + c * 0.5, prev[2]), (prev[0] + n * 0.5, prev[1] - c * 0.5, prev[2]), (at[0] + n * wide, at[1] - c * wide, at[2]), (at[0] - n * wide, at[1] + c * wide, at[2]), key if (step + k) % 2 else other)
            prev = at
    return s


def drifter():
    s = Solid("drifter", "A drifter, a slow grazer of the reef under a shell like a hill: its body and head.")
    shell, plate = ("g", (-20, 0)), ("h", (-34, 2))
    hide = ("c", (20, -4))
    s.lathe([(-2.2, 5.6, 4.6), (-0.6, 9.4, 7.6), (0.6, 8.8, 7.0), (3.8, 5.2, 4.4, -0.6, 0), (5.2, 1.6, 1.4, -1.2, 0)], 8, lambda span, side: PALE if span == 0 else (("a", (10, 0)) if span == 1 else (plate if (span + side) % 2 else shell)), axis="z", phase=TAU / 16)
    s.loft([ring(8.0, 1.5, 1.4, 0), ring(11.4, 1.8, 1.7, 0.6), ring(14.4, 1.2, 1.0, 0.5), [(15.6, 0, 0.1)]], hide)
    s.loft([ring(-8.4, 0.9, 0.8, -0.6), [(-12.4, 0, -0.8)]], hide)
    eyes(s, 13.0, 1.55, 1.2, 0.45, BLACK)
    # Weed that has grown on it.
    for x, y, z in ((-2, 2.6, 4.4), (1.6, -2.2, 4.6), (-3.6, -1.8, 4.2)):
        s.flat((x - 0.7, y, z), (x + 0.7, y, z), (x - 0.6, y + 0.6, z + 3.2), "i")
        s.flat((x, y - 0.7, z), (x, y + 0.7, z), (x + 0.8, y, z + 2.4), "h")
    return s


def flipper(name, note, long, wide):
    s = Solid(name, note)
    hide, dark = ("c", (20, -4)), ("b", (20, -4))
    s.loft([[(wide * 0.5, 0, 0.35), (wide * 0.5, 0, -0.35), (-wide * 0.5, 0, -0.35), (-wide * 0.5, 0, 0.35)], [(wide * 0.3, long * 0.5, 0.25), (wide * 0.3, long * 0.5, -0.25), (-wide * 0.6, long * 0.5, -0.25), (-wide * 0.6, long * 0.5, 0.25)], [(-wide * 0.7, long, 0)]], lambda span, side: hide if span == 0 else dark)
    return s


def squidlet():
    s = Solid("squidlet", "A squid the length of a hand that jets backward: its mantle at +x, its arms behind.")
    a, b = ("w", (-20, 4)), ("x", (-10, 0))
    s.lathe([(4.6, 0, 0), (2.6, 0.9, 0.9), (-0.6, 1.2, 1.2), (-1.8, 0.8, 0.8)], 6, lambda span, side: a if side % 2 else b)
    for side in (-1, 1):
        s.flat((4.2, 0, 0), (2.0, side * 2.2, 0), (1.4, 0, 0), a)
        s.gem((-1.6, side * 0.8, 0.2), 0.4, BLACK)
    for k in range(5):
        t = TAU * k / 5
        y, z = math.cos(t) * 0.5, math.sin(t) * 0.5
        s.flat((-1.8, y - 0.25, z), (-1.8, y + 0.25, z), (-5.6, y * 2.4, z * 2.4), b)
    return s


def star():
    s = Solid("sea_star", "A star that lies on the floor.")
    for k in range(5):
        with s.at(rz=72 * k):
            s.loft([[(0.0, 0.9, 0), (0.0, 0, 1.1), (0.0, -0.9, 0)], [(1.6, 0.8, 0), (1.6, 0, 0.8), (1.6, -0.8, 0)], [(4.0, 0, 0.1)]], lambda _span, side: ("v", (24, 4)) if side == 0 else ("w", (18, 0)))
    return s


def urchin():
    s = Solid("urchin", "An urchin of long spines.")
    s.ball((0, 0, 1.3), (1.7, 1.7, 1.5), lambda span, side: ("2", (22, -4)) if side % 2 else ("1", (26, 2)), sides=8, levels=3)
    for ring, (count, up) in enumerate(((9, 0.12), (7, 0.62), (4, 1.1))):
        for k in range(count):
            a = TAU * (k + ring * 0.4) / count
            c, h = math.cos(up), math.sin(up)
            way = (math.cos(a) * c, math.sin(a) * c, h)
            near, far = (tuple(way[n] * r + (1.3 if n == 2 else 0) for n in range(3)) for r in (1.2, 3.5 + 0.5 * (k % 2)))
            s.tube([near, far], [0.24, 0.0], 3, ("3", (20, 0)) if (k + ring) % 3 == 0 else ("2", (20, 0)))
    return s



def with_mirror(solid):
    """A part for +y and `NAME_l`, its mirror for the other side."""
    other = Solid(solid.name + "_l", solid.note.split(",")[0].rstrip(".") + ", for the other side.")
    with other.at(size=(1, -1, 1)):
        other.add(solid)
    return [solid, other]


SIDED = ("snapper_fin", "lancer_fin", "maw_fin", "clamper_leg", "clamper_claw", "emberwing_wing", "emberwing_tip", "skate_wing", "skate_tip", "cinder_leg", "cinder_jaw", "drifter_fore", "drifter_hind")

SOLIDS = [
    snapper(),
    snapper_jaw(),
    tail("snapper_tail", "A snapper's tail; it joins at (-8, 0, 0.2).", 5.2, 4.4, 3.2, CRIMSON),
    side_fin("snapper_fin", "A snapper's side fin for +y, at (1.6, 2, -0.6).", 3.6, 1.8, CRIMSON),
    lancer(),
    tail("lancer_tail", "A lancer's tail; it joins at (-17.6, 0, 0).", 8, 8.4, 3.0, AZURE),
    side_fin("lancer_fin", "A lancer's side fin for +y, at (2, 2.3, -0.6).", 9.0, 3.6, AZURE, 0.85),
    maw(),
    maw_jaw(),
    tail("maw_tail", "A maw's tail; it joins at (-30.4, 0, 0).", 13, 11.5, 6, PLUM),
    side_fin("maw_fin", "A maw's side fin for +y, at (-2, 10, -3).", 13, 8, PLUM, 0.7),
    coiler_head(),
    coiler_jaw(),
    coiler_link(),
    coiler_tip(),
    clamper(),
    clamper_leg(),
    clamper_claw(),
    emberwing(),
    emberwing_wing(),
    emberwing_tip(),
    skate(),
    skate_wing(),
    skate_tip(),
    cinder(),
    cinder_leg(),
    cinder_jaw(),
    warden_head(),
    warden_jaw(),
    warden_link(),
    warden_tail(),
    fish("minnow", "A small fish of a school.", [("5", (30, 0)), ("N", None), "O", "O"], "8", 5.6, 1.1),
    fish("fish_disc", "A disc of a reef fish, yellow with a dark bar.", [BLACK, "r", "s", "t"], "s", 6.0, 3.0, stripes=(1,), slim=0.2),
    fish("fish_dart", "A slim blue reef fish.", [("6", (50, 0)), ("5", (44, 0)), ("6", (44, -6)), "7"], "7", 7.5, 1.1, slim=0.22),
    fish("fish_blush", "A round pink reef fish.", ["u", "v", "w", "x"], "x", 5.4, 2.0, slim=0.34),
    fish("fish_lamp", "A dark fish of the deep with a lit belly.", ["K", "L", "L", "M"], lit("7"), 6.4, 1.8, slim=0.3),
    puffer(),
    jelly("jelly", "A jelly's bell, which the game pulses.", ("x", (-20, 4)), ("w", (-20, 4)), "x"),
    jelly_arms("jelly_arms", "A jelly's arms, hung from the bell's origin.", ("x", (-20, 4)), ("w", (-20, 4))),
    jelly("jelly_glow", "A jelly of the deep, lit from inside.", ("5", (10, -8)), lit("6"), lit("7")),
    jelly_arms("jelly_glow_arms", "The lit jelly's arms.", "6", "5"),
    drifter(),
    flipper("drifter_fore", "A drifter's front flipper for +y, at (5, 6, -0.6).", 9.5, 3.6),
    flipper("drifter_hind", "A drifter's hind flipper for +y, at (-6, 5, -0.8).", 5.0, 2.8),
    squidlet(),
    star(),
    urchin(),
]
SOLIDS = [part for solid in SOLIDS for part in (with_mirror(solid) if solid.name in SIDED else [solid])]
