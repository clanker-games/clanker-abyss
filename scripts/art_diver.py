"""A diver, in parts that `src/figure.rs` puts together: `assets/diver.mesh`.

Standing, a diver is 14 units tall. Every part has its origin at the joint it
turns on and hangs down -z from it, facing +x: the hips are 6.8 over the
ground, the shoulders 4.5 over the hips and 2.1 to a side, the neck 5.1 over
the hips. An upper arm is 2.7 long, a thigh 3.2; a forearm ends at the grip,
2.9 on; a shin ends at the ankle, 3.0 on, with a foot under it.
"""

import math

from colors import *
from mesh import Solid, TAU, cut_rect, shifted

SKINS = [("c", (-8, 2)), ("b", (-10, -4)), ("a", (-14, -6)), ("a", (-16, -18))]

NEOPRENE = ("K", (-6, 2))
NEOPRENE_LIGHT = ("L", (-6, 0))
PLATE = "N"
PLATE_LIGHT = "O"
QUILT = ("v", (28, -2))
QUILT_LIGHT = ("w", (24, 0))
SHELL = ("L", (0, 2))
SHELL_LIGHT = ("N", (0, 4))

# For each suit: the main color, its lighter one, its joints, how bulky.
SUITS = [
    ("SHORTY", NEOPRENE_LIGHT, "5", NEOPRENE, 1.0),
    ("RIBBED", NEOPRENE, NEOPRENE_LIGHT, "L", 1.06),
    ("PLATED", PLATE, PLATE_LIGHT, NEOPRENE, 1.16),
    ("THERMAL", QUILT, QUILT_LIGHT, NEOPRENE, 1.3),
    ("ABYSSAL", SHELL, SHELL_LIGHT, BLACK, 1.48),
]


# The SHORTY diver, closer made: about twice the corners of the plainer parts.


def oval(t, front, back, wide, sides, x=0.0, low=None, square=1.0):
    """A ring about z at the height `t`, a flat of it dead ahead: how far it
    goes ahead, behind and to each side of `x`. Under 1, `square` fills its
    corners. `low`, if given, is the height of each corner by its angle off the
    front, in degrees."""
    ring = []
    for k in range(sides):
        angle = TAU * (k + 0.5) / sides
        c, s = math.cos(angle), math.sin(angle)
        c, s = math.copysign(abs(c) ** square, c), math.copysign(abs(s) ** square, s)
        off = abs((math.degrees(angle) + 180) % 360 - 180)
        ring.append((x + c * (front if c > 0 else back), s * wide, t if low is None else low(off)))
    return ring


def shorty_body():
    main, light, joint = SUITS[0][1:4]
    s = Solid("diver_body_0", "A diver's trunk in the SHORTY suit, its origin at the hips.")
    rings = [
        oval(-0.95, 0.55, 0.62, 0.8, 10),
        oval(-0.3, 1.0, 1.12, 1.45, 10, square=0.9),
        oval(0.5, 1.0, 1.0, 1.45, 10, square=0.9),
        oval(1.55, 0.9, 0.84, 1.26, 10, square=0.9),
        oval(2.95, 1.1, 1.05, 1.62, 10, square=0.85),
        oval(3.95, 1.27, 1.14, 1.88, 10, square=0.8),
        oval(4.7, 1.0, 1.02, 1.66, 10, square=0.85),
        oval(5.12, 0.68, 0.74, 0.8, 10),
        oval(5.42, 0.64, 0.66, 0.68, 10),
    ]
    # Darker down the flanks, from the arm to the belt, and at the collar.
    s.loft(rings, lambda span, side: joint if span == 7 or (span in (2, 3, 4) and side in (1, 2, 6, 7)) else main, (None, False))
    # The belt and its buckle.
    s.loft([oval(-0.1, 1.18, 1.22, 1.66, 10, square=0.82), oval(0.5, 1.17, 1.2, 1.6, 10, square=0.82)], BLACK)
    with s.at(1.2, 0, 0.2):
        s.loft([[(-0.15, y, z) for y, z in cut_rect(0.46, 0.36, 0.1)], [(0.16, y * 0.86, z * 0.82) for y, z in cut_rect(0.46, 0.36, 0.1)]], STEEL_LIGHT, (False, None))
    # The zip, which lies on the chest.
    spine = [(1.9, 0.86), (2.95, 1.03), (3.95, 1.2), (4.55, 1.05)]
    s.loft([[(x, -0.19, z), (x + 0.13, -0.13, z), (x + 0.13, 0.13, z), (x, 0.19, z)] for z, x in spine], "7", closed=False)
    return s


def shorty_arm():
    main, light, joint = SUITS[0][1:4]
    s = Solid("diver_arm_0", "An upper arm of the SHORTY suit, from the shoulder.")
    rings = [(-2.9, 0.53, 0.52), (-2.45, 0.5, 0.49), (-1.2, 0.73, 0.66, 0.03, 0), (-0.32, 0.8, 0.71), (0.55, 0.32, 0.28)]
    s.lathe(rings, 8, lambda span, _side: joint if span == 0 else main, axis="z", phase=TAU / 16)
    return s


def shorty_fore(skin):
    s = Solid(f"diver_fore_0_{skin}", "A forearm of the SHORTY suit with its hand, from the elbow; the grip is at (0, 0, -2.9).")
    tone = SKINS[skin]
    # An elbow, the muscle under it, and a wrist that is wider than thick.
    s.lathe([(-2.4, 0.33, 0.28), (-1.5, 0.45, 0.41), (-0.55, 0.59, 0.55, 0.03, 0), (0.38, 0.38, 0.38)], 8, tone, axis="z", phase=TAU / 16, ends=(False, None))
    # The watch.
    s.lathe([(-2.0, 0.48, 0.45), (-1.6, 0.52, 0.49)], 8, NEOPRENE, axis="z", phase=TAU / 16)
    with s.at(0, 0, -1.8):
        s.lathe([(-0.72, 0.33, 0.33), (-0.38, 0.4, 0.4)], 8, "5", axis="y", phase=TAU / 16, ends=("6", False))
    # The palm, its thumb ahead. One hand serves both sides, so it bends to
    # neither.
    palm = [(-2.3, 0.3, 0.24, 0.0), (-2.62, 0.42, 0.3, 0.03), (-3.05, 0.47, 0.31, 0.03)]
    s.loft([[(x0 + x, y, z) for x, y in cut_rect(w, h, 0.13)] for z, w, h, x0 in palm], tone, (False, False))
    for k, tip in enumerate((-3.52, -3.66, -3.68, -3.6)):
        x = -0.31 + 0.227 * k
        slant = 0.02 * (k - 1.5)
        shade = shifted(tone, 0, (-2, 1, -1, 2)[k])
        rings = []
        for z, a, b, dx in ((-3.0, 0.108, 0.27, 0), (-3.34, 0.112, 0.25, slant), (tip, 0.088, 0.15, slant * 1.2)):
            rings.append([(x + dx - a, -b, z), (x + dx + a, -b, z), (x + dx + a, b, z), (x + dx - a, b, z)])
        s.loft(rings, shade, (False, None))
    s.tube([(0.3, 0, -2.42), (0.6, 0, -2.78), (0.66, 0, -3.24)], [0.2, 0.19, 0.11], 4, tone, (False, None), phase=TAU / 8)
    return s


def shorty_thigh():
    main, light, joint = SUITS[0][1:4]
    s = Solid("diver_thigh_0", "A thigh of the SHORTY suit, from the hip.")
    rings = [(-3.32, 0.67, 0.65), (-2.9, 0.63, 0.61), (-0.85, 0.89, 0.8), (0.1, 0.66, 0.58), (0.5, 0.26, 0.24)]
    s.lathe(rings, 8, lambda span, _side: joint if span == 0 else main, axis="z", phase=TAU / 16)
    return s


def shorty_shin(skin):
    main, light, joint = SUITS[0][1:4]
    s = Solid(f"diver_shin_0_{skin}", "A shin of the SHORTY suit with its foot, from the knee; the ankle is at (0, 0, -3).")
    # A knee, a calf behind, a thin ankle.
    s.lathe([(-2.75, 0.38, 0.36), (-1.9, 0.52, 0.49, -0.06, 0), (-0.95, 0.7, 0.64, -0.12, 0), (-0.05, 0.63, 0.59, 0.03, 0), (0.48, 0.38, 0.38)], 8, SKINS[skin], axis="z", phase=TAU / 16, ends=(False, None))

    # The boot: a sole, the foot over it, and a cuff round the ankle.
    def foot(z, heel, toe, wide, slim):
        mid = (heel + toe) / 2
        return [(toe, -slim * 0.5, z), (toe, slim * 0.5, z), (toe - 0.5, wide, z), (mid - 0.35, wide * 0.84, z), (heel, slim * 0.62, z), (heel, -slim * 0.62, z), (mid - 0.35, -wide * 0.84, z), (toe - 0.5, -wide, z)]

    def up(z, toe_z, ring):
        """The foot falls from the ankle to the toe."""
        return [(x, y, toe_z if x > 0.7 else z) for x, y, _ in ring]

    sole = foot(-3.75, -0.68, 1.58, 0.56, 0.52)
    welt = foot(-3.52, -0.7, 1.62, 0.6, 0.54)
    top = up(-3.1, -3.3, foot(0, -0.6, 1.3, 0.54, 0.46))
    cuff = [(x * 1.0, y, z) for x, y, z in ((0.5, -0.2, -2.72), (0.5, 0.2, -2.72), (0.22, 0.43, -2.62), (-0.2, 0.43, -2.56), (-0.5, 0.2, -2.52), (-0.5, -0.2, -2.52), (-0.2, -0.43, -2.56), (0.22, -0.43, -2.62))]
    s.loft([sole, welt, top, cuff], lambda span, _side: STEEL_DARK if span == 0 else joint, (BLACK, None))
    return s


def shorty_head(skin):
    """A face behind a mask that goes round it, hair with a parting, and the
    regulator with its hose."""
    main, light, joint = SUITS[0][1:4]
    s = Solid(f"diver_head_0_{skin}", "A diver's head in the SHORTY suit's mask, from the neck.")
    tone = SKINS[skin]
    hair = [("a", (-16, -20)), ("q", (-8, -8)), BLACK, BLACK][skin]
    s.lathe([(-0.35, 0.6, 0.6), (0.7, 0.54, 0.5)], 8, tone, axis="z", phase=TAU / 16, ends=(False, False))
    # The jaw, the cheeks and the brow.
    s.loft([oval(0.42, 0.55, 0.45, 0.42, 10, x=0.25), oval(0.78, 0.98, 0.85, 0.78, 10), oval(1.5, 1.04, 1.05, 0.97, 10), oval(2.4, 0.94, 0.78, 0.74, 10)], tone, (None, False))
    for side in (-1, 1):
        # An ear.
        s.loft([[(0.1, side * 0.9, 1.15), (0.14, side * 0.9, 1.72), (-0.22, side * 0.9, 1.74), (-0.16, side * 0.9, 1.2)], [(0.04, side * 1.1, 1.28), (0.04, side * 1.14, 1.64), (-0.24, side * 1.17, 1.66), (-0.14, side * 1.12, 1.3)]], tone, (False, None))

    # Hair, its edge high over the brow, down before the ears and low behind.
    # Broad locks run from the crown down to the strap.
    def around(half):
        return half + [(x, -y, z) for x, y, z in reversed(half)]

    under = around([(0.82, 0.3, 2.44), (0.55, 0.68, 2.3), (0.0, 0.88, 1.72), (-0.52, 0.72, 1.1), (-0.86, 0.28, 0.84)])
    edge = around([(1.02, 0.34, 2.42), (0.66, 0.8, 2.3), (0.02, 1.02, 1.72), (-0.62, 0.84, 1.1), (-1.0, 0.33, 0.84)])
    brow = around([(0.9, 0.33, 2.76), (0.56, 0.76, 2.72), (-0.06, 1.0, 2.36), (-0.72, 0.8, 2.3), (-1.08, 0.33, 2.2)])
    # The fringe is higher on one side.
    brow[0], brow[1] = (0.92, 0.36, 2.84), (0.55, 0.8, 2.77)
    locks = (0, 2, -1, 1, -1, 0, -1, 1, -2, 1)
    s.loft([under, edge, brow], lambda span, side: shifted(hair, 0, locks[side] if span else -4), (False, False))
    fore, rear, rear2, fore2, top = (0.4, 0.46, 3.02), (-0.52, 0.48, 2.9), (-0.52, -0.42, 2.88), (0.4, -0.36, 2.96), (-0.06, 0.06, 3.14)
    a, b, c, d, e, e2, d2, c2, b2, a2 = brow
    crown = [(a, b, fore), (b, c, fore), (c, rear, fore), (c, d, rear), (d, e, rear), (e, e2, rear2), (e, rear2, rear), (e2, d2, rear2), (d2, c2, rear2), (c2, fore2, rear2), (c2, b2, fore2), (b2, a2, fore2), (a2, a, fore), (a2, fore, fore2)]
    crown += [(fore, rear, top), (rear, rear2, top), (rear2, fore2, top), (fore2, fore, top)]
    for lock in crown:
        s.flat(*lock, hair)
    # The strap, a buckle at each end of it.
    s.loft([oval(1.72, 1.2, 1.26, 1.14, 10), oval(2.1, 1.2, 1.28, 1.16, 10)], BLACK)

    # The mask: a skirt on the face, a frame that bends round it, and two panes.
    half = [(0.62, 2.5), (0.95, 2.26), (0.98, 1.82), (0.76, 1.47), (0.38, 1.4), (0.17, 1.68)]
    shape = [(0.0, 2.52)] + half + [(0.0, 1.7)] + [(-y, z) for y, z in reversed(half)]

    def face(front, size, bend):
        mid = 1.94
        return [(front - bend * abs(y * size), y * size, mid + (z - mid) * size) for y, z in shape]

    frame = ("s", None)
    s.loft([face(0.92, 0.95, 0.66), face(1.18, 1.02, 0.6), face(1.54, 0.95, 0.24), face(1.49, 0.82, 0.24)], lambda span, _side: BLACK if span == 0 else frame, (False, False))
    rim = face(1.49, 0.82, 0.24)
    # Each pane meets the frame all the way round, and the other at the fold.
    s.fan(rim[:8], "6")
    s.fan([rim[0]] + rim[:6:-1], "6")
    # The light on one of them.
    glint = [(1.5 - 0.24 * y, y, z) for y, z in ((0.2, 1.72), (0.4, 1.53), (0.66, 2.3), (0.44, 2.4))]
    s.quad(*glint, "7")
    # The nose.
    nose = [[(1.12, -0.25, 1.36), (1.12, 0.25, 1.36), (1.3, 0.12, 1.86), (1.3, -0.12, 1.86)], [(1.6, -0.16, 1.42), (1.6, 0.16, 1.42), (1.53, 0.08, 1.7), (1.53, -0.08, 1.7)]]
    s.loft(nose, shifted("s", 0, -16), (False, None))
    # The regulator, its vent under it, and the hose over the right shoulder,
    # which goes in under the yoke; the bottle has the rest of it.
    with s.at(0, 0, 0.93):
        s.lathe([(0.95, 0.4, 0.32), (1.5, 0.47, 0.38), (1.64, 0.28, 0.22)], 8, lambda span, _side: STEEL if span == 0 else STEEL_LIGHT, phase=TAU / 16, ends=(False, STEEL_DARK))
    s.box((1.22, 0, 0.56), (0.42, 0.86, 0.26), BLACK, taper=(0.9, 0.6))
    s.tube([(1.3, 0.36, 0.95), (1.1, 0.98, 1.0), (0.35, 1.38, 0.8), (-0.55, 1.2, 0.3), (-0.72, 0.8, -0.5)], 0.18, 4, BLACK, (False, False))
    return s


def shorty_tank():
    s = Solid("diver_tank_0", "One small bottle of air. Its origin is at the hips; it rides the back.")
    x = -1.9
    rings = [(1.1, 0.52), (1.4, 0.82), (4.0, 0.82), (4.4, 0.6), (4.75, 0.28)]
    s.lathe([(z, r, r, x, 0) for z, r in rings], 8, lambda span, _side: HAZARD if span < 2 else STEEL_LIGHT, axis="z", phase=TAU / 16)
    # The band that holds it, its valve, and the hose from that to the yoke.
    s.lathe([(3.0, 0.9, 0.9, x, 0), (3.35, 0.9, 0.9, x, 0)], 8, BLACK, axis="z", phase=TAU / 16)
    s.box((x, 0, 4.9), (0.56, 0.56, 0.4), STEEL_DARK, taper=(0.8, 0.8))
    s.tube([(x, 0.1, 4.9), (-1.62, 0.66, 4.98), (-0.75, 0.84, 4.5)], 0.18, 4, BLACK, (False, False))
    s.box((-0.97, 0, 2.4), (0.6, 1.9, 2.6), BLACK, taper=(1.0, 0.8))
    return s


def shorty_fin():
    s = Solid("diver_fin_0", "A short fin. Its origin is at the ankle and it runs along +x, ahead of the foot.")
    key, edge = ("5", None), "6"

    # The pocket.
    def ring(x, wide, low, high, cut):
        mid, tall = (low + high) / 2, (high - low) / 2
        return [(x, y, mid + z) for y, z in cut_rect(wide, tall, min(cut, tall * 0.9))]

    s.loft([ring(-0.25, 0.64, -0.74, 0.05, 0.24), ring(0.75, 0.73, -0.75, 0.12, 0.28), ring(2.2, 0.66, -0.66, -0.2, 0.14)], lambda _span, side: edge if side in (1, 2, 3) else shifted(edge, 0, -4), (None, None))

    # The blade: a stout rail down each side of a web that falls to its middle.
    def blade(xs, wide, low, high, web):
        half = [(xs[0], wide, low), (xs[0], wide, high), (xs[1], wide - 0.17, high), (xs[2], wide - 0.24, web)]
        return [(xs[3], 0.0, low + 0.02)] + half + [(xs[3], 0.0, web - 0.07)] + [(x, -y, z) for x, y, z in reversed(half)]

    s.loft(
        [blade((1.7,) * 4, 0.56, -0.58, -0.3, -0.44), blade((3.3,) * 4, 0.8, -0.58, -0.3, -0.44), blade((4.45, 4.5, 4.9, 4.6), 1.0, -0.6, -0.42, -0.48)],
        lambda _span, side: edge if side in (2, 7) else shifted(key, 0, -5) if side in (0, 9) else key,
        (False, key),
    )
    return s


def shorty_lamp():
    s = Solid("diver_lamp_0", "A small lamp on the shoulder. Its origin is on top of the shoulder.")
    s.box((-0.05, 0, -0.02), (0.8, 0.56, 0.66), STEEL, taper=(0.6, 0.6))
    s.lathe([(-0.7, 0.28, 0.28, 0, 0.5), (0.15, 0.38, 0.38, 0, 0.5), (0.4, 0.52, 0.52, 0, 0.5), (0.68, 0.52, 0.52, 0, 0.5), (0.58, 0.38, 0.38, 0, 0.5)], 8, lambda span, _side: STEEL_DARK if span in (2, 3) else IRON, phase=TAU / 16, ends=(None, LAMP))
    return s


def body(tier):
    if tier == 0:
        return shorty_body()
    title, main, light, joint, bulk = SUITS[tier]
    s = Solid(f"diver_body_{tier}", f"A diver's trunk in the {title} suit, its origin at the hips.")
    b = bulk

    def key(span, side):
        if tier == 1:
            return light if span % 2 else main
        if tier == 3:
            return light if span % 2 == 0 else main
        return main

    rings = [(-0.9, 1.0 * b, 1.35 * b), (0.3, 1.05 * b, 1.5 * b), (1.6, 0.95 * b, 1.35 * b), (3.0, 1.2 * b, 1.75 * b), (4.3, 1.2 * b, 1.95 * b), (5.0, 0.85 * b, 1.15 * b), (5.3, 0.6 * b, 0.6 * b)]
    s.lathe(rings, 8, key, axis="z", phase=TAU / 16)
    # The belt.
    s.lathe([(-0.1, 1.2 * b, 1.62 * b), (0.6, 1.2 * b, 1.62 * b)], 8, joint, axis="z", phase=TAU / 16)
    s.box((1.2 * b, 0, 0.25), (0.4, 0.9, 0.7), STEEL_LIGHT)
    if tier == 0:
        s.box((1.06, 0, 3.2), (0.4, 0.35, 2.6), "7")
    if tier == 2:
        s.prism([(-1.7, 1.7), (1.7, 1.7), (1.9, 4.5), (0.8, 4.9), (-0.8, 4.9), (-1.9, 4.5)], 1.15, 1.75, light, axis="x")
        s.prism([(-1.4, 0.8), (1.4, 0.8), (1.6, 1.6), (-1.6, 1.6)], 1.05, 1.5, main, axis="x")
    if tier == 3:
        s.box((1.55, 0, 3.4), (0.5, 1.8, 1.6), IRON, top=STEEL)
        s.gem((1.9, 0, 3.4), (0.3, 0.45, 0.45), AMBER)
    if tier == 4:
        s.lathe([(4.6, 2.0, 2.2), (5.5, 1.9, 2.0)], 8, STEEL_LIGHT, axis="z", phase=TAU / 16)
        s.prism([(-1.9, 1.4), (1.9, 1.4), (2.5, 3.9), (1.6, 4.7), (-1.6, 4.7), (-2.5, 3.9)], 1.5, 2.1, light, axis="x")
        s.gem((2.1, 0, 3.2), (0.4, 0.7, 0.7), "7")
        for y in (-1.5, 1.5):
            s.box((2.1, y, 2.0), (0.3, 0.5, 0.5), "6")
    return s


def band(name, note, color):
    s = Solid(name, note)
    # A yoke over both shoulders, wide enough for any suit's chest: two pads,
    # lower at their outer edge, and a bar behind the neck.
    for side in (-1, 1):

        def pad(z, x, near, far, cut, fall=0.0):
            mid, wide = (near + far) / 2, (far - near) / 2
            return [(a, side * (mid + c), z - (fall if c > 0 else 0.0)) for a, c in cut_rect(x, wide, cut)]

        s.loft(
            [pad(4.66, 1.16, 1.06, 2.73, 0.34, 0.2), pad(4.98, 1.1, 1.08, 2.68, 0.34, 0.08), pad(5.35, 0.74, 1.24, 2.3, 0.28)],
            lambda span, _side: color("r"),
            (None, color("s")),
        )
    s.box((-0.95, 0, 4.95), (0.34, 2.5, 0.42), color("r"), top=color("s"), taper=(0.6, 1.0))
    s.quad((-1.9, -0.7, 4.0), (-1.9, 0.7, 4.0), (-1.9, 0.6, 2.6), (-1.9, -0.6, 2.6), color("r"))
    return s


def arm(tier):
    if tier == 0:
        return shorty_arm()
    title, main, light, joint, bulk = SUITS[tier]
    s = Solid(f"diver_arm_{tier}", f"An upper arm of the {title} suit, from the shoulder.")
    r = 0.62 * bulk
    s.lathe([(-2.9, r * 0.8, r * 0.8), (-1.4, r * 0.95, r * 0.95), (-0.1, r * 1.25, r * 1.25), (0.6, r * 0.8, r * 0.8)], 6, lambda span, _side: light if tier in (1, 3) and span == 1 else main, axis="z")
    if tier >= 2:
        s.lathe([(-1.0, r * 1.5, r * 1.5), (0.2, r * 1.5, r * 1.5), (0.95, r * 0.8, r * 0.8)], 6, light, axis="z", phase=TAU / 12)
    return s


def fore(tier, skin=None):
    if tier == 0:
        return shorty_fore(skin)
    title, main, light, joint, bulk = SUITS[tier]
    ending = f"_{skin}" if skin is not None else ""
    s = Solid(f"diver_fore_{tier}{ending}", f"A forearm of the {title} suit with its hand, from the elbow; the grip is at (0, 0, -2.9).")
    r = 0.56 * bulk
    cover = SKINS[skin] if skin is not None else main
    glove = SKINS[skin] if skin is not None else joint
    s.lathe([(-2.3, r * 0.72, r * 0.72), (-0.8, r * 1.02, r * 1.02), (0.4, r * 0.75, r * 0.75)], 6, cover, axis="z")
    if tier >= 1:
        s.lathe([(-2.35, r * 1.1, r * 1.1), (-1.7, r * 1.15, r * 1.15)], 6, light, axis="z")
    if tier == 0:
        s.lathe([(-2.0, 0.55, 0.55), (-1.5, 0.6, 0.6)], 6, NEOPRENE, axis="z")
        s.box((0, -0.62, -1.75), (0.7, 0.2, 0.6), "6")
    if tier == 4:
        # The deep suit's claw.
        s.ball((0, 0, -2.6), (0.75, 0.75, 0.6), joint, sides=6, levels=2)
        for a in (-1, 1):
            s.prism([(-0.4, -2.7), (0.5, -2.7), (0.7, -3.6), (0.1, -4.2)], a * 0.55 - 0.18, a * 0.55 + 0.18, STEEL_LIGHT)
    else:
        s.box((0.08, 0, -2.95), (0.95 * min(bulk, 1.2), 0.75 * min(bulk, 1.2), 1.2), glove, taper=(0.9, 0.85))
        s.box((0.55, 0.0, -2.6), (0.4, 0.35, 0.7), glove)
    return s


def thigh(tier):
    if tier == 0:
        return shorty_thigh()
    title, main, light, joint, bulk = SUITS[tier]
    s = Solid(f"diver_thigh_{tier}", f"A thigh of the {title} suit, from the hip.")
    r = 0.82 * bulk
    s.lathe([(-3.3, r * 0.75, r * 0.75), (-1.6, r * 0.95, r * 0.95), (0.3, r * 1.05, r * 1.05), (0.7, r * 0.6, r * 0.6)], 6, lambda span, _side: light if tier in (1, 3) and span == 0 else main, axis="z")
    if tier in (2, 4):
        s.prism([(-0.75 * bulk, -2.6), (0.75 * bulk, -2.6), (0.85 * bulk, -0.5), (-0.85 * bulk, -0.5)], r * 0.8, r * 1.2, light, axis="x")
    return s


def shin(tier, skin=None):
    if tier == 0:
        return shorty_shin(skin)
    title, main, light, joint, bulk = SUITS[tier]
    ending = f"_{skin}" if skin is not None else ""
    s = Solid(f"diver_shin_{tier}{ending}", f"A shin of the {title} suit with its foot, from the knee; the ankle is at (0, 0, -3).")
    r = 0.7 * bulk
    cover = SKINS[skin] if skin is not None else main
    s.lathe([(-3.0, r * 0.62, r * 0.62), (-1.0, r * 1.0, r * 1.0), (0.5, r * 0.85, r * 0.85)], 6, cover, axis="z")
    if tier >= 1:
        s.lathe([(-3.0, r * 0.95, r * 0.95), (-2.0, r * 1.05, r * 1.05)], 6, joint, axis="z")
    if tier in (2, 4):
        s.box((r * 0.9, 0, -0.1), (0.5, 1.3 * bulk, 1.4), light, taper=(1.0, 0.7))
    f = min(bulk, 1.35)
    s.box((0.45, 0, -3.3), (2.3 * f, 1.0 * f, 0.9), joint, taper=(0.75, 0.85), lean=(-0.25, 0))
    return s


def head(tier, skin):
    """Suits 0 and 1 show the face: one a skin."""
    if tier == 0:
        return shorty_head(skin)
    title, main, light, joint, bulk = SUITS[tier]
    s = Solid(f"diver_head_{tier}_{skin}", f"A diver's head in the {title} suit's hood and mask, from the neck.")
    tone = SKINS[skin]
    s.lathe([(-0.3, 0.55, 0.55), (0.5, 0.6, 0.6)], 6, tone if tier == 0 else main, axis="z")
    hood = main if tier == 1 else [("a", (-16, -20)), ("q", (-8, -8)), BLACK, BLACK][skin]
    s.ball((0.0, 0, 1.75), (1.15, 1.1, 1.35), lambda span, side: tone if side in (0, 7) and span < 2 else hood, sides=8, levels=3, phase=TAU / 16)
    # The mask, its strap, and the regulator with its hose.
    s.soft_box((1.05, 0, 1.95), (0.8, 1.9, 1.05), BLACK if tier else ("s", None), cut=0.25)
    s.quad((1.5, -0.72, 1.6), (1.5, 0.72, 1.6), (1.5, 0.78, 2.3), (1.5, -0.78, 2.3), "6")
    s.quad((1.52, 0.1, 1.6), (1.52, 0.35, 1.6), (1.52, 0.7, 2.3), (1.52, 0.45, 2.3), "7")
    s.lathe([(1.7, 1.2, 1.16), (2.1, 1.2, 1.16)], 8, BLACK, axis="z", phase=TAU / 16)
    s.box((1.25, 0, 0.95), (0.8, 0.9, 0.7), STEEL)
    s.tube([(1.2, 0.4, 0.95), (0.9, 1.5, 0.7), (-0.6, 1.5, 0.1), (-1.4, 0.7, -0.4)], 0.2, 4, BLACK)
    return s


def helmet(tier):
    title, main, light, joint, bulk = SUITS[tier]
    s = Solid(f"diver_head_{tier}", f"The {title} suit's helmet, from the neck.")
    if tier == 2:
        s.lathe([(-0.4, 0.85, 0.95), (0.4, 0.95, 1.05)], 8, joint, axis="z", phase=TAU / 16)
        s.ball((-0.05, 0, 1.75), (1.45, 1.4, 1.6), lambda span, side: main if span < 2 else light, sides=8, levels=3, phase=TAU / 16)
        s.prism([(-1.05, 1.0), (1.05, 1.0), (1.25, 1.7), (0.95, 2.5), (-0.95, 2.5), (-1.25, 1.7)], 0.9, 1.55, "6", axis="x", ends=(None, "6"))
        s.quad((1.57, 0.1, 1.0), (1.57, 0.4, 1.0), (1.57, 0.8, 2.5), (1.57, 0.5, 2.5), "7")
        for side in (-1, 1):
            s.box((0.4, side * 1.35, 0.9), (1.0, 0.5, 0.9), IRON)
    elif tier == 3:
        s.lathe([(-0.4, 1.3, 1.4), (0.5, 1.45, 1.55), (0.9, 1.2, 1.3)], 8, STEEL, axis="z", phase=TAU / 16)
        s.ball((-0.1, 0, 1.95), (1.65, 1.6, 1.65), lambda span, side: main if span % 2 == 0 else light, sides=8, levels=3, phase=TAU / 16)
        with s.at(1.25, 0, 1.95):
            s.lathe([(-0.4, 1.15, 1.15), (0.35, 1.05, 1.05), (0.55, 0.7, 0.7)], 8, lambda span, _side: STEEL_LIGHT if span == 0 else GLASS_LIGHT, phase=TAU / 16, ends=(None, GLASS_LIGHT))
        for side in (-1, 1):
            with s.at(0, side * 1.45, 1.9):
                s.lathe([(-0.35, 0.65, 0.65), (0.35, 0.65, 0.65)], 6, STEEL, axis="y")
    else:
        # A dome of glass in a cage of the shell.
        s.lathe([(-0.2, 1.85, 1.95), (0.7, 2.0, 2.1), (1.0, 1.7, 1.8)], 8, light, axis="z", phase=TAU / 16)
        s.ball((0, 0, 1.75), (1.75, 1.75, 1.85), lambda span, side: GLASS_LIGHT if side in (0, 7, 1, 6) and span < 3 else main, sides=8, levels=3, phase=TAU / 16)
        s.hoop((0, 0, 1.75), 1.85, 0.16, 8, light, axis="y")
        for side in (-1, 1):
            s.gem((0.7, side * 1.85, 2.3), (0.6, 0.45, 0.45), LAMP)
    return s


def tank(tier):
    if tier == 0:
        return shorty_tank()
    s = Solid(f"diver_tank_{tier}", ["One small bottle of air.", "One tall bottle.", "Two bottles.", "Two wide bottles and a manifold.", "A rebreather's shell with its lamps."][tier] + " Its origin is at the hips; it rides the back.")

    def bottle(y, r, low, high, key, x):
        s.lathe([(low, r * 0.7, r * 0.7, x, y), (low + 0.4, r, r, x, y), (high, r, r, x, y), (high + 0.6, r * 0.5, r * 0.5, x, y), (high + 1.1, r * 0.4, r * 0.4, x, y)], 6, lambda span, _side: STEEL_DARK if span == 3 else (key if span < 2 else STEEL_LIGHT), axis="z")

    back = [-1.9, -2.0, -2.1, -2.45, -2.6][tier]
    if tier == 0:
        bottle(0, 0.8, 1.2, 4.0, HAZARD, back)
    elif tier == 1:
        bottle(0, 0.95, 0.3, 4.4, ORANGE, back)
    elif tier == 2:
        for y in (-0.95, 0.95):
            bottle(y, 0.85, 0.3, 4.4, STEEL, back)
    elif tier == 3:
        for y in (-1.15, 1.15):
            bottle(y, 1.05, 0.0, 4.6, CREAM, back)
        s.box((back, 0, 5.2), (0.7, 2.8, 0.6), IRON)
    else:
        s.soft_box((back, 0, 2.6), (1.9, 3.8, 5.6), SHELL_LIGHT, cut=0.8, axis="z", ends=(None, STEEL_LIGHT))
        for y in (-1.0, 1.0):
            s.box((back - 1.0, y, 2.6), (0.25, 0.5, 3.4), SCREEN)
    s.box((back + 0.95, 0, 2.4), (0.6, 1.9, 2.6), BLACK)
    return s


def fin(tier):
    if tier == 0:
        return shorty_fin()
    s = Solid(f"diver_fin_{tier}", ["A short fin.", "A long fin with ribs.", "A split fin that glows at its edge."][tier] + " Its origin is at the ankle and it runs along +x, ahead of the foot.")
    long, wide = [(4.4, 1.0), (6.2, 1.15), (6.8, 1.35)][tier]
    key, edge = [(("5", None), "6"), (HAZARD, "r"), (BLACK, SCREEN)][tier]
    s.box((0.9, 0, -0.3), (2.3, 1.5, 0.9), edge if tier < 2 else IRON, taper=(0.7, 0.8))
    blade = [(1.6, -0.55), (long, -wide), (long + 0.5, -wide * 0.4), (long + 0.5, wide * 0.4), (long, wide), (1.6, 0.55)]
    if tier < 2:
        s.prism(blade, -0.55, -0.35, key, axis="z")
        for y in (-0.45, 0.45):
            s.box((long / 2 + 0.6, y, -0.32), (long - 1.4, 0.16, 0.3), edge)
    else:
        for side in (-1, 1):
            s.prism([(1.6, side * 0.1), (long + 0.6, side * 0.35), (long, side * wide), (1.6, side * 0.6)], -0.55, -0.35, key, axis="z")
            s.quad((1.8, side * 0.62, -0.3), (long, side * wide * 1.02, -0.3), (long, side * wide * 0.84, -0.3), (1.8, side * 0.46, -0.3), edge)
    return s


def lamp(tier):
    if tier == 0:
        return shorty_lamp()
    s = Solid(f"diver_lamp_{tier}", ["A small lamp on the shoulder.", "A brighter lamp.", "A pair of lamps in one housing."][tier] + " Its origin is on top of the shoulder.")
    if tier == 0:
        s.box((-0.05, 0, 0.0), (0.7, 0.5, 0.7), STEEL)
        s.lathe([(-0.7, 0.36, 0.36, 0, 0.5), (0.65, 0.52, 0.52, 0, 0.5), (0.6, 0.31, 0.31, 0, 0.5)], 6, IRON, ends=(None, LAMP))
    elif tier == 1:
        s.box((-0.1, 0, 0.0), (0.8, 0.6, 0.8), IRON)
        s.lathe([(-0.9, 0.45, 0.45, 0, 0.65), (0.3, 0.55, 0.55, 0, 0.65), (0.95, 0.78, 0.78, 0, 0.65), (0.88, 0.54, 0.54, 0, 0.65)], 6, HAZARD, ends=(None, LAMP))
    else:
        s.box((0, 0, 0.7), (1.5, 1.7, 1.1), IRON)
        for y in (-0.42, 0.42):
            s.quad((0.77, y - 0.33, 0.35), (0.77, y + 0.33, 0.35), (0.77, y + 0.33, 1.05), (0.77, y - 0.33, 1.05), LAMP)
    return s


# What a hand holds: the grip is at the origin, and it points along +x.


def cutter():
    s = Solid("tool_cutter", "The hand cutter: a laser that cuts ore. Its muzzle is at (6.4, 0, 0.6).")
    s.box((0, 0, -0.4), (0.8, 0.7, 1.8), BLACK, lean=(0.3, 0))
    s.soft_box((1.6, 0, 0.8), (4.6, 1.3, 1.5), HAZARD, cut=0.35)
    s.box((-1.3, 0, 0.8), (1.4, 1.0, 1.1), IRON)
    s.lathe([(3.9, 0.55, 0.55, 0, 0.7), (5.4, 0.45, 0.45, 0, 0.7), (6.2, 0.7, 0.7, 0, 0.7)], 6, STEEL, ends=(None, LAMP))
    s.box((1.6, 0, 1.75), (2.4, 0.5, 0.4), "6")
    return s


def knife():
    s = Solid("tool_knife", "A dive knife.")
    s.box((0, 0, 0), (2.0, 0.55, 0.7), BLACK)
    s.box((1.1, 0, 0), (0.3, 0.8, 1.3), STEEL)
    s.prism([(1.2, -0.45), (3.4, -0.4), (4.4, 0.35), (1.2, 0.4)], -0.1, 0.1, STEEL_LIGHT)
    return s


def scanner():
    s = Solid("tool_scanner", "A hand scanner with a screen and a dish.")
    s.box((0, 0, -0.4), (0.8, 0.7, 1.7), BLACK)
    s.soft_box((0.6, 0, 0.9), (2.8, 1.8, 1.0), CREAM, cut=0.3)
    s.quad((-0.6, -0.65, 1.43), (1.2, -0.65, 1.43), (1.2, 0.65, 1.43), (-0.6, 0.65, 1.43), SCREEN)
    s.lathe([(2.0, 0.35, 0.35, 0, 0.9), (2.6, 1.2, 1.2, 0, 0.9)], 8, TEAL_LIGHT, ends=(None, GLASS))
    return s


TEAL_LIGHT = "6"


def welder():
    s = Solid("tool_welder", "The mender: a torch that puts a hull right. Its tip is at (5.2, 0, 0.9).")
    s.box((0, 0, -0.4), (0.8, 0.7, 1.7), BLACK)
    s.soft_box((0.5, 0, 0.8), (2.9, 1.2, 1.2), ORANGE, cut=0.3)
    s.tube([(1.9, 0, 0.8), (3.8, 0, 1.3), (5.2, 0, 0.9)], [0.3, 0.25, 0.15], 4, STEEL)
    s.gem((5.2, 0, 0.9), 0.35, LAMP)
    return s


def torch():
    s = Solid("tool_torch", "A hand lamp.")
    s.lathe([(-1.8, 0.45, 0.45), (1.2, 0.45, 0.45), (2.0, 0.95, 0.95), (2.8, 0.95, 0.95)], 6, lambda span, _side: BLACK if span == 0 else HAZARD, ends=(None, LAMP))
    return s


def builder():
    s = Solid("tool_builder", "The builder, which sets base parts: a frame round a lit coil.")
    s.box((0, 0, -0.4), (0.8, 0.7, 1.7), BLACK)
    s.soft_box((0.3, 0, 0.8), (2.6, 1.5, 1.2), STEEL_LIGHT, cut=0.3)
    for y in (-0.85, 0.85):
        s.prism([(1.4, 0.4), (4.4, 0.2), (4.4, 0.8), (1.4, 1.4)], y - 0.2, y + 0.2, HAZARD)
    s.gem((2.9, 0, 0.8), (1.2, 0.5, 0.5), LAMP)
    return s


def tablet():
    s = Solid("tool_tablet", "A tablet, held by its edge at +y: its lit side is to +x.")
    s.box((-0.1, -0.9, 0.9), (0.4, 3.6, 2.5), IRON)
    s.box((-0.1, 0.7, 0.9), (0.6, 0.5, 2.7), HAZARD)
    s.box((0.14, -1.0, 0.9), (0.1, 2.7, 1.9), SCREEN)
    return s


def speargun():
    s = Solid("tool_speargun", "A dart gun for what bites. Its muzzle is at (7.6, 0, 0.8).")
    s.box((0, 0, -0.4), (0.8, 0.7, 1.8), BLACK, lean=(0.3, 0))
    s.box((1.6, 0, 0.7), (7.4, 0.7, 0.8), IRON)
    s.box((-1.7, 0, 0.4), (1.8, 0.8, 1.4), HAZARD)
    for side in (-1, 1):
        s.flat((5.0, 0, 0.8), (4.2, side * 2.0, 0.8), (3.6, side * 0.3, 0.8), STEEL)
    s.tube([(1.0, 0, 1.3), (7.4, 0, 1.3)], 0.18, 4, STEEL_LIGHT)
    with s.at(0, 0, 1.3):
        s.lathe([(7.0, 0.5, 0.5), (8.4, 0, 0)], 4, RED)
    return s


def bolt_gun():
    s = Solid("tool_bolt_gun", "The bolt gun: short, a drum of bolts under it. Its muzzle is at (6.6, 0, 0.9).")
    s.box((0, 0, -0.4), (0.8, 0.7, 1.8), BLACK, lean=(0.3, 0))
    s.soft_box((1.2, 0, 0.8), (4.6, 1.3, 1.4), HAZARD, cut=0.35)
    s.lathe([(3.4, 0.55, 0.55, 0, 0.9), (6.6, 0.45, 0.45, 0, 0.9)], 6, IRON, ends=(None, BLACK))
    s.lathe([(1.4, 0.95, 0.95, 0, -0.5), (3.0, 0.95, 0.95, 0, -0.5)], 8, STEEL, ends=(STEEL_LIGHT, STEEL_LIGHT))
    s.box((-1.4, 0, 0.9), (0.8, 1.0, 1.0), IRON)
    s.box((0.8, 0, 1.7), (2.4, 0.4, 0.4), IRON)
    return s


def shock_lance():
    s = Solid("tool_shock_lance", "The shock lance: a long pole, two prongs and the arc's coil between. Its tip is at (12.4, 0, 0).")
    s.lathe([(-4.0, 0.35, 0.35), (7.0, 0.3, 0.3)], 5, IRON, ends=(BLACK, None))
    for x in (-1.0, 3.2):
        s.lathe([(x - 0.8, 0.5, 0.5), (x + 0.8, 0.5, 0.5)], 6, HAZARD)
    s.lathe([(6.4, 0.5, 0.5), (7.2, 1.0, 1.0), (8.2, 1.0, 1.0), (8.8, 0.4, 0.4)], 6, lambda span, _side: SCREEN if span == 1 else STEEL)
    for side in (-1, 1):
        s.tube([(8.0, side * 0.8, 0), (9.6, side * 1.3, 0), (12.4, side * 0.5, 0)], 0.2, 3, STEEL_LIGHT)
    s.gem((10.0, 0, 0), (1.0, 0.45, 0.45), LAMP)
    return s


def rail_spear():
    s = Solid("tool_rail_spear", "The rail spear: two rails, coils along them and the spear between. Its tip is at (13.0, 0, 1.0).")
    s.box((0, 0, -0.4), (0.8, 0.7, 1.8), BLACK, lean=(0.3, 0))
    s.soft_box((-1.6, 0, 0.8), (3.6, 1.5, 1.8), CREAM, cut=0.4)
    s.box((-3.6, 0, 0.6), (0.7, 1.2, 2.0), IRON)
    for side in (-1, 1):
        s.box((5.2, side * 0.75, 1.0), (10.6, 0.4, 0.7), IRON)
    for x in (2.0, 5.0, 8.0):
        s.box((x, 0, 1.0), (0.9, 2.3, 1.7), ORANGE)
        s.box((x, 0, 1.95), (0.5, 1.2, 0.3), LAMP)
    s.lathe([(0.6, 0.2, 0.2, 0, 1.0), (11.4, 0.2, 0.2, 0, 1.0), (11.5, 0.5, 0.5, 0, 1.0), (13.0, 0, 0, 0, 1.0)], 4, STEEL_LIGHT)
    return s


def flare():
    s = Solid("tool_flare", "A flare, lit: its flame is at (3.6, 0, 0).")
    s.lathe([(-2.0, 0.5, 0.5), (1.6, 0.5, 0.5)], 6, RED, ends=(IRON, None))
    s.lathe([(1.6, 0.6, 0.6), (2.4, 0.6, 0.6)], 6, IRON)
    s.gem((3.4, 0, 0), (1.5, 0.7, 0.7), HAZARD)
    s.gem((3.2, 0, 0), (0.8, 0.9, 0.9), CREAM)
    return s


def brimstone():
    s = Solid("tool_brimstone", "The brimstone gun: a fat barrel, a glass drum of sulfur over it. Its muzzle is at (9.6, 0, 0.9).")
    s.box((0, 0, -0.4), (0.8, 0.7, 1.8), BLACK, lean=(0.3, 0))
    s.soft_box((0.8, 0, 0.8), (5.0, 1.5, 1.7), RUST, cut=0.4)
    s.box((-2.6, 0, 0.5), (1.8, 0.9, 1.6), IRON)
    s.lathe([(3.2, 0.9, 0.9, 0, 0.9), (7.6, 0.8, 0.8, 0, 0.9), (8.0, 1.15, 1.15, 0, 0.9), (9.6, 1.25, 1.25, 0, 0.9)], 8, lambda span, _side: [IRON, HAZARD, IRON][span], ends=(None, BLACK))
    for x in (4.4, 6.0):
        s.lathe([(x - 0.3, 1.1, 1.1, 0, 0.9), (x + 0.3, 1.1, 1.1, 0, 0.9)], 8, STEEL)
    # The drum: sulfur behind a band of steel.
    s.lathe([(-0.8, 0.95, 0.95, 0, 2.3), (2.4, 0.95, 0.95, 0, 2.3)], 8, "s", ends=(STEEL_LIGHT, STEEL_LIGHT))
    s.lathe([(0.5, 1.05, 1.05, 0, 2.3), (1.1, 1.05, 1.05, 0, 2.3)], 8, IRON)
    return s


def noise():
    s = Solid("tool_noise", "A noise maker: a tin drum on a clapper, thrown to call what hunts.")
    s.lathe([(-1.6, 1.5, 1.5), (-1.3, 1.9, 1.9), (1.3, 1.9, 1.9), (1.6, 1.5, 1.5)], 8, lambda span, side: HAZARD if span != 1 else (ORANGE if side % 2 else IRON), axis="z", ends=(STEEL, STEEL_LIGHT), phase=TAU / 16)
    s.lathe([(1.6, 0.5, 0.5), (2.2, 0.5, 0.5)], 6, IRON, axis="z", ends=(None, STEEL_LIGHT))
    for side in (-1, 1):
        s.tube([(side * 1.9, 0, 0.6), (side * 2.9, 0, 0.9)], 0.2, 4, STEEL_LIGHT)
        s.gem((side * 3.1, 0, 0.9), (0.55, 0.55, 0.55), STEEL_LIGHT)
    return s


def tnt():
    s = Solid("tool_tnt", "TNT: a bundle of red sticks in two bands, with a clock on it.")
    for y, z in ((0, 1.0), (-1.05, 1.0), (1.05, 1.0), (-0.55, 0.05), (0.55, 0.05), (-0.55, 1.95), (0.55, 1.95)):
        s.lathe([(-2.6, 0.55, 0.55, y, z - 1.0), (2.6, 0.55, 0.55, y, z - 1.0)], 6, RED, ends=(CREAM, CREAM))
    for x in (-1.5, 1.5):
        s.box((x, 0, 0), (0.5, 3.4, 3.1), BLACK)
    s.box((0, 0, 1.75), (1.9, 1.7, 0.7), IRON, top=HAZARD)
    s.tube([(0.8, 0.5, 2.0), (2.0, 0.9, 2.2), (2.7, 0.4, 0.8)], 0.14, 3, STEEL_LIGHT)
    return s


def dart():
    s = Solid("dart", "The dart gun's dart.")
    s.lathe([(-3, 0.16, 0.16), (2, 0.16, 0.16)], 4, STEEL_LIGHT)
    s.lathe([(1.8, 0.5, 0.5), (3.4, 0, 0)], 4, RED)
    s.flat((-1.6, 0, 0), (-3.2, 0.8, 0), (-3.2, -0.8, 0), HAZARD)
    s.flat((-1.6, 0, 0), (-3.2, 0, 0.8), (-3.2, 0, -0.8), HAZARD)
    return s


def scooter():
    s = Solid("tool_scooter", "A scooter that tows a diver: two grips, a ducted screw. The hands hold it at (0, 1.9, 0) and (0, -1.9, 0).")
    s.lathe([(5.6, 0, 0), (4.6, 1.1, 1.1), (1.6, 1.8, 1.8), (-1.2, 1.5, 1.5), (-2.6, 0.8, 0.8)], 8, lambda span, _side: "7" if span == 0 else (HAZARD if span < 2 else IRON), phase=TAU / 16)
    s.hoop((-2.4, 0, 0), 2.0, 0.35, 8, HAZARD)
    for side in (-1, 1):
        s.tube([(0.8, side * 1.4, 0), (0, side * 2.6, 0), (-0.8, side * 2.6, 0)], 0.3, 4, BLACK)
    for k in range(3):
        with s.at(-2.4, 0, 0, rx=120 * k):
            s.quad((0.2, -0.2, 0.3), (-0.2, 0.2, 0.3), (-0.5, 0.6, 1.7), (0.4, -0.5, 1.7), STEEL_LIGHT)
    return s


# What a suit bay fits to a suit: `src/supply/rig.rs`. `rigged` in `src/figure.rs`
# has the place of each.


def rig_headlamp():
    s = Solid("rig_headlamp", "A headlamp on its strap. Its origin is at the neck; it goes with the head.")
    s.lathe([(2.35, 1.42, 1.4), (2.85, 1.3, 1.28)], 8, BLACK, axis="z", phase=TAU / 16, ends=(None, BLACK))
    s.box((1.35, 0, 2.95), (0.6, 1.3, 0.9), IRON)
    s.lathe([(1.5, 0.5, 0.5, 0, 3.0), (2.1, 0.8, 0.8, 0, 3.0), (2.02, 0.56, 0.56, 0, 3.0)], 8, HAZARD, ends=(None, LAMP))
    s.box((-1.35, 0, 2.6), (0.5, 1.1, 0.8), IRON, top=STEEL)
    return s


def rig_echo():
    s = Solid("rig_echo", "An echo mask: a dish over each ear and a fin that calls. Its origin is at the neck; it goes with the head.")
    for side in (-1, 1):
        with s.at(0, side * 1.45, 1.8):
            s.lathe([(0, 0.35, 0.35), (side * 0.35, 0.95, 0.95), (side * 0.75, 1.15, 1.15), (side * 0.6, 0.8, 0.8)], 8, lambda span, _side: IRON if span == 0 else TEAL_LIGHT, axis="y", ends=(None, SCREEN))
    s.prism([(-1.3, 2.9), (0.6, 3.2), (-0.3, 4.5), (-1.5, 4.3)], -0.14, 0.14, "5")
    s.box((-0.35, 0, 3.15), (2.0, 0.5, 0.4), IRON)
    s.gem((-0.9, 0, 4.5), (0.35, 0.3, 0.3), LAMP)
    return s


def rig_gun():
    s = Solid("rig_gun", "The foot of a shoulder gun, on top of the right shoulder; its head turns on it, 1.5 over its origin.")
    s.box((-0.2, 0, 0.2), (1.7, 1.3, 0.5), IRON, taper=(0.8, 0.8))
    s.lathe([(0.3, 0.55, 0.55), (1.1, 0.4, 0.4)], 6, STEEL, axis="z", ends=(None, STEEL_LIGHT))
    s.tube([(-0.8, 0, 0.3), (-1.7, -0.4, -0.2), (-1.9, -0.8, -1.4)], 0.17, 4, BLACK)
    return s


def rig_gun_head():
    s = Solid("rig_gun_head", "The head of a shoulder gun: it points along +x and turns on its origin. Its muzzle is at (3.1, 0, 0.1).")
    s.soft_box((-0.1, 0, 0.1), (2.3, 1.2, 1.1), HAZARD, cut=0.3)
    s.box((-0.3, 0, 0.75), (1.3, 0.6, 0.3), IRON)
    for y in (-0.7, 0.7):
        s.box((-0.1, y, 0.0), (0.8, 0.25, 0.8), STEEL)
    s.lathe([(0.9, 0.3, 0.3, 0, 0.1), (2.5, 0.24, 0.24, 0, 0.1), (2.55, 0.38, 0.38, 0, 0.1), (3.1, 0.38, 0.38, 0, 0.1)], 6, STEEL_DARK, ends=(None, BLACK))
    s.box((1.05, 0, 0.62), (0.35, 0.4, 0.3), RED)
    return s


def rig_coil():
    s = Solid("rig_coil", "A jolt coil, on top of the right shoulder: three rings about a rod.")
    s.box((-0.2, 0, 0.2), (1.7, 1.4, 0.5), IRON, taper=(0.8, 0.8))
    s.tube([(-0.1, 0, 0.3), (-0.1, 0, 2.6)], 0.24, 5, STEEL_LIGHT)
    for z, r in ((0.8, 0.85), (1.45, 0.7), (2.1, 0.52)):
        with s.at(-0.1, 0, z):
            s.lathe([(-0.14, r, r), (0.0, r + 0.16, r + 0.16), (0.14, r, r)], 8, ORANGE, axis="z", ends=(RUST_LIGHT, RUST_LIGHT))
    s.gem((-0.1, 0, 2.85), (0.42, 0.42, 0.5), LAMP)
    return s


def rig_booster():
    s = Solid("rig_booster", "A booster: two nozzles low on the back, under the tank. Its origin is at the hips.")
    s.soft_box((-2.0, 0, 0.0), (1.1, 3.3, 1.5), IRON, cut=0.3)
    s.box((-2.5, 0, 0.2), (0.3, 1.1, 0.8), HAZARD)
    for y in (-1.25, 1.25):
        s.lathe([(0.9, 0.45, 0.45, -2.3, y), (0.5, 0.72, 0.72, -2.3, y), (-0.7, 0.72, 0.72, -2.3, y), (-1.1, 0.48, 0.48, -2.3, y), (-1.9, 0.82, 0.82, -2.3, y), (-1.75, 0.6, 0.6, -2.3, y)], 7, lambda span, _side: ORANGE if span < 2 else (STEEL_LIGHT if span == 2 else STEEL), axis="z", ends=(STEEL, BLACK))
    return s


def rig_booster_fire():
    s = Solid("rig_booster_fire", "What a booster gives off while it pushes, from its two nozzles. Its origin is the booster's.")
    for y in (-1.25, 1.25):
        s.lathe([(-1.8, 0.5, 0.5, -2.3, y), (-2.6, 0.72, 0.72, -2.3, y), (-5.4, 0.12, 0.12, -2.3, y)], 6, lambda span, _side: LAMP if span == 0 else SCREEN, axis="z")
    return s


def rig_lung():
    s = Solid("rig_lung", "A spare lung: a round flask low on the back, on the left. Its origin is at the hips.")
    s.ball((-2.1, -1.7, 0.2), (1.05, 1.05, 1.35), lambda span, _side: CREAM if span == 1 else ORANGE, sides=7, levels=3)
    s.lathe([(1.4, 0.35, 0.35, -2.1, -1.7), (2.0, 0.3, 0.3, -2.1, -1.7)], 5, STEEL_LIGHT, axis="z", ends=(None, STEEL))
    s.tube([(-2.1, -1.7, 1.8), (-1.6, -2.1, 2.9), (-0.4, -1.9, 3.9), (0.7, -1.1, 4.6)], 0.17, 4, BLACK)
    s.box((-1.4, -1.5, 0.2), (0.8, 1.0, 1.2), BLACK)
    return s


def rig_magnet():
    s = Solid("rig_magnet", "A magnet: a red horseshoe on the right hip, its poles ahead. Its origin is on the belt.")
    s.box((0, 0.1, 0), (0.9, 0.5, 1.2), IRON)
    with s.at(0, 0.75, 0):
        s.prism([(-0.9, -1.0), (0.5, -1.0), (0.5, -0.4), (-0.35, -0.4), (-0.35, 0.4), (0.5, 0.4), (0.5, 1.0), (-0.9, 1.0), (-1.3, 0.5), (-1.3, -0.5)], -0.35, 0.35, RED)
        for z in (-0.7, 0.7):
            s.box((0.95, 0, z), (0.9, 0.7, 0.6), STEEL_LIGHT)
    return s


def rig_muffler():
    s = Solid("rig_muffler", "A muffler: a ribbed can on the left hip. Its origin is on the belt.")
    s.box((0, -0.1, 0), (0.9, 0.5, 1.0), IRON)
    s.lathe([(-1.4, 0.45, 0.45, -0.85, 0), (-1.2, 0.75, 0.75, -0.85, 0), (-0.5, 0.75, 0.75, -0.85, 0), (-0.4, 0.6, 0.6, -0.85, 0), (0.0, 0.6, 0.6, -0.85, 0), (0.1, 0.75, 0.75, -0.85, 0), (1.2, 0.75, 0.75, -0.85, 0), (1.4, 0.45, 0.45, -0.85, 0)], 7, lambda span, _side: BLACK if span in (1, 5) else ("6" if span == 3 else STEEL_DARK), ends=(STEEL, STEEL))
    return s


SOLIDS = (
    [body(t) for t in range(5)]
    + paints("diver_band", "The yoke over a diver's shoulders, in a crew member's color.", band)
    + [arm(t) for t in range(5)]
    + [fore(0, k) for k in range(4)]
    + [fore(t) for t in range(1, 5)]
    + [thigh(t) for t in range(5)]
    + [shin(0, k) for k in range(4)]
    + [shin(t) for t in range(1, 5)]
    + [head(t, k) for t in range(2) for k in range(4)]
    + [helmet(t) for t in range(2, 5)]
    + [tank(t) for t in range(5)]
    + [fin(t) for t in range(3)]
    + [lamp(t) for t in range(3)]
    + [cutter(), knife(), scanner(), welder(), torch(), builder(), tablet(), speargun(), bolt_gun(), shock_lance(), rail_spear(), flare(), dart(), scooter(), brimstone(), noise(), tnt()]
    + [rig_headlamp(), rig_echo(), rig_gun(), rig_gun_head(), rig_coil(), rig_booster(), rig_booster_fire(), rig_lung(), rig_magnet(), rig_muffler()]
)
