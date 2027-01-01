"""The creatures: `assets/life.mesh`. `src/beasts.rs` puts their parts
together and moves them.

One family: a dark back, a flank of the creature's own color and a pale belly,
fins one face thick with a darker root, eyes that catch the light. What hunts
is long, with a mouth that shows; what does not is round. The deeper it lives,
the more of it glows.
"""

import math

from colors import AMBER, BLACK, LAMP, lit
from mesh import Solid, TAU, cross, shifted, unit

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


# What hunts, and the rays: bodies of ten sides, and eyes, teeth and fins that
# are theirs alone.


def hull(x, wide, high, low, dz=0.0, roof=None):
    """Ten corners round a body at `x`: 0 the back, 1 to 4 down its starboard
    side, 5 the belly, 6 to 9 up its port. With `roof` it is a snout, flat
    under at that height: the roof of its mouth."""
    right = [(wide * 0.62, dz + high * 0.82), (wide, dz + high * 0.3), (wide * 0.95, dz - low * 0.36), (wide * 0.56, dz - low * 0.86)]
    under = dz - low
    if roof is not None:
        right[2:] = [(wide * 0.94, roof), (wide * 0.6, roof + high * 0.1)]
        under = roof + high * 0.16
    return [(x, 0, dz + high)] + [(x, y, z) for y, z in right] + [(x, 0, under)] + [(x, -y, z) for y, z in right[::-1]]


def hide(colors, belly=PALE, stripes=(), mouth=(), gills=(), inside=BLACK):
    """`skin` for a `hull`: the back dark, the flank the color, the belly pale.
    The spans in `mouth` have a dark under side, those in `gills` are a dark
    step behind the cheek."""

    def key(span, side):
        side = min(side, 9 - side)
        dark = 1 if span in stripes else 0
        if span in mouth and side >= 3:
            return inside
        if span in gills:
            return colors[0]
        if side == 2:
            # Between the colors over and under it.
            return shifted(colors[2 - dark], 0, 7)
        return belly if side == 4 else colors[min(side + 1, 3) - dark]

    return key


def along_hull(rings, x, corner):
    """Where a corner's line is at `x` on a body of `hull` rings."""
    for a, b in zip(rings, rings[1:]):
        a, b = a[corner], b[corner]
        if b[0] <= x <= a[0] and a[0] > b[0]:
            return tuple(a[n] + (b[n] - a[n]) * (a[0] - x) / (a[0] - b[0]) for n in range(3))
    raise ValueError(x)


def over(s, x, y, lift=0.0):
    """A place on top of what is made so far."""
    best = None
    for p, q, r, *_ in s.faces:
        d = (q[1] - r[1]) * (p[0] - r[0]) + (r[0] - q[0]) * (p[1] - r[1])
        if abs(d) < 1e-9:
            continue
        a = ((q[1] - r[1]) * (x - r[0]) + (r[0] - q[0]) * (y - r[1])) / d
        b = ((r[1] - p[1]) * (x - r[0]) + (p[0] - r[0]) * (y - r[1])) / d
        if min(a, b, 1 - a - b) >= -1e-6:
            z = a * p[2] + b * q[2] + (1 - a - b) * r[2]
            best = z if best is None else max(best, z)
    return (x, y, best + lift)


def fang(s, a, b, tip, thick, inside):
    """A tooth of three faces, on a lip from `a` to `b`, its ridge turned away
    from `inside`, a place in the mouth."""
    middle = tuple((a[n] + b[n]) / 2 for n in range(3))
    out = unit(cross(tuple(b[n] - a[n] for n in range(3)), tuple(tip[n] - middle[n] for n in range(3))))
    if sum(out[n] * (middle[n] - inside[n]) for n in range(3)) < 0:
        out = tuple(-v for v in out)
    ridge = tuple(middle[n] + out[n] * thick for n in range(3))
    s.flat(a, ridge, tip, TOOTH)
    s.flat(ridge, b, tip, TOOTH)
    s.flat(b, a, tip, TOOTH)


def fang_row(s, lip, teeth, lean, inside, thick=0.3):
    """Teeth along a lip of places: each where it begins and ends on it, in
    lengths of it from 0 to 1, and how long it is. `lean` is the way they go."""
    parts = [math.dist(a, b) for a, b in zip(lip, lip[1:])]

    def on(t):
        left = t * sum(parts)
        for k, part in enumerate(parts):
            if left <= part or k == len(parts) - 1:
                return tuple(lip[k][n] + (lip[k + 1][n] - lip[k][n]) * left / part for n in range(3))
            left -= part

    for begin, end, long in teeth:
        a, b = on(begin), on(end)
        # They go a little in toward the middle.
        way = unit((lean[0], lean[1] - (a[1] + b[1]) * 0.5 * lean[3], lean[2]))
        tip = tuple((a[n] + b[n]) / 2 + way[n] * long for n in range(3))
        fang(s, a, b, tip, math.dist(a, b) * thick, inside)


def hunter_eye(s, at, out, size, lid, color=EYE, brow=None, pupil=BLACK, slant=0.5):
    """An eye on each side: a dark lid, a dome of six faces with a slit in it,
    and, with `brow`, a ridge over it that falls toward the nose."""
    out = unit(out)
    along = unit(tuple((1.0 if n == 0 else 0.0) - out[n] * out[0] for n in range(3)))
    up = cross(out, along)
    if up[2] < 0:
        up = tuple(-v for v in up)
    skull = Solid("skull", "")
    skull.faces = list(s.faces)

    def put(a, b, rise):
        return tuple(at[n] + (along[n] * a + up[n] * b + out[n] * rise) * size for n in range(3))

    def one():
        rings = [[put(math.cos(TAU * k / 6) * r, math.sin(TAU * k / 6) * r, rise) for k in range(6)] for r, rise in ((1.4, -0.35), (1.0, 0.3))]
        s.loft(rings + [[put(0, 0, 0.6)]], lambda span, side: lid if span == 0 else color, ends=(False, False))
        fore, hind = put(0.24, 0, 0.68), put(-0.24, 0, 0.68)
        s.flat(fore, put(0, 0.72, 0.5), hind, pupil)
        s.flat(hind, put(0, -0.72, 0.5), fore, pupil)
        if brow:
            # Its fore end low by the nose, its edge out past the eye.
            high, low = 0.62 + slant * 0.5, 0.62 - slant * 0.5
            a, b = put(-1.6, high + 0.9, -0.25), put(1.9, low + 0.9, -0.25)
            c, d = put(1.45, low, 0.68), put(-1.25, high, 0.74)
            e, f = put(1.7, low - 0.25, -0.6), put(-1.6, high - 0.2, -0.6)
            s.quad(a, b, c, d, brow)
            s.quad(d, c, e, f, shifted(brow, 0, -4))
            s.flat(b, e, c, brow)
            s.flat(a, d, f, brow)
            # Behind it slopes into the head, so that it stands on it.
            g, h = (over(skull, *put(*of, -1.0)[:2], -0.15) for of in ((-1.6, high + 1.2), (1.9, low + 1.2)))
            s.quad(g, h, b, a, brow)
            s.flat(a, f, g, brow)
            s.flat(b, h, e, brow)

    s.both(one)


def web(s, roots, tips, thick, inner, outer, across=(0, 1, 0), share=0.45, pleat=0.0, bow=(0, 0, 0)):
    """A fin: from a root as thick as `thick`, thin to its middle, and from
    there a skin in folds, one for each ray, to its edge. `bow` moves the fore
    edge's middle."""
    last = len(roots) - 1
    middles = []
    for k, (root, tip) in enumerate(zip(roots, tips)):
        fold = 0.0 if k in (0, last) else pleat * (1 if k % 2 else -1)
        middles.append(tuple(root[n] + (tip[n] - root[n]) * share + across[n] * fold + bow[n] * (1 - k / last) ** 2 for n in range(3)))
    for k in range(last):
        for sign in (1, -1):
            a, b = (tuple(roots[j][n] + across[n] * sign * (thick if 0 < j < last else 0.0) for n in range(3)) for j in (k, k + 1))
            s.quad(a, b, middles[k + 1], middles[k], inner, k)
        s.quad(middles[k], middles[k + 1], tips[k + 1], tips[k], outer, k)


def hunter_tail(name, note, back, high, notch, colors, rays=3, wide=0.45):
    """A hunter's tail, that the game wags about its origin: a thick stalk that
    goes into the body, and two lobes of rays, drawn back to their points."""
    s = Solid(name, note)
    root = back * 0.22
    s.loft([[(1.0, 0, 0)], [(0, wide, 0), (0, 0, root), (0, -wide, 0), (0, 0, -root)], [(-back * 0.4, 0, 0)]], colors[1])
    for sign in (1, -1):
        roots, tips = [], []
        for k in range(rays + 1):
            t = k / rays
            roots.append((-back * (0.02 + 0.26 * t), 0, sign * root * 0.9 * (1 - t)))
            x = -back + (back - notch * 0.8) * t**1.3
            tips.append((x, 0, sign * high * (1 - t)))
        web(s, roots, tips, wide * 0.5, colors[1], colors[2], pleat=back * 0.022, bow=(-back * 0.02, 0, sign * high * 0.07), share=0.42)
    return s


def hunter_fin(name, note, long, wide, colors, sweep=0.5, thick=0.07, plug=(0.5, 0.7)):
    """A hunter's side fin for +y, that the game flaps about x: narrow where it
    joins, its fore edge bowed, its hind edge drawn out in rays. `plug` is how far
    its root goes into the body, ahead and behind."""
    s = Solid(name, note)
    reach = long * sweep
    roots = [(-wide * 0.85 * t, 0, 0) for t in (0, 0.3, 0.65, 1)]
    tips = [(-reach, long, 0), (-reach - wide * 0.6, long * 0.82, 0), (-reach * 0.6 - wide * 0.96, long * 0.54, 0), (-reach * 0.2 - wide * 0.96, long * 0.25, 0)]
    web(s, roots, tips, wide * thick, colors[1], colors[2], across=(0, 0, 1), share=0.5, pleat=wide * 0.045, bow=(reach * 0.14, 0, 0))
    p, q = (-wide * 0.2, -plug[0], 0), (-wide * 0.68, -plug[1], 0)
    for sign in (1, -1):
        a, b, c, d = (tuple(root[:2]) + (sign * wide * thick if 0 < k < 3 else 0.0,) for k, root in enumerate(roots))
        s.flat(a, b, p, colors[1])
        s.quad(b, c, q, p, colors[1])
        s.flat(c, d, q, colors[1])
    return s


def jaw_ring(x, wide, rim, keel, lip=0.22):
    """Ten corners round a lower jaw at `x`: the rim's outer and inner edge, the
    floor of the mouth, and under it two corners a side and the keel."""
    deep = rim - keel
    right = [(wide, rim), (wide * (1 - lip), rim - deep * 0.04)]
    under = [(wide * 0.84, rim - deep * 0.5), (wide * 0.46, rim - deep * 0.9)]
    return (
        [(x, y, z) for y, z in right]
        + [(x, 0, rim - deep * 0.5)]
        + [(x, -y, z) for y, z in right[::-1]]
        + [(x, -y, z) for y, z in under]
        + [(x, 0, keel)]
        + [(x, y, z) for y, z in under[::-1]]
    )


def jaw_skin(lip, flank, belly, inside):
    def key(span, side):
        if side in (0, 3):
            return lip
        if side in (1, 2):
            return inside
        return flank if side in (4, 9) else belly

    return key


def stud(s, at, out, size, rise, key):
    """A low point of four faces on a hide, its foot in it."""
    out = unit(out)
    along = unit(tuple((1.0 if n == 0 else 0.0) - out[n] * out[0] for n in range(3)))
    up = cross(out, along)
    foot = [tuple(at[n] + along[n] * a * size[0] + up[n] * b * size[1] - out[n] * 0.1 for n in range(3)) for a, b in ((1, 0), (0, 1), (-1, 0), (0, -1))]
    s.loft([foot, [tuple(at[n] + out[n] * rise for n in range(3))]], key, ends=(False, False))


def vane(s, chords, colors, fore=None, plug=0.0, edge=1.0, lids=True):
    """A ray's wing for +y, thick and round ahead, thin behind: `chords` are how
    far out, where its fore and its hind edge are, and how thick over and under.
    `colors` are over, over behind, and under; `fore` is its fore edge's.
    `plug` is how far its end goes back into the part it joins. With no `lids`
    its ends are open, where another vane goes on."""
    rings = []
    if plug:
        y, a, b, *_ = chords[0]
        rings.append([((a + b) / 2, y - plug, 0)])
    for y, a, b, top, low in chords:
        if a == b:
            rings.append([(a, y, 0)])
            continue
        long = a - b
        nose = edge * min(1.0, long / 8)
        rings.append([(a, y, (top - low) * 0.2), (a - nose, y, top), (b + long * 0.34, y, top * 0.72), (b, y, 0), (b + long * 0.34, y, -low * 0.72), (a - nose, y, -low)])
    fore = fore or colors[0]
    s.loft(rings, lambda span, side: (fore, colors[0], colors[1], colors[2], colors[2], colors[2])[side], ends=(colors[0], colors[0]) if lids else (False, False))


# The snapper: a deep-bodied biter of the shallows, 17 long.


def snapper():
    s = Solid("snapper", "A snapper of the shallows: deep and short, with an underbite.")
    c = CRIMSON
    gullet = shifted(c[0], 0, -6)
    rings = [
        hull(6.8, 0.75, 0.75, 0, 0.85, roof=0.55),
        hull(5.7, 1.35, 1.65, 0, 0.75, roof=0.4),
        hull(4.0, 1.85, 2.6, 0, 0.6, roof=0.2),
        hull(3.4, 1.98, 2.85, 1.9, 0.5),
        hull(2.0, 2.2, 3.3, 2.35, 0.45),
        hull(1.75, 1.95, 3.35, 2.3, 0.45),
        hull(-0.6, 2.05, 3.35, 2.5, 0.4),
        hull(-3.0, 1.62, 2.75, 2.15, 0.3),
        hull(-5.6, 0.9, 1.6, 1.2, 0.3),
        hull(-8.0, 0.4, 0.9, 0.8, 0.2),
    ]
    s.loft(rings, hide(c, stripes=(0, 1, 2, 3, 6, 8), mouth=(0, 1, 2), gills=(4,), inside=gullet), ends=(c[3], c[1]))
    # A back fin of spines, and one under.
    spines = [(1.9, 5.5), (0.7, 6.4), (-0.5, 5.9), (-1.6, 6.8), (-2.9, 5.6), (-3.8, 5.8), (-5.0, 4.4), (-6.2, 4.0)]
    roots = [(x, 0, along_hull(rings, x, 0)[2] - 0.2) for x in (2.6 - k * 7.2 / 7 for k in range(8))]
    web(s, roots, [(x, 0, z) for x, z in spines], 0.32, c[1], c[2], pleat=0.1)
    roots = [(x, 0, along_hull(rings, x, 5)[2] + 0.2) for x in (-1.0, -2.3, -3.6, -4.8)]
    web(s, roots, [(-2.6, 0, -4.4), (-3.6, 0, -3.7), (-4.6, 0, -4.1), (-6.2, 0, -2.8)], 0.25, c[1], c[2], pleat=0.14)
    hunter_eye(s, (4.5, 1.62, 1.85), (0.25, 1, 0.3), 0.72, BLACK, EYE, c[1])
    lip = [rings[2][3], rings[1][3], rings[0][3], rings[0][7], rings[1][7], rings[2][7]]
    half = [(0.03, 0.13, 1.1), (0.15, 0.25, 1.15), (0.28, 0.41, 1.7)]
    fang_row(s, lip, half + [(1 - b, 1 - a, long) for a, b, long in half], (0.15, 0, -1, 0.1), (3.5, 0, 0))
    return s


def snapper_jaw():
    s = Solid("snapper_jaw", "A snapper's lower jaw, which the game opens about y; it hinges at (3.6, 0, 0).")
    c = CRIMSON
    rings = [jaw_ring(0, 1.4, 0.2, -1.6), jaw_ring(2.5, 1.3, 0.15, -1.4), jaw_ring(4.0, 0.9, 0.35, -0.8), jaw_ring(4.6, 0.4, 0.55, -0.2)]
    s.loft(rings, jaw_skin(c[3], c[3], PALE, shifted(c[0], 0, -6)), ends=(c[0], c[3]))
    lip = [rings[1][0], rings[2][0], rings[3][0], rings[3][4], rings[2][4], rings[1][4]]
    half = [(0.0, 0.13, 0.9), (0.15, 0.28, 1.0), (0.31, 0.45, 1.05)]
    fang_row(s, lip, half + [(1 - b, 1 - a, long) for a, b, long in half], (0.1, 0, 1, 0.1), (2, 0, 0))
    return s


# The lancer: a long rusher of the slope, 44 long.


def lancer():
    s = Solid("lancer", "A lancer of the slope: long and lean, with a bone lance and a back fin like a sail.")
    c = AZURE
    bone = ("e", None)
    s.lathe([(26, 0, 0), (19, 0.36, 0.3), (13.5, 0.62, 0.52), (10.4, 1.0, 0.8, 0, 0.1)], 6, lambda span, side: TOOTH if span == 0 else bone, ends=(False, False))
    # The short bill under it.
    s.tube([(14.6, 0, -0.75), (11.6, 0, -0.85), (8.6, 0, -0.8)], [0, 0.42, 0.75], 5, shifted(bone, 0, -6), ends=(False, False))
    rings = [
        hull(11.3, 0.9, 0.85, 0.5, 0.05),
        hull(9.4, 1.4, 1.75, 1.2, 0.1),
        hull(6.9, 2.05, 2.75, 2.0, 0.15),
        hull(4.4, 2.55, 3.4, 2.6, 0.2),
        hull(4.1, 2.25, 3.4, 2.55, 0.2),
        hull(0.0, 2.5, 3.6, 2.85, 0.2),
        hull(-5.0, 2.25, 3.15, 2.6, 0.15),
        hull(-10.0, 1.55, 2.25, 1.9, 0.1),
        hull(-14.6, 0.8, 1.15, 1.05, 0.0),
        hull(-17.6, 0.45, 0.8, 0.8, 0.0),
    ]
    s.loft(rings, hide(c, stripes=(5, 7), gills=(3,)), ends=(c[0], c[1]))
    # The sail, its rays rising to the first third.
    edge = [(3.4, 6.9), (2.0, 9.3), (0.2, 10.4), (-1.6, 9.5), (-3.4, 9.5), (-5.4, 8.1), (-7.4, 7.8), (-9.5, 6.2), (-11.6, 5.2)]
    roots = [(x, 0, along_hull(rings, x, 0)[2] - 0.25) for x in (4.3 - k * 13.8 / 8 for k in range(9))]
    web(s, roots, [(x, 0, z) for x, z in edge], 0.36, c[1], c[2], pleat=0.1)
    roots = [(x, 0, along_hull(rings, x, 5)[2] + 0.2) for x in (-8.0, -9.7, -11.4, -13.0)]
    web(s, roots, [(-11.0, 0, -5.8), (-12.2, 0, -4.7), (-13.6, 0, -4.4), (-15.6, 0, -2.6)], 0.25, c[1], c[2], pleat=0.2)
    hunter_eye(s, (7.8, 1.7, 1.15), (0.3, 1, 0.25), 0.9, BLACK, EYE, c[1])
    for side in (-1, 1):
        for x in (3.3, 2.4):
            p, q = (along_hull(rings, x, k) for k in (2, 3))
            s.flat((x, side * (p[1] + 0.05), p[2]), (x - 0.5, side * (p[1] + 0.05), p[2] - 0.2), (x - 0.4, side * (q[1] + 0.06), q[2] + 0.1), c[0])
    return s


# The maw: a mouth of the trench with a body behind it, 52 long.

MAW_MOUTH = ("1", (-10, -5))


def maw():
    s = Solid("maw", "A maw of the trench: a barrel of a body, a lure on a stalk and lights down its flanks.")
    c, under = PLUM, ("4", (0, 12))
    rings = [
        hull(9.0, 11.1, 10.4, 7.8, 0.6),
        hull(2.0, 11.2, 10.5, 9.1, 0.1),
        hull(-5.0, 10.3, 9.7, 8.5),
        hull(-12.0, 7.7, 7.8, 7.0),
        hull(-21.5, 4.0, 4.7, 4.2),
        hull(-30.4, 1.0, 1.8, 1.6),
    ]
    s.loft(rings, hide(c, belly=under, stripes=(1, 3)), ends=(False, c[1]))
    # The throat, and over it the upper jaw: a hood with a roof.
    neck = rings[0]
    s.loft([neck, [(3.0, 0, 0.5)]], BLACK, ends=(False, False))
    arch = neck[3:0:-1] + [neck[0]] + neck[:6:-1]
    half = lambda x, *p: [(x, y, z) for y, z in p] + [(x, -y, z) for y, z in p[-2::-1]]
    brow = half(12.8, (10.0, -0.2), (10.2, 4.3), (6.7, 8.9), (0, 10.3))
    rim = half(15.5, (8.4, 1.3), (8.2, 4.4), (5.2, 7.5), (0, 8.7))
    gum = rim[:1] + half(14.9, (7.4, 4.2), (4.5, 6.7), (0, 7.6)) + rim[-1:]
    roof = arch[:1] + half(9.0, (8.8, 3.0), (5.4, 6.9), (0, 8.2)) + arch[-1:]
    hood = lambda span, side: c[1] if side in (2, 3) else c[2] if side in (1, 4) else c[3]
    s.loft([arch, brow, rim], hood, closed=False, ends=(False, False))
    s.loft([rim, gum], ("4", (0, 6)), closed=False, ends=(False, False))
    s.loft([gum, roof], MAW_MOUTH, closed=False, ends=(False, False))
    teeth = [(0.0, 0.1, 2.8), (0.1, 0.21, 3.4), (0.21, 0.34, 5.0), (0.34, 0.45, 3.4), (0.45, 0.55, 4.0)]
    teeth += [(1 - b, 1 - a, long) for a, b, long in teeth[:4]]
    fang_row(s, [tuple((p[n] + q[n]) / 2 for n in range(3)) for p, q in zip(rim, gum)], teeth, (0.45, 0, -1, 0.05), (9, 0, 2))
    hunter_eye(s, (12.0, 8.9, 6.5), (0.3, 1, 0.5), 1.6, BLACK, "6", c[1])
    # The lure.
    s.tube([(8.0, 0, 10.0), (9.2, 0, 15.6), (14.4, 0, 19.6), (20.9, 0, 18.2)], [1.0, 0.58, 0.42, 0.25], 4, c[1], ends=(False, False))
    s.ball((21.4, 0, 17.4), (1.7, 1.7, 2.1), LAMP, sides=5, levels=2)
    for x, high in ((3, 15.4), (-4, 14.6), (-11, 12.0), (-17, 9.6)):
        a, b = (along_hull(rings, x + off, 0) for off in (2.4, -3.4))
        foot = [(a[0], 0, a[2] - 0.2), (b[0], 0.9, b[2] - 0.5), (b[0], -0.9, b[2] - 0.5)]
        s.loft([foot, [(x - 4.4, 0, high)]], c[0], ends=(False, False))
    # Lights down its flanks.
    for side in (-1, 1):
        for k in range(5):
            x = 4 - k * 6.4
            p, q = along_hull(rings, x, 2), along_hull(rings, x, 3)
            t = (p[2] + 0.6) / (p[2] - q[2])
            y = p[1] + (q[1] - p[1]) * t
            s.quad(*[(x + a, side * (y + 0.3 + a * 0.09 * k), -0.6 + b) for a, b in ((1, 0), (0, 0.75), (-1, 0), (0, -0.75))], lit("6"))
    return s


def maw_jaw():
    s = Solid("maw_jaw", "A maw's lower jaw, which the game opens about y; it hinges at (9, 0, -4).")
    c, under = PLUM, ("4", (0, 12))
    rings = [jaw_ring(*of, 0.12) for of in ((0, 9.6, 1.0, -5.2), (3.8, 9.3, 1.2, -4.9), (7.4, 7.8, 1.6, -3.7), (10.0, 5.2, 2.0, -2.1), (11.15, 2.2, 2.3, -0.6))]
    s.loft(rings, jaw_skin(("4", (0, 6)), c[2], under, MAW_MOUTH), ends=(MAW_MOUTH, c[3]))
    lip = [tuple((ring[k][n] + ring[m][n]) / 2 for n in range(3)) for k, m, order in ((0, 1, rings), (4, 3, rings[::-1])) for ring in order]
    teeth = [(0.04, 0.13, 2.6), (0.14, 0.24, 3.2), (0.25, 0.34, 2.8), (0.345, 0.45, 4.1)]
    fang_row(s, lip, teeth + [(0.46, 0.54, 2.6)] + [(1 - b, 1 - a, long) for a, b, long in teeth], (-0.06, 0, 1, 0.03), (5, 0, 0), 0.2)
    return s


# The coiler: an eel of the caves, a head and a chain of links.

EEL_BELLY = ("c", (30, 0))


def coiler_head():
    s = Solid("coiler_head", "A coiler's head, an eel of the caves; its neck is at its origin.")
    c = MOSS
    rings = [
        hull(8.6, 0.7, 0.6, 0, 0.75, roof=0.5),
        hull(7.2, 1.3, 1.2, 0, 0.65, roof=0.3),
        hull(4.6, 1.95, 2.05, 0, 0.45, roof=0.0),
        hull(2.0, 2.35, 2.5, 0, 0.25, roof=-0.35),
        hull(1.4, 2.4, 2.55, 2.2, 0.15),
        hull(-1.0, 2.25, 2.55, 2.2),
        # Round behind, so that the neck turns on it with no gap.
        hull(-2.5, 1.5, 1.7, 1.45),
    ]
    s.loft(rings, hide(c, belly=EEL_BELLY, stripes=(1, 2), mouth=(0, 1, 2, 3)), ends=(c[3], c[1]))
    hunter_eye(s, (4.9, 1.72, 1.55), (0.25, 1, 0.35), 0.68, BLACK, AMBER, c[1])
    for side in (-1, 1):
        s.gem((8.3, side * 0.45, 1.2), (0.3, 0.2, 0.2), c[0])
        # The holes of its gills.
        for x in (0.7, -0.3):
            s.quad((x + 0.3, side * 2.42, 0.5), (x, side * 2.44, 0.8), (x - 0.3, side * 2.42, 0.2), (x, side * 2.42, -0.6), c[0])
    crest = [(0.6, 0, 3.9), (-0.3, 0, 4.9), (-1.2, 0, 4.5), (-2.0, 0, 5.2), (-3.0, 0, 4.2)]
    web(s, [(1.6 - k * 0.8, 0, z) for k, z in enumerate((2.5, 2.5, 2.4, 2.2, 1.7))], crest, 0.3, c[1], c[2], pleat=0.16)
    lip = [rings[2][3], rings[1][3], rings[0][3], rings[0][7], rings[1][7], rings[2][7]]
    half = [(0.06, 0.14, 1.0), (0.18, 0.26, 1.1), (0.31, 0.41, 1.5)]
    fang_row(s, lip, half + [(1 - b, 1 - a, long) for a, b, long in half], (0.1, 0, -1, 0.1), (4, 0, 0))
    return s


def coiler_jaw():
    s = Solid("coiler_jaw", "A coiler's lower jaw; it hinges at (1.5, 0, -0.8).")
    c = MOSS
    rings = [jaw_ring(0, 1.9, 0.3, -1.7), jaw_ring(3.8, 1.5, 0.25, -1.35), jaw_ring(6.0, 0.8, 0.4, -0.6), [(6.8, 0, 0.45)]]
    s.loft(rings, jaw_skin(c[3], c[2], EEL_BELLY, BLACK), ends=(BLACK, None))
    lip = [rings[1][0], rings[2][0], rings[2][4], rings[1][4]]
    half = [(0.0, 0.12, 0.9), (0.24, 0.38, 1.15)]
    fang_row(s, lip, half + [(1 - b, 1 - a, long) for a, b, long in half], (0.1, 0, 1, 0.1), (3, 0, 0))
    return s


def coiler_link():
    s = Solid("coiler_link", "A link of a coiler's body, 6 long, its front at its origin; the game sizes each smaller toward the tail.")
    c = MOSS
    # Its hind end is round, so that the next turns on it with no gap.
    rings = [hull(0.8, 2.0, 2.3, 2.0), hull(-1.6, 2.25, 2.55, 2.2), hull(-4.4, 2.25, 2.55, 2.2), hull(-6.3, 1.95, 2.25, 1.95), hull(-7.3, 1.3, 1.5, 1.3)]
    s.loft(rings, hide(c, belly=EEL_BELLY, stripes=(1,)), ends=(False, c[1]))
    web(s, [(0.7, 0, 2.2), (-1.7, 0, 2.4), (-4.0, 0, 2.4), (-6.4, 0, 2.1)], [(-0.5, 0, 4.2), (-2.9, 0, 4.6), (-4.9, 0, 4.1), (-7.4, 0, 4.4)], 0.3, c[1], c[2], pleat=0.2)
    for side in (-1, 1):
        stud(s, (-3, side * 2.25, 0.3), (0, side, 0), (0.75, 0.5), 0.28, AMBER)
    return s


def coiler_tip():
    s = Solid("coiler_tip", "The end of a coiler's tail, 9 long.")
    c = MOSS
    s.loft([hull(0.6, 1.9, 2.2, 1.9), hull(-3.0, 1.35, 1.65, 1.4), hull(-6.2, 0.6, 0.8, 0.7), [(-9, 0, 0)]], hide(c, belly=EEL_BELLY, stripes=(1,)), ends=(False, None))
    web(s, [(0.4, 0, 2.1), (-2.2, 0, 1.7), (-5.0, 0, 0.9), (-7.6, 0, 0.2), (-8.9, 0, 0)], [(-0.6, 0, 4.2), (-3.4, 0, 4.0), (-6.0, 0, 3.0), (-8.2, 0, 3.1), (-9.6, 0, 1.6)], 0.22, c[1], c[2], pleat=0.16)
    web(s, [(-2, 0, -1.5), (-4.6, 0, -0.9), (-7.0, 0, -0.4), (-8.9, 0, 0)], [(-4.2, 0, -2.4), (-6.2, 0, -2.2), (-7.9, 0, -2.2), (-9.6, 0, 1.6)], 0.2, c[1], c[2], pleat=0.14)
    return s


# The clamper: a crab of the wrecks, that walks.


def clamper():
    s = Solid("clamper", "A clamper, a crab of the wrecks: its shell, eyes and lights, its origin in its middle, 6 over the ground.")
    c = EMBER

    def shell(span, side):
        if span == 0:
            return PALE
        # Ridges run in from every other corner of the rim.
        if span == 1:
            return c[0]
        return c[2] if span == 2 else (c[1] if side % 3 == 1 else c[2]) if span == 3 else c[2] if side % 3 == 1 else c[3]

    s.lathe(
        [(-2.4, 4.2, 4.8), (-1.0, 6.4, 7.7), (0.5, 7.08, 8.55), (1.9, 6.2, 7.6), (3.7, 4.2, 5.2, -0.5, 0), (4.6, 1.8, 2.4, -0.8, 0)],
        12,
        shell,
        axis="z",
        phase=TAU / 24,
        ends=(PALE, c[3]),
    )

    def half():
        s.tube([(6.0, 2.1, 1.0), (7.0, 2.4, 2.5), (7.7, 2.65, 3.8)], [0.55, 0.38, 0.45], 4, c[1], ends=(False, False))
        s.ball((7.8, 2.7, 4.4), 0.9, EYE, sides=6, levels=3)
        for off in (-0.24, 0.24):
            for z in (3.86, 4.94):
                s.flat((8.55, 2.7, z), (8.75, 2.7, 4.4), (8.62, 2.7 + off, 4.4), BLACK)
        # The thorns of the rim, longer toward the side.
        for turn, long in ((38, 1.5), (62, 2.3), (84, 2.9), (106, 2.4), (128, 1.5)):
            a, b, m = (math.radians(turn + off) for off in (-8, 8, 3))
            on = lambda t, far=0.0: ((6.9 + far) * math.cos(t), (8.35 + far) * math.sin(t))
            s.loft([[(*on(a), 0.5), (*on((a + b) / 2, -0.3), 1.4), (*on(b), 0.5), (*on((a + b) / 2, -0.2), -0.4)], [(*on(m, long), 1.0)]], c[0], ends=(False, False))
        # Its mouth's plates.
        s.loft([[(5.6, 0.1, 0.2), (7.2, 0.1, 0.1), (6.9, 2.0, 0.1), (5.4, 2.2, 0.2)], [(5.4, 0.2, -1.4), (7.4, 0.2, -1.2), (6.6, 1.3, -1.5), (5.2, 1.6, -1.6)]], c[1], (c[1], c[0]))

    s.both(half)
    return s


def clamper_leg():
    s = Solid("clamper_leg", "A clamper's leg for +y, from its hip at its origin, out and down to the ground at (0, 9, -5).")
    c = EMBER
    # A thick thigh, a knee that stands out, and a shin to a point.
    s.tube([(0, 0, 0), (0, 2.2, 2.0), (0, 4.5, 3.25), (0, 5.5, 2.5), (0, 7.2, -0.6), (0, 9.05, -5.0)], [0.95, 1.03, 0.85, 1.0, 0.62, 0], 4, lambda span, _side: (c[2], c[2], c[1], c[1], c[0])[span], ends=(False, False))
    return s


def claw_finger(s, rings, colors, tip):
    """A finger of a claw: rings of six corners along +x, each its two edges
    and how thick, to a point."""
    made = []
    for x, low, high, thick in rings:
        wide = high - low
        made.append([(x, high, 0.1), (x, high - wide * 0.3, 0.1 + thick), (x, low + wide * 0.2, 0.1 + thick * 0.75), (x, low, 0.1), (x, low + wide * 0.2, 0.1 - thick * 0.75), (x, high - wide * 0.3, 0.1 - thick)])
    s.loft(made + [[tip]], lambda span, side: colors[min(span, len(colors) - 1)])


def clamper_claw():
    s = Solid("clamper_claw", "A clamper's claw arm, from its shoulder at its origin, reaching ahead.")
    c = EMBER
    s.tube([(0, 0, 0), (2.9, 2.3, 0.75), (4.6, 2.2, 0.7), (6.4, 1.0, 0.3)], [1.0, 1.25, 0.95, 0.9], 5, lambda span, _side: c[2] if span == 1 else c[1], ends=(None, False))
    claw_finger(s, [(5.9, 0.2, 1.9, 0.9), (7.6, -0.25, 2.8, 1.2), (9.8, 0.1, 2.8, 1.2), (12.0, 0.45, 2.4, 1.0), (13.7, 0.3, 1.5, 0.65)], [c[2], c[2], c[2], c[1], c[0]], (15.0, -0.4, 0.1))
    claw_finger(s, [(7.0, -1.9, -0.2, 0.8), (9.2, -2.6, -0.45, 0.95), (11.8, -2.45, -0.65, 0.75)], [c[3], c[3], c[0]], (14.0, -1.2, 0.1))
    for x, edge, long in ((9.4, 0.15, 0.6), (10.8, 0.4, 0.7), (12.2, 0.55, 0.7)):
        fang(s, (x - 0.5, edge, 0.1), (x + 0.5, edge, 0.1), (x + 0.1, edge - long, 0.1), 0.35, (x, edge, -1))
    return s


# The emberwing: a ray of the vents.


def emberwing():
    s = Solid("emberwing", "An emberwing, a ray of the vents: its body and tail, lit from under.")
    c = ABYSS
    rings = [
        hull(14.0, 1.9, 0.6, 0.5),
        hull(12.2, 4.0, 1.4, 0.9),
        hull(9.0, 5.4, 2.1, 1.3),
        hull(3.0, 5.6, 2.8, 1.6),
        hull(-3.0, 5.6, 2.6, 1.6),
        hull(-8.0, 5.2, 1.9, 1.4),
        hull(-10.6, 2.7, 1.2, 0.9),
        hull(-13.0, 1.0, 0.8, 0.6),
    ]
    plain = hide(c, belly=c[2])
    s.loft(rings, lambda span, side: ORANGE_GLOW if side in (4, 5) and span in (2, 3, 4) else plain(span, side), ends=(BLACK, False))
    # Lit slits across its back.
    for side in (-1, 1):
        for k in range(3):
            x = 7.2 - k * 4.4
            places = [(x, 1.0), (x - 0.9, 2.5), (x - 2.4, 3.7), (x - 3.2, 3.5), (x - 2.3, 2.2), (x - 1.5, 1.0)]
            at = [over(s, px, side * py, 0.12) for px, py in places]
            s.quad(at[0], at[1], at[4], at[5], ORANGE_GLOW)
            s.quad(at[1], at[2], at[3], at[4], ORANGE_GLOW)
    s.tube([(-12.0, 0, 0), (-17, 0, 0.5), (-24, 0, 0.8), (-34, 0, 0)], [0.85, 0.6, 0.36, 0.0], 4, c[1], ends=(False, False))

    def horn():
        # One each side of its mouth, curled under.
        s.loft(
            [
                [(11.6, 4.3, 0.5), (13.2, 1.7, 0.45), (13.2, 1.7, -0.45), (11.6, 4.3, -0.5)],
                [(14.6, 4.6, 0.25), (15.4, 2.7, 0.3), (15.4, 2.7, -0.3), (14.6, 4.6, -0.3)],
                [(17.6, 3.1, -0.6)],
            ],
            lambda span, side: c[2] if span else c[1],
        )

    s.both(horn)
    hunter_eye(s, (10.2, 4.3, 1.25), (0.3, 0.8, 0.8), 0.68, BLACK, AMBER)
    return s


ORANGE_GLOW = lit(("s", (-22, -4)))


def emberwing_wing():
    s = Solid("emberwing_wing", "An emberwing's inner wing for +y, from its root at its origin to its joint at (0, 9, 0).")
    c = ABYSS
    vane(s, [(0, 9, -8, 0.75, 0.55), (3, 8.7, -7.1, 0.65, 0.5), (6, 7.5, -6.7, 0.5, 0.4), (9, 5.5, -7, 0.3, 0.25)], (c[1], c[1], c[2]), ORANGE_GLOW)
    at = [over(s, x, y, 0.1) for x, y in ((3.2, 1.0), (1.2, 1.0), (1.0, 4.8), (2.6, 4.8), (0.4, 8.6), (1.4, 8.6))]
    s.quad(at[0], at[1], at[2], at[3], ORANGE_GLOW)
    s.quad(at[3], at[2], at[4], at[5], ORANGE_GLOW)
    return s


def emberwing_tip():
    s = Solid("emberwing_tip", "An emberwing's outer wing for +y, from the joint.")
    c = ABYSS
    chords = [(0, 5.5, -7, 0.3, 0.25), (3.6, 3.4, -7.4, 0.26, 0.2), (7.4, -0.5, -8.3, 0.2, 0.15), (10.4, -4.8, -9.1, 0.12, 0.1), (12.5, -9.5, -9.5, 0, 0)]
    vane(s, chords[:3], (c[1], c[1], c[1]), ORANGE_GLOW, plug=0.35, lids=False)
    vane(s, chords[2:], (c[2], c[2], c[2]), lids=False)
    return s


# The skate: a calm ray of the reef, 40 across.

SKATE = [("a", (-4, -4)), ("b", (-6, 0)), ("c", (-6, 0)), ("d", None)]


def skate():
    s = Solid("skate", "A skate, a calm ray of the sand: its body and tail.")
    c = SKATE
    rings = [
        hull(11.0, 0.6, 0.4, 0.3),
        hull(9.4, 2.7, 0.95, 0.6),
        hull(7.0, 3.7, 1.6, 0.9),
        hull(0.0, 3.8, 2.1, 1.1),
        hull(-5.0, 3.7, 1.6, 1.0),
        hull(-8.4, 2.9, 1.0, 0.8),
        hull(-10.5, 0.8, 0.6, 0.4),
    ]
    s.loft(rings, hide(c), ends=(c[1], False))
    hunter_eye(s, (6.5, 2.0, 1.55), (0.25, 0.75, 1), 0.55, c[0], AMBER)
    for side in (-1, 1):
        for x, y in ((3.0, 1.5), (-0.6, 2.0), (-4.0, 1.6)):
            stud(s, over(s, x, side * y), (0, side * 0.2, 1), (0.75, 0.6), 0.2, c[3])
    # Thorns down its back and its tail, and two small fins near the tail's end.
    s.tube([(-9.8, 0, 0), (-14, 0, 0.45), (-20, 0, 0.55), (-28, 0, 0)], [0.62, 0.45, 0.3, 0.0], 4, c[1], ends=(False, False))
    for x, high in ((-6.5, 0.5), (-8.8, 0.55), (-11.4, 0.5), (-13.8, 0.45)):
        p = over(s, x, 0)
        s.loft([[(x + 0.6, 0, p[2] - 0.1), (x - 0.3, 0.3, p[2] - 0.2), (x - 0.3, -0.3, p[2] - 0.2)], [(x - 0.8, 0, p[2] + high)]], c[0], ends=(False, False))
    for x, high in ((-17.0, 2.6), (-21.4, 2.1)):
        s.loft([[(x, 0, 0.7), (x - 1.8, 0.16, 0.6), (x - 3.0, 0, 0.55), (x - 1.8, -0.16, 0.6)], [(x - 2.9, 0, high)]], c[0], ends=(False, False))
    return s


def skate_wing():
    s = Solid("skate_wing", "A skate's inner wing for +y, from its root at its origin to its joint at (0, 8, 0).")
    c = SKATE
    vane(s, [(0, 8.6, -8, 0.5, 0.45), (2.8, 7.6, -7.7, 0.5, 0.35), (5.6, 5.7, -7.2, 0.36, 0.25), (8, 3.4, -6.5, 0.22, 0.15)], (c[1], c[1], PALE), c[2], edge=1.4)
    for x, y in ((3.0, 2.0), (-2.0, 3.0), (0.6, 5.4)):
        stud(s, over(s, x, y), (0, 0, 1), (0.95, 0.75), 0.14, c[3])
    return s


def skate_tip():
    s = Solid("skate_tip", "A skate's outer wing for +y, from the joint.")
    c = SKATE
    vane(s, [(0, 3.4, -6.5, 0.22, 0.15), (3.2, 0.9, -6.2, 0.17, 0.12), (6.2, -2.0, -5.6, 0.12, 0.08), (8.5, -4.6, -4.6, 0, 0)], (c[2], c[2], c[2]), plug=0.3, edge=1.2)
    return s


# The cinder: armored and low, of the vents, 26 long.


def plate_ring(x, wide, high, dz, low):
    """Nine corners round a cinder's plate: seven over it, 3 the back, and two under."""
    over = [(x, wide * math.cos(math.pi * k / 6), dz + high * math.sin(math.pi * k / 6)) for k in range(7)]
    return over + [(x, -wide * 0.6, dz - low), (x, wide * 0.6, dz - low)]


def cinder():
    s = Solid("cinder", "A cinder of the vents: a low back of plates with the heat showing between them; its origin is 4 over the ground.")
    c = ABYSS
    under = ("u", (14, -8))
    plates = [(9.5, 4.6, 3.2), (4.2, 6.4, 4.8), (-1.8, 6.8, 5.2), (-7.4, 5.4, 4.2), (-12.0, 3.2, 2.8)]
    for k, (x, wide, high) in enumerate(plates):
        # Its hind edge turned in over the heat between it and the next.
        rings = [plate_ring(x + 3.4, wide * 0.84, high * 0.84, -0.6, 2.0), plate_ring(x - 2.3, wide, high, -0.6, 2.4), plate_ring(x - 2.9, wide * 0.93, high * 0.93, -0.6, 2.2)]
        back = c[1] if k % 2 else ("K", (0, 4))

        def key(span, side):
            if side > 5:
                return under
            if span == 1:
                return c[3]
            return back if side in (1, 2, 3, 4) else c[2]

        # Under, one face runs from its front to its hind edge.
        s.loft([ring_[:7] for ring_ in rings], key, ends=(False, False), closed=False)
        for a, b in ((6, 7), (7, 8), (8, 0)):
            s.quad(rings[0][a], rings[0][b], rings[2][b], rings[2][a], under)
        for a in (0, 6):
            s.flat(rings[0][a], rings[1][a], rings[2][a], under)
        for ring_ in (rings[0], rings[2]):
            s.fan(ring_, EMBER_LINE)
        # A thorn on the back of each and one at either side of it.
        s.loft([[(x + 1.2, 0, high * 0.9 - 0.6), (x - 1.9, 0.55, high * 0.93 - 0.6), (x - 1.9, -0.55, high * 0.93 - 0.6)], [(x - 3.4, 0, high + 1.8)]], lambda span, side: c[2] if side == 1 else c[3], ends=(False, False))
        for side in (-1, 1):
            s.loft([[(x + 1.0, side * wide * 0.94, -0.5), (x - 1.9, side * wide * 0.97, 0.3), (x - 1.9, side * wide * 0.97, -1.1)], [(x - 3.4, side * (wide + 2.4), -1.4)]], lambda span, side: c[2] if side == 0 else c[0], ends=(False, False))
    # The head, a wedge with a brow over its eyes.
    s.loft([plate_ring(15.6, 1.7, 0.9, -1.0, 0.7), plate_ring(14.6, 2.5, 1.5, -0.95, 1.1), plate_ring(12.6, 3.5, 2.4, -0.8, 1.6)], lambda span, side: under if side == 7 else c[2] if side in (2, 3) else c[1], ends=(EMBER_LINE, False))
    for side in (-1, 1):
        x, y, z = 13.7, 2.95, 0.55
        turns = [TAU * k / 6 for k in range(6)]
        out = lambda a, r, rise: (x + r * math.cos(a) + rise * 0.9, side * (y + rise - r * math.sin(a) * 0.35), z + r * math.sin(a))
        s.loft([[out(a, 0.95, -0.8) for a in turns], [out(a, 0.68, 0.14) for a in turns], [out(0, 0, 0.42)]], lambda span, k: AMBER if span else BLACK, ends=(False, False))
    # The tail, in joints, and its sting.
    s.tube([(-14.3, 0, -0.4), (-17, 0, 0.0), (-19.2, 0, 1.1), (-21, 0, 3.4)], [1.7, 1.25, 0.85, 0.0], 5, lambda span, side: c[3] if span == 2 else c[2] if side < 3 else c[1], ends=(False, False))
    return s


EMBER_LINE = lit(("s", (-24, -2)))


def cinder_leg():
    s = Solid("cinder_leg", "A cinder's leg for +y, from its hip at its origin, to the ground at (0, 5, -3.4).")
    c = ABYSS
    s.tube([(0, 0, 0), (0, 2.3, 0.85), (0, 3.2, 1.33), (0, 4.2, -1.0), (0, 5.2, -3.48)], [1.0, 0.74, 0.95, 0.55, 0.0], 6, lambda span, side: c[2] if span == 0 else c[3] if span == 1 else c[1] if span == 2 else c[0], ends=(c[1], False))
    return s


def cinder_jaw():
    s = Solid("cinder_jaw", "A cinder's side jaw for +y, at (15, 1.6, -1.2): it opens about z.")
    bone, dark = ("e", (0, -8)), ("e", (-4, -18))
    # A bowed blade, thick over its root, its edge inside.
    rings = []
    for x, inner, outer, high in ((0, -0.6, 0.8, 0.5), (1.1, -0.25, 1.4, 0.6), (2.9, 0.1, 1.25, 0.5), (4.1, -0.3, 0.45, 0.32)):
        middle = inner + (outer - inner) * 0.55
        rings.append([(x, outer, 0), (x, middle, high), (x, inner, 0), (x, middle, -high)])
    s.loft(rings + [[(5.0, -0.8, 0)]], lambda span, side: dark if side in (1, 2) else bone, ends=(dark, False))
    for x, y in ((1.5, -0.05), (2.7, 0.08)):
        s.loft([[(x + 0.45, y + 0.15, 0), (x - 0.45, y + 0.1, 0.26), (x - 0.45, y + 0.1, -0.26)], [(x + 0.3, y - 0.8, 0)]], TOOTH, ends=(False, False))
    return s


# The warden: the old one of the trench, 210 long, a head and a chain of links.

TRENCH = ("5", (20, -18))
WEB, RAY = "5", ("5", (4, -12))
OLD_BONE = (("e", (0, -10)), ("e", (-4, -20)))


def halved(x, crown, *right, low):
    """A ring of ten corners: the crown, four down starboard, the middle under, and port up again."""
    return [(x, 0, crown)] + [(x, y, z) for y, z in right] + [(x, 0, low)] + [(x, -y, z) for y, z in right[::-1]]


def warden_head():
    s = Solid("warden_head", "The warden's head, the great serpent of the trench: 60 long, horned, its neck at its origin.")
    c = ABYSS
    rings = [
        halved(58, 9.4, (2.4, 9.8), (4.4, 8.6), (5.0, 7.0), (4.0, 5.5), low=5.8),
        halved(52, 12.2, (4.2, 13.0), (7.6, 10.8), (8.8, 7.8), (7.6, 4.6), low=5.2),
        halved(41, 14.6, (5.4, 16.4), (11.2, 13.4), (12.4, 8.0), (11.8, 2.6), low=4.0),
        # The plate of its brow lies over that of its snout.
        halved(40, 16.2, (6.0, 18.0), (12.8, 15.0), (12.6, 8.4), (11.9, 2.4), low=4.0),
        halved(28, 18.6, (7.2, 20.0), (15.8, 15.2), (15.0, 7.0), (15.4, -1.4), low=1.0),
        halved(16, 18.8, (8.0, 19.2), (16.0, 13.0), (16.9, 4.0), (15.6, -4.0), low=-2.0),
        halved(13, 18.9, (8.4, 18.6), (15.8, 12.0), (17.0, 2.6), (13.6, -7.6), low=-10.6),
        halved(-6, 15.0, (7.6, 13.2), (12.6, 7.4), (14.0, 0.0), (10.0, -9.2), low=-13.0),
    ]

    def key(span, side):
        side = min(side, 9 - side)
        if side == 4:
            return BLACK if span == 5 else TRENCH
        if span == 2 and side < 3:
            return c[0]
        if side == 0:
            return c[0] if span in (0, 4) else c[1]
        if side == 1:
            return c[1] if span in (0, 3, 6) else c[2]
        if side == 2:
            return c[2] if span != 4 else c[1]
        return c[3] if span != 5 else c[2]

    s.loft(rings, key, ends=(c[3], c[0]))
    # The crest, off the middle of its crown.
    for a, b, tip in ((4, 5, (16.5, 0, 27.4)), (5, 6, (7, 0, 29)), (6, 7, (-9, 0, 26))):
        fore, hind = rings[a][0], rings[b][0]
        if b == 6:
            hind = (6.0, 0, 17.4)
        elif a == 6:
            fore = (6.0, 0, 17.4)
        s.flat(fore, hind, tip, WEB)
    hull = rings
    for other in (False, True):
        way = -1 if other else 1
        # Horns in rings, swept back.
        s.tube([(21, way * 11.5, 14.5), (14.5, way * 17.6, 21.6), (3, way * 22.4, 26.4), (-14, way * 25, 29)], [3.3, 2.6, 1.6, 0.0], 6, lambda span, side: OLD_BONE[span == 0], ends=(False, False))
        s.tube([(6, way * 15, 8), (-7, way * 23.4, 10), (-24, way * 27, 8)], [2.8, 1.8, 0.0], 5, lambda span, side: OLD_BONE[0], ends=(False, False))
        # Its eyes: one great one with a slot, and two behind and under it.
        for n, (x, share, size) in enumerate(((36, 2.5, 2.5), (31.0, 2.84, 1.45), (26.4, 3.34, 1.2))):
            side = 9 - int(share) if other else int(share)
            where = 1 - share % 1 if other else share % 1
            middle, far = on_hull(hull, x, side, where, 0.12), on_hull(hull, x, side, where, 1.12)
            out = tuple(far[n] - middle[n] for n in range(3))
            along = unit(tuple((1.0, 0, 0)[n] - out[0] * out[n] for n in range(3)))
            up = cross(out, along)
            up = up if up[2] > 0 else tuple(-v for v in up)
            put = lambda a, b, rise: tuple(middle[n] + (along[n] * a + up[n] * b + out[n] * rise) * size for n in range(3))
            # Slanted to the nose, the great one with a heavy lid that cuts it off.
            sides = 6 if n else 8
            edge = [(1.3 * math.cos(TAU * k / sides), 0.86 * math.sin(TAU * k / sides)) for k in range(sides)]
            s.loft([[put(a, (b if n else min(b, 0.34)) - a * 0.28, -0.1) for a, b in edge], [put(0, 0, 0.42)]], lit("6" if n else "7"), ends=(False, False))
            if n == 0:
                s.quad(put(-0.24, 0, 0.45), put(0, 0.34, 0.45), put(0.24, -0.06, 0.45), put(0, -0.66, 0.36), BLACK)
        # Its teeth along the lip, a long one and a short one by turns.
        for k in range(8):
            x = 55.5 - k * 4.4
            lip = on_hull(hull, x, 5 if other else 4, 0.94 if other else 0.06)
            long = (4.6, 9.4, 5.0, 10.4, 4.8, 9.0, 4.4, 7.2)[k]
            wide = 2.0 if k % 2 else 1.35
            y, z = lip[1], lip[2] + 0.5
            tip = (x - long * 0.1, y - way * 0.5, z - long)
            if k % 2:
                s.loft([[(x + wide, y, z), (x - wide, y + way * 0.3, z), (x, y - way * 1.7, z)], [tip]], TOOTH, ends=(False, False))
            else:
                s.flat((x + wide, y, z), (x - wide, y, z), tip, TOOTH)
    return s


def warden_jaw():
    s = Solid("warden_jaw", "The warden's lower jaw; it hinges at (14, 0, -6).")
    c = ABYSS
    gum, tongue = ("5", (30, -12)), ("u", (-10, -12))
    rings = []
    for x, wide, top, low in ((0, 14, 2, -5), (10, 13.4, 2.1, -4.9), (21, 11.2, 2.8, -3.8), (32, 8.2, 3.8, -1.8), (39, 5.2, 5.1, 1.4), (42, 2.6, 6.0, 3.9)):
        high = top - low
        right = [(wide, top), (wide * 0.96, top - high * 0.42), (wide * 0.6, low + high * 0.06)]
        inner = [(wide * 0.84, top), (wide * 0.56, top - high * 0.24)]
        rings.append([(x, y, z) for y, z in right] + [(x, 0, low)] + [(x, -y, z) for y, z in right[::-1]] + [(x, -y, z) for y, z in inner] + [(x, 0, top - high * 0.1)] + [(x, y, z) for y, z in inner[::-1]])

    def key(span, side):
        if side in (0, 5):
            return c[2] if span % 2 else c[1]
        if side in (1, 4):
            return c[1] if span % 2 else c[0]
        if side in (2, 3):
            return c[3]
        if side in (8, 9):
            return tongue if 0 < span < 4 else TRENCH
        return gum if side in (6, 11) else TRENCH

    s.loft(rings, key, ends=(BLACK, c[2]))
    for way in (-1, 1):
        for k in range(8):
            x = 39.6 - k * 4.4
            near = next((a, b) for a, b in zip(rings, rings[1:]) if a[0][0] <= x <= b[0][0])
            t = (x - near[0][0][0]) / (near[1][0][0] - near[0][0][0])
            y, z = (near[0][0][n] + (near[1][0][n] - near[0][0][n]) * t for n in (1, 2))
            y -= 0.9 - 0.3 * (k == 0)
            long = (5.0, 4.0, 7.0, 4.2, 7.8, 4.0, 6.2, 3.4)[k]
            wide = 1.15 if k % 2 else 1.8
            s.loft([[(x + wide, way * y, z - 0.3), (x - wide, way * (y + 0.4), z - 0.3), (x, way * (y - 1.5), z - 0.3)], [(x - long * 0.12, way * (y - 0.2), min(z + long, 10.4))]], TOOTH, ends=(False, False))
        # Barbs under its chin.
        for x, y, z, long in ((33, 4.4, -1.0, 5), (24, 6.0, -2.9, 6)):
            s.loft([[(x + 1.6, way * y, z + 0.4), (x - 1.6, way * (y - 1.0), z), (x - 1.6, way * (y + 1.2), z + 0.9)], [(x - long * 0.8, way * (y + 1.0), z - 6.0)]], OLD_BONE[0], ends=(False, False))
    return s


def old_ring(x, wide, high, low):
    """A ring of ten corners round the warden's body."""
    return halved(x, high, (wide * 0.5, high * 0.87), (wide * 0.87, high * 0.5), (wide, 0.0), (wide * 0.72, -low * 0.72), low=-low)


def old_hide(span, side):
    c = ABYSS
    side = min(side, 9 - side)
    if side < 2:
        return c[1] if span % 2 == 0 else c[0]
    return (c[2] if span % 2 == 0 else c[1]) if side == 2 else c[3] if side == 3 else TRENCH


def shingle(s, a, b, p, q, rise, key, edge):
    """A scale of armor: flush along its fore edge `a` to `b`, its hind edge `p` to `q` standing off by `rise`."""
    high = [tuple(v[n] + rise[n] for n in range(3)) for v in (p, q)]
    s.quad(a, b, high[1], high[0], key)
    s.quad(p, q, high[1], high[0], edge)
    s.flat(a, p, high[0], edge)
    s.flat(b, q, high[1], edge)


def warden_link():
    s = Solid("warden_link", "A link of the warden's body, 26 long, its front at its origin; the game sizes each smaller toward the tail.")
    c = ABYSS
    s.loft([old_ring(3, 13, 14, 12), old_ring(-12, 14.5, 15.5, 13), old_ring(-28, 12, 13, 11.5)], old_hide, ends=(False, False))
    # The shield on its back, its keel running out behind.
    fore, mid, hind = [(1, 0, 14.0), (0, 5.6, 12.8), (-9, 7.0, 13.2)], [(-9, 0, 18.5), (-9, 5.2, 16.6)], [(-27, 0, 17.0), (-24, 4.4, 15.4), (-22, 5.4, 12.6)]
    for way in (1, -1):
        at = lambda p: (p[0], p[1] * way, p[2])
        s.quad(at(fore[0]), at(fore[1]), at(mid[1]), at(mid[0]), c[2])
        s.quad(at(mid[0]), at(mid[1]), at(hind[1]), at(hind[0]), c[2] if way > 0 else shifted(c[2], 0, -2))
        s.flat(at(fore[1]), at(fore[2]), at(mid[1]), c[1])
        s.quad(at(fore[2]), at(hind[2]), at(hind[1]), at(mid[1]), c[1])
        s.quad(at(hind[0]), at(hind[1]), at(hind[2]), (-25, 0, 12.0), c[0])
        # Scales down the flank, over its lights and under them.
        for x in (-1.0, -12.5):
            for (y, z), (v, w), lift, key in (((9.4, 11.2), (13.0, 6.9), (-0.6, 1.0 * way, 0.9), c[2]), ((14.0, 1.9), (12.6, -5.2), (-0.6, 1.3 * way, -0.1), c[3])):
                swell = 1.0 if x > -5 else 1.03
                shingle(s, (x, way * y * swell, z * swell), (x, way * v * swell, w * swell), (x - 10.5, way * y * 1.03, z * 1.03), (x - 10.5, way * v * 1.03, w * 1.03), lift, key, c[1])
        # A webbed fin at its side, and the lights along it.
        root, tips = [(-3, 13.5, -0.5), (-9, 14.2, -0.5), (-15, 14.0, -0.5)], [(-15, 25, -4), (-17.4, 20.6, -2.5), (-24, 24, -4), (-20.5, 17.8, -1.8)]
        web = shifted(c[2], 0, -2)
        s.flat(at(root[0]), at(tips[0]), at(root[1]), c[2])
        s.flat(at(root[1]), at(tips[0]), at(tips[1]), web)
        s.flat(at(root[1]), at(tips[1]), at(tips[2]), c[2])
        s.quad(at(root[1]), at(tips[2]), at(tips[3]), at(root[2]), web)
        for x in (-4, -12, -20):
            y = (14.0 if x == -12 else 13.6) + 0.1
            s.loft([[(x + 1.9 * math.cos(TAU * k / 6), way * (y - 0.35 - 0.3 * math.sin(TAU * k / 6)), 4.4 + 1.25 * math.sin(TAU * k / 6)) for k in range(6)], [(x, way * (y + 0.6), 4.5)]], lit("6"), ends=(False, False))
    # The sail: a dark ray and a torn web behind it.
    ray = [(-3, 0, 17.0), (-8, 0.8, 18.0), (-8, -0.8, 18.0)]
    s.loft([ray, [(-16, 0, 29)]], RAY, ends=(False, False))
    for a, b, p in (((-16, 0, 29), (-19.5, 0, 24.6), (-8, 0, 18.0)), ((-19.5, 0, 24.6), (-24.6, 0, 27.4), (-8, 0, 18.0)), ((-24.6, 0, 27.4), (-25, 0, 23.2), (-8, 0, 18.0)), ((-25, 0, 23.2), (-30, 0, 25), (-20, 0, 17.2)), ((-25, 0, 23.2), (-20, 0, 17.2), (-8, 0, 18.0))):
        s.flat(a, b, p, WEB)
    return s


def warden_tail():
    s = Solid("warden_tail", "The end of the warden's tail, with its fluke.")
    c = ABYSS
    s.loft([old_ring(2, 11, 12, 10), old_ring(-10, 8.6, 9.6, 8.0), old_ring(-22, 5.2, 6.0, 5.2), old_ring(-38, 2, 3, 2.6), [(-45, 0, 0)]], old_hide, ends=(False, False))
    # Plates down its back, as its links have.
    for x, high, long in ((-1, 11.6, 9), (-11, 9.2, 8), (-20, 6.5, 7)):
        for way in (1, -1):
            s.quad((x, 0, high), (x - 2, way * high * 0.42, high * 0.82), (x - long, way * high * 0.3, high * 0.92), (x - long - 2, 0, high * 0.98), c[2])
            s.flat((x - 2, way * high * 0.42, high * 0.82), (x - long, way * high * 0.3, high * 0.92), (x - long, way * high * 0.4, high * 0.6), c[0])
        s.flat((x - 1, 0, high * 0.98), (x - long - 1, 0, high * 0.96), (x - long - 5, 0, high * 1.1 + 4), WEB)
    # The fluke: three rays to a side, a web torn between them.
    for sign in (1, -1):
        at = lambda x, z: (x, 0, sign * z)
        root = at(-33, 1.6)
        rays = [at(-66, 26), at(-62, 15.5), at(-63, 11), at(-56, 6.6), at(-55, 3.4), at(-45, 0)]
        s.flat(root, at(-46, 13.4), at(-45, 9.0), RAY)
        s.flat(at(-46, 13.4), rays[0], at(-45, 9.0), RAY)
        s.flat(at(-45, 9.0), rays[0], rays[1], WEB)
        for k in range(1, 5):
            s.flat(root if k > 2 else at(-45, 9.0), rays[k], rays[k + 1], c[2] if k == 4 else WEB)
        s.flat(root, at(-45, 9.0), rays[3], WEB)
    return s


# What does no harm.


def pressed_on(s, start, way):
    """Where a line from `start` along `way` first meets the faces of a solid
    so far, and which way the face looks, toward the start: to lay a thing
    right on a skin."""
    best = None
    for p, q, r, _, _ in s.faces:
        a, b = tuple(q[n] - p[n] for n in range(3)), tuple(r[n] - p[n] for n in range(3))
        out = cross(a, b)
        down = sum(out[n] * way[n] for n in range(3))
        if abs(down) < 1e-9:
            continue
        t = sum(out[n] * (p[n] - start[n]) for n in range(3)) / down
        at = tuple(start[n] + way[n] * t for n in range(3))
        inside = [sum(cross(tuple(v[n] - u[n] for n in range(3)), tuple(at[n] - u[n] for n in range(3)))[n] * out[n] for n in range(3)) >= -1e-7 for u, v in ((p, q), (q, r), (r, p))]
        if t > 0 and all(inside) and (best is None or t < best[0]):
            best = (t, at, unit(tuple(-c if down > 0 else c for c in out)))
    if best is None:
        raise SystemExit(f"{s.name}: nothing to press on from {start}")
    return best[1:]


def bead_on(s, at, out, rings, colors, sides=6, glint=None):
    """A round thing on a skin at `at` that looks along `out`: rings of (how
    wide, how far out), the last a point, and a glint high on its fore side."""
    along = unit(tuple((1.0, 0.0, 0.0)[n] - out[0] * out[n] for n in range(3)))
    up = cross(out, along)
    up = up if up[2] > 0 else tuple(-v for v in up)
    put = lambda angle, r, rise: tuple(at[n] + (along[n] * math.cos(angle) + up[n] * math.sin(angle)) * r + out[n] * rise for n in range(3))
    made = [[put(TAU * k / sides, r, rise) for k in range(sides)] if r else [put(0, 0, rise)] for r, rise in rings]
    s.loft(made, lambda span, _side: colors[span], ends=(False, False))
    if glint:
        r, rise = rings[-2][0], rings[-1][1]
        s.flat(*(put(a, r * far, rise) for a, far in ((0.35, 0.75), (1.25, 0.75), (0.8, 0.2))), glint)


# Where a small fish is cut across, nose to tail, as shares of its length and
# height: how far ahead, its half width, its back and its belly; then the fins
# on its back and under it, each ray from where it stands to its tip, or to
# none where the fin runs out.
SLENDER = dict(
    form=[(0.41, 0.2, 0.44, 0.4), (0.22, 0.37, 0.84, 0.7), (0.02, 0.42, 1.0, 0.9), (-0.2, 0.26, 0.62, 0.56)],
    back=[(0.12, None), (-0.03, (-0.13, 1.24)), (-0.14, (-0.25, 1.35)), (-0.22, None)],
    under=[(0.0, None), (-0.12, (-0.2, -1.2)), (-0.24, None)],
    stalk=(0.2, 0.75, 0.4, -0.5),
)
DISC = dict(
    form=[(0.41, 0.15, 0.2, 0.2), (0.25, 0.32, 0.76, 0.66), (0.03, 0.42, 1.0, 0.9), (-0.2, 0.3, 0.74, 0.68)],
    back=[(0.12, None), (-0.04, (-0.1, 1.2)), (-0.16, (-0.29, 1.35)), (-0.28, (-0.37, 0.62))],
    under=[(0.06, None), (-0.06, (-0.12, -1.06)), (-0.17, (-0.28, -1.2)), (-0.28, (-0.36, -0.54))],
    stalk=(0.14, 0.62, 0.34, -0.6),
)
ROUND = dict(
    form=[(0.41, 0.21, 0.36, 0.38), (0.23, 0.38, 0.84, 0.72), (0.02, 0.42, 1.0, 0.9), (-0.2, 0.26, 0.6, 0.54)],
    back=[(0.16, None), (0.04, (-0.04, 1.3)), (-0.12, (-0.26, 1.35)), (-0.25, (-0.34, 0.66))],
    under=[(0.0, None), (-0.1, (-0.22, -1.2)), (-0.25, (-0.33, -0.6))],
    stalk=(0.17, 0.75, 0.36, -0.52),
)


def fish(name, note, colors, belly, long, high, stripes=(), fins=None, slim=0.32, shape=SLENDER, eye=0.24, iris="8", rim=1.35):
    """A small fish: a closed body, a tail and fins in one solid."""
    s = Solid(name, note)
    f = fins or colors[1]
    stalk, lobe, inner, notch = shape["stalk"]
    rings = [[(long * 0.5, 0, -0.04 * high)]]
    for x, w, u, l in shape["form"]:
        w, u, l = w * long * slim, u * high, l * high
        rings.append([(x * long, y, z) for y, z in ((0, u), (w * 0.94, u * 0.38), (w, -l * 0.22), (0, -l), (-w, -l * 0.22), (-w * 0.94, u * 0.38))])
    # It ends in an upright edge, which the tail goes on from.
    e = stalk * high
    rings.append([(-0.37 * long, 0, z) for z in (e, e, -e, -e, -e, e)])

    def key(span, side):
        if span in stripes:
            return colors[0]
        return belly if side in (2, 3) else shifted(colors[2], 0, -3) if side in (0, 5) else colors[2]

    s.loft(rings, key, ends=(False, False))
    for sign in (1, -1):
        s.fan([(-0.37 * long, 0, 0), (-0.37 * long, 0, sign * e), (-0.68 * long, 0, sign * lobe * high), (-0.64 * long, 0, sign * inner * high), (notch * long, 0, 0)], f)

    def outline(x, part):
        line = [(0.5, 0.0, 0.0), *((at, u, -l) for at, _, u, l in shape["form"]), (-0.37, stalk, -stalk)]
        for a, b in zip(line, line[1:]):
            if b[0] <= x <= a[0]:
                return a[part] + (b[part] - a[part]) * (a[0] - x) / (a[0] - b[0])

    for part, rays in ((1, shape["back"]), (2, shape["under"])):
        # Each ray stands a little inside the body.
        rays = [((x * long, 0, outline(x, part) * 0.94 * high), tip and (tip[0] * long, 0, tip[1] * high)) for x, tip in rays]
        for (a, b), (c, d) in zip(rays, rays[1:]):
            s.fan([p for p in (a, b, d, c) if p], f)
    broad = max(w for _, w, _, _ in shape["form"]) * long * slim
    for side in (-1, 1):
        far = lambda x, z: pressed_on(s, (x * long, side * 9.0, z * high), (0, -side, 0))
        at, out = far(0.3, 0.16)
        # The bright of the eye lies on the skin, the dark of it stands out.
        lies = tuple(at[n] + out[n] * 0.03 for n in range(3))
        bead_on(s, lies, out, [(eye * rim, 0.0), (0, 0.0)], [iris], sides=6)
        bead_on(s, lies, out, [(eye, 0.03), (0, eye * 0.5)], [BLACK], sides=6)
        # A fin at its side, laid back, its end off the flank but no wider than the fish.
        end = far(-0.17, -0.16)[0]
        fin = [(far(x, z)[0], 0.03) for x, z in ((0.0, 0.14), (0.0, -0.13))] + [(end, min(0.3, broad - abs(end[1])))]
        s.flat(*((p[0], p[1] + side * lift, p[2]) for p, lift in fin), f)
    return s


def puffer():
    s = Solid("fish_puff", "A puffer: a ball of spines with a small tail.")
    back, belly = ("d", (-4, 0)), PALE
    sides = 10
    rings = [[(2.5, 0, -0.1)]]
    for x, wide, high in ((2.25, 0.8, 0.75), (1.35, 1.75, 1.6), (0.1, 2.1, 2.0), (-1.15, 1.6, 1.5), (-2.1, 0.65, 0.65)):
        rings.append([(x, wide * math.cos(TAU * k / sides), high * math.sin(TAU * k / sides)) for k in range(sides)])
    rings.append([(-2.6, 0, 0)])

    def key(span, side):
        if side >= sides // 2:
            return belly
        return shifted(back, 0, -5) if side == 2 else back

    s.loft(rings, key)
    # Spines in rows round it, each bent back a little; none where it is highest.
    spine, fin = ("a", (-8, 0)), ("b", (-6, 0))
    for x, turns in ((0.85, (18, 54, 126, 162, 215, 325)), (-0.45, (0, 36, 144, 180, 235, 305)), (-1.5, (30, 150))):
        for turn in turns:
            way = (0, -math.cos(math.radians(turn)), -math.sin(math.radians(turn)))
            at, out = pressed_on(s, (x, *(-9 * v for v in way[1:])), way)
            out = unit((out[0] - 0.35, out[1], out[2]))
            bead_on(s, tuple(at[n] - out[n] * 0.06 for n in range(3)), out, [(0.17, 0), (0, 0.62)], [spine], sides=3)
    # The tail, like a small paddle, and its four small fins.
    for sign in (1, -1):
        s.fan([(-2.2, 0, 0), (-2.5, 0, sign * 0.3), (-4.0, 0, sign * 1.3), (-4.2, 0, sign * 0.6), (-4.15, 0, 0)], fin)
    s.fan([(-1.0, 0, 1.45), (-1.9, 0, 1.95), (-2.35, 0, 1.5), (-1.9, 0, 0.75)], fin)
    s.fan([(-1.2, 0, -1.4), (-2.0, 0, -1.75), (-2.3, 0, -1.3), (-1.9, 0, -0.75)], fin)
    for side in (-1, 1):
        s.fan([(0.1, side * 2.0, 0.25), (-0.9, side * 3.1, 0.75), (-1.35, side * 3.2, 0.0), (-1.0, side * 3.0, -0.75), (0.0, side * 1.95, -0.45)], fin)
        at, out = pressed_on(s, (1.55, side * 9, 0.75), (0, -side, 0))
        bead_on(s, at, out, [(0.6, -0.1), (0.48, 0.18), (0, 0.24)], [("b", (-6, 0)), ("e", (0, 6))], sides=8)
        bead_on(s, tuple(at[n] + out[n] * 0.2 for n in range(3)), out, [(0.37, 0), (0, 0.16)], [BLACK], sides=6, glint="8")
    # Lips drawn into a kiss.
    s.lathe([(2.2, 0.55, 0.45, 0, -0.1), (2.68, 0.36, 0.28, 0, -0.1), (2.5, 0, 0, 0, -0.1)], 6, lambda span, _side: ("w", None) if span == 0 else ("u", None), ends=(False, False))
    return s


def jelly(name, note, bell, rim, core):
    s = Solid(name, note)
    sides = 12
    light = shifted(bell, 0, 6)
    # A smooth bell of gores, light and dark by turns, over a bright rim.
    s.lathe([(4.2, 0, 0), (3.75, 1.75, 1.75), (2.75, 3.1, 3.1), (1.6, 3.9, 3.9), (0.55, 4.2, 4.2), (0.6, 2.6, 2.6)], sides, lambda span, side: rim if span == 3 else shifted(bell, 0, -5) if span > 3 else (bell if side % 2 else light), axis="z", ends=(None, core))
    # A lappet hangs from each gore: the rim's scallops.
    place = lambda turn, r, z: (r * math.cos(TAU * turn / sides), r * math.sin(TAU * turn / sides), z)
    for k in range(sides):
        s.quad(place(k, 4.2, 0.55), place(k + 1, 4.2, 0.55), place(k + 0.72, 4.12, 0.0), place(k + 0.28, 4.12, 0.0), rim)
    s.lathe([(-0.4, 0, 0), (0.6, 1.3, 1.3), (1.9, 0, 0)], 6, core, axis="z")
    return s


def jelly_arms(name, note, key, other):
    """Three broad arms with a fold down the middle, each in a slow curl of its
    own, and between them six threads."""
    s = Solid(name, note)
    for k in range(3):
        a = TAU * k / 3
        long, steps = 9.0 + k, 6
        places = []
        for step in range(steps + 1):
            t = step / steps
            turn = a + 0.5 * math.sin(t * 4.0 + k)
            r = 1.35 + 0.95 * math.sin(t * 4.4)
            wide = (0.8, 1.0, 1.0, 0.86, 0.66, 0.42, 0.0)[step]
            x, y, z = r * math.cos(turn), r * math.sin(turn), 0.5 - (long + 0.5) * t
            c, n = math.cos(a + 0.5 * t), math.sin(a + 0.5 * t)
            # The edges lie behind the fold.
            places.append(((x - n * wide - c * 0.45 * wide, y + c * wide - n * 0.45 * wide, z), (x, y, z), (x + n * wide - c * 0.45 * wide, y - c * wide - n * 0.45 * wide, z)))
        for p, q in zip(places, places[1:]):
            s.quad(p[0], p[1], q[1], q[0], key)
            s.quad(p[1], p[2], q[2], q[1], other)
    for k in range(6):
        a = TAU * (k + 0.5) / 6
        long, steps = (10, 12, 9, 11, 9.5, 10)[k], 4
        places = []
        for step in range(steps + 1):
            t = step / steps
            r = 3.35 + 0.45 * math.sin(t * 5.5 + k * 0.9) * min(1.0, 3 * t)
            turn = a + 0.16 * math.sin(t * 4.5 + k)
            wide = 0.27 * (1 - t) + 0.04
            x, y, z = r * math.cos(turn), r * math.sin(turn), 0.5 - (long + 0.5) * t
            places.append(((x - math.sin(a) * wide, y + math.cos(a) * wide, z), (x + math.sin(a) * wide, y - math.cos(a) * wide, z)) if step < steps else ((x, y, z),) * 2)
        for p, q in zip(places, places[1:]):
            s.quad(p[0], p[1], q[1], q[0], other if k % 2 else key)
    return s


# The drifter's shell, a hill 17 long: eighteen places round its foot, a plate
# of the rim between each two, and seven plates over them.

HILL = [("g", (-20, -7)), ("g", (-20, 0)), ("h", (-34, 2)), ("h", (-30, 7))]
GRAZER = [("b", (20, -4)), ("c", (20, -4)), ("d", (10, 0))]
ROUND_HILL = 18


def brim(turn, size, z):
    """A place on the outline of a drifter's shell, `turn` plates round from
    its nose by starboard: an egg's, a little square at the shoulders."""
    a = TAU * turn / ROUND_HILL
    c, n = math.cos(a), math.sin(a)
    square = lambda v: math.copysign(abs(v) ** 0.84, v)
    return (8.7 * square(c) * size, 7.0 * square(n) * size, z)


def hill(x, y):
    """A place on the dome of a drifter's shell."""
    off = (abs(x / 8.2) ** 2.3 + abs(y / 6.6) ** 2.3) ** (1 / 2.3)
    return (x, y, 0.7 + 4.4 * max(0.0, 1 - off ** 1.75) ** 0.85)


def knoll(s, places, color, seam, rise):
    """A plate of the hill: its corners in a groove, its shoulders inside them
    and over them, and its top, a little knoll."""
    count = len(places)
    mx, my = (sum(p[n] for p in places) / count for n in range(2))
    top = []
    for x, y, z in places:
        # At the hill's foot the groove is narrow.
        k = 1 - (0.2 if z < 0.75 else 0.34) / math.hypot(x - mx, y - my)
        px, py = mx + (x - mx) * k, my + (y - my) * k
        top.append((px, py, max(hill(px, py)[2] + 0.12, z + 0.2)))
    for k in range(count):
        after = (k + 1) % count
        s.quad(places[k], places[after], top[after], top[k], seam)
    middle = (mx, my, hill(mx, my)[2] + rise)
    for k in range(count):
        s.flat(top[k], top[(k + 1) % count], middle, color)


def drifter():
    s = Solid("drifter", "A drifter, a slow grazer of the reef under a shell like a hill: its body and head.")
    dark, hide, beak = GRAZER
    count = ROUND_HILL
    foot = [brim(k - 0.5, 0.93, 0.7) for k in range(count)]
    edge = [brim(k - 0.5, 1.0, -0.6) for k in range(count)]
    # Under, a breastplate of nine sides, and a skirt from it to the rim.
    belly = [brim(2 * k + 0.5, 0.58, -2.2) for k in range(count // 2)]
    for k in range(count // 2):
        a, b = belly[k - 1], belly[k]
        p, q, r = edge[2 * k - 1], edge[2 * k], edge[2 * k + 1]
        s.quad(a, b, q, p, PALE)
        s.flat(b, r, q, PALE)
    s.fan(belly, PALE)
    s.loft([edge, foot], lambda _span, side: ("a", (10, 2)) if side % 2 else ("a", (10, -6)), ends=(False, False))
    # Six plates round one at the top, a groove between.
    crown = [hill(2.7 * math.cos(TAU * k / 6) - 0.3, 2.3 * math.sin(TAU * k / 6)) for k in range(6)]
    for k in range(6):
        after = (k + 1) % 6
        # Each stands on three of the rim's.
        low = [foot[(3 * k + n) % count] for n in range(1, 5)]
        knoll(s, [crown[after], crown[k], *low], HILL[2] if k % 2 else HILL[1], HILL[0], 0.55)
    knoll(s, crown, HILL[3], HILL[0], 0.45)

    # The neck and the head: over, a dark crown; under, pale.
    def round_(x, top, brow, cheek, jaw):
        right = [brow, cheek, jaw]
        return [(x, y, z) for y, z in right[::-1]] + [(x, 0, top)] + [(x, -y, z) for y, z in right]

    rings = [
        round_(7.4, 1.35, (0.95, 1.05), (1.45, 0.1), (0.8, -1.2)),
        round_(10.0, 1.5, (0.9, 1.2), (1.35, 0.2), (0.75, -0.9)),
        round_(11.5, 2.15, (1.15, 1.8), (1.8, 0.75), (1.0, -0.95)),
        round_(13.2, 2.2, (1.15, 1.85), (1.75, 0.65), (0.95, -0.9)),
        round_(14.7, 1.5, (0.75, 1.2), (1.2, 0.25), (0.7, -0.75)),
        round_(15.6, 0.5, (0.35, 0.3), (0.55, -0.15), (0.35, -0.55)),
    ]

    def key(span, side):
        # 0 the jaw, 1 the cheek, 2 and 3 the crown, and back; 6 under.
        side = min(side, 5 - side) if side < 6 else -1
        if span == 4 and side >= 1:
            return beak
        return dark if side == 2 else hide if side == 1 else PALE

    s.loft(rings, key, ends=(False, beak))
    for side in (-1, 1):
        at, out = pressed_on(s, (13.0, side * 9, 1.25), (0, -side, 0))
        bead_on(s, at, out, [(0.68, -0.12), (0.5, 0.14), (0, 0.34)], [dark, BLACK], sides=6, glint="8")
    # The tail.
    s.loft([[(-8.0, 0.95, -0.6), (-8.0, 0, 0.3), (-8.0, -0.95, -0.6), (-8.0, 0, -1.4)], [(-10.4, 0.5, -0.7), (-10.4, 0, -0.3), (-10.4, -0.5, -0.7), (-10.4, 0, -1.1)], [(-12.4, 0, -0.9)]], hide, ends=(False, False))
    # Weed that has grown on it, in tufts of bent leaves.
    for x, y, tall, turn in ((-2.2, 2.7, 3.6, 0.4), (1.9, -2.3, 2.6, 2.6), (-3.8, -1.9, 2.9, 4.4)):
        z = hill(x, y)[2] + 0.1
        for k in range(3):
            a = turn + TAU * k / 3
            c, n = math.cos(a), math.sin(a)
            high = tall * (1.0, 0.72, 0.85)[k]
            p, q = (x - n * 0.55, y + c * 0.55, z), (x + n * 0.55, y - c * 0.55, z)
            mid = high * 0.55
            r, t = (x + c * 0.55 + n * 0.38, y + n * 0.55 - c * 0.38, z + mid), (x + c * 0.55 - n * 0.38, y + n * 0.55 + c * 0.38, z + mid)
            leaf = ("i", "h", ("h", (0, 5)))[k]
            s.quad(p, q, r, t, leaf)
            s.flat(t, r, (x + c * 0.75, y + n * 0.75, z + high), leaf)
    return s


def flipper(name, note, long, wide):
    """A drifter's paddle for +y, dark over with a light scale by turns, pale
    under, its end round."""
    s = Solid(name, note)
    dark, hide, _ = GRAZER
    rings = []
    for out, fore, hind, thick in ((0.0, 0.42, -0.42, 0.35), (0.26, 0.5, -0.5, 0.33), (0.54, 0.32, -0.62, 0.27), (0.8, -0.02, -0.7, 0.19), (1.0, -0.4, -0.62, 0.07)):
        span = fore - hind
        x = lambda share: (fore - span * share) * wide
        y = out * long
        rings.append([(x(0), y, 0), (x(0.32), y, thick), (x(0.72), y, thick * 0.7), (x(1), y, 0), (x(0.5), y, -thick)])

    def key(span, side):
        if side == 0:
            return dark
        if side == 1:
            return dark if span % 2 else hide
        if side == 2:
            return shifted(dark, 0, 4)
        return PALE

    s.loft(rings, key)
    return s


# The turtle: a glider of the reef and the flats, its shell 21 long.

SHELL = [("a", (-14, -16)), ("p", (-10, -13)), ("p", (-6, -5)), ("q", (-8, -8))]
HIDE = [("L", (-150, -8)), ("M", (-160, -8)), ("e", (0, 2))]
HORN = ("d", (-6, -4))
PLATES = 20
# Where the dome stands on the rim: how far in, and how high.
INNER, FOOT = 0.88, 1.3


def rim(turn, size, z):
    """A place on the outline of a turtle's shell, `turn` plates round from the
    nose by starboard: broad ahead and drawn out behind."""
    c, n = math.cos(TAU * turn / PLATES), math.sin(TAU * turn / PLATES)
    # Over the neck it lifts a little.
    lift = {0: 0.55, 1: 0.25}.get(int(min(turn % PLATES, -turn % PLATES)), 0.0) if z > 0 else 0.0
    return ((10.0 if c > 0 else 11.4) * c * size, 8.4 * n * size * (1 - 0.3 * max(0.0, -c)), z + lift)


def domed(x, y):
    """A place on the dome of the shell, which stands on the rim's inner edge.
    It starts no steeper than the rim, so that it casts no shadow there."""
    off = math.hypot(x / (10.0 if x > 0 else 11.4), y / (8.4 * (1 - 0.3 * max(0.0, -x / 11.4 / INNER)))) / INNER
    return (x, y, FOOT + 3.05 * max(0.0, 1 - off * off) ** 0.88)


def scute(s, places, color, seam, rise=0.3, inset=0.36, peak=0.0):
    """A horny plate of the shell: its corners in a groove, its top inside them
    and over them, folded about its middle so that it goes with the dome."""
    count = len(places)
    mx, my = (sum(p[n] for p in places) / count for n in range(2))
    top = []
    for x, y, z in places:
        far = math.hypot(x - mx, y - my)
        # At the dome's foot the groove is narrow.
        foot = domed(x, y)[2] < FOOT + 0.05
        k = 1 - (0.24 if foot else inset) / far
        px, py = mx + (x - mx) * k, my + (y - my) * k
        top.append((px, py, max(domed(px, py)[2] + rise * (0.5 if foot else 0.6), z + 0.22)))
    for k in range(count):
        after = (k + 1) % count
        s.quad(places[k], places[after], top[after], top[k], seam)
    middle = (mx, my, domed(mx, my)[2] + rise + peak)
    for k in range(count):
        s.flat(top[k], top[(k + 1) % count], middle, color)


def turtle():
    s = Solid("turtle", "A turtle of the reef: its shell, low and drawn out behind, its origin in the middle; its head joins at (9, 0, 0.2).")
    c = SHELL
    foot = [rim(k - 0.5, INNER, FOOT) for k in range(PLATES)]

    def key(span, side):
        if span == 1:
            return ("d", (-8, 2)) if side % 2 else ("d", (-10, -10))
        # Plates in turn, a light one between two dark.
        return (c[0], c[2])[side % 2]

    # Under, the breastplate of ten sides, and a skirt from it to the rim.
    belly = [rim(2 * k + 1, 0.6, -2.4) for k in range(PLATES // 2)]
    edge = [rim(k - 0.5, 0.98, -0.5) for k in range(PLATES)]
    for k in range(PLATES // 2):
        a, b = belly[k - 1], belly[k]
        p, q, r = edge[2 * k], edge[2 * k + 1], edge[(2 * k + 2) % PLATES]
        s.quad(a, b, q, p, HIDE[2])
        s.flat(b, r, q, ("d", (0, 4)))
    for k in range(4):
        # Its plates lie square across it, in turn.
        s.quad(belly[k], belly[9 - k], belly[8 - k], belly[k + 1], HIDE[2] if k % 2 else ("d", (0, 8)))
    # The plates of the rim.
    s.loft([edge, [rim(k - 0.5, 1.0, 0.1) for k in range(PLATES)], foot], lambda span, side: key(span + 1, side), ends=(False, False))

    # The dome: five plates down the back, three on each side, a groove between.
    def near(k, other):
        """A corner of the dome's foot, `k` plates from the nose."""
        return foot[(1 - k) % PLATES] if other else foot[k]

    def on(x, y, other):
        return domed(x, -y if other else y)

    seams = [(5.0, 2.0), (1.2, 2.1), (-3.0, 2.0), (-6.9, 1.6)]
    points = [(3.1, 3.4), (-0.9, 3.5), (-4.9, 2.7)]
    for other in (False, True):
        side = [
            [near(2, other), near(3, other), near(4, other), on(*points[0], other), on(*seams[0], other)],
            [near(4, other), near(5, other), near(6, other), on(*points[1], other), on(*seams[1], other), on(*points[0], other)],
            [near(6, other), near(7, other), near(8, other), on(*seams[3], other), on(*points[2], other), on(*seams[2], other), on(*points[1], other)],
        ]
        for k, places in enumerate(side):
            scute(s, places[::-1] if other else places, c[2] if k % 2 else c[1], c[0])
    half = lambda other: [[near(1, other), near(2, other), on(*seams[0], other)]] + [
        [on(*seams[k], other), on(*points[k], other), on(*seams[k + 1], other)] for k in range(3)
    ] + [[on(*seams[3], other), near(8, other), near(9, other), near(10, other)]]
    for k, (right, left) in enumerate(zip(half(False), half(True))):
        scute(s, right + left[::-1], c[2] if k % 2 == 0 else c[3], c[0], peak=0.15)
    # The tail.
    s.loft([[(-10.0, 0.9, 0.0), (-10.0, 0, 0.7), (-10.0, -0.9, 0.0), (-10.0, 0, -0.8)], [(-14.2, 0, -0.4)]], HIDE[1])
    return s


def round_eye(s, face, size, lid, color, glint):
    """An eye on a face of four corners: a lid round it, a dome in the lid, and
    a glint high on its fore side."""
    middle = tuple(sum(p[n] for p in face) / 4 for n in range(3))
    along = unit(tuple(face[1][n] - face[0][n] for n in range(3)))
    out = unit(cross(tuple(face[2][n] - face[0][n] for n in range(3)), tuple(face[3][n] - face[1][n] for n in range(3))))
    if out[1] * middle[1] < 0:
        out = tuple(-v for v in out)
    up = cross(out, along)

    def put(angle, r, rise):
        a, b = math.cos(angle) * r, math.sin(angle) * r
        return tuple(middle[n] + along[n] * a + up[n] * b + out[n] * rise for n in range(3))

    rings = [[put(TAU * (k + 0.5) / 8, r * size, rise * size) for k in range(8)] for r, rise in ((1.35, -0.15), (1.0, 0.35))]
    s.loft(rings + [[put(0, 0, 0.62 * size)]], lambda span, side: lid if span == 0 else color, ends=(False, False))
    lift = 1 if up[2] > 0 else -1
    s.flat(*[put(lift * angle, r * size, 0.62 * size) for angle, r in ((0.5, 0.62), (1.3, 0.62), (0.9, 0.2))][::lift], glint)


def turtle_head():
    s = Solid("turtle_head", "A turtle's neck and head, from the shell at its origin; the game turns it.")
    dark, hide, pale = HIDE

    def round_(x, top, *half):
        """Nine corners: starboard from the brow down, and port, the crown last."""
        right = list(half)
        return [(x, y, z) for y, z in right[::-1]] + [(x, 0, top)] + [(x, -y, z) for y, z in right]

    rings = [
        round_(-1.5, 1.45, (1.3, 1.2), (2.35, 0.3), (2.1, -0.8), (1.0, -1.55)),
        round_(1.6, 1.3, (0.95, 1.1), (1.75, 0.3), (1.55, -0.5), (0.75, -0.95)),
        round_(3.3, 2.25, (1.2, 1.9), (2.0, 0.75), (1.85, -0.4), (0.9, -1.0)),
        round_(5.2, 2.6, (1.3, 2.2), (2.2, 0.85), (1.9, -0.4), (0.85, -0.85)),
        round_(7.0, 2.15, (1.0, 1.75), (1.6, 0.65), (1.4, -0.35), (0.6, -0.5)),
        round_(8.3, 1.2, (0.5, 0.95), (0.8, 0.35), (0.7, -0.3), (0.3, -0.35)),
        [(8.9, 0, -0.5)],
    ]

    def key(span, side):
        # 0 the jaw, 1 the cheek, 2 the temple, 3 and 4 the crown, and back.
        side = min(side, 7 - side) if side < 8 else -1
        if side == 3:
            return (hide, hide, dark, dark, dark, HORN)[span]
        if side == 2:
            return (hide, hide, hide, pale, pale, HORN)[span]
        if side == 1:
            return (pale, pale, pale, pale, HORN, HORN)[span]
        return pale

    s.loft(rings, key)
    for face in ((rings[3][2], rings[4][2], rings[4][3], rings[3][3]), (rings[3][6], rings[4][6], rings[4][5], rings[3][5])):
        round_eye(s, face, 0.5, dark, BLACK, "8")
    # The under jaw, shorter than the beak over it.
    jaw = [(4.3, 1.5, -0.45, 0.8, -0.8), (6.7, 1.2, -0.35, 0.55, -0.95)]
    s.loft([[(x, wide, z), (x, -wide, z), (x, -flat, low), (x, flat, low)] for x, wide, z, flat, low in jaw] + [[(8.3, 0, -0.5)]], ("d", (0, 8)))
    return s


def blade(name, note, chords, plug=None):
    """A flipper for +y, dark over and pale under: `chords` are how far out,
    where its fore and its hind edge are, and how thick. Over, a dark fore edge,
    two rows of broad scales, light and dark by turns as the rim's plates are,
    and a pale hind edge. `plug` is how far a blunt end goes back into the part
    it joins, so that no gap opens however it turns."""
    s = Solid(name, note)
    dark, hide, pale = HIDE
    rings = []
    for n, (y, fore, hind, z) in enumerate(chords):
        if fore == hind:
            rings.append([(fore, y, 0)])
            continue
        wide = fore - hind
        # The scales' middle corners lie farther out, but at the ends.
        out = 0.0 if n == 0 or n == len(chords) - 1 else 0.5
        rings.append([(fore - wide * 0.2, y, z), (fore, y, -z * 0.15), (fore - wide * 0.34, y, -z * 0.9), (hind, y, -z * 0.45), (hind, y, z * 0.3), (fore - wide * 0.6, y + out, z * 0.85)])
    if plug:
        y, fore, hind, _ = chords[0]
        rings.insert(0, [((fore + hind) / 2, y - plug, 0)])
    light, web = shifted(hide, 0, 5), shifted(hide, 0, -5)

    def key(span, side):
        # The plug has the colors of the scales before it, which it goes into.
        span -= 1 if plug else 0
        if side == 0:
            return dark
        if side == 5:
            return dark if span % 2 else light
        if side == 3 and span < 0:
            return dark
        if side == 4:
            return web if span % 2 else dark
        return pale

    s.loft(rings, key, ends=(hide, False))
    if len(rings[-1]) > 1:
        # Its end is dark over and pale under too, where the next part turns on it.
        s.fan(rings[-1][4:] + rings[-1][:4], lambda span, side: dark if side < 3 else pale)
    return s


# The whale shark: the giant that harms nothing, 187 long. Its head and four
# links, one behind another, that the game bends in a slow wave. What is painted
# on its hide is a solid of its own, `_marks`, that casts no shadow: on a steep
# flank each spot's would lie far beside it. Each part draws in a little past its
# joint, so that the next comes out of it there with no step.

GIANT = [("L", (-4, 0)), ("M", (-8, -6)), ("N", (-8, -4)), ("8", (0, -4))]


SPECK = lit(("6", (0, 0)))
ABOVE = [(1.0, 0.0), (0.965, 0.27), (0.865, 0.53), (0.68, 0.76), (0.38, 0.935)]
BELOW = [(0.92, 0.36), (0.74, 0.7), (0.42, 0.97)]
GIRTH = 18
# The last face over the port side: the mirror of face k is this less k.
GIRTH_BACK = 9


def girth(x, wide, high, low, dz=0.0):
    """Eighteen corners round a giant: 0 starboard, 5 the back, 10 port, 14 the
    belly, which is flatter than the back."""
    half = [(y, high * z) for y, z in ABOVE] + [(0.0, high)] + [(-y, high * z) for y, z in ABOVE[::-1]]
    half += [(-y, -low * z) for y, z in BELOW] + [(0.0, -low * 1.05)] + [(y, -low * z) for y, z in BELOW[::-1]]
    return [(x, wide * y, dz + z) for y, z in half]


# The giant's whole line, from its mouth to its stalk: how far ahead of its
# first link, half its width, its back and its belly, and how high it lies.
GIANT_LINE = [(64, 10.5, 2.0, 1.6, 0.6), (60, 13.6, 4.4, 3.8, 0.4), (46, 15.4, 8.0, 7.2, 0.2), (26, 15.6, 11.4, 10.6, 0.0), (4, 15.8, 13.6, 12.2, 0.0), (1, 15.4, 13.3, 11.9, 0.0), (-14, 14.8, 13.0, 11.6, 0.0), (-29, 12.6, 11.2, 10.4, 0.0), (-42, 10.6, 9.6, 8.6, 0.0), (-55, 8.0, 7.4, 6.6, 0.0), (-67, 5.8, 5.6, 4.8, 0.0), (-79, 3.2, 3.2, 2.8, 0.0)]


def girth_at(x, off=0.0):
    """The girth where the giant is `x` ahead of its first link, on a smooth
    curve through its line; `off` is how far behind it the part's own joint is."""
    k = max(0, min(len(GIANT_LINE) - 2, next((n for n in range(len(GIANT_LINE) - 1) if GIANT_LINE[n + 1][0] <= x), 99)))
    a, b = GIANT_LINE[k], GIANT_LINE[k + 1]
    t = (a[0] - x) / (a[0] - b[0])
    slope = lambda n, m: (GIANT_LINE[min(n + 1, len(GIANT_LINE) - 1)][m] - GIANT_LINE[max(n - 1, 0)][m]) / (GIANT_LINE[max(n - 1, 0)][0] - GIANT_LINE[min(n + 1, len(GIANT_LINE) - 1)][0])
    long = a[0] - b[0]
    out = []
    for m in range(1, 5):
        p, q, u, v = a[m], b[m], slope(k, m) * long, slope(k + 1, m) * long
        out.append(p + u * t + (3 * (q - p) - 2 * u - v) * t * t + (u + v - 2 * (q - p)) * t ** 3)
    return girth(x + off, *out)


def tucked(x, share, off=0.0):
    """The girth at `x`, a little drawn in, where one part goes into the next:
    the one behind comes out of the one ahead right at the joint, however it bends."""
    return [(a, y * share, z * share) for a, y, z in girth_at(x, off)]


def hide_of(span, side):
    """Dark over, a lighter flank, pale below."""
    if side in (2, 3, 4, 5, 6, 7):
        return GIANT[0]
    if side in (0, 1, 8, 9):
        return GIANT[1]
    if side in (10, 17):
        return GIANT[2]
    return GIANT[3]


def on_hide(a, b, along, side, share, off=0.12):
    """A place on the hide between two girths: `along` of the way from one to
    the other, `share` of the way over the face at `side`, a little off it."""
    corner = lambda r: tuple(r[side][n] + (r[(side + 1) % GIRTH][n] - r[side][n]) * share for n in range(3))
    p, q = corner(a), corner(b)
    at = tuple(p[n] + (q[n] - p[n]) * along for n in range(3))
    out = math.hypot(at[1], at[2]) or 1.0
    return (at[0], at[1] * (1 + off / out), at[2] * (1 + off / out))


def spotted(s, rings, columns, sizes, bare=None, lead=0.0):
    """Rows of pale spots across the back and down the flanks, and between two
    rows a thin bar, as the giant has them. `columns` are how many to each span
    of `rings`, `sizes` how long a spot is. Aft of `bare` the flanks have none,
    and the first `lead` has none at all: there the part ahead may lie over it."""
    for span in range(len(rings) - 1):
        a, b = rings[span], rings[span + 1]
        long = a[0][0] - b[0][0]
        count, size = columns[span], sizes[span]
        for k in range(count):
            along = (k + 0.5) / count
            if span == 0:
                along += lead / long * (1 - along)
            for row, (side, share, much) in enumerate(((0, 0.5, 0.7), (2, 0.35, 0.8), (4, 0.2, 0.82))):
                shift = (-0.1, 0.16, -0.1)[row] / count
                if row == 0 and bare is not None and a[0][0] - (along + shift) * long < bare:
                    continue
                # Six corners on the one face, and four for the small ones by the spine.
                shape = ((0.5, 0), (0, 0.5), (-0.5, 0), (0, -0.5)) if side == 4 else ((0.5, 0), (0.27, 0.4), (-0.27, 0.4), (-0.5, 0), (-0.27, -0.4), (0.27, -0.4))
                wide = math.dist(a[side], a[side + 1]) * (1 - along) + math.dist(b[side], b[side + 1]) * along
                for face, at in ((side, share), (GIRTH_BACK - side, 1 - share)):
                    places = []
                    for d, e in shape:
                        places.append((along + shift + d * much * size / long, at + e * much * size / wide))
                    low = min(0.0, min(v for _, v in places) - 0.03)
                    high = max(0.0, max(v for _, v in places) - 0.97)
                    s.fan([on_hide(a, b, min(1, max(0, u)), face, v - low - high) for u, v in places], SPECK)
            # The bar goes over the back from shoulder to shoulder, drawn to a point at each end.
            if k + 1 < count or span + 2 < len(rings):
                line = min(0.98, along + 0.5 / count)
                wide = 0.34 / long
                for side in range(2, 8):
                    thin = lambda corner: (0.0 if corner in (2, 8) else wide)
                    s.quad(on_hide(a, b, line - thin(side), side, 0.0), on_hide(a, b, line - thin(side + 1), side, 1.0), on_hide(a, b, line + thin(side + 1), side, 1.0), on_hide(a, b, line + thin(side), side, 0.0), GIANT[2])


def marks_of(s):
    return Solid(s.name + "_marks", f"The spots, bars and gills painted on `{s.name}`, at its place.")


def giant_head():
    s = Solid("whale_head", "A whale shark's head, 64 to 26 ahead of its origin at its first link: broad and flat, its mouth across the front.")
    rings = [girth(64, 10.5, 2.0, 1.6, 0.6), girth_at(62.2), girth_at(58.5), girth_at(51), girth_at(39), girth_at(26)]
    s.loft(rings, hide_of, ends=(False, False))
    # The lips round the mouth, the upper one over the lower, and the dark in them.
    front = rings[0]
    juts = [(65.3, 0.0), (65.45, 0.2), *[(65.6, 0.3)] * 7, (65.45, 0.2), (65.3, 0.0), (65.15, -0.2), *[(65.0, -0.35)] * 5, (65.15, -0.2)]
    lip = [(x, y * 0.97, z + rise) for (_, y, z), (x, rise) in zip(front, juts)]
    inner = [(61.5, y * 0.82, 0.6 + (z - 0.6) * 0.66) for _, y, z in front]
    # A lip is as thick as a hand, and the corner of the mouth as well.
    rim = [(x - 0.1, y * 0.94, z + (0.6 - z) * min(1.0, 0.5 / max(0.5, abs(z - 0.6)))) for x, y, z in lip]
    s.loft([front, lip, rim], lambda span, side: GIANT[3] if side >= 10 and span == 0 else GIANT[2], ends=(False, False))
    s.loft([rim, inner], BLACK, ends=(False, BLACK))
    marks = marks_of(s)
    spotted(marks, rings[2:], (1, 2, 2), (1.7, 2.1, 2.5))
    for side in (-1, 1):
        at, out = pressed_on(s, (55.5, side * 40, 0.7), (0, -side, 0))
        # It looks straight out, over the ridge of the cheek.
        out = unit((out[0], out[1], 0.12))
        bead_on(s, at, out, [(1.8, -0.55), (1.25, 0.2)], [GIANT[0]], sides=8)
        bead_on(s, at, out, [(1.25, 0.2), (0.8, 0.52), (0, 0.62)], [BLACK, BLACK], sides=8, glint="8")
    return [s, marks]


def giant_shoulder():
    s = Solid("whale_shoulder", "A whale shark behind its head, from 26 ahead of its origin to it, with its gills; it goes with `whale_head`.")
    rings = [girth_at(26), girth_at(15), girth_at(4), girth_at(0), tucked(-3.6, 0.965)]
    s.loft(rings, hide_of, ends=(False, GIANT[1]))
    marks = marks_of(s)
    spotted(marks, rings[:3], (2, 2), (2.8, 2.8), bare=21)
    # Five slits ahead of the fin, each over the side's ridge and under it,
    # drawn to a point at both ends and bent back.
    for k in range(5):
        x = 5.0 + k * 3.55
        for side in (-1, 1):
            # Its corners lie on the ridges, so that none is under the hide.
            places = []
            for face, share, back, wide in ((1, 0.45, 1.3, 0.0), (1, 0.0, 0.6, 0.48), (0, 0.0, 0.0, 0.55), (17, 0.0, 0.5, 0.48), (16, 0.88, 0.9, 0.0)):
                row = []
                for w in (wide, -wide) if wide else (0.0,):
                    ahead = x - back + w
                    a, b = (rings[0], rings[1]) if ahead > rings[1][0][0] else (rings[1], rings[2])
                    at = on_hide(a, b, (a[0][0] - ahead) / (a[0][0] - b[0][0]), face, share, 0.17)
                    row.append((at[0], side * at[1], at[2]))
                places.append(row)
            marks.flat(places[0][0], *places[1], GIANT[0])
            marks.quad(*places[1], *places[2][::-1], GIANT[0])
            marks.quad(*places[2], *places[3][::-1], GIANT[0])
            marks.flat(*places[3], places[4][0], GIANT[0])
    return [s, marks]


def giant_link(name, note, joint, places, columns, sizes, more=None):
    """A link whose joint is `joint` ahead of the first one's: its front, a little
    inside the part ahead, then girths at `places` along the giant's line, the
    last at the next joint, and a plug that goes into the next."""
    s = Solid(name, note)
    rings = [tucked(joint + 1, 0.99, -joint), *(girth_at(x, -joint) for x in places), tucked(places[-1] - 2.6, 0.965, -joint)]
    s.loft(rings, hide_of, ends=(GIANT[1], GIANT[1]))
    marks = marks_of(s)
    spotted(marks, rings[:-1], columns, sizes, lead=1.9)
    if more:
        more(s)
    return [s, marks]


def sail(s, stations, tip, keys):
    """An upright fin of two faces, with a ridge between its fore and its hind
    edge: for each station up it, its two edges (x, z) and how thick it is, and
    its tip. `keys` are the colors before the ridge and behind it."""
    for side in (-1, 1):
        rows = []
        for (ax, az), (bx, bz), thick in stations:
            rows.append(((ax, 0, az), (ax + (bx - ax) * 0.38, side * thick, az + (bz - az) * 0.38), (bx, 0, bz)))
        for p, q in zip(rows, rows[1:]):
            s.quad(p[0], p[1], q[1], q[0], keys[0])
            s.quad(p[1], p[2], q[2], q[1], keys[1])
        end = (tip[0], 0, tip[1])
        s.flat(rows[-1][0], rows[-1][1], end, keys[0])
        s.flat(rows[-1][1], rows[-1][2], end, keys[1])


def first_sail(s):
    sail(s, [((0.5, 12.4), (-24, 10.2), 1.5), ((-7.6, 18.6), (-23.0, 15.2), 1.15), ((-13.8, 23.6), (-23.4, 20.4), 0.8), ((-19.6, 27.0), (-25.2, 25.2), 0.4)], (-29, 28.0), (GIANT[1], GIANT[0]))


def second_sail(s):
    sail(s, [((-3.5, 6.4), (-16, 4.6), 0.8), ((-10.2, 10.6), (-16.4, 8.6), 0.5)], (-19.2, 12.8), (GIANT[1], GIANT[0]))
    sail(s, [((-8.5, -5.4), (-17, -3.8), 0.7), ((-13.6, -8.9), (-17.6, -7.0), 0.4)], (-20.2, -10.4), (GIANT[2], GIANT[1]))


def giant_tail():
    s = Solid("whale_tail", "A whale shark's tail fin, tall over and short under, from its stalk at its origin.")
    s.loft([tucked(-79, 0.97, 80), girth(-7, 2.0, 2.6, 2.2), [(-15.5, 0, 0)]], hide_of, ends=(GIANT[1], False))
    # Two horns of a crescent, each broad at the stalk and drawn out to a point.
    sail(s, [((-1, 2.2), (-14.5, 0.0), 1.7), ((-7.6, 9.6), (-17.0, 6.8), 1.25), ((-14.2, 16.9), (-21.6, 13.6), 0.9), ((-21.6, 24.0), (-27.4, 20.8), 0.6), ((-30.0, 30.8), (-34.0, 28.6), 0.3)], (-43, 39), (GIANT[1], GIANT[0]))
    sail(s, [((-2, -2.0), (-14.5, 0.0), 1.6), ((-7.4, -7.2), (-15.6, -4.8), 1.0), ((-12.4, -12.6), (-18.4, -9.8), 0.65), ((-18.6, -18.0), (-22.6, -15.6), 0.3)], (-29, -24), (GIANT[2], GIANT[1]))
    marks = marks_of(s)
    for x, z in ((-12.2, 7.8), (-18.0, 14.9), (-24.6, 21.9)):
        for side in (-1, 1):
            places = []
            for k in range(6):
                turn = TAU * k / 6
                at, out = pressed_on(s, (x + 1.15 * math.cos(turn), side * 9, z + 1.15 * math.sin(turn)), (0, -side, 0))
                places.append(tuple(at[n] + out[n] * 0.1 for n in range(3)))
            marks.fan(places, SPECK)
    return [s, marks]


def giant_fin():
    s = Solid("whale_fin", "A whale shark's side fin for +y, 34 long and swept back, from its root at its origin.")
    rings = []
    for y, fore, hind, thick in ((0, 7.0, -9.0, 0.9), (7, 5.6, -9.7, 0.85), (14, 2.2, -10.6, 0.72), (20.5, -2.6, -12.6, 0.56), (26.5, -8.6, -15.8, 0.38), (31, -14.6, -18.6, 0.22)):
        wide = fore - hind
        rings.append([(fore, y, 0), (fore - wide * 0.3, y, thick), (hind, y, 0), (fore - wide * 0.3, y, -thick)])
    rings.append([(-20.5, 34, 0)])

    def key(span, side):
        if side > 1:
            return GIANT[3]
        # Over, a paler fore edge and a dark blade.
        return GIANT[1] if side == 0 else GIANT[0]

    s.loft(rings, key)
    marks = marks_of(s)
    for x, y in ((-2.0, 4), (-5.8, 8.0), (-2.9, 11.3), (-7.2, 15), (-9.9, 19.3), (-8.1, 22.7), (-13.4, 26.6)):
        places = []
        for k in range(6):
            turn = TAU * k / 6
            at, out = pressed_on(s, (x + 1.15 * math.cos(turn), y + 1.15 * math.sin(turn), 9), (0, 0, -1))
            places.append(tuple(at[n] + out[n] * 0.16 for n in range(3)))
        marks.fan(places, SPECK)
    return [s, marks]


# The small crabs of the sand, 7 across, their origin on the ground.


def crab(name, note, colors):
    s = Solid(name, note)
    dark, main, light = colors
    # The shell: broad ahead, a tooth at each shoulder, its back in two steps.
    sides = 12
    shape = [(1.0, 1.0), (1.0, 1.0), (0.98, 1.08), (0.9, 1.0), (1.0, 0.96), (1.0, 0.92), (1.0, 1.0)]
    rings = []
    for z, a, b, off in ((1.0, 1.05, 1.5, 0.0), (1.8, 1.7, 2.25, 0.0), (2.55, 1.35, 1.75, -0.08), (3.0, 0.65, 0.9, -0.18)):
        ring = []
        for k in range(sides):
            turn = TAU * k / sides
            p, q = shape[min(k, sides - k)]
            ring.append((off + a * p * math.cos(turn), b * q * math.sin(turn), z))
        rings.append(ring)

    def key(span, side):
        if span == 0:
            return PALE
        # Over the back a light saddle, and a light brow before it.
        return light if span == 2 and side in (0, 1, 10, 11) else main

    s.loft(rings, key, ends=(PALE, light))
    for side in (-1, 1):
        s.tube([(1.3, side * 0.6, 2.3), (1.5, side * 0.72, 3.4)], [0.2, 0.13], 4, dark, ends=(False, False))
        with s.at(1.55, side * 0.72, 3.56, ry=-22):
            s.lathe([(-0.34, 0, 0), (-0.16, 0.31, 0.31), (0.17, 0.31, 0.31), (0.34, 0, 0)], 6, BLACK)
        at, out = pressed_on(s, (4.0, side * 1.7, 4.9), (-2.45, side * -0.98, -1.25))
        bead_on(s, tuple(at[n] + out[n] * 0.012 for n in range(3)), out, [(0.1, 0.0), (0, 0.0)], ["8"], sides=3)
        # Its claws, folded before it, one the larger.
        big = 1.0 if side > 0 else 0.74
        s.tube([(0.9, side * 1.8, 1.7), (1.7, side * 2.5, 1.75), (2.3, side * 2.6, 1.6)], [0.32, 0.4, 0.3], 4, main, ends=(False, False))
        # Along the claw and across it, from the wrist: a broad hand, the finger
        # that stays and the one that shuts on it, with a gap between.
        put = lambda u, v: (2.0 + big * (u * 0.9 + v * 0.44), side * (2.6 - big * (u * 0.44 - v * 0.9)), 1.6)
        tips = lambda span, _side: light if span == 0 else dark
        s.tube([put(0.0, 0.0), put(0.62, 0.02), put(1.3, 0.0)], [0.3 * big, 0.74 * big, 0.54 * big], 6, light, ends=(False, main))
        s.tube([put(1.0, 0.28), put(1.72, 0.44), put(2.45, 0.06)], [0.36 * big, 0.3 * big, 0], 4, tips, ends=(False, False))
        s.tube([put(1.0, -0.3), put(1.6, -0.46), put(2.2, -0.2)], [0.3 * big, 0.23 * big, 0], 4, tips, ends=(False, False))
    return s


def crab_legs(name, note, colors, first):
    """Three legs that step together: two of one side and one of the other."""
    s = Solid(name, note)
    dark, main, _ = colors
    for side, x, turn in (((1, 0.9, 0.5), (1, -1.1, -0.6), (-1, -0.1, 0.0)) if first else ((-1, 0.9, 0.5), (-1, -1.1, -0.6), (1, -0.1, 0.0))):
        s.tube([(x * 0.9, side * 1.15, 1.6), (x + turn * 0.3, side * 2.35, 2.05), (x + turn * 0.6, side * 2.95, 2.28), (x + turn * 1.05, side * 3.6, 1.1), (x + turn * 1.3, side * 3.95, -0.02)], [0.2, 0.32, 0.27, 0.19, 0], 3, lambda span, _side: main if span < 2 else dark, ends=(False, False), phase=TAU / 4)
    return s


RED = [("p", (-26, -8)), ("q", (-28, -2)), ("r", (-26, 2))]
# On the dry sand, which is bright by day, a pale one could not be seen.
SHORE = [("1", (0, 0)), ("u", (6, 0)), ("v", (10, 6))]


def squidlet():
    s = Solid("squidlet", "A squid the length of a hand that jets backward: its mantle at +x, its arms behind.")
    a, b = ("w", (-20, 4)), ("x", (-10, 0))
    # Darker down its back, from the tip to the collar; then the narrow neck and the head.
    s.lathe([(4.6, 0, 0), (3.1, 0.75, 0.7), (1.2, 1.2, 1.14), (-0.75, 1.02, 0.98), (-0.95, 0.72, 0.7), (-1.6, 0.86, 0.78), (-2.3, 0.45, 0.42)], 8, lambda span, side: a if side in (1, 2) or span == 3 else b, phase=0.0, ends=(None, a))
    for side in (-1, 1):
        s.fan([(4.45, 0, 0.1), (3.6, side * 1.5, 0.1), (2.7, side * 2.2, 0.1), (1.9, side * 1.9, 0.1), (1.5, side * 0.6, 0.1)], a)
        at, out = pressed_on(s, (-1.55, side * 9, 0.15), (0, -side, 0))
        bead_on(s, at, out, [(0.43, 0.02), (0, 0.06)], [("x", (-10, 8))], sides=6)
        bead_on(s, at, out, [(0.34, 0.06), (0, 0.26)], [BLACK], sides=6)
    for k in range(6):
        t = TAU * (k + 0.5) / 6
        y, z = math.cos(t), math.sin(t)
        long = 1.0 if k in (0, 5) else 0.78
        # Each arm spreads and then draws in, two of them the longer.
        p = [(-2.0 - 3.6 * long * u, y * r, z * r * 0.9, w) for u, r, w in ((0.0, 0.34, 0.2), (0.45, 0.95, 0.17), (1.0, 0.8, 0.0))]
        side = lambda q, sign: (q[0], q[1] - z * q[3] * sign, q[2] + y * q[3] * sign)
        for m, n in zip(p, p[1:]):
            s.quad(side(m, 1), side(m, -1), side(n, -1), side(n, 1), b if k % 2 else a)
    return s


def star():
    s = Solid("sea_star", "A star that lies on the floor.")
    ridge, flank = ("w", (18, 3)), ("v", (24, 4))
    for k in range(5):
        with s.at(rz=72 * k):
            turned = lambda angle, r, z: (r * math.cos(math.radians(angle)), r * math.sin(math.radians(angle)), z)
            top, tip = (0, 0, 1.1), (4.0, 0, 0.12)
            # A ridge down each arm, soft shoulders beside it and a rounded end.
            high = [(1.6, 0, 0.92), (2.9, 0, 0.66), (3.72, 0, 0.36)]
            for side in (1, -1):
                crook = turned(36 * side, 1.3, 0)
                hollow = turned(36 * side, 0.75, 0.72)
                over = [(1.55, side * 0.5, 0.72), (2.8, side * 0.36, 0.52)]
                low = [(1.75, side * 0.9, 0), (2.9, side * 0.66, 0), (3.72, side * 0.34, 0)]
                s.flat(top, high[0], hollow, ridge)
                s.flat(hollow, high[0], over[0], ridge)
                s.quad(high[0], high[1], over[1], over[0], ridge)
                s.flat(high[1], high[2], over[1], ridge)
                s.quad(hollow, over[0], low[0], crook, flank)
                s.quad(over[0], over[1], low[1], low[0], flank)
                s.quad(over[1], high[2], low[2], low[1], flank)
                s.flat(high[2], tip, low[2], flank)
                # Under, flat on the floor.
                s.fan([(0, 0, 0), crook, low[0], tip], flank)
    return s


def urchin():
    s = Solid("urchin", "An urchin of long spines.")
    s.ball((0, 0, 1.3), (1.75, 1.75, 1.5), lambda span, side: ("2", (22, -4)) if side % 2 else ("1", (26, 2)), sides=10, levels=3)
    spine = [("3", (20, 0)), ("2", (20, 0)), ("2", (20, -5))]

    def stand(a, up, long, wide, color):
        c, h = math.cos(up), math.sin(up)
        way = (math.cos(a) * c, math.sin(a) * c, h)
        near, far = (tuple(way[n] * r + (1.3 if n == 2 else 0) for n in range(3)) for r in (1.3, long))
        s.tube([near, far], [wide, 0.0], 3, color, ends=(False, False))

    # The long ones, and between them short ones, more the higher.
    for ring, (count, up) in enumerate(((9, 0.12), (7, 0.62), (4, 1.1))):
        for k in range(count):
            stand(TAU * (k + ring * 0.4) / count, up, 3.5 + 0.5 * (k % 2), 0.24, spine[0] if (k + ring) % 3 == 0 else spine[1])
    for ring, (count, up, long) in enumerate(((9, 0.38, 2.9), (7, 0.86, 2.7), (4, 1.3, 2.6), (7, -0.22, 2.3))):
        for k in range(count):
            stand(TAU * (k + 0.5 + (ring % 2) * 0.35) / count, up, long + 0.3 * (k % 2), 0.2, spine[2] if k % 3 else spine[0])
    return s



def with_mirror(solid):
    """A part for +y and `NAME_l`, its mirror for the other side."""
    other = Solid(solid.name + "_l", solid.note.split(",")[0].rstrip(".") + ", for the other side.")
    with other.at(size=(1, -1, 1)):
        other.add(solid)
    return [solid, other]


# The sharks: a gray one of the slope, 46 long, and the great one, of the same
# parts made heavier, 104 long. Their game is the ring they swim round what they
# hunt, so what shows from the side is the fin, the tail and the pale belly.

GRAY = [("K", (0, 8)), ("L", (0, 0)), ("M", (0, 0)), ("N", (0, 0))]
SLATE = [("K", (0, 0)), ("K", (4, 10)), ("L", (4, 4)), ("M", (4, 2))]
WHITE = ("8", (0, -2))


def hunter_ring(x, wide, high, dz=0.0, low=None, lip=None, turns=(0, 30, 60, 90, 120, 150, 180)):
    """Ten corners round a shark: 0 starboard, 3 the back, 6 port, and three
    under it. With a `lip`, its height, the under side is cut off there: the roof of its mouth."""
    low = high if low is None else low
    over = [(x, wide * math.cos(math.radians(turn)), dz + high * math.sin(math.radians(turn))) for turn in turns]
    if lip is not None:
        return over + [(x, -wide * 0.88, lip), (x, 0, lip + high * 0.1), (x, wide * 0.88, lip)]
    return over + [(x, -wide * 0.72, dz - low * 0.72), (x, 0, dz - low), (x, wide * 0.72, dz - low * 0.72)]


def on_hull(rings, x, side, share, off=0.0):
    """A place on the loft of `rings`, at `x` and a `share` of the way over a
    side, `off` out from it."""
    for near, far in zip(rings, rings[1:]):
        if len(near) == len(far) and near[0][0] > far[0][0] and near[0][0] >= x >= far[0][0]:
            break
    t = (near[0][0] - x) / (near[0][0] - far[0][0])
    along = lambda k: tuple(near[k][n] + (far[k][n] - near[k][n]) * t for n in range(3))
    a, b = along(side), along((side + 1) % len(near))
    out = unit(cross(tuple(near[side][n] - far[side][n] for n in range(3)), tuple(b[n] - a[n] for n in range(3))))
    if out[1] * (a[1] + b[1]) + out[2] * (a[2] + b[2]) < 0:
        out = tuple(-v for v in out)
    return tuple(a[n] + (b[n] - a[n]) * share + out[n] * off for n in range(3))


def stare(s, middle, out, size, sides, lid, brow, color, glint):
    """A hunter's eye, looking along `out`: a dome in a lid, which a dark brow
    crosses from behind down to its fore side."""
    along = unit(tuple((1.0, 0, 0)[n] - out[0] * out[n] for n in range(3)))
    up = cross(out, along)
    up = up if up[2] > 0 else tuple(-v for v in up)

    def put(angle, r, rise, fore=0.0):
        a, b = math.cos(angle) * r + fore, math.sin(angle) * r
        return tuple(middle[n] + along[n] * a * size + up[n] * b * size + out[n] * rise * size for n in range(3))

    turns = [TAU * (k + 0.5) / sides for k in range(sides)]
    rings = [[put(a, 1.55, -0.3) for a in turns], [put(a, 1.0, 0.3) for a in turns], [put(0, 0, 0.62)]]
    s.loft(rings, lambda span, side: color if span else (brow if side < sides // 2 else lid), ends=(False, False))
    s.flat(put(0.3, 0.72, 0.56), put(1.5, 0.66, 0.56), put(0.9, 0.2, 0.68), glint)


def foil(s, chords, end, put, key):
    """A fin with a section: `chords` are how far out, its fore and hind edge
    and how thick, and `end` where it runs out to, (out, along). `put` lays
    (along, across, out). Sides 0 and 3 go to the fore edge, 1 and 2 to the hind one."""
    rings = []
    for out, fore, hind, thick in chords:
        fat = fore + (hind - fore) * 0.36
        rings.append([put(fore, 0, out), put(fat, thick / 2, out), put(hind, 0, out), put(fat, -thick / 2, out)])
    s.loft(rings + [[put(end[1], 0, end[0])]], key, ends=(False, False))


def upright(x, y, z):
    return (x, y, z)


def back_fin(c, count):
    """The colors of a back fin: its foot darker, and its hind side."""
    return lambda span, side: (c[1] if span < count else c[2]) if side in (0, 3) else (shifted(c[1], 0, -3) if span < count else c[1])


def sail_out(name, note, c, sail, count, low):
    """What of a back fin is over the height `low`: seen over the water while the rest is in it."""
    s = Solid(name, note)
    chords, end = sail
    over = [k for k, chord in enumerate(chords) if chord[0] > low]
    below, first = chords[over[0] - 1], chords[over[0]]
    t = (low - below[0]) / (first[0] - below[0])
    foil(s, [tuple(below[n] + (first[n] - below[n]) * t for n in range(4))] + chords[over[0]:], end, upright, lambda span, side: back_fin(c, count)(span + over[0] - 1, side))
    return s


def shark(name, note, c, rings, mouth, sail, count, small, eye, gills, arc, teeth, scars=()):
    """A shark's body. `rings` are as `hunter_ring` takes them, from the nose
    back, and `mouth` is the one that is the back of its mouth."""
    s = Solid(name, note)
    throat = ("u", (0, -20))
    made = []
    for k, r in enumerate(rings):
        if k == mouth:
            # The wall of the throat, which the jaw hangs before.
            made.append(hunter_ring(*r[:5], lip=r[5]))
            made.append(hunter_ring(*r[:5]))
        elif 0 < k < len(rings) - 1:
            made.append(hunter_ring(*r))
        else:
            # Its ends are small, and eight corners round enough for them.
            made.append(hunter_ring(*r, turns=(0, 48, 48, 90, 132, 132, 180)))
    made.insert(0, [(rings[0][0] + rings[0][1] * 0.75, 0, rings[0][3] + rings[0][2] * 0.1)])

    def key(span, side):
        # The back dark down to a line along its middle, and white under it.
        if side in (2, 3):
            return c[0] if span > 1 and span % 3 == 1 else c[1]
        if side in (1, 4):
            return c[1]
        if side in (0, 5):
            return c[2]
        if side in (7, 8) and 2 <= span <= mouth + 1:
            return throat
        # The tip of its snout is dark all round.
        return c[1] if span == 0 else WHITE

    s.loft(made, key)
    foil(s, *sail, upright, back_fin(c, count))
    for chords, end in small:
        foil(s, chords, end, upright, lambda span, side: c[2] if side in (0, 3) else c[1])
    hull = made[mouth + 2:]
    for other in (False, True):
        x, share, size, sides = eye
        near, far = (on_hull(made, x, 5 if other else 0, 1 - share if other else share, off) for off in (0.0, 1.0))
        stare(s, near, tuple(far[n] - near[n] for n in range(3)), size, sides, c[3], c[0], BLACK, "8")
        # Five gill slits, each folded over the line along its middle.
        x, apart, long, wide, off = gills
        up, down = (5, 6) if other else (0, 9)
        turned = lambda side, share: share if side == 0 or side == 6 else 1 - share
        for k in range(5):
            at, tall = x - k * apart, long * (1 - k * 0.07)
            mid = [on_hull(hull, at - step, up, turned(up, 0.0), off) for step in (0, wide)]
            s.flat(on_hull(hull, at - wide * 1.2, up, turned(up, tall), off), *mid, c[0])
            s.flat(on_hull(hull, at - wide * 0.2, down, turned(down, tall * 0.8), off), *mid, c[0])
        # Its scars are most on one side.
        for a, b, wide in scars[2:] if other else scars:
            ends = [on_hull(hull, x, up, turned(up, share), off) for x, share in (a, (a[0] - wide, a[1]), b)]
            s.flat(*ends, c[3])
    # The upper teeth, round the front of the mouth from corner to corner.
    x, long, wide, z, lean = arc
    places = []
    for k in range(teeth + 1):
        angle = math.radians(-82 + 164 * k / teeth)
        places.append((x + long * math.cos(angle) ** 0.75, wide * math.copysign(abs(math.sin(angle)) ** 0.9, angle), z))
    for k, (a, b) in enumerate(zip(places, places[1:])):
        mid = tuple((a[n] + b[n]) / 2 for n in range(3))
        size = lean * (0.62 + 0.38 * math.sin(math.pi * (k + 0.5) / teeth)) * (1.0 if k % 2 else 0.84)
        s.flat(a, b, (mid[0] - size * 0.12, mid[1] * 0.97, z - size), TOOTH)
    return s


def shark_jaw(name, note, c, long, wide, high, teeth, rows=1):
    """The lower jaw: a trough with a dark gum along its rim, a tongue in it and
    `rows` of teeth round it."""
    s = Solid(name, note)
    gum, floor, tongue = ("u", (0, -14)), ("u", (0, -20)), ("u", (0, -6))

    def half(t):
        """How wide it is a share `t` of the way to its chin."""
        return wide * max(0.0, 1 - t ** 2.6) ** 0.62

    rings = []
    for t, deep in ((0.0, 1.0), (0.36, 0.95), (0.68, 0.74), (0.9, 0.46)):
        y, x = half(t), long * t
        right = [(y, 0.4), (y, 0.4 - high * 0.17 * deep), (y * 0.94, 0.4 - high * 0.56 * deep), (y * 0.6, 0.4 - (high + 0.4) * deep)]
        inner = [(y * 0.3, 0.12), (y * 0.8, 0.4)]
        rings.append([(x, a, z) for a, z in right] + [(x, -a, z) for a, z in right[::-1]] + [(x, -a, z) for a, z in inner[::-1]] + [(x, a, z) for a, z in inner])
    key = (gum, WHITE, WHITE, WHITE, WHITE, WHITE, gum, gum, floor, tongue, floor, gum)
    s.loft(rings + [[(long, 0, 0.3)]], lambda span, side: key[side], ends=(WHITE, False))

    def at(angle, inside):
        t = math.cos(angle) ** 0.8
        return long * (t * 0.97 - inside * 0.05), half(min(t, 0.97)) * (0.93 - inside * 0.1) * math.copysign(1, angle)

    for row in range(rows):
        for k in range(teeth * 2 - row):
            middle = math.radians(-80 + 160 * (k + 0.5) / (teeth * 2 - row))
            (ax, ay), (bx, by) = at(middle - 0.9 / teeth, row), at(middle + 0.9 / teeth, row)
            mx, my = (ax + bx) / 2, (ay + by) / 2
            tall = long * (0.125 + 0.035 * (k % 2)) * (1 - row * 0.25)
            tip, root = (mx - tall * 0.25, my * 0.96, 0.4 + tall), (mx - long * 0.06, my * 0.84, 0.3)
            s.flat((ax, ay, 0.34), (bx, by, 0.34), tip, TOOTH)
            if row == 0:
                s.flat((bx, by, 0.34), root, tip, TOOTH)
                s.flat(root, (ax, ay, 0.34), tip, TOOTH)
    return s


def shark_tail(name, note, c, back, high, low):
    """The tail fin, long over and short under, its stalk's end at the origin."""
    s = Solid(name, note)
    thick = back * 0.09
    stalk = []
    for x, wide, tall, z in ((0.75, 0.12, 0.5, 0), (-back * 0.1, 0.98, 1.35, 0), (-back * 0.22, 0.6, 1.25, high * 0.03)):
        stalk.append([(x, thick * wide * math.cos(TAU * k / 6), z + thick * tall * math.sin(TAU * k / 6)) for k in range(6)])
    s.loft(stalk + [[(-back * 0.42, 0, high * 0.06)]], lambda span, side: WHITE if side > 2 and span == 0 else c[1], ends=(c[1], False))
    under = [(-0.76, -0.45, -0.61, 0.25), (-0.42, -0.26, -0.5, 0.6)]
    over = [(0.0, 0.02, -0.33, 1.1), (0.27, -0.2, -0.5, 0.8), (0.54, -0.45, -0.72, 0.6), (0.72, -0.63, -0.83, 0.45), (0.85, -0.78, -1.03, 0.3)]
    chords = [(z * low, a * back, b * back, t * thick) for z, a, b, t in under] + [(z * high, a * back, b * back, t * thick) for z, a, b, t in over]
    shade = (c[2], c[1], c[1], c[1], c[2], c[2], c[2])
    foil(s, chords, (high, -back * 1.01), upright, lambda span, side: shade[span] if side in (0, 3) else c[1])
    s.loft([[(-back * 0.6, 0, -low)], [(a, y * t / 2, chords[0][0]) for a, y, t in ((chords[0][1], 0, 0), (chords[0][1] * 0.64 + chords[0][2] * 0.36, 1, chords[0][3]), (chords[0][2], 0, 0), (chords[0][1] * 0.64 + chords[0][2] * 0.36, -1, chords[0][3]))]], c[2], ends=(False, False))
    return s


def shark_fin(name, note, c, long, wide, sweep):
    """A wing for +y, its fore edge bowed and its hind one hollow, dark over and white under."""
    s = Solid(name, note)
    t, back = wide * 0.14, sweep + wide * 0.24
    chords = [(0.0, 0.0, -wide, 1.0), (0.24, -sweep * 0.13, -wide * 0.98 - sweep * 0.06, 0.9), (0.5, -sweep * 0.36, -wide * 0.9 - sweep * 0.22, 0.68), (0.76, -sweep * 0.66, -wide * 0.74 - sweep * 0.45, 0.42), (0.93, -sweep * 0.9, -back * 1.0, 0.22)]
    rings = [[(fore, y * long, 0), (fore + (hind - fore) * 0.34, y * long, t * z * 0.5), (hind, y * long, 0), (fore + (hind - fore) * 0.34, y * long, -t * z * 0.5)] for y, fore, hind, z in chords]

    def key(span, side):
        if side in (2, 3):
            # Under, white to its dark end.
            return WHITE if span < 3 else c[1]
        return c[1] if side == 0 or span > 3 else c[2]

    s.loft(rings + [[(-back * 0.985, long, 0)]], key, ends=(c[1], False))
    return s


# The back fins: their chords from the root in the back up, and where they end.
GRAY_SAIL = ([(3.5, 7.0, -1.2, 0.9), (5.2, 5.5, -3.4, 0.8), (7.4, 3.45, -2.9, 0.65), (9.6, 1.35, -2.3, 0.42), (11.1, -0.25, -2.4, 0.25)], (11.6, -1.5))
GREAT_SAIL = ([(10.6, 15.0, -6.0, 2.4), (14.0, 11.9, -11.0, 2.2), (18.6, 8.0, -8.7, 1.8), (23.4, 3.7, -7.2, 1.4), (28.4, -1.4, -6.7, 0.7)], (30.0, -4.8))


def gray_shark():
    return shark(
        "shark",
        "A gray shark of the slope: lean, its back dark and its belly white.",
        GRAY,
        [(19.7, 1.1, 0.85, 0.5, 0.6), (18.6, 1.9, 1.4, 0.45, None, -0.36), (16.2, 2.85, 2.25, 0.35, None, -0.45), (13.0, 3.6, 3.15, 0.2, 2.6, -0.5), (9.0, 4.05, 3.95, 0.1, 3.3), (4.5, 4.2, 4.3, 0, 3.7), (-1.0, 3.95, 4.15, 0, 3.6), (-6.5, 3.0, 3.35, 0.05, 2.85), (-11.5, 1.8, 2.2, 0.1, 1.85), (-15.5, 1.0, 1.3, 0.2, 1.15), (-18.0, 0.8, 0.9, 0.3, 0.9)],
        3,
        GRAY_SAIL,
        1,
        (([(1.6, -9.3, -12.6, 0.5), (3.2, -10.9, -14.0, 0.3)], (4.4, -13.3)), ([(-1.6, -7.8, -11.4, 0.5), (-3.4, -9.6, -13.0, 0.3)], (-4.8, -12.0))),
        (15.0, 0.66, 0.6, 6),
        (9.9, 0.95, 0.75, 0.42, 0.07),
        (13.2, 5.35, 2.85, -0.32, 1.25),
        11,
    )


def great_shark():
    return shark(
        "great",
        "The great shark: as long as a bus and as deep as a man is tall, scarred.",
        SLATE,
        [(44.3, 2.8, 2.3, 1.9, 1.7), (42.6, 4.7, 3.7, 1.55, None, -1.5), (37.4, 7.4, 6.5, 1.1, None, -1.9), (31.0, 9.4, 9.0, 0.5, 6.6, -2.1), (22.0, 11.4, 11.7, 0, 9.9), (11.0, 12.0, 12.6, 0, 11.2), (-2.0, 11.3, 12.1, 0, 10.7), (-15.0, 8.5, 9.6, 0, 8.2), (-28.0, 4.7, 5.9, 0.2, 5.0), (-42.0, 2.2, 2.4, 0.6, 2.4)],
        3,
        GREAT_SAIL,
        1,
        (([(4.0, -23.5, -30.0, 1.2), (7.6, -26.0, -33.4, 0.7)], (10.4, -31.6)), ([(-4.2, -19.5, -28.0, 1.2), (-8.4, -23.0, -31.4, 0.7)], (-12.0, -29.0))),
        (35.6, 0.66, 1.35, 8),
        (24.6, 2.4, 0.74, 1.0, 0.16),
        (31.4, 12.5, 7.3, -1.6, 3.2),
        11,
        scars=(((9.0, 0.78), (-1.5, 0.3), 1.5), ((5.5, 0.5), (-2.0, 0.16), 1.3), ((30.4, 0.85), (25.0, 0.5), 1.3)),
    )


# The giant squid, the leviathan of the open dark: 118 of mantle and head behind
# where its arms join, and 90 of arms ahead of that. +x is where the arms point.
# The game puts the arms together link by link (`src/squid.rs`), so a link is a
# length that thins from its front to its end by `THINS`, and the next is it again
# that much smaller.

DEEP_RED = [("u", (14, -24)), ("u", (16, -14)), ("u", (20, -4)), ("v", (22, 6))]
SUCKER = ("e", (-8, 2))
ARM_LONG, ARM_WIDE, THINS = 15.0, 4.6, 0.86
SPOT = lit(("6", (0, 0)))


def tube_ring(x, wide, high, dz=0.0, sides=14):
    return [(x, wide * math.cos(TAU * k / sides), dz + high * math.sin(TAU * k / sides)) for k in range(sides)]


# How wide and how high the mantle is along it, from its collar back.
MANTLE = [(-1.0, 16.4, 15.8), (-7.0, 17.6, 16.9), (-20.0, 18.7, 17.7), (-35.0, 18.9, 17.8), (-50.0, 17.9, 16.8), (-64.0, 15.6, 14.5), (-77.0, 12.1, 11.1), (-89.0, 7.9, 7.3), (-99.0, 3.9, 3.7)]


def on_mantle(x, angle, off=0.0):
    """A place on the mantle's hide, `angle` round from starboard by the back."""
    for (a, wide_a, high_a), (b, wide_b, high_b) in zip(MANTLE, MANTLE[1:]):
        if a >= x >= b:
            t = (a - x) / (a - b)
            return (x, (wide_a + (wide_b - wide_a) * t + off) * math.cos(angle), (high_a + (high_b - high_a) * t + off) * math.sin(angle))


def squid_mantle():
    s = Solid("squid_mantle", "The giant squid's mantle, 106 long, from its collar behind the head at its origin to its point.")
    c = DEEP_RED

    def key(span, side):
        # The back dark, in bands, the belly paler; 3 and 10 are the middles.
        side = min(side, 6 - side) if side < 7 else side
        if side in (2, 3):
            return c[0]
        if side == 1:
            return c[1] if span % 2 else ("u", (15, -18))
        if side == 0:
            return c[2]
        return ("w", (24, 6)) if side in (9, 10, 11) and 1 < span < 8 else c[3]

    # Its collar has a lip, rolled in round the head.
    s.loft([tube_ring(0.4, 12.6, 12.0), tube_ring(3, 14.2, 13.6)] + [tube_ring(*r) for r in MANTLE] + [[(-107, 0, 0)]], lambda span, side: ("u", (0, -28)) if span == 0 else key(span, side), ends=(("u", (0, -28)), None))
    # The pen under the hide, a ridge down the back.
    pen = [(-3, 2.0, 15.9, 17.6), (-20, 2.9, 17.0, 19.6), (-42, 2.8, 16.9, 19.7), (-64, 2.1, 13.9, 16.0), (-86, 1.2, 7.9, 9.4)]
    s.loft([[(x, wide, low), (x, 0, high), (x, -wide, low)] for x, wide, low, high in pen] + [[(-100, 0, 3.6)]], lambda span, side: c[1] if side == 0 else c[0], ends=(None, False))
    return s


def squid_spots():
    s = Solid("squid_spots", "The lights in the giant squid's hide, which run and flash: it goes with `squid_mantle`.")
    for k, x in enumerate((-10, -24, -38, -52, -66, -80)):
        # Each a low dome in the hide, drawn out along it.
        for angle in (0.05, 0.5, 0.97) if k % 2 else (0.27, 0.74):
            size = 1.9 - k * 0.14 - (0.5 if angle > 0.6 else 0)
            for side in (-1, 1):
                put = lambda along, round_, off: tuple(v * (side if n == 1 else 1) for n, v in enumerate(on_mantle(x + along * size * 1.5, angle + round_ * size * 1.06 / 17.0 * (1.0 + k * 0.06), off)))
                turns = [TAU * n / 7 for n in range(7)]
                s.loft([[put(math.cos(a), math.sin(a), -0.35) for a in turns], [put(0, 0, size * 0.85)]], SPOT, ends=(False, False))
    return s


def squid_fin():
    s = Solid("squid_fin", "The giant squid's fin for +y, a broad leaf by the mantle's point, from its root at its origin; the game waves it about x.")
    c = DEEP_RED
    # Rays from the root to the edge: where each starts, its bend and its end.
    rays = [((16, 0), (12.6, 3.4), (8.6, 9.4)), ((9, 0), (7.0, 9.4), (2.6, 18.6)), ((1, 0), (0.0, 14.6), (-5.2, 27.2)), ((-8, 0), (-9.0, 17.6), (-15.0, 32.0)), ((-17, 0), (-18.4, 16.4), (-25.0, 29.4)), ((-27, 0), (-28.4, 11.6), (-35.0, 20.4)), ((-36, 0), (-37.6, 4.6), (-42.0, 9.0))]
    for sign in (1, -1):
        # A leaf with a section: thick by the mantle, its edge thin.
        thick = [0.9 * math.sin(math.pi * (k + 0.5) / len(rays)) for k in range(len(rays))]
        for k, ((a, b, t), (p, q, r)) in enumerate(zip(rays, rays[1:])):
            h, j = sign * thick[k], sign * thick[k + 1]
            under = 1 if sign < 0 else 0
            s.quad((*a, h), (*p, j), (*q, j * 0.6), (*b, h * 0.6), c[1 + under] if k % 2 else c[0 + under])
            s.quad((*b, h * 0.6), (*q, j * 0.6), (*r, 0), (*t, 0), c[2] if k % 2 else c[1 + under])
    return s


def squid_head():
    s = Solid("squid_head", "The giant squid's head, 28 long, the mantle's collar behind its origin and its arms joined 14 ahead of it.")
    c = DEEP_RED

    def key(span, side):
        side = min(side, 6 - side) if side < 7 else side
        return c[0] if side in (2, 3) else c[1] if side == 1 else c[2] if side == 0 else c[3]

    s.loft([tube_ring(-8, 10.6, 10.0), tube_ring(-3, 12.2, 11.2), tube_ring(4, 13.0, 11.7), tube_ring(10, 12.3, 11.2), tube_ring(15, 10.8, 10.2), tube_ring(18, 8.9, 8.7)], key, ends=(c[0], ("u", (0, -26))))
    # The siphon, under it, with a rolled lip.
    s.tube([(-6, 0, -9), (1, 0, -12.9), (7, 0, -14.6), (10, 0, -15)], [4.6, 3.9, 2.9, 2.75], 8, lambda span, side: c[2] if span == 2 else c[3], ends=(False, False))
    s.tube([(10, 0, -15), (7.6, 0, -14.6)], [2.75, 1.7], 8, BLACK, ends=(False, BLACK))
    # The sockets of its eyes: a ring of flesh, a heavy lid over the upper half of it.
    for side in (-1, 1):
        rings = []
        for size, y in ((8.9, 8.2), (7.5, 12.2), (6.3, 14.0), (5.3, 13.0)):
            rings.append([(3 + size * math.cos(TAU * (k + 0.5) / 12), side * (y + (0.0 if size > 8 else 0.25 if k in (1, 2, 3, 4) else 0.0)), 2.4 + size * 0.96 * math.sin(TAU * (k + 0.5) / 12)) for k in range(12)])

        s.loft(rings, lambda span, turn: (c[1], c[3], c[2] if turn < 5 else BLACK)[span], ends=(False, BLACK))
    return s


def squid_eye():
    s = Solid("squid_eye", "The giant squid's eye for +y, as wide as a diver is tall: gold, lit, with a black slot, looking along +y from its origin.")
    gold, rim, deep = lit(("s", (-4, 0))), lit(("r", (-12, 0))), lit(("r", (-4, 2)))
    sides = 12
    ring_ = lambda size, y: [(size * math.cos(TAU * (k + 0.5) / sides) * 1.035, y, size * math.sin(TAU * (k + 0.5) / sides)) for k in range(sides)]
    # A dome: its dark edge, the gold, and a deeper ring round the slot.
    s.loft([ring_(5.6, -0.7), ring_(4.7, 0.75), ring_(3.1, 1.5), [(0, 1.8, 0)]], lambda span, side: (rim, gold, deep)[span], ends=(False, False))
    # The slot, bent like a smile, and the light in the eye.
    top = [(-3.6, 0.5), (-1.9, 1.35), (0, 1.15), (1.9, 1.35), (3.6, 0.5)]
    low = [(-3.6, 0.5), (-2.2, -0.75), (0, -1.15), (2.2, -0.75), (3.6, 0.5)]
    face = lambda x, z: (x, 1.92 - max(0.0, math.hypot(x, z) - 1.0) * 0.16, z)
    for k in range(4):
        s.quad(face(*low[k]), face(*low[k + 1]), face(*top[k + 1]), face(*top[k]), BLACK)
    s.quad((1.3, 1.93, 2.5), (2.4, 1.9, 1.9), (1.8, 1.94, 1.3), (0.8, 1.94, 1.7), lit("8"))
    # Its lid, a fold over the top of the dome, lower at the fore side.
    fold = [(5.75 * math.cos(TAU * (k + 0.5) / sides), 0.3, 5.65 * math.sin(TAU * (k + 0.5) / sides)) for k in range(6)]
    brow = [(5.3, 0.45, 1.2), (4.2, 1.2, 2.4), (1.5, 1.72, 2.85), (-1.5, 1.72, 3.1), (-4.2, 1.2, 3.0), (-5.3, 0.45, 1.5)]
    s.loft([fold, brow], lambda span, k: DEEP_RED[2], ends=(False, False), closed=False)
    return s


def squid_beak(name, note, sign):
    """Half a parrot's beak, hooked and hollow, its root in a cuff of flesh."""
    s = Solid(name, note)
    shell, dark = "9", ("K", (0, -2))
    rings = []
    for x, wide, high, low in ((0, 5.0, 5.0, 0.0), (3.4, 4.5, 4.9, 0.2), (7.0, 3.1, 4.2, 0.1), (10.4, 1.5, 2.5, -0.7)):
        right = [(wide, low), (wide * 0.9, low + (high - low) * 0.62)]
        rings.append([(x, y, sign * z) for y, z in right] + [(x, 0, sign * high)] + [(x, -y, sign * z) for y, z in right[::-1]] + [(x, 0, sign * (low + (high - low) * 0.34))])
    s.loft(rings + [[(13, 0, -1.8 * sign)]], lambda span, side: dark if side > 3 else shell if span < 1 else ("K", (0, 4)) if side in (1, 2) else dark)
    return s


def sucker(s, x, y, z, size, tilt=0.0, sides=6):
    """A cup that looks along -z: a rolled rim and a dark middle sunk in it."""
    turns = [TAU * (k + 0.5) / sides for k in range(sides)]
    with s.at(x, y, z, rx=tilt):
        s.loft([[(size * 1.12 * math.cos(a), size * math.sin(a), 0.55) for a in turns], [(size * 0.84 * math.cos(a), size * 0.74 * math.sin(a), -0.62) for a in turns], [(0, 0, 0.1)]], lambda span, side: SUCKER if span == 0 else ("w", (16, -14)), ends=(False, False))


def arm_ring(x, r, sides=10):
    """An arm's section: round over, a little flat under, where its suckers are."""
    out = []
    for k in range(sides):
        a = TAU * k / sides + TAU / 4
        y, z = r * math.cos(a), r * math.sin(a)
        out.append((x, y, max(z, -r * 0.9)))
    return out


def arm_hide(span, side):
    """The back of an arm dark, its flanks red, pale by the suckers."""
    c = DEEP_RED
    side = min(side, 9 - side)
    return (c[1] if span % 2 else c[0]) if side == 0 else c[1] if side == 1 else c[2] if side == 2 else c[3]


def squid_link():
    s = Solid("squid_link", "A link of the giant squid's arm, 15 long along +x and thinning by 0.86; its suckers are on its -z side, which is turned inward.")
    near, far = ARM_WIDE, ARM_WIDE * THINS
    # A round end goes back into the link before, and one on into the next, so that it bends as one arm.
    s.loft([arm_ring(-2.6, near * 0.84), arm_ring(0, near), arm_ring(ARM_LONG * 0.5, (near + far) * 0.5), arm_ring(ARM_LONG, far), [(ARM_LONG + 1.8, 0, 0)]], lambda span, side: arm_hide((1, 0, 1, 0)[span], side), ends=(False, False))
    for x, r in ((3.6, near * 0.96), (11.0, far * 1.04)):
        for side in (-1, 1):
            sucker(s, x, side * r * 0.46, -r * 0.9, 1.55 * r / near, side * 22)
    return s


def squid_tip():
    s = Solid("squid_tip", "The end of the giant squid's arm, as a link of it is, drawn out to a point.")
    s.loft([arm_ring(-2.6, ARM_WIDE * 0.84), arm_ring(0, ARM_WIDE), arm_ring(9, ARM_WIDE * 0.8), arm_ring(19, ARM_WIDE * 0.53), arm_ring(30, ARM_WIDE * 0.24), [(40, 0, 0)]], lambda span, side: arm_hide(span + 1, side), ends=(False, False))
    for x, size in ((3.4, 1.35), (10.0, 1.1), (17.0, 0.8)):
        r = ARM_WIDE * (1 - x / 41)
        for side in (-1, 1):
            s.gem((x, side * r * 0.42, -r * 0.96), (size * 1.1, size, 0.8), SUCKER)
    return s


def squid_cord():
    s = Solid("squid_cord", "A length of the giant squid's two long arms, 18 along +x, as thick at one end as at the other.")
    c = DEEP_RED
    with s.at(size=(1, 1, 0.87)):
        s.tube([(-1.5, 0, 0), (0, 0, 0), (18, 0, 0), (19.5, 0, 0)], [1.9, 2.3, 2.3, 1.9], 8, lambda span, side: c[1] if side in (1, 2) else c[2] if side in (0, 3) else c[3], ends=(False, False))
    return s


def squid_club():
    s = Solid("squid_club", "The hooked club at the end of each long arm of the giant squid, 34 along +x; its suckers and hooks are on its -z side.")
    c = DEEP_RED
    rings = []
    for x, wide, high, low in ((-1, 2.2, 2.2, 2.0), (4, 4.5, 2.5, 2.1), (10, 6.4, 2.6, 2.0), (17, 6.6, 2.4, 1.9), (24, 5.0, 1.9, 1.5), (30, 2.3, 1.2, 0.7)):
        # Broad, its rim thin, a keel over it and its palm flat.
        rings.append([(x, wide, 0), (x, wide * 0.52, high * 0.8), (x, 0, high), (x, -wide * 0.52, high * 0.8), (x, -wide, 0), (x, -wide * 0.6, -low), (x, wide * 0.6, -low)])
    s.loft(rings + [[(34, 0, 0.6)]], lambda span, side: (c[0] if span in (2, 4) else c[1]) if side in (1, 2) else c[2] if side in (0, 3) else c[3], ends=(c[1], False))
    for x, y, size in ((6, 2.0, 1.4), (11, 2.6, 1.75), (16.5, 2.7, 1.85), (22, 2.0, 1.45)):
        for side in (-1, 1):
            sucker(s, x, side * y, -2.1 + (0.45 if x > 20 else 0), size)
            # A hook beside each, curved back to the arm.
            root = [(x + size * 0.8, side * (y + 1.5), -1.5), (x - size * 0.8, side * (y + 1.5), -1.5), (x, side * (y + 0.9), -2.0)]
            s.loft([root, [(x - size * 0.9, side * (y + 0.9), -5.4)]], TOOTH, ends=(False, False))
    return s


def ink():
    s = Solid("ink", "A ball of a cloud of ink, 1 to each side; the game heaps and swells them.")
    s.ball((0, 0, 0), (0.97, 1.01, 0.92), lambda span, side: "9" if (span + side) % 2 else ("K", (0, -9)), sides=9, levels=4)
    s.rough(0.07, seed=16)
    return s


# What a maw leaves that the giant squid comes for.


def bait():
    s = Solid("bait", "A maw's heart, the great bait: a lump of dark meat with its lure still alight in it, 9 across.")
    meat, lean = ("u", (0, -8)), ("v", (0, -4))

    # A heart: heavy at one side, drawn to a blunt end, a deep fold round it.
    def round_(x, wide, high, dy, dz, fold=0.0):
        ring = []
        for k in range(10):
            a = TAU * k / 10
            r = 1.0 - (fold if k in (2, 7) else 0.0)
            ring.append((x, dy + wide * r * math.cos(a), dz + high * r * math.sin(a)))
        return ring

    rings = [[(4.5, 0.3, -0.5)], round_(3.7, 1.9, 1.8, 0.1, -0.1), round_(1.9, 3.3, 3.3, 0.0, -0.1, 0.2), round_(-0.6, 3.85, 3.9, 0.0, 0.0, 0.24), round_(-2.9, 2.9, 3.0, 0.1, 0.2, 0.18), round_(-4.2, 1.4, 1.5, 0.1, 0.4), [(-4.6, 0.1, 0.4)]]
    s.loft(rings, lambda span, side: lean if side in (3, 4, 8, 9) else meat)
    s.rough(0.16, low=-3.84)
    # What of the lure is alight in it: beads sunk in the meat.
    for x, y, z, size in ((2.6, 1.6, 2.4, 1.3), (-1.4, -2.6, 2.0, 1.05), (0.6, 2.8, -1.8, 1.0), (-3.0, 2.6, -1.0, 1.1)):
        way = unit((-x * 0.4, -y, -z))
        at, out = pressed_on(s, tuple(c - w * 12 for c, w in zip((x, y, z), way)), way)
        bead_on(s, at, out, [(size * 1.06, -0.3), (size * 0.86, 0.2)], [lean], sides=7)
        bead_on(s, at, out, [(size * 0.86, 0.2), (0, 0.62)], [lit("6")], sides=7)
    # Two cut vessels, each with a lip and dark inside.
    for path, wide, key in (([(3.2, 0, 0.8), (5.2, 0.55, 2.0), (7.1, 0.8, 2.15), (8.35, 0.45, 1.1)], [1.5, 1.15, 0.85, 0.72], ("v", (0, -8))), ([(-3.1, 0.6, 1.0), (-5.0, 0.45, 2.2), (-6.1, -0.1, 3.7), (-6.75, -0.7, 4.95)], [1.6, 1.2, 0.95, 0.8], ("u", (0, -4)))):
        s.tube(path, wide, 7, key, ends=(False, False))
        a, b = path[-2], path[-1]
        on = unit(tuple(b[n] - a[n] for n in range(3)))
        r = wide[-1]
        bead_on(s, b, on, [(r * 0.98, -0.12), (r * 1.12, 0.06), (r * 0.98, 0.3), (r * 0.62, 0.3), (0, -0.4)], [shifted(key, 0, 8)] * 3 + [("u", (0, -20))], sides=7)
    return s


SIDED = ("snapper_fin", "lancer_fin", "maw_fin", "clamper_leg", "clamper_claw", "emberwing_wing", "emberwing_tip", "skate_wing", "skate_tip", "cinder_leg", "cinder_jaw", "drifter_fore", "drifter_hind", "turtle_fore", "turtle_tip", "turtle_hind", "whale_fin", "whale_fin_marks", "shark_fin", "great_fin", "squid_fin", "squid_eye")

SOLIDS = [
    snapper(),
    snapper_jaw(),
    hunter_tail("snapper_tail", "A snapper's tail; it joins at (-8, 0, 0.2).", 5.2, 4.4, 3.2, CRIMSON),
    hunter_fin("snapper_fin", "A snapper's side fin for +y, at (1.6, 2, -0.6).", 3.6, 1.8, CRIMSON),
    lancer(),
    hunter_tail("lancer_tail", "A lancer's tail; it joins at (-17.6, 0, 0).", 8, 8.4, 3.0, AZURE),
    hunter_fin("lancer_fin", "A lancer's side fin for +y, at (2, 2.3, -0.6).", 9.0, 3.6, AZURE, 0.85),
    maw(),
    maw_jaw(),
    hunter_tail("maw_tail", "A maw's tail; it joins at (-30.4, 0, 0).", 13, 11.5, 6, PLUM),
    hunter_fin("maw_fin", "A maw's side fin for +y, at (-2, 10, -3).", 13, 8, PLUM, 0.7, plug=(1.0, 2.8)),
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
    fish("minnow", "A small fish of a school.", [("5", (30, 0)), ("N", None), "O", "O"], "8", 5.6, 1.1, eye=0.25),
    fish("fish_disc", "A disc of a reef fish, yellow with a dark bar.", [BLACK, "r", "s", "t"], "s", 6.0, 3.0, stripes=(2,), slim=0.2, shape=DISC, eye=0.3, iris=("t", (0, 8))),
    fish("fish_dart", "A slim blue reef fish.", [("6", (50, 0)), ("5", (44, 0)), ("6", (44, -6)), "7"], "7", 7.5, 1.1, slim=0.22, eye=0.26, iris="7"),
    fish("fish_blush", "A round pink reef fish.", ["u", "v", "w", "x"], "x", 5.4, 2.0, slim=0.34, shape=ROUND, eye=0.29, iris=("x", (0, 8))),
    fish("fish_lamp", "A dark fish of the deep with a lit belly.", ["K", "L", "L", "M"], lit("7"), 6.4, 1.8, slim=0.3, shape=ROUND, eye=0.27, iris=("O", (0, 4)), rim=1.9),
    puffer(),
    jelly("jelly", "A jelly's bell, which the game pulses.", ("x", (-20, 4)), ("w", (-20, 4)), "x"),
    jelly_arms("jelly_arms", "A jelly's arms, hung from the bell's origin.", ("x", (-20, 4)), ("w", (-20, 4))),
    jelly("jelly_glow", "A jelly of the deep, lit from inside.", ("5", (10, -8)), lit("6"), lit("7")),
    jelly_arms("jelly_glow_arms", "The lit jelly's arms.", "6", "5"),
    drifter(),
    flipper("drifter_fore", "A drifter's front flipper for +y, at (5, 6, -0.6).", 9.5, 3.6),
    flipper("drifter_hind", "A drifter's hind flipper for +y, at (-6, 5, -0.8).", 5.0, 2.8),
    turtle(),
    turtle_head(),
    blade("turtle_fore", "A turtle's front flipper for +y, at (6, 6.4, -0.4), to its joint at (-1.5, 9, 0).", [(0, 2.4, -2.4, 0.7), (2.4, 2.85, -2.6, 0.66), (4.8, 2.6, -3.05, 0.6), (7.0, 1.8, -3.6, 0.53), (9.0, 0.9, -4.2, 0.46)]),
    blade("turtle_tip", "The end of a turtle's front flipper for +y, from its joint.", [(0, 2.4, -2.7, 0.46), (2.3, 1.3, -3.4, 0.44), (4.6, 0.1, -4.25, 0.37), (6.9, -1.75, -5.15, 0.29), (9.2, -4.3, -6.3, 0.2), (11.4, -7.5, -7.5, 0)], plug=1.0),
    blade("turtle_hind", "A turtle's hind flipper for +y, at (-7.4, 4, -0.8).", [(0, 1.3, -1.5, 0.45), (2.2, 1.25, -2.5, 0.4), (4.4, -0.2, -3.9, 0.32), (6.2, -2.9, -4.7, 0.2)]),
    *giant_head(),
    *giant_shoulder(),
    *giant_link("whale_link_0", "A whale shark's first link, 30 long, with its great back fin.", 0, (-9, -19, -30), (2, 2, 2), (3.0, 2.9, 2.8), first_sail),
    *giant_link("whale_link_1", "A whale shark's second link, 26 long.", -30, (-42, -56), (3, 3), (2.6, 2.3)),
    *giant_link("whale_link_2", "A whale shark's third link, 24 long, with its small fins.", -56, (-67, -80), (3, 2), (2.0, 1.7), second_sail),
    *giant_tail(),
    *giant_fin(),
    crab("crab", "A small crab of the shallows' sand.", RED),
    crab_legs("crab_legs", "Three legs of the small crab, that step together.", RED, True),
    crab_legs("crab_legs_l", "The small crab's three other legs.", RED, False),
    crab("crab_shore", "A dark red crab of the cay's sand.", SHORE),
    crab_legs("crab_shore_legs", "Three legs of the cay's crab, that step together.", SHORE, True),
    crab_legs("crab_shore_legs_l", "The three other legs of the cay's crab.", SHORE, False),
    squidlet(),
    star(),
    urchin(),
    gray_shark(),
    sail_out("shark_sail", "What of a gray shark's back fin is out of the water.", GRAY, GRAY_SAIL, 1, 6.6),
    shark_jaw("shark_jaw", "A gray shark's lower jaw, which the game opens about y; it hinges at (13, 0, -0.9).", GRAY, 5.6, 2.7, 1.5, 4),
    shark_tail("shark_tail", "A gray shark's tail, which the game wags about its origin; it joins at (-17.6, 0, 0.3).", GRAY, 9.0, 11.0, 6.0),
    shark_fin("shark_fin", "A gray shark's side fin for +y, at (7, 3.4, -1.8).", GRAY, 11.0, 5.2, 6.6),
    great_shark(),
    sail_out("great_sail", "What of the great shark's back fin is out of the water.", SLATE, GREAT_SAIL, 1, 18.0),
    shark_jaw("great_jaw", "The great shark's lower jaw; it hinges at (31, 0, -2.4).", SLATE, 12.6, 7.0, 4.0, 6, rows=2),
    shark_tail("great_tail", "The great shark's tail; it joins at (-41, 0, 0.6).", SLATE, 21.0, 26.0, 17.0),
    shark_fin("great_fin", "The great shark's side fin for +y, at (17, 10, -5.4).", SLATE, 27.0, 13.0, 15.0),
    squid_mantle(),
    squid_spots(),
    squid_fin(),
    squid_head(),
    squid_eye(),
    squid_beak("squid_beak", "The giant squid's upper beak, at (17, 0, 1) of its head.", 1),
    squid_beak("squid_beak_low", "The giant squid's lower beak, at (17, 0, -1) of its head.", -1),
    squid_link(),
    squid_tip(),
    squid_cord(),
    squid_club(),
    bait(),
    ink(),
]
SOLIDS = [part for solid in SOLIDS for part in (with_mirror(solid) if solid.name in SIDED else [solid])]
