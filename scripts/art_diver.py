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
        [blade((1.7,) * 4, 0.56, -0.58, -0.3, -0.44), blade((3.3,) * 4, 0.8, -0.58, -0.3, -0.44), blade((4.45, 4.46, 4.5, 4.75), 1.0, -0.6, -0.4, -0.48)],
        lambda _span, side: edge if side in (2, 7) else shifted(key, 0, -5) if side in (0, 9) else key,
        (False, key),
    )
    return s


def shorty_lamp():
    s = Solid("diver_lamp_0", "A small lamp on the shoulder. Its origin is on top of the shoulder.")
    s.box((-0.05, 0, -0.02), (0.8, 0.56, 0.66), STEEL, taper=(0.6, 0.6))
    s.lathe([(-0.7, 0.28, 0.28, 0, 0.5), (0.15, 0.38, 0.38, 0, 0.5), (0.4, 0.52, 0.52, 0, 0.5), (0.68, 0.52, 0.52, 0, 0.5), (0.58, 0.38, 0.38, 0, 0.5)], 8, lambda span, _side: STEEL_DARK if span in (2, 3) else IRON, phase=TAU / 16, ends=(None, LAMP))
    return s


# The four other suits, made as closely: what their parts share.


def limb(s, rings, key, ends=(None, None), sides=8):
    """A round part about z, a flat of it dead ahead: a lathe's rings."""
    s.lathe(rings, sides, key, axis="z", phase=TAU / (2 * sides), ends=ends)


def bent(s, rows, depth, key, ends=(None, None)):
    """A plate that bends round what it covers. A row is its height and its
    places (x, y) from the middle to one side; its rims go `depth` back. The
    sides of `key` count from the -y rim to the +y one, then the back."""
    rings = []
    for z, half in rows:
        face = [(x, -y, z) for x, y in reversed(half) if y > 0] + [(x, y, z) for x, y in half]
        x, y = half[-1]
        rings.append(face + [(x - depth, y * 0.96, z), (x - depth, -y * 0.96, z)])
    s.loft(rings, key, ends)


def belt(s, bulk, key, wide, buckle, front):
    """A belt that stands off the trunk, and its buckle."""
    s.loft([oval(-0.1, front, front, wide, 10, square=0.82), oval(0.58, front * 0.98, front * 0.98, wide * 0.97, 10, square=0.82)], key)
    with s.at(front, 0, 0.24):
        s.loft([[(-0.15, y, z) for y, z in cut_rect(0.48, 0.33, 0.1)], [(buckle - front, y * 0.86, z * 0.82) for y, z in cut_rect(0.48, 0.33, 0.1)]], STEEL_LIGHT, (False, None))


def body(tier):
    return [shorty_body, ribbed_body, plated_body, thermal_body, abyssal_body][tier]()


def ribbed_body():
    title, main, light, joint, bulk = SUITS[1]
    s = Solid("diver_body_1", f"A diver's trunk in the {title} suit, its origin at the hips.")
    # Three ribs round the waist, where it bends, under a plain chest.
    rings = [
        oval(-0.9, 0.62, 0.68, 0.86, 10),
        oval(-0.2, 1.06, 1.14, 1.52, 10, square=0.9),
        oval(0.72, 1.02, 1.02, 1.46, 10, square=0.9),
        oval(0.98, 1.16, 1.14, 1.6, 10, square=0.9),
        oval(1.3, 0.99, 0.95, 1.38, 10, square=0.9),
        oval(1.58, 1.14, 1.1, 1.56, 10, square=0.9),
        oval(1.9, 0.99, 0.95, 1.4, 10, square=0.9),
        oval(2.18, 1.18, 1.14, 1.66, 10, square=0.9),
        oval(2.5, 1.07, 1.03, 1.58, 10, square=0.88),
        oval(3.95, 1.24, 1.2, 1.91, 10, square=0.8),
        oval(4.7, 1.04, 1.06, 1.7, 10, square=0.85),
        oval(5.3, 0.66, 0.68, 0.7, 10),
    ]

    def key(span, side):
        if span in (3, 5, 7):
            return light
        # A lighter panel down each flank, from the arm to the ribs.
        return light if span == 8 and side in (1, 2, 6, 7) else joint if span == 10 else main

    s.loft(rings, key, (None, False))
    belt(s, bulk, joint, 1.68, 1.47, 1.24)
    return s


def plated_body():
    title, main, light, joint, bulk = SUITS[2]
    s = Solid("diver_body_2", f"A diver's trunk in the {title} suit, its origin at the hips.")
    rings = [
        oval(-0.9, 0.7, 0.78, 0.96, 10),
        oval(-0.2, 1.18, 1.24, 1.64, 10, square=0.9),
        oval(0.54, 1.12, 1.12, 1.58, 10, square=0.9),
        oval(1.75, 1.05, 1.02, 1.5, 10, square=0.9),
        oval(3.0, 1.22, 1.2, 1.9, 10, square=0.85),
        oval(4.0, 1.3, 1.29, 2.09, 10, square=0.8),
        oval(4.75, 1.1, 1.12, 1.84, 10, square=0.85),
        oval(5.3, 0.72, 0.74, 0.76, 10),
    ]
    # The rubber shows at the waist, between the plates, and at the neck.
    s.loft(rings, lambda span, _side: joint if span in (2, 6) else main, (None, False))
    belt(s, bulk, joint, 1.8, 1.59, 1.36)
    # The breastplate, with a keel down it, and two lames that go
    # round the belly to the flanks.
    bent(
        s,
        [
            (1.72, [(1.38, 0), (1.27, 0.72), (0.98, 1.24)]),
            (2.0, [(1.6, 0), (1.47, 0.84), (1.1, 1.44)]),
            (3.45, [(1.75, 0), (1.63, 1.0), (1.18, 1.82)]),
            (4.45, [(1.6, 0), (1.5, 0.98), (1.12, 1.76)]),
            (4.85, [(1.3, 0), (1.22, 0.62), (0.96, 1.16)]),
        ],
        0.35,
        lambda span, side: shifted(light, 0, -5) if span == 0 or side in (0, 3) else light,
    )
    bent(s, [(1.22, [(1.5, 0), (1.24, 0.88), (0.46, 1.72)]), (1.8, [(1.38, 0), (1.16, 0.84), (0.44, 1.62)])], 0.94, main)
    bent(s, [(0.66, [(1.46, 0), (1.22, 0.88), (0.46, 1.74)]), (1.3, [(1.38, 0), (1.14, 0.84), (0.44, 1.64)])], 0.94, main)
    return s


def thermal_body():
    title, main, light, joint, bulk = SUITS[3]
    s = Solid("diver_body_3", f"A diver's trunk in the {title} suit, its origin at the hips.")
    # Three thick rolls of quilt over the belt.
    rings = [
        oval(-0.9, 0.84, 0.9, 1.14, 10),
        oval(-0.3, 1.34, 1.38, 1.86, 10, square=0.88),
        oval(0.9, 1.36, 1.32, 1.84, 10, square=0.88),
        oval(1.6, 1.36, 1.32, 1.86, 10, square=0.86),
        oval(1.86, 1.2, 1.16, 1.7, 10, square=0.86),
        oval(2.12, 1.38, 1.34, 1.98, 10, square=0.84),
        oval(2.82, 1.42, 1.38, 2.1, 10, square=0.84),
        oval(3.08, 1.28, 1.24, 1.96, 10, square=0.84),
        oval(3.36, 1.48, 1.44, 2.24, 10, square=0.82),
        oval(4.3, 1.44, 1.42, 2.32, 10, square=0.82),
        oval(4.86, 0.98, 1.0, 1.56, 10, square=0.9),
        oval(5.3, 0.78, 0.78, 0.82, 10),
    ]
    s.loft(rings, lambda span, _side: light if span == 5 else main if span in (0, 1, 2, 8, 9, 10) else shifted(main, 0, -5), (None, False))
    belt(s, bulk, joint, 2.02, 1.76, 1.54)
    # The heater on the chest: a case, its dial and two knobs.
    with s.at(0, 0, 3.35):
        s.loft([[(x, y * k, z * k) for y, z in cut_rect(0.9, 0.82, 0.22)] for x, k in ((1.3, 1.0), (1.72, 1.0), (1.82, 0.88))], lambda span, side: STEEL if side == 2 or span == 1 else IRON, (False, IRON))
    with s.at(0, 0, 3.52):
        s.lathe([(1.78, 0.5, 0.5), (1.94, 0.46, 0.46), (1.92, 0.34, 0.34), (2.18, 0, 0)], 8, lambda span, _side: STEEL_LIGHT if span < 2 else AMBER, phase=TAU / 16, ends=(False, False))
    for y in (-0.38, 0.38):
        s.box((1.84, y, 2.78), (0.2, 0.3, 0.16), STEEL_LIGHT)
    return s


def abyssal_body():
    title, main, light, joint, bulk = SUITS[4]
    s = Solid("diver_body_4", f"A diver's trunk in the {title} suit, its origin at the hips.")
    rings = [
        oval(-0.9, 0.95, 1.0, 1.3, 10),
        oval(-0.3, 1.5, 1.56, 2.1, 10, square=0.86),
        oval(0.75, 1.42, 1.42, 1.96, 10, square=0.86),
        oval(1.5, 1.38, 1.36, 1.94, 10, square=0.86),
        oval(3.1, 1.58, 1.56, 2.46, 10, square=0.82),
        oval(4.1, 1.64, 1.62, 2.66, 10, square=0.8),
        oval(4.75, 1.48, 1.5, 2.3, 10, square=0.84),
        oval(5.0, 1.3, 1.3, 1.9, 10),
    ]
    s.loft(rings, main, (None, False))
    belt(s, bulk, joint, 2.3, 1.98, 1.76)
    # The ring the helmet locks into.
    s.loft([oval(4.55, 1.8, 1.72, 2.02, 10), oval(4.8, 1.92, 1.84, 2.16, 10), oval(5.26, 1.86, 1.78, 2.08, 10), oval(5.5, 1.62, 1.58, 1.84, 10)], lambda span, _side: STEEL if span == 0 else STEEL_LIGHT, (False, None))
    # The breastplate, its edge cut all round, with a port in its middle and a
    # light at each side under that.
    bent(
        s,
        [
            (1.34, [(1.62, 0.6), (1.52, 1.66)]),
            (1.6, [(1.96, 0.72), (1.72, 1.9)]),
            (3.7, [(2.12, 0.86), (1.76, 2.44)]),
            (4.35, [(1.98, 0.84), (1.66, 2.16)]),
            (4.68, [(1.66, 0.74), (1.46, 1.66)]),
        ],
        0.4,
        lambda span, side: shifted(light, 0, 5) if span == 3 else shifted(light, 0, -5) if span == 0 or side in (3, 5) else light,
    )
    with s.at(0, 0, 3.15):
        s.lathe([(1.98, 0.84, 0.84), (2.26, 0.78, 0.78), (2.22, 0.58, 0.58), (2.5, 0, 0)], 8, lambda span, _side: STEEL if span == 0 else STEEL_LIGHT if span == 1 else "7", phase=TAU / 16, ends=(False, False))
    for y in (-1.38, 1.38):
        with s.at(1.9, y, 1.98, rz=math.degrees(math.atan2(0.3, 1.25)) * (1 if y > 0 else -1)):
            s.loft([[(-0.12, a, b) for a, b in cut_rect(0.34, 0.34, 0.1)], [(0.16, a, b) for a, b in cut_rect(0.26, 0.26, 0.08)]], STEEL, (False, "6"))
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
    if tier == 1:
        # Two ribs over the elbow, and a plain sleeve.
        rings = [(-2.9, 0.57, 0.54), (-2.62, 0.67, 0.63), (-2.34, 0.56, 0.53), (-2.06, 0.7, 0.65), (-1.78, 0.62, 0.58), (-0.5, 0.88, 0.73), (0.2, 0.66, 0.58), (0.6, 0.3, 0.27)]
        limb(s, rings, lambda span, _side: light if span in (1, 3) else joint if span == 0 else main)
    elif tier == 2:
        limb(s, [(-2.9, 0.62, 0.58), (-2.52, 0.64, 0.6), (-2.5, 0.72, 0.68), (-0.9, 0.84, 0.78)], lambda span, _side: joint if span == 0 else main, ends=(None, False))
        # The pauldron: a cap over a lame.
        limb(s, [(-1.12, 0.92, 1.06), (-0.48, 0.86, 0.99)], main, ends=(None, False))
        limb(s, [(-0.66, 1.0, 1.15), (-0.24, 0.95, 1.09), (0.38, 0.72, 0.82), (0.87, 0.34, 0.39)], light)
    elif tier == 3:
        # A roll of quilt under the thick one over the shoulder.
        rings = [(-2.9, 0.65, 0.63), (-2.6, 0.83, 0.81), (-1.5, 0.91, 0.89), (-1.2, 0.78, 0.8), (-1.0, 0.96, 1.08), (-0.56, 1.07, 1.232), (-0.1, 0.96, 1.1), (0.42, 0.74, 0.85), (0.87, 0.35, 0.4)]
        limb(s, rings, lambda span, _side: light if span >= 3 else main)
    else:
        # A hard sleeve between two rings it turns in, and a dome.
        limb(s, [(-2.9, 0.72, 0.68), (-2.56, 0.74, 0.7), (-2.52, 0.9, 0.86), (-2.1, 0.92, 0.88), (-2.04, 0.78, 0.74), (-0.9, 0.9, 0.86)], lambda span, _side: joint if span == 0 else light if span in (1, 2, 3) else main, ends=(None, False))
        limb(s, [(-1.08, 1.12, 1.3), (-0.86, 1.28, 1.49), (-0.2, 1.24, 1.44), (0.46, 0.97, 1.13), (0.87, 0.48, 0.56)], lambda span, _side: shifted(light, 0, -6) if span == 0 else light)
    return s


def glove(s, tone, back, wide, thick, tip, thumb, fat=0.0):
    """A hand in a glove, made as the bare one is: the grip is at (0, 0, -2.9).
    `back` is the color of what lies over its knuckles."""
    palm = [(-2.25, 0.3, 0.25, 0.0), (-2.6, 0.44, 0.31, 0.03), (-3.04, 0.48, 0.32, 0.03)]
    s.loft([[((x0 + x) * wide, y * thick, z) for x, y in cut_rect(w, h, 0.13)] for z, w, h, x0 in palm], lambda span, _side: back if span else tone, (False, tone))
    for k, short in enumerate((0.15, 0.02, 0.0, 0.08)):
        x = (-0.3 + 0.227 * k) * wide
        shade = shifted(tone, 0, (-2, 1, -1, 2)[k])
        rings = []
        for z, a, b in ((-2.99, 0.103, 0.305), (-3.32, 0.105, 0.285 + fat), (tip + short, 0.088 + fat, 0.16 + fat)):
            a, b = a * wide, b * thick
            rings.append([(x - a, -b, z), (x + a, -b, z), (x + a, b, z), (x - a, b, z)])
        s.loft(rings, shade, (False, None))
    r = 0.19 + fat * 1.5
    s.tube([(0.28 * wide, 0, -2.4), (thumb - r * 0.72, 0, -2.78), (thumb - 0.1, 0, -3.22)], [r, r, 0.11 + fat], 4, tone, (False, None), phase=TAU / 8)


def fore(tier, skin=None):
    if tier == 0:
        return shorty_fore(skin)
    title, main, light, joint, bulk = SUITS[tier]
    s = Solid(f"diver_fore_{tier}", f"A forearm of the {title} suit with its hand, from the elbow; the grip is at (0, 0, -2.9).")
    if tier == 1:
        limb(s, [(-1.8, 0.44, 0.41), (-0.6, 0.64, 0.59, 0.02, 0), (0.05, 0.56, 0.52), (0.4, 0.34, 0.32)], lambda span, _side: joint if span == 2 else main, ends=(False, None))
        # The glove's cuff, with a rib at its edge.
        limb(s, [(-2.36, 0.46, 0.42), (-1.96, 0.6, 0.54), (-1.62, 0.72, 0.62), (-1.46, 0.64, 0.56)], lambda span, _side: joint if span == 0 else light)
        glove(s, joint, joint, 1.03, 1.18, -3.64, 0.72)
    elif tier == 2:
        limb(s, [(-1.9, 0.5, 0.46), (-0.62, 0.68, 0.63), (-0.58, 0.58, 0.54), (0.02, 0.6, 0.56), (0.4, 0.36, 0.34)], lambda span, _side: joint if span >= 2 else main, ends=(False, None))
        # The gauntlet flares to its edge, and a plate lies over the knuckles.
        limb(s, [(-2.4, 0.5, 0.46), (-1.74, 0.79, 0.69), (-1.56, 0.76, 0.66)], light)
        glove(s, joint, main, 1.1, 1.22, -3.64, 0.73)
    elif tier == 3:
        limb(s, [(-1.8, 0.6, 0.555), (-1.2, 0.8, 0.74), (-0.5, 0.82, 0.76), (-0.06, 0.67, 0.62), (0.4, 0.41, 0.38)], lambda span, _side: main, ends=(False, None))
        limb(s, [(-2.38, 0.62, 0.56), (-2.1, 0.86, 0.76), (-1.72, 0.9, 0.78), (-1.5, 0.72, 0.64)], light)
        glove(s, joint, joint, 1.16, 1.28, -3.63, 0.82, 0.012)
    else:
        limb(s, [(-1.72, 0.64, 0.6), (-0.66, 0.86, 0.8), (-0.6, 0.7, 0.66), (0.0, 0.72, 0.68), (0.4, 0.44, 0.42)], lambda span, _side: joint if span >= 2 else main, ends=(False, None))
        # The deep suit's claw: a ring it turns in, a ball, and two jaws.
        limb(s, [(-2.36, 0.84, 0.72), (-2.2, 1.0, 0.87), (-1.74, 1.01, 0.88), (-1.58, 0.84, 0.74)], light)
        limb(s, [(-3.12, 0.3, 0.3), (-2.9, 0.62, 0.62), (-2.3, 0.74, 0.7)], joint, ends=(None, False))
        for side in (-1, 1):
            # Each bends in at its tip; a pin holds it to the ball.
            jaw = [(-2.62, -0.38, 0.42, 0.46, 0.76), (-3.1, -0.24, 0.6, 0.48, 0.8), (-3.66, 0.06, 0.66, 0.4, 0.7), (-4.18, 0.28, 0.48, 0.2, 0.38)]
            s.loft([[(x0, side * near, z), (x1, side * near, z), (x1 - 0.06, side * far, z), (x0 + 0.06, side * far, z)] for z, x0, x1, near, far in jaw], lambda span, side_: STEEL if span == 2 or side_ == 0 else STEEL_LIGHT)
    return s


def thigh(tier):
    if tier == 0:
        return shorty_thigh()
    title, main, light, joint, bulk = SUITS[tier]
    s = Solid(f"diver_thigh_{tier}", f"A thigh of the {title} suit, from the hip.")
    if tier == 1:
        rings = [(-3.3, 0.66, 0.63), (-3.02, 0.76, 0.72), (-2.74, 0.66, 0.63), (-2.46, 0.8, 0.75), (-2.16, 0.74, 0.69), (-0.7, 0.98, 0.85), (0.2, 0.76, 0.66), (0.68, 0.32, 0.28)]
        limb(s, rings, lambda span, _side: light if span in (1, 3) else joint if span == 0 else main, ends=(None, False))
    elif tier == 3:
        rings = [(-3.3, 0.8, 0.71), (-3.0, 1.0, 0.89), (-2.2, 1.06, 0.94), (-1.9, 0.92, 0.81), (-1.6, 1.12, 0.98), (-0.5, 1.2, 1.04), (0.14, 0.97, 0.84), (0.68, 0.45, 0.39)]
        limb(s, rings, lambda span, _side: light if span in (1, 2) else main, ends=(None, False))
    elif tier == 2:
        limb(s, [(-3.3, 0.68, 0.64), (-2.86, 0.7, 0.66), (-0.7, 1.02, 0.94), (0.2, 0.8, 0.72), (0.68, 0.36, 0.32)], lambda span, _side: joint if span == 0 else main, ends=(None, False))
        bent(s, [(-2.68, [(0.86, 0.36), (0.6, 0.66)]), (-2.44, [(0.98, 0.42), (0.68, 0.78)]), (-0.76, [(1.15, 0.5), (0.74, 0.98)]), (-0.4, [(1.07, 0.42), (0.78, 0.84)])], 0.25, lambda span, _side: shifted(light, 0, -5) if span == 0 else light)
    else:
        limb(s, [(-3.3, 0.86, 0.82), (-2.94, 0.88, 0.84), (-0.7, 1.32, 1.16), (0.2, 1.02, 0.9), (0.68, 0.46, 0.42)], lambda span, _side: joint if span == 0 else main, ends=(None, False))
        bent(s, [(-2.68, [(1.12, 0.44), (0.78, 0.84)]), (-2.4, [(1.26, 0.52), (0.88, 0.98)]), (-0.8, [(1.46, 0.64), (0.94, 1.25)]), (-0.4, [(1.36, 0.54), (0.98, 1.08)])], 0.3, lambda span, _side: shifted(light, 0, -6) if span == 0 else light)
    return s


def boot(s, heel, toe, wide, shaft, sole, upper, cap):
    """A boot and its shaft: a sole, a welt, the foot with a cap on its toe, the
    ankle, and then the `shaft`, rings of (z, x, ahead, to a side)."""

    def foot(z, heel, toe, wide, lift=0.0):
        ball, mid, long = toe - 0.48, (heel + toe) / 2 - 0.3, (toe - heel) * 0.12
        half = [(toe, wide * 0.48, z - lift), (ball, wide, z - lift * 0.6), (mid, wide * 0.86, z), (heel + long, wide * 0.84, z), (heel, wide * 0.44, z)]
        return [half[0], *half[1:], *[(x, -y, z) for x, y, z in reversed(half)]]

    def about(z, x, a, b):
        angles = [18, 54, 90, 126, 162, 198, 234, 270, 306, 342]
        return [(x + a * math.cos(math.radians(t)), b * math.sin(math.radians(t)), z) for t in angles]

    rings = [foot(-3.75, heel, toe, wide), foot(-3.48, heel, toe, wide * 1.03), foot(-3.0, heel + 0.1, toe - 0.24, wide * 0.92, 0.26)]
    rings += [about(*ring) for ring in shaft]

    def key(span, side):
        if span == 0:
            return sole
        # Side 9 is dead ahead.
        return cap if span == 1 and side in (8, 9, 0) else upper[min(span - 1, len(upper) - 1)]

    s.loft(rings, key, (BLACK, None))


def shin(tier, skin=None):
    if tier == 0:
        return shorty_shin(skin)
    title, main, light, joint, bulk = SUITS[tier]
    s = Solid(f"diver_shin_{tier}", f"A shin of the {title} suit with its foot, from the knee; the ankle is at (0, 0, -3).")
    if tier == 1:
        limb(s, [(-2.1, 0.5, 0.47, -0.04, 0), (-1.1, 0.74, 0.68, -0.08, 0), (-0.62, 0.68, 0.64), (-0.3, 0.8, 0.73), (0.02, 0.68, 0.64), (0.5, 0.36, 0.34)], lambda span, _side: light if span in (2, 4) else main, ends=(False, None))
        boot(s, -0.76, 1.66, 0.56, [(-2.74, 0.0, 0.68, 0.54), (-2.0, -0.05, 0.7, 0.66)], STEEL_DARK, [joint], joint)
    elif tier == 2:
        limb(s, [(-2.1, 0.58, 0.54, -0.04, 0), (-1.1, 0.84, 0.77, -0.06, 0), (0.05, 0.72, 0.68), (0.5, 0.42, 0.4)], lambda span, _side: joint if span == 2 else main, ends=(False, None))
        # A greave down the shin, and a cop over the knee.
        bent(s, [(-2.02, [(0.76, 0.2), (0.5, 0.52)]), (-0.62, [(0.98, 0.3), (0.62, 0.72)])], 0.25, light)
        bent(s, [(-0.72, [(0.84, 0.2), (0.62, 0.48)]), (-0.16, [(1.04, 0.3), (0.72, 0.74)]), (0.58, [(0.72, 0.18), (0.56, 0.46)])], 0.3, shifted(light, 0, 4))
        boot(s, -0.88, 1.78, 0.6, [(-2.74, 0.0, 0.76, 0.62), (-1.96, -0.05, 0.78, 0.73)], STEEL_DARK, [joint], main)
    elif tier == 3:
        limb(s, [(-2.1, 0.68, 0.61), (-1.7, 0.94, 0.84), (-0.8, 1.0, 0.89), (-0.3, 0.88, 0.785), (0.1, 0.83, 0.74), (0.5, 0.46, 0.41)], lambda span, _side: main if span < 2 else light, ends=(False, None))
        boot(s, -1.02, 1.92, 0.68, [(-2.74, 0.0, 0.9, 0.76), (-2.16, -0.05, 0.96, 0.83), (-1.9, -0.05, 0.86, 0.76)], STEEL_DARK, [joint, joint, NEOPRENE_LIGHT], NEOPRENE_LIGHT)
    else:
        limb(s, [(-2.1, 0.74, 0.7), (-1.1, 1.04, 0.95), (0.05, 0.92, 0.86), (0.5, 0.52, 0.5)], lambda span, _side: joint if span == 2 else main, ends=(False, None))
        bent(s, [(-0.84, [(1.1, 0.34), (0.84, 0.7)]), (-0.5, [(1.24, 0.42), (0.92, 0.9)]), (0.12, [(1.2, 0.4), (0.9, 0.86)]), (0.58, [(0.96, 0.26), (0.74, 0.62)])], 0.35, light)
        # A ring where the boot locks on.
        boot(s, -1.08, 1.98, 0.72, [(-2.66, 0.02, 0.94, 0.82), (-2.42, -0.04, 1.06, 0.96), (-1.98, -0.04, 1.04, 0.95)], STEEL_DARK, [joint, joint, light], shifted(light, 0, -4))
    return s


def head(tier, skin):
    """Suits 0 and 1 show the face: one a skin."""
    if tier == 0:
        return shorty_head(skin)
    title, main, light, joint, bulk = SUITS[tier]
    s = Solid(f"diver_head_{tier}_{skin}", f"A diver's head in the {title} suit's hood and mask, from the neck.")
    tone = SKINS[skin]
    # The hood's neck, with a rib round it.
    s.lathe([(-0.35, 0.62, 0.62), (0.02, 0.76, 0.74), (0.66, 0.6, 0.58)], 8, lambda span, _side: light if span else main, axis="z", phase=TAU / 16, ends=(False, False))
    # The hood, open at the face: side 9 is dead ahead.
    hood = [oval(0.34, 0.5, 0.5, 0.46, 10, x=0.1), oval(0.72, 1.0, 0.94, 0.86, 10), oval(1.45, 1.1, 1.13, 1.07, 10), oval(2.15, 1.07, 1.12, 1.04, 10), oval(2.72, 0.8, 0.86, 0.8, 10), oval(3.04, 0.34, 0.4, 0.36, 10)]
    for span in range(5):
        for side in range(10):
            if span == 1 and side in (8, 9, 0):
                continue
            after = (side + 1) % 10
            s.quad(hood[span][side], hood[span][after], hood[span + 1][after], hood[span + 1][side], light if span == 4 else main)
    s.fan(hood[5], light)
    # The face in it, a little way in, with the hood's hem round that.
    hem = [hood[1][8], hood[1][9], hood[1][0], hood[1][1], hood[2][1], hood[2][0], hood[2][9], hood[2][8]]
    skinned = [(x * 0.93, y * 0.84, z + (0.07 if z < 1 else 0.0)) for x, y, z in hem]
    for k in (7, 0, 1, 2, 3):
        s.quad(hem[k], hem[(k + 1) % 8], skinned[(k + 1) % 8], skinned[k], light)
    for k in range(3):
        s.quad(skinned[k], skinned[k + 1], skinned[6 - k], skinned[7 - k], tone)
    # The strap, and the mask: a skirt, a frame, and a pane in three that bends
    # round the face.
    s.loft([oval(1.72, 1.22, 1.24, 1.14, 10), oval(2.1, 1.2, 1.24, 1.13, 10)], BLACK)
    half = [(0.42, 2.5), (0.82, 2.44), (0.99, 2.14), (0.93, 1.66), (0.62, 1.44), (0.36, 1.48)]
    shape = half + [(-y, z) for y, z in reversed(half)]

    def rim(front, size, bend):
        mid = 1.96
        return [(front - bend * max(0.0, abs(y * size) - 0.36), y * size, mid + (z - mid) * size) for y, z in shape]

    pane = rim(1.45, 0.8, 0.3)
    s.loft([rim(0.86, 0.96, 0.62), rim(1.16, 1.0, 0.56), rim(1.5, 0.94, 0.34), pane], lambda span, _side: joint if span == 2 else BLACK, (False, False))
    s.quad(pane[0], pane[11], pane[6], pane[5], "6")
    s.fan(pane[:6], "6")
    s.fan(pane[6:], "6")
    s.quad(*[(1.47, y, z) for y, z in ((0.02, 1.62), (0.2, 1.62), (0.33, 2.32), (0.15, 2.32))], "7")
    # The nose's pocket.
    s.loft([[(1.06, -0.25, 1.28), (1.06, 0.25, 1.28), (1.28, 0.18, 1.54), (1.28, -0.18, 1.54)], [(1.46, -0.17, 1.3), (1.46, 0.17, 1.3), (1.46, 0.14, 1.5), (1.46, -0.14, 1.5)]], BLACK, (False, None))
    # The regulator, its vent, and the hose over the right shoulder.
    with s.at(0, 0, 0.93):
        s.lathe([(0.9, 0.4, 0.33), (1.5, 0.48, 0.38), (1.66, 0.28, 0.22)], 8, lambda span, _side: STEEL if span == 0 else STEEL_LIGHT, phase=TAU / 16, ends=(False, STEEL_DARK))
    s.box((1.2, 0, 0.56), (0.44, 0.88, 0.26), STEEL_DARK, taper=(0.9, 0.6))
    s.tube([(1.3, 0.36, 0.95), (1.02, 1.1, 0.98), (0.1, 1.46, 0.66), (-0.9, 1.1, 0.1), (-1.38, 0.66, -0.42)], 0.18, 4, BLACK, (False, None))
    return s


def helmet(tier):
    return {2: plated_helmet, 3: thermal_helmet, 4: abyssal_helmet}[tier]()


def plated_helmet():
    title, main, light, joint, bulk = SUITS[2]
    s = Solid("diver_head_2", f"The {title} suit's helmet, from the neck.")
    s.loft([oval(-0.4, 0.84, 0.84, 0.92, 10), oval(0.1, 0.96, 0.96, 1.04, 10), oval(0.56, 0.84, 0.86, 0.94, 10)], joint, (False, False))
    # A steel skull, full at the back, over a jaw that comes forward.
    shell = [oval(0.28, 0.82, 0.86, 0.84, 10), oval(0.62, 1.2, 1.16, 1.1, 10), oval(1.4, 1.34, 1.42, 1.3, 10), oval(2.15, 1.3, 1.42, 1.32, 10), oval(2.78, 1.06, 1.16, 1.1, 10), oval(3.16, 0.66, 0.76, 0.7, 10), oval(3.33, 0.24, 0.3, 0.26, 10)]
    s.loft(shell, lambda span, _side: main if span < 3 else light, (False, None))

    # The visor: three panes bent round the face, in a frame that stands out.
    half = [(0.5, 2.56), (1.08, 2.42), (1.24, 1.74), (1.0, 1.06), (0.44, 0.94)]
    shape = half + [(-y, z) for y, z in reversed(half)]

    def rim(front, size, bend):
        mid = 1.76
        return [(front - bend * max(0.0, abs(y * size) - 0.44), y * size, mid + (z - mid) * size) for y, z in shape]

    pane = rim(1.5, 0.88, 0.62)
    s.loft([rim(1.0, 1.04, 0.85), rim(1.52, 1.0, 0.66), pane], STEEL_DARK, (False, False))
    s.quad(pane[0], pane[9], pane[5], pane[4], "6")
    s.fan(pane[:5], "6")
    s.fan(pane[5:], "6")
    s.quad(*[(1.53, y, z) for y, z in ((0.0, 1.14), (0.2, 1.14), (0.36, 2.36), (0.16, 2.36))], "7")
    # A brow over it.
    bent(s, [(2.49, [(1.63, 0.48), (1.22, 1.12)]), (2.76, [(1.42, 0.42), (1.04, 1.02)])], 0.95, main)
    for side in (-1, 1):
        # A can of scrubber at each cheek, its cap ahead.
        with s.at(0, side * 1.24, 0.96, rz=side * -8):
            s.lathe([(-0.26, 0.34, 0.34), (0.66, 0.36, 0.36), (0.84, 0.28, 0.28)], 8, lambda span, _side: STEEL_DARK if span else IRON, phase=TAU / 16, ends=(None, STEEL))
    return s


def thermal_helmet():
    title, main, light, joint, bulk = SUITS[3]
    s = Solid("diver_head_3", f"The {title} suit's helmet, from the neck.")
    # The collar.
    s.loft([oval(-0.4, 1.24, 1.2, 1.28, 10), oval(0.1, 1.4, 1.36, 1.46, 10), oval(0.5, 1.4, 1.36, 1.46, 10), oval(0.86, 1.16, 1.14, 1.22, 10)], lambda span, _side: STEEL if span < 2 else STEEL_LIGHT, (None, False))
    # The dome, quilted in rolls.
    dome = [oval(0.6, 1.1, 1.1, 1.1, 10, x=-0.08), oval(1.1, 1.46, 1.5, 1.46, 10, x=-0.08), oval(1.66, 1.5, 1.52, 1.52, 10, x=-0.08), oval(2.2, 1.5, 1.52, 1.52, 10, x=-0.08), oval(2.78, 1.24, 1.26, 1.26, 10, x=-0.1), oval(3.3, 0.78, 0.8, 0.8, 10, x=-0.1), oval(3.57, 0.28, 0.28, 0.28, 10, x=-0.1)]
    s.loft(dome, lambda span, _side: main if span in (0, 1, 3) else light, (False, None))
    # The port: a deep ring, and glass that bulges in it.
    with s.at(1.25, 0, 1.95):
        s.lathe([(-0.6, 1.14, 1.14), (0.16, 1.16, 1.16), (0.38, 1.06, 1.06), (0.3, 0.92, 0.92), (0.54, 0.5, 0.5)], 10, lambda span, side: STEEL if span == 0 else STEEL_LIGHT if span < 3 else "7" if side in (2, 3) else GLASS_LIGHT, phase=TAU / 20, ends=(False, GLASS_LIGHT))
    for side in (-1, 1):
        # A port at each side, shut by a cap.
        with s.at(0, side * 1.45, 1.9):
            s.lathe([(side * -0.3, 0.66, 0.66), (side * 0.2, 0.68, 0.68), (side * 0.35, 0.5, 0.5)], 8, lambda span, _side: STEEL_LIGHT if span else STEEL, axis="y", phase=TAU / 16, ends=(False, STEEL_DARK))
    return s


def abyssal_helmet():
    title, main, light, joint, bulk = SUITS[4]
    s = Solid("diver_head_4", f"The {title} suit's helmet, from the neck.")
    s.loft([oval(-0.2, 1.76, 1.74, 1.82, 10), oval(0.3, 1.96, 1.94, 2.02, 10), oval(0.7, 1.94, 1.92, 2.0, 10), oval(0.98, 1.66, 1.64, 1.72, 10)], lambda span, _side: shifted(light, 0, -6) if span == 0 else light, (None, False))
    # A dome: glass round the face, the shell over and behind it.
    dome = [oval(0.5, 1.44, 1.44, 1.44, 10), oval(1.2, 1.78, 1.78, 1.76, 10), oval(1.95, 1.84, 1.84, 1.82, 10), oval(2.68, 1.58, 1.58, 1.56, 10), oval(3.24, 1.06, 1.06, 1.06, 10), [(0.0, 0.0, 3.62)]]
    s.loft(dome, lambda span, side: (GLASS_LIGHT if span != 3 else ("6", (0, -7))) if side in (7, 8, 9, 0, 1) and span < 4 else main, (False, main))

    # The cage: a bar over the middle, one across from ear to ear, and a brow
    # where the glass ends.
    def bar(places, wide, deep):
        """A flat bar with its edges cut, along places of (along, up)."""
        rings = []
        for a, b in places:
            rings.append([(a * (1 - deep), -wide, 1.7 + (b - 1.7) * (1 - deep)), (a, -wide * 0.6, b), (a, wide * 0.6, b), (a * (1 - deep), wide, 1.7 + (b - 1.7) * (1 - deep))])
        return rings

    arc = [(1.74, 0.72), (1.96, 1.24), (2.0, 2.0), (1.7, 2.86), (1.12, 3.46), (0.38, 3.74), (-0.38, 3.74), (-1.12, 3.46), (-1.7, 2.86), (-2.0, 2.0), (-1.96, 1.24), (-1.74, 0.72)]
    s.loft(bar(arc, 0.2, 0.15), light, (False, False), closed=False)
    with s.at(-0.3, 0, 0, rz=90):
        s.loft(bar([(a * 0.96, 1.7 + (b - 1.7) * 0.97) for a, b in arc], 0.2, 0.15), light, (False, False), closed=False)
    for side in (-1, 1):
        # A lamp at each side: a bulb wider than its socket, so that it
        # shows from behind too.
        with s.at(0.7, side * 1.86, 2.3):
            s.loft([[(-0.52, y, z) for y, z in cut_rect(0.24, 0.26, 0.1)], [(0.0, y, z) for y, z in cut_rect(0.33, 0.34, 0.15)]], IRON, (None, False))
            s.loft([[(0.0, y, z) for y, z in cut_rect(0.33, 0.34, 0.15)], [(0.14, y, z) for y, z in cut_rect(0.45, 0.45, 0.2)], [(0.42, y, z) for y, z in cut_rect(0.3, 0.3, 0.13)], [(0.6, 0, 0)]], LAMP, (False, False))
    return s


def tank(tier):
    if tier == 0:
        return shorty_tank()
    s = Solid(f"diver_tank_{tier}", ["One small bottle of air.", "One tall bottle.", "Two bottles.", "Two wide bottles and a manifold.", "A rebreather's shell with its lamps."][tier] + " Its origin is at the hips; it rides the back.")

    def bottle(x, y, r, low, high, key, foot=None):
        """A bottle with a round shoulder, its neck and the valve on that."""
        rings = [(low, r * 0.66), (low + 0.3, r), (high, r), (high + 0.36, r * 0.78), (high + 0.68, r * 0.32)]
        limb(s, [(z, a, a, x, y) for z, a in rings], lambda span, _side: (foot or key) if span == 0 else key if span < 2 else STEEL_LIGHT, ends=(None, False))
        s.box((x, y, high + 0.86), (r * 0.66, r * 0.66, 0.48), STEEL_DARK, taper=(0.84, 0.84))

    def strap(x, y, r, z, key=BLACK):
        limb(s, [(z, r, r, x, y), (z + 0.32, r, r, x, y)], key)

    def pair(wide, far, z, key=BLACK):
        """A strap round two bottles."""
        s.prism([(back + x, y) for x, y in cut_rect(wide, far, wide * 0.52)], z, z + 0.32, key, axis="z")

    back = [-1.9, -2.0, -2.1, -2.45, -2.6][tier]
    if tier == 1:
        bottle(back, 0, 1.02, 0.3, 4.4, ORANGE, STEEL_DARK)
        for z in (1.3, 3.3):
            strap(back, 0, 1.06, z)
        s.tube([(back, 0.16, 5.24), (-1.56, 0.66, 5.22), (-0.86, 0.62, 4.5)], 0.17, 4, BLACK, (False, False))
    elif tier == 2:
        for y in (-0.88, 0.88):
            bottle(back, y, 0.86, 0.3, 4.4, STEEL, STEEL_DARK)
        pair(0.9, 1.69, 1.4)
        pair(0.9, 1.69, 3.3)
        # The manifold between their valves, with a knob in its middle.
        s.tube([(back, -0.88, 5.2), (back, 0.88, 5.2)], 0.16, 6, STEEL_LIGHT, (False, False))
        s.box((back - 0.1, 0, 5.2), (0.5, 0.4, 0.44), RED, taper=(0.8, 0.8))
        s.tube([(back, 0.96, 5.2), (-1.5, 1.24, 5.18), (-0.9, 1.45, 4.85)], 0.17, 4, BLACK, (False, False))
    elif tier == 3:
        for y in (-1.08, 1.08):
            bottle(back, y, 1.05, 0.0, 4.6, CREAM, STEEL_DARK)
        pair(1.08, 2.08, 1.2)
        pair(1.08, 2.08, 3.5, OXIDE)
        s.loft([[(back + x, y, z + 5.24) for x, z in cut_rect(0.36, 0.3, 0.12)] for y in (-1.5, 1.5)], lambda _span, side: STEEL if side in (1, 2, 3) else IRON, (IRON, IRON))
        with s.at(0, 0, 5.3):
            s.lathe([(back - 0.72, 0.3, 0.3), (back - 0.5, 0.36, 0.36), (back - 0.3, 0.36, 0.36)], 8, HAZARD, phase=TAU / 16, ends=(STEEL_DARK, None))
        s.tube([(back + 0.3, 0.9, 5.24), (-1.5, 1.0, 5.0), (-1.38, 0.72, 4.2), (-1.5, 0.6, 3.4)], 0.18, 4, BLACK, (False, False))
    else:
        # The shell, its edges cut, with a lid, a spine and a lamp each side.
        rings = [(-0.2, 0.66, 1.5, 0.5), (0.3, 0.9, 1.86, 0.62), (4.7, 0.95, 1.9, 0.66), (5.15, 0.84, 1.72, 0.58), (5.4, 0.56, 1.36, 0.4)]
        s.loft([[(back + x, y, z) for x, y in cut_rect(w, h, cut)] for z, w, h, cut in rings], lambda span, _side: STEEL if span == 0 else SHELL_LIGHT if span == 1 else STEEL_LIGHT)
        rings = [(0.2, 0.7, 0.3), (0.56, 1.06, 0.38), (4.5, 1.1, 0.38), (4.94, 0.8, 0.3)]
        s.loft([[(back - 0.4, -h, z), (back - 0.4, h, z), (back - w, h * 0.7, z), (back - w, -h * 0.7, z)] for z, w, h in rings], STEEL_DARK)
        for y in (-1.0, 1.0):
            # The lamp's frame, and the lamp in it.
            s.loft([[(back + x, y + a, 2.6 + b) for a, b in cut_rect(0.25 + w, 1.7 + w, 0.1)] for x, w in ((-0.64, 0.2), (-0.97, 0.14))], IRON, (False, IRON))
            s.box((back - 1.0, y, 2.6), (0.25, 0.5, 3.4), SCREEN)
        for z in (1.4, 3.6):
            s.box((back - 1.06, 0, z), (0.16, 0.36, 0.5), HAZARD)
        for side in (-1, 1):
            # The hoses of its loop, out at the top and in again lower down.
            s.tube([(back + 0.2, side * 1.1, 5.06), (-1.74, side * 1.3, 5.02), (-1.62, side * 1.36, 4.5), (back + 0.5, side * 1.3, 3.9)], 0.22, 4, BLACK, (False, False))
    s.box((back + 0.95, 0, 2.4), (0.6, 1.9, 2.6), BLACK, taper=(1.0, 0.86))
    return s


def fin(tier):
    if tier == 0:
        return shorty_fin()
    s = Solid(f"diver_fin_{tier}", ["A short fin.", "A long fin with ribs.", "A split fin that glows at its edge."][tier] + " Its origin is at the ankle and it runs along +x, ahead of the foot.")
    key, edge = [(("5", None), "6"), (HAZARD, "r"), (BLACK, SCREEN)][tier]

    # The pocket.
    def ring(x, wide, low, high, cut):
        mid, tall = (low + high) / 2, (high - low) / 2
        return [(x, y, mid + z) for y, z in cut_rect(wide, tall, min(cut, tall * 0.9))]

    shell = edge if tier == 1 else IRON
    s.loft([ring(-0.25, 0.66, -0.74, 0.06, 0.24), ring(0.8, 0.75, -0.75, 0.15, 0.28), ring(2.3, 0.64, -0.66, -0.18, 0.14)], lambda _span, side: shell if side in (1, 2, 3) else shifted(shell, 0, -4))
    if tier == 1:
        # Long: a rail down each side of a web, and two ribs on that.
        def blade(xs, wide, low, high, web):
            half = [(xs[0], wide, low), (xs[0], wide, high), (xs[1], wide - 0.2, high), (xs[2], wide - 0.28, web)]
            return [(xs[3], 0.0, low + 0.02)] + half + [(xs[3], 0.0, web - 0.06)] + [(x, -y, z) for x, y, z in reversed(half)]

        s.loft(
            [blade((1.7,) * 4, 0.58, -0.57, -0.24, -0.38), blade((4.2,) * 4, 0.92, -0.57, -0.24, -0.38), blade((5.9,) * 4, 1.15, -0.57, -0.32, -0.4), blade((6.4, 6.42, 6.46, 6.75), 0.9, -0.56, -0.34, -0.43)],
            lambda _span, side: edge if side in (2, 7) else shifted(key, 0, -6) if side in (0, 9) else key,
            (False, key),
        )
        for side in (-1, 1):
            s.loft([[(x, side * y - 0.11, z), (x, side * y + 0.11, z), (x, side * y, z + up)] for x, y, z, up in ((1.9, 0.2, -0.46, 0.3), (5.2, 0.4, -0.46, 0.2), (5.9, 0.46, -0.46, 0.05))], edge, (False, False))
    else:
        for side in (-1, 1):
            # Each half is thick at its outer edge, where it glows, and curves
            # away from the other.
            rows = [(1.7, 0.06, 0.6), (3.6, 0.09, 0.94), (5.6, 0.2, 1.26), (6.9, 0.3, 1.34), (7.4, 0.46, 0.9)]
            blade = [[(x, side * a, -0.54), (x - 0.06 * k, side * b, -0.57), (x - 0.06 * k, side * b, -0.33), (x, side * a, -0.42)] for k, (x, a, b) in enumerate(rows)]
            s.loft(blade, lambda _span, face: key if face != 1 else IRON, (False, None))
            for k in range(3):
                strip = [(rows[n][0] - 0.06 * n, side * (rows[n][2] + off), z) for n, off, z in ((k, 0.02, -0.29), (k + 1, 0.02, -0.29), (k + 1, -0.18, -0.31), (k, -0.18, -0.31))]
                s.quad(*strip, edge)
    return s


def lamp(tier):
    if tier == 0:
        return shorty_lamp()
    s = Solid(f"diver_lamp_{tier}", ["A small lamp on the shoulder.", "A brighter lamp.", "A pair of lamps in one housing."][tier] + " Its origin is on top of the shoulder.")
    if tier == 1:
        s.box((-0.1, 0, 0.0), (0.86, 0.6, 0.8), IRON, taper=(0.7, 0.8))
        # A long body, and a bell.
        s.lathe(
            [(-0.9, 0.34, 0.34, 0, 0.65), (-0.7, 0.48, 0.48, 0, 0.65), (0.1, 0.5, 0.5, 0, 0.65), (0.46, 0.78, 0.74, 0, 0.65), (0.95, 0.83, 0.74, 0, 0.65), (0.84, 0.6, 0.55, 0, 0.65)],
            8,
            lambda span, _side: IRON if span == 0 else HAZARD if span != 2 else shifted(HAZARD, 0, -5),
            phase=TAU / 16,
            ends=(IRON, LAMP),
        )
    else:
        # The housing, its back edges cut, with a brow over two deep lamps.
        s.loft([[(x, y * k, 0.7 + z * k) for y, z in cut_rect(0.85, 0.55, 0.16)] for x, k in ((-0.75, 0.74), (-0.5, 1.0), (0.66, 1.0))], lambda _span, side: STEEL_DARK if side in (1, 2, 3) else IRON)
        s.box((0.5, 0, 1.2), (0.52, 1.36, 0.14), HAZARD)
        for y in (-0.42, 0.42):
            hole = lambda x, w, h: [(x, y + a, 0.68 + b) for a, b in cut_rect(w, h, 0.12)]
            s.loft([hole(0.6, 0.4, 0.42), hole(0.77, 0.38, 0.4), hole(0.7, 0.31, 0.33)], STEEL, (False, LAMP))
    return s


# What a hand holds: the grip is at the origin, and it points along +x.


def held(s, stations, key, cut=0.3, ends=(None, None), y=0.0):
    """A body along +x, its long edges cut: for each station how far along, half
    its width, its lowest and its highest. Its sides, in order: the right one,
    the edge over it, the top, the edge, the left one, the edge, the bottom, the
    edge."""
    rings = []
    for x, wide, low, high in stations:
        tall = (high - low) / 2
        rings.append([(x, y + a, (low + high) / 2 + b) for a, b in cut_rect(wide, tall, min(cut, wide * 0.75, tall * 0.75))])
    s.loft(rings, key, ends)


def handle(s, lean=0.3, low=-1.3, cap=STEEL_DARK):
    """What the hand closes on: raked, its edges cut, with a wider foot."""
    rings = []
    for z, long, wide in ((low, 0.43, 0.38), (low + 0.28, 0.43, 0.38), (low + 0.28, 0.36, 0.3), (0.4, 0.38, 0.33)):
        x = lean * (z + 1.3) / 1.8
        rings.append([(x + a, b, z) for a, b in cut_rect(long, wide, 0.13)])
    s.loft(rings[:2], cap, (None, None))
    s.loft(rings[2:], BLACK, (False, False))


def round_at(s, z, rings, sides, key, ends=(None, None), y=0.0, flat=True):
    """A round thing along +x whose middle is at the height `z`, a flat of it up
    if `flat`: for each ring how far along and the radius."""
    s.lathe([(x, r, r, y, z) if r else (x, 0, 0, y, z) for x, r in rings], sides, key, phase=TAU / sides / 2 if flat else 0.0, ends=ends)


def plate_on(s, shape, y, out, key):
    """A plate that lies on a side: its shape in (x, z) at `y`, drawn in a little
    as it stands out by `out`."""
    mx, mz = (sum(p[n] for p in shape) / len(shape) for n in (0, 1))
    low = [(x, y, z) for x, z in shape]
    high = [(mx + (x - mx) * 0.9, y + out, mz + (z - mz) * 0.84) for x, z in shape]
    s.loft([low, high], key, (False, None))


def cutter():
    s = Solid("tool_cutter", "The hand cutter: a laser that cuts ore. Its muzzle is at (6.4, 0, 0.6).")
    handle(s)
    held(s, [(-0.7, 0.5, 0.22, 1.38), (-0.45, 0.65, 0.05, 1.55), (3.3, 0.65, 0.05, 1.55), (3.9, 0.48, 0.2, 1.3)], HAZARD, 0.32, (None, False))
    for side in (-1, 1):
        plate_on(s, [(0.9, 0.5), (2.7, 0.5), (3.05, 1.1), (1.2, 1.1)], side * 0.65, side * 0.07, IRON)
    held(s, [(-2.0, 0.36, 0.4, 1.2), (-1.72, 0.5, 0.25, 1.35), (-0.55, 0.5, 0.25, 1.35)], IRON, 0.2, (STEEL_DARK, False))
    # The barrel: a collar, a neck, and a bell with the lens in it.
    round_at(s, 0.7, [(3.7, 0.62), (4.25, 0.62), (4.35, 0.46), (5.4, 0.42), (5.95, 0.7), (6.2, 0.7), (6.16, 0.59)], 8, lambda span, _side: [IRON, IRON, STEEL, STEEL, STEEL_LIGHT, STEEL_DARK][span], (False, LAMP))
    # The cell of light on top.
    held(s, [(0.4, 0.14, 1.5, 1.72), (0.72, 0.25, 1.5, 1.95), (2.5, 0.25, 1.5, 1.95), (2.8, 0.14, 1.5, 1.72)], "6", 0.12)
    return s


def knife():
    s = Solid("tool_knife", "A dive knife.")

    def six(x, wide, high):
        return [(x, wide, 0), (x, wide * 0.55, high), (x, -wide * 0.55, high), (x, -wide, 0), (x, -wide * 0.55, -high), (x, wide * 0.55, -high)]

    # A pommel, a grip with a waist, and the guard.
    s.loft([six(-1.0, 0.2, 0.28), six(-0.84, 0.28, 0.38), six(-0.62, 0.28, 0.38)], STEEL_DARK)
    s.loft([six(-0.62, 0.22, 0.28), six(0.0, 0.27, 0.35), six(0.98, 0.22, 0.28)], BLACK, (False, False))
    s.loft([six(0.95, 0.3, 0.55), six(1.1, 0.4, 0.65), six(1.25, 0.3, 0.55)], STEEL)
    # The blade: a back with a hook for a line, and an edge ground on both sides.
    side = [(1.2, 0.4, -0.06, -0.45, 0.1), (1.75, 0.4, -0.06, -0.45, 0.1), (1.92, 0.24, -0.06, -0.44, 0.1), (2.1, 0.4, -0.06, -0.44, 0.1), (3.45, 0.38, -0.04, -0.4, 0.09), (4.0, 0.36, 0.14, -0.06, 0.05)]
    rings = []
    for x, back, mid, edge, half in side:
        rings.append([(x, half, back), (x, half, mid), (x, 0, edge), (x, -half, mid), (x, -half, back)])
    rings.append([(4.4, 0, 0.35)])
    s.loft(rings, lambda _span, k: ("O", (0, 9)) if k in (1, 2) else STEEL_LIGHT, (False, None))
    return s


def scanner():
    s = Solid("tool_scanner", "A hand scanner with a screen and a dish.")
    handle(s, 0.0, -1.25)
    held(s, [(-0.8, 0.74, 0.54, 1.26), (-0.64, 0.9, 0.4, 1.4), (1.7, 0.9, 0.4, 1.4), (2.0, 0.6, 0.55, 1.2)], CREAM, 0.22, (STEEL, None))
    # The screen in its frame.
    frame = [[(x, y, z) for x, y in ((0.3 - a, -b), (0.3 + a, -b), (0.3 + a, b), (0.3 - a, b))] for a, b, z in ((0.94, 0.76, 1.3), (0.94, 0.76, 1.44), (0.9, 0.72, 1.5), (0.82, 0.63, 1.5), (0.82, 0.63, 1.45))]
    s.loft(frame, IRON, (False, SCREEN))
    for side in (-1, 1):
        plate_on(s, [(-0.2, 0.68), (1.3, 0.68), (1.5, 1.08), (-0.2, 1.08)], side * 0.9, side * 0.06, HAZARD)
    # The dish, hollow, and the horn in it.
    round_at(s, 0.9, [(1.9, 0.42), (2.14, 0.42), (2.5, 1.2), (2.6, 1.2), (2.56, 1.02), (2.3, 0.36)], 10, lambda span, _side: [IRON, TEAL_LIGHT, TEAL_LIGHT, "7", GLASS][span], (False, GLASS), flat=False)
    round_at(s, 0.9, [(2.28, 0.18), (2.6, 0)], 5, STEEL_LIGHT, (False, None))
    return s


TEAL_LIGHT = "6"


def welder():
    s = Solid("tool_welder", "The mender: a torch that puts a hull right. Its tip is at (5.2, 0, 0.9).")
    handle(s, 0.0, -1.25)
    held(s, [(-0.95, 0.4, 0.4, 1.2), (-0.7, 0.56, 0.23, 1.37), (1.5, 0.56, 0.23, 1.37), (1.95, 0.4, 0.4, 1.2)], ORANGE, 0.26, (STEEL, None))
    # The band round it, and the knob that sets the flame.
    held(s, [(0.15, 0.61, 0.17, 1.43), (0.6, 0.61, 0.17, 1.43)], IRON, 0.28)
    s.lathe([(1.35, 0.3, 0.3, 1.1, 0), (1.62, 0.24, 0.24, 1.1, 0)], 6, HAZARD, axis="z", ends=(False, None))
    # The pipe, its nut, and the nozzle with the flame at it.
    round_at(s, 0.8, [(1.85, 0.44), (2.22, 0.44)], 6, STEEL_DARK, (False, STEEL_DARK))
    s.tube([(2.0, 0, 0.8), (2.95, 0, 1.13), (3.75, 0, 1.28), (4.7, 0, 1.08)], [0.28, 0.27, 0.25, 0.2], 6, STEEL, (False, False))
    s.tube([(4.55, 0, 1.13), (5.1, 0, 0.94)], [0.3, 0.17], 6, STEEL_LIGHT, (None, STEEL_DARK))
    ring = [(5.2 + 0.35 * c, 0.35 * n, 0.9) for c, n in ((math.cos(TAU * k / 6), math.sin(TAU * k / 6)) for k in range(6))]
    s.loft([[(5.2, 0, 0.55)], ring, [(5.2, 0, 1.25)]], LAMP)
    return s


def torch():
    s = Solid("tool_torch", "A hand lamp.")
    # A cap, a barrel with a ring where the thumb lies, and the bell.
    rings = [(-1.8, 0.34), (-1.62, 0.46), (-1.25, 0.46), (-1.2, 0.39), (1.0, 0.43), (1.45, 0.64), (1.95, 0.9), (2.5, 0.95), (2.8, 0.95), (2.74, 0.79)]
    s.lathe([(x, r, r * 0.92) for x, r in rings], 10, lambda span, _side: [IRON, IRON, IRON, BLACK, HAZARD, HAZARD, HAZARD, IRON, IRON][span], ends=(STEEL_DARK, LAMP))
    # Its switch.
    s.box((0.1, 0, 0.42), (0.7, 0.3, 0.16), HAZARD, taper=(0.7, 0.8))
    return s


def builder():
    s = Solid("tool_builder", "The builder, which sets base parts: a frame round a lit coil.")
    handle(s, 0.0, -1.25)
    held(s, [(-1.0, 0.55, 0.38, 1.22), (-0.75, 0.75, 0.2, 1.4), (1.2, 0.75, 0.2, 1.4), (1.6, 0.5, 0.4, 1.2)], STEEL_LIGHT, 0.3, (IRON, IRON))
    # Two jaws that taper to their tips, their outer edges cut.
    for side in (-1, 1):
        rings = []
        for x, low, high in ((1.1, 0.4, 1.4), (3.6, 0.24, 0.96), (4.4, 0.3, 0.72)):
            a, b, e = side * 0.65, side * 1.05, 0.12
            rings.append([(x, a, low), (x, b - side * e, low), (x, b, low + e), (x, b, high - e), (x, b - side * e, high), (x, a, high)])
        s.loft(rings, lambda span, k: HAZARD, (None, IRON))
        s.box((1.75, side * 0.99, 0.88), (0.5, 0.18, 0.44), IRON)
    # The coil: three windings on a lit core.
    round_at(s, 0.8, [(1.7, 0), (2.25, 0.46), (3.5, 0.46), (4.1, 0)], 6, LAMP, flat=False)
    for x in (2.45, 3.1):
        round_at(s, 0.8, [(x - 0.09, 0.56), (x + 0.09, 0.56)], 6, STEEL_DARK, flat=False)
    s.box((0.1, 0, 1.4), (0.9, 0.6, 0.1), "6", taper=(0.85, 0.8))
    return s


def tablet():
    s = Solid("tool_tablet", "A tablet, held by its edge at +y: its lit side is to +x.")
    # Its corners cut, and its back narrower.
    with s.at(0, -0.9, 0.9):
        s.loft([[(x, y, z) for y, z in cut_rect(1.8 * k, 1.25 * k, 0.28)] for x, k in ((-0.3, 0.9), (-0.16, 1.0), (0.04, 1.0), (0.1, 0.96))], IRON, (STEEL_DARK, None))
        s.box((-0.3, -0.35, 0), (0.14, 1.5, 0.3), STEEL_DARK)
    with s.at(0, -1.0, 0.9):
        lip = [[(x, y, z) for y, z in cut_rect(a, b, 0.14)] for x, a, b in ((0.09, 1.42, 1.02), (0.17, 1.42, 1.02), (0.15, 1.33, 0.93))]
        s.loft(lip, STEEL_DARK, (False, SCREEN))
    # The edge the hand has, with a rib for each finger.
    with s.at(-0.1, 0.7, 0.9):
        s.loft([[(x, y, z) for x, y in cut_rect(0.3 * k, 0.25 * k, 0.1)] for z, k in ((-1.35, 0.8), (-1.2, 1.0), (1.2, 1.0), (1.35, 0.8))], HAZARD)
    return s


def speargun():
    s = Solid("tool_speargun", "A dart gun for what bites. Its muzzle is at (7.6, 0, 0.8).")
    handle(s)
    # The stock, its butt, and a butt pad.
    held(s, [(-1.0, 0.35, 0.3, 1.1), (4.6, 0.35, 0.3, 1.1), (5.3, 0.24, 0.45, 1.1)], IRON, 0.14, (False, None))
    held(s, [(-2.6, 0.32, -0.2, 0.98), (-2.35, 0.4, -0.3, 1.1), (-1.3, 0.4, 0.0, 1.1), (-0.8, 0.3, 0.3, 1.04)], HAZARD, 0.16, (BLACK, None))
    # The bow: two limbs that bend back, with the line to the dart's tail.
    for side in (-1, 1):
        limb = []
        for x, y, half in ((4.85, 0.2, 0.2), (4.72, 1.1, 0.16), (4.2, 1.96, 0.09)):
            limb.append([(x, side * y, 0.8 + half), (x + 0.16, side * y, 0.8), (x, side * y, 0.8 - half), (x - 0.3, side * y, 0.8)])
        s.loft(limb, STEEL, (False, None))
        s.tube([(4.15, side * 1.9, 0.84), (1.3, side * 0.1, 1.22)], 0.05, 3, CREAM, (None, False))
    # The rail it slides in, a bridge at each end.
    for x in (1.1, 4.5):
        s.box((x, 0, 1.16), (0.5, 0.5, 0.36), STEEL_DARK, taper=(0.7, 0.9))
    round_at(s, 1.3, [(1.0, 0.18), (7.3, 0.18)], 5, STEEL_LIGHT, (None, False))
    round_at(s, 1.3, [(6.75, 0.2), (7.0, 0.5), (8.4, 0)], 6, RED)
    return s


def bolt_gun():
    s = Solid("tool_bolt_gun", "The bolt gun: short, a drum of bolts under it. Its muzzle is at (6.6, 0, 0.9).")
    handle(s)
    held(s, [(-1.1, 0.5, 0.28, 1.32), (-0.85, 0.65, 0.1, 1.5), (3.0, 0.65, 0.1, 1.5), (3.5, 0.5, 0.28, 1.42)], HAZARD, 0.32, (False, None))
    held(s, [(-1.8, 0.36, 0.52, 1.28), (-1.6, 0.5, 0.4, 1.4), (-0.95, 0.5, 0.4, 1.4)], IRON, 0.2, (BLACK, False))
    # The barrel, its sleeve, and a bore.
    round_at(s, 0.9, [(3.3, 0.56), (4.7, 0.56), (4.75, 0.43), (6.1, 0.43), (6.1, 0.5), (6.6, 0.5), (6.54, 0.3)], 8, lambda span, _side: [IRON, IRON, STEEL_DARK, IRON, IRON, STEEL][span], (False, BLACK))
    # The drum, and the heads of the bolts in its face.
    round_at(s, -0.55, [(1.4, 0.72), (1.56, 0.95), (2.84, 0.95), (3.0, 0.78)], 10, lambda span, _side: STEEL if span == 1 else STEEL_DARK, (STEEL_LIGHT, STEEL_LIGHT), flat=False)
    for k in range(5):
        angle = TAU * (k + 0.25) / 5
        with s.at(0, math.cos(angle) * 0.47, -0.55 + math.sin(angle) * 0.47):
            s.loft([[(x, c * r, n * r) for c, n in ((1, 0), (0, 1), (-1, 0), (0, -1))] for x, r in ((2.98, 0.17), (3.08, 0.13))], STEEL_DARK, (False, IRON))
    # The sight.
    held(s, [(-0.4, 0.2, 1.45, 1.9), (2.0, 0.2, 1.45, 1.9)], IRON, 0.1)
    return s


def shock_lance():
    s = Solid("tool_shock_lance", "The shock lance: a long pole, two prongs and the arc's coil between. Its tip is at (12.4, 0, 0).")
    round_at(s, 0, [(-4.0, 0.3), (-3.85, 0.42), (-3.4, 0.42), (-3.3, 0.33), (7.0, 0.3)], 6, lambda span, _side: BLACK if span < 3 else IRON, (BLACK, False), flat=False)
    # A collar before the hand alone: one behind it would stand out of the wrist.
    round_at(s, 0, [(2.4, 0.5), (4.0, 0.5)], 8, HAZARD)
    # The head: a flare, the lit ring with a lip each side, and its nose.
    round_at(s, 0, [(6.3, 0.42), (7.1, 0.94), (7.3, 0.94), (7.3, 0.86), (8.1, 0.86), (8.1, 0.94), (8.25, 0.94), (8.8, 0.42)], 8, lambda span, _side: SCREEN if span == 3 else (STEEL_LIGHT if span in (1, 5) else STEEL), (STEEL, STEEL_DARK))
    for side in (-1, 1):
        s.tube([(8.0, side * 0.8, 0), (9.0, side * 1.2, 0), (10.6, side * 1.24, 0), (12.4, side * 0.5, 0)], [0.26, 0.24, 0.2, 0], 4, STEEL_LIGHT, (False, None))
    # The arc: a lit core in two windings.
    round_at(s, 0, [(9.0, 0), (9.6, 0.45), (10.4, 0.45), (11.0, 0)], 6, LAMP, flat=False)
    return s


def rail_spear():
    s = Solid("tool_rail_spear", "The rail spear: two rails, coils along them and the spear between. Its tip is at (13.0, 0, 1.0).")
    handle(s)
    held(s, [(-3.4, 0.58, 0.0, 1.55), (-3.1, 0.75, -0.1, 1.7), (-0.3, 0.75, -0.1, 1.7), (0.2, 0.58, 0.1, 1.5)], CREAM, 0.36, (False, IRON))
    # The butt: a pad that hooks under the arm.
    held(s, [(-3.95, 0.45, -0.28, 1.5), (-3.75, 0.6, -0.4, 1.6), (-3.3, 0.6, -0.2, 1.6)], IRON, 0.2, (BLACK, None))
    for side in (-1, 1):
        plate_on(s, [(-2.7, 0.45), (-1.0, 0.45), (-0.7, 1.15), (-2.7, 1.15)], side * 0.75, side * 0.07, ORANGE)
        # A rail, its outer edges cut, its end drawn in.
        rings = []
        for x, low, high, out in ((-0.1, 0.65, 1.35, 0.95), (10.0, 0.65, 1.35, 0.95), (10.5, 0.78, 1.22, 0.82)):
            a, b, e = side * 0.55, side * out, 0.12
            rings.append([(x, a, low), (x, b - side * e, low), (x, b, low + e), (x, b, high - e), (x, b - side * e, high), (x, a, high)])
        s.loft(rings, IRON, (None, STEEL_LIGHT))
    # The coils, each with its lamp.
    for x in (2.0, 5.0, 8.0):
        held(s, [(x - 0.45, 1.15, 0.15, 1.85), (x + 0.45, 1.15, 0.15, 1.85)], ORANGE, 0.34)
        s.box((x, 0, 1.95), (0.5, 1.2, 0.3), LAMP, taper=(0.7, 0.86))
    round_at(s, 1.0, [(0.6, 0.2), (11.2, 0.2)], 5, STEEL_LIGHT, (False, False))
    round_at(s, 1.0, [(11.1, 0.22), (11.4, 0.5), (13.0, 0)], 6, STEEL_LIGHT, (STEEL, None))
    return s


def flare():
    s = Solid("tool_flare", "A flare, lit: its flame is at (3.6, 0, 0).")
    # A cap, the stick with its paper band, and the collar the flame comes out of.
    round_at(s, 0, [(-1.7, 0.2), (-1.6, 0.3), (-1.2, 0.3), (-1.2, 0.44), (1.6, 0.44)], 8, lambda span, _side: RED if span == 3 else IRON, (STEEL_DARK, False), flat=False)
    round_at(s, 0, [(1.5, 0.52), (1.64, 0.6), (2.4, 0.6)], 8, IRON, flat=False)
    # The flame: a ring of the hottest round a longer one, side on side.
    round_at(s, 0, [(2.2, 0.42), (2.75, 0.5)], 8, HAZARD, (False, False), flat=False)
    round_at(s, 0, [(2.6, 0.4), (3.15, 0.9), (3.5, 0.66)], 8, CREAM, (False, False), flat=False)
    round_at(s, 0, [(3.48, 0.67), (4.1, 0.42), (4.9, 0)], 8, HAZARD, (False, None), flat=False)
    return s


def brimstone():
    s = Solid("tool_brimstone", "The brimstone gun: a fat barrel, a glass drum of sulfur over it. Its muzzle is at (9.6, 0, 0.9).")
    handle(s)
    held(s, [(-1.7, 0.58, 0.12, 1.48), (-1.4, 0.75, -0.05, 1.65), (2.9, 0.75, -0.05, 1.65), (3.3, 0.62, 0.1, 1.55)], RUST, 0.36, (False, None))
    held(s, [(-3.5, 0.45, -0.3, 1.25), (-1.6, 0.45, 0.0, 1.3)], IRON, 0.2, (BLACK, False))
    # The barrel, two bands on it, and the bell with a bore in it.
    round_at(s, 0.9, [(3.1, 0.9), (7.5, 0.8), (7.95, 1.15), (9.6, 1.25), (9.56, 1.0), (8.8, 0.8)], 10, lambda span, _side: [IRON, HAZARD, IRON, STEEL_DARK, BLACK][span], (None, BLACK), flat=False)
    for x in (4.4, 6.0):
        round_at(s, 0.9, [(x - 0.3, 1.1), (x + 0.3, 1.1)], 10, STEEL, flat=False)
    # The drum: sulfur behind a band of steel, a cap at each end.
    round_at(s, 2.3, [(-0.8, 0.7), (-0.45, 0.95), (2.05, 0.95), (2.4, 0.7)], 10, lambda span, _side: "s" if span == 1 else STEEL_LIGHT, (STEEL_LIGHT, STEEL_LIGHT), flat=False)
    round_at(s, 2.3, [(0.5, 1.05), (1.1, 1.05)], 10, IRON, flat=False)
    # The pipe from the drum down to the barrel.
    s.tube([(2.3, 0, 2.35), (3.3, 0, 2.3), (3.7, 0, 1.6)], 0.24, 4, STEEL_DARK, (False, False))
    return s


def noise():
    s = Solid("tool_noise", "A noise maker: a tin drum on a clapper, thrown to call what hunts.")
    s.lathe([(-1.6, 1.5, 1.5), (-1.3, 1.9, 1.9), (-1.0, 1.9, 1.9), (-0.9, 1.78, 1.78), (0.9, 1.78, 1.78), (1.0, 1.9, 1.9), (1.3, 1.9, 1.9), (1.6, 1.5, 1.5)], 10, lambda span, side: HAZARD if span != 3 else (ORANGE if side % 2 else IRON), axis="z", ends=(STEEL, STEEL_LIGHT))
    s.lathe([(1.55, 0.5, 0.5), (2.02, 0.5, 0.5), (2.2, 0.34, 0.34)], 6, IRON, axis="z", ends=(None, STEEL_LIGHT))
    for side in (-1, 1):
        s.tube([(side * 1.7, 0, 0.5), (side * 2.4, 0, 0.64), (side * 2.9, 0, 0.9)], 0.2, 4, STEEL_LIGHT, (False, False))
        s.ball((side * 3.1, 0, 0.9), (0.55, 0.55, 0.55), STEEL_LIGHT, sides=6, levels=2)
    return s


def tnt():
    s = Solid("tool_tnt", "TNT: a bundle of red sticks in two bands, with a clock on it.")
    for y, z in ((0, 0), (-1.05, 0), (1.05, 0), (-0.55, -0.95), (0.55, -0.95), (-0.55, 0.95), (0.55, 0.95)):
        inner = y == 0
        rings = [(-2.6, 0.42), (-2.45, 0.55), (2.45, 0.55), (2.6, 0.42)]
        round_at(s, z, rings[:1] + rings[-1:] if inner else rings, 6, RED, (CREAM, CREAM), y=y, flat=False)
    # The bands lie round the bundle.
    around = [(1.68, 0), (0.98, 1.54), (-0.98, 1.54), (-1.68, 0), (-0.98, -1.54), (0.98, -1.54)]
    for x in (-1.5, 1.5):
        s.loft([[(x - 0.25, y, z) for y, z in around], [(x + 0.25, y, z) for y, z in around]], BLACK, (None, None))
    # The clock: a case, its face, a hand, and the two wires.
    with s.at(0, 0, 1.4):
        s.loft([[(x, y, z) for x, y in cut_rect(a, b, 0.25)] for a, b, z in ((0.95, 0.85, 0), (0.95, 0.85, 0.56), (0.82, 0.72, 0.7))], IRON, (False, HAZARD))
        s.box((-0.1, 0.1, 0.74), (0.7, 0.16, 0.1), BLACK)
        s.box((0.2, -0.1, 0.74), (0.16, 0.5, 0.1), BLACK)
    s.tube([(0.7, 0.5, 2.0), (1.4, 0.8, 2.2), (2.35, 0.78, 1.95), (2.7, 0.62, 1.4), (2.5, 0.55, 0.95)], 0.13, 4, STEEL_LIGHT, (False, False))
    s.tube([(0.7, -0.5, 2.0), (1.5, -0.8, 2.2), (2.65, -0.7, 1.6), (2.5, -0.55, 0.95)], 0.12, 3, HAZARD, (False, False))
    return s


def dart():
    s = Solid("dart", "The dart gun's dart.")
    round_at(s, 0, [(-3, 0.16), (2, 0.16)], 4, STEEL_LIGHT, (None, False), flat=False)
    round_at(s, 0, [(1.7, 0.2), (1.95, 0.5), (3.4, 0)], 6, RED, flat=False)
    s.fan([(-1.5, 0, 0), (-2.4, 0.66, 0), (-3.2, 0.8, 0), (-2.9, 0, 0), (-3.2, -0.8, 0), (-2.4, -0.66, 0)], HAZARD)
    s.fan([(-1.5, 0, 0), (-2.4, 0, 0.66), (-3.2, 0, 0.8), (-2.9, 0, 0), (-3.2, 0, -0.8), (-2.4, 0, -0.66)], HAZARD)
    return s


def scooter():
    s = Solid("tool_scooter", "A scooter that tows a diver: two grips, a ducted screw. The hands hold it at (0, 1.9, 0) and (0, -1.9, 0).")
    # The lamp in the nose, a shell of two colors with a step between, and the
    # motor's tail.
    round_at(s, 0, [(5.6, 0), (5.25, 0.68), (4.7, 1.05), (4.4, 1.2), (1.7, 1.77), (1.5, 1.66), (-1.2, 1.45), (-2.6, 0.75)], 10, lambda span, _side: ["7", "7", IRON, HAZARD, IRON, IRON, IRON][span], flat=False)
    # The duct, and the three struts that hold it.
    rings = []
    for k in range(12):
        c, n = math.cos(TAU * k / 12), math.sin(TAU * k / 12)
        rings.append([(x, r * c, r * n) for x, r in ((-2.05, 1.85), (-1.98, 2.2), (-2.5, 2.35), (-2.78, 2.0))])
    s.loft(rings + rings[:1], HAZARD, (False, False))
    for k in range(3):
        with s.at(rx=120 * k + 90):
            s.loft([[(-1.5, 0, 1.1), (-1.9, 0.12, 1.1), (-2.3, 0, 1.0), (-1.9, -0.12, 1.1)], [(-2.05, 0, 2.0), (-2.25, 0.08, 2.0), (-2.5, 0, 2.0), (-2.25, -0.08, 2.0)]], IRON, (False, False))
    for side in (-1, 1):
        s.tube([(0.95, side * 1.3, 0), (0.45, side * 2.1, 0), (0.0, side * 2.6, 0), (-0.8, side * 2.6, 0)], [0.34, 0.3, 0.3, 0.3], 5, BLACK, (False, None))
    # The screw, each blade in two that twist, on a hub.
    round_at(s, 0, [(-2.5, 0.5), (-2.9, 0)], 5, STEEL_DARK, (False, None))
    for k in range(3):
        with s.at(-2.4, 0, 0, rx=120 * k):
            s.quad((0.25, -0.15, 0.3), (-0.25, 0.15, 0.3), (-0.34, 0.42, 1.0), (0.3, -0.38, 1.0), STEEL_LIGHT)
            s.quad((0.3, -0.38, 1.0), (-0.34, 0.42, 1.0), (-0.2, 0.62, 1.7), (0.16, -0.4, 1.75), STEEL_LIGHT)
    return s


# What a suit bay fits to a suit: `src/supply/rig.rs`. `rigged` in `src/figure.rs`
# has the place of each.


def rig_headlamp():
    s = Solid("rig_headlamp", "A headlamp on its strap. Its origin is at the neck; it goes with the head.")
    s.lathe([(2.35, 1.4, 1.32), (2.85, 1.28, 1.22)], 10, BLACK, axis="z", phase=TAU / 20, ends=(None, BLACK))
    s.loft([[(x, y * k, 2.95 + z * k) for y, z in cut_rect(0.65, 0.45, 0.16)] for x, k in ((1.0, 1.0), (1.5, 1.0), (1.66, 0.84))], lambda _span, side: STEEL_DARK if side in (1, 2, 3) else IRON, (IRON, None))
    s.lathe([(1.5, 0.38, 0.38, 0, 3.0), (1.74, 0.74, 0.74, 0, 3.0), (2.1, 0.8, 0.8, 0, 3.0), (2.0, 0.58, 0.58, 0, 3.0)], 10, HAZARD, phase=TAU / 20, ends=(False, LAMP))
    # The battery behind.
    s.loft([[(x, y * k, 2.6 + z * k) for y, z in cut_rect(0.55, 0.4, 0.14)] for x, k in ((-1.1, 1.0), (-1.48, 1.0), (-1.6, 0.82))], lambda _span, side: STEEL if side in (1, 2, 3) else IRON, (IRON, None))
    return s


def rig_echo():
    s = Solid("rig_echo", "An echo mask: a dish over each ear and a fin that calls. Its origin is at the neck; it goes with the head.")
    for side in (-1, 1):
        with s.at(0, side * 1.45, 1.8):
            # A dish with a deep face, and the horn in its middle.
            s.lathe([(0, 0.4, 0.4), (side * 0.3, 0.86, 0.86), (side * 0.62, 1.2, 1.2), (side * 0.75, 1.16, 1.16), (side * 0.56, 0.82, 0.82)], 10, lambda span, _side: IRON if span == 0 else TEAL_LIGHT if span != 2 else STEEL_LIGHT, axis="y", phase=TAU / 20, ends=(None, SCREEN))
            s.lathe([(side * 0.5, 0.3, 0.3), (side * 0.74, 0.16, 0.16)], 6, IRON, axis="y", ends=(False, STEEL_LIGHT))
    # The fin, thin at its edges, with a rib down it.
    fin = [(-1.3, 2.9), (0.6, 3.16), (0.34, 3.72), (-0.3, 4.5), (-1.08, 4.58), (-1.5, 4.24)]
    mid = (sum(x for x, _ in fin) / 6, sum(z for _, z in fin) / 6)
    small = [(mid[0] + (x - mid[0]) * 0.66, mid[1] + (z - mid[1]) * 0.66) for x, z in fin]
    s.loft([[(x, y, z) for x, z in shape] for y, shape in ((-0.16, small), (0.0, fin), (0.16, small))], lambda _span, side: ("5", (0, -5)) if side in (0, 5) else "5")
    s.loft([[(x, y, 3.15 + z) for y, z in cut_rect(w, 0.2, 0.08)] for x, w in ((-1.35, 0.18), (-0.9, 0.25), (0.2, 0.25), (0.65, 0.16))], IRON)
    s.gem((-0.9, 0, 4.5), (0.35, 0.3, 0.3), LAMP)
    return s


def rig_gun():
    s = Solid("rig_gun", "The foot of a shoulder gun, on top of the right shoulder; its head turns on it, 1.5 over its origin.")
    s.loft([[(-0.2 + x * k, y * k, z) for x, y in cut_rect(0.85, 0.65, 0.22)] for z, k in ((-0.05, 1.0), (0.22, 1.0), (0.45, 0.78))], lambda span, _side: STEEL_DARK if span else IRON)
    s.lathe([(0.3, 0.58, 0.58), (0.56, 0.58, 0.58), (0.64, 0.42, 0.42), (1.1, 0.42, 0.42)], 8, lambda span, _side: STEEL_LIGHT if span == 1 else STEEL, axis="z", phase=TAU / 16, ends=(False, STEEL_LIGHT))
    # Its feed, in a ribbed hose.
    s.tube([(-0.8, 0, 0.3), (-1.4, -0.16, 0.2), (-1.8, -0.5, -0.4), (-1.9, -0.8, -1.4)], 0.17, 5, BLACK)
    return s


def rig_gun_head():
    s = Solid("rig_gun_head", "The head of a shoulder gun: it points along +x and turns on its origin. Its muzzle is at (3.1, 0, 0.1).")
    s.loft([[(x, y * k, 0.1 + z * k) for y, z in cut_rect(0.6, 0.55, 0.22)] for x, k in ((-1.25, 0.74), (-1.0, 1.0), (0.78, 1.0), (1.05, 0.7))], lambda span, _side: HAZARD if span == 1 else shifted(HAZARD, 0, -5))
    # The rail on its back, and the sight at the end of that.
    s.box((-0.3, 0, 0.74), (1.36, 0.5, 0.3), IRON, taper=(0.9, 0.7))
    s.box((0.9, 0, 0.66), (0.32, 0.34, 0.42), RED, taper=(0.7, 0.8))
    for side in (-1, 1):
        # The trunnions it tips on.
        with s.at(0, 0, 0):
            s.lathe([(side * 0.4, 0.42, 0.42, -0.1, 0), (side * 0.76, 0.42, 0.42, -0.1, 0), (side * 0.82, 0.3, 0.3, -0.1, 0)], 8, lambda span, _side: STEEL if span == 0 else STEEL_LIGHT, axis="y", phase=TAU / 16, ends=(False, STEEL_DARK))
    s.lathe([(0.9, 0.38, 0.38, 0, 0.1), (1.5, 0.34, 0.34, 0, 0.1), (1.56, 0.25, 0.25, 0, 0.1), (2.46, 0.24, 0.24, 0, 0.1), (2.52, 0.4, 0.4, 0, 0.1), (3.02, 0.4, 0.4, 0, 0.1), (3.1, 0.3, 0.3, 0, 0.1), (2.9, 0.2, 0.2, 0, 0.1)], 8, lambda span, _side: STEEL if span in (0, 4) else BLACK if span == 6 else STEEL_DARK, phase=TAU / 16, ends=(False, BLACK))
    return s


def rig_coil():
    s = Solid("rig_coil", "A jolt coil, on top of the right shoulder: three rings about a rod.")
    s.loft([[(-0.2 + x * k, y * k, z) for x, y in cut_rect(0.85, 0.7, 0.24)] for z, k in ((-0.05, 1.0), (0.22, 1.0), (0.45, 0.78))], lambda span, _side: STEEL_DARK if span else IRON)
    s.tube([(-0.1, 0, 0.3), (-0.1, 0, 2.6)], 0.24, 8, STEEL_LIGHT, (False, None), phase=TAU / 16)
    for z, r in ((0.8, 1.01), (1.45, 0.86), (2.1, 0.68)):
        # Each ring is round, and its middle dips to the rod.
        limb(s, [(z - 0.08, 0.2, 0.2, -0.1, 0), (z - 0.16, r - 0.14, r - 0.14, -0.1, 0), (z, r, r, -0.1, 0), (z + 0.16, r - 0.14, r - 0.14, -0.1, 0), (z + 0.08, 0.2, 0.2, -0.1, 0)], lambda span, _side: RUST_LIGHT if span in (0, 3) else ORANGE, ends=(False, False), sides=10)
    s.gem((-0.1, 0, 2.85), (0.42, 0.42, 0.5), LAMP)
    return s


def rig_booster():
    s = Solid("rig_booster", "A booster: two nozzles low on the back, under the tank. Its origin is at the hips.")
    s.soft_box((-2.0, 0, 0.0), (1.1, 3.3, 1.5), IRON, cut=0.3, axis="y")
    s.loft([[(x, y * k, 0.2 + z * k) for y, z in cut_rect(0.55, 0.4, 0.14)] for x, k in ((-2.4, 1.0), (-2.6, 1.0), (-2.68, 0.8))], HAZARD, (False, None))
    for y in (-1.25, 1.25):
        # A rounded tank, a narrow throat, and a bell that is hollow.
        rings = [(0.9, 0.3), (0.72, 0.58), (0.4, 0.76), (-0.62, 0.76), (-1.04, 0.44), (-1.3, 0.5), (-1.9, 0.82), (-1.7, 0.62)]
        s.lathe(
            [(z, r, r, -2.3, y) for z, r in rings],
            10,
            lambda span, _side: ORANGE if span < 3 else STEEL_LIGHT if span in (3, 6) else STEEL if span < 6 else BLACK,
            axis="z",
            phase=TAU / 20,
            ends=(STEEL, BLACK),
        )
    return s


def rig_booster_fire():
    s = Solid("rig_booster_fire", "What a booster gives off while it pushes, from its two nozzles. Its origin is the booster's.")
    for y in (-1.25, 1.25):
        s.lathe([(-1.8, 0.48, 0.48, -2.3, y), (-2.6, 0.78, 0.66, -2.3, y), (-3.9, 0.46, 0.42, -2.3, y), (-5.4, 0.1, 0.1, -2.3, y)], 8, lambda span, _side: LAMP if span == 0 else SCREEN, axis="z", phase=TAU / 16)
    return s


def rig_lung():
    s = Solid("rig_lung", "A spare lung: a round flask low on the back, on the left. Its origin is at the hips.")
    s.ball((-2.1, -1.7, 0.2), (0.98, 1.0, 1.35), lambda span, _side: CREAM if span in (1, 2) else ORANGE, sides=10, levels=5, phase=TAU / 20)
    # The band that holds it, its neck, and the hose to the chest.
    limb(s, [(0.03, 1.05, 1.06, -2.1, -1.7), (0.37, 1.05, 1.06, -2.1, -1.7)], BLACK, sides=10)
    limb(s, [(1.36, 0.36, 0.36, -2.1, -1.7), (1.7, 0.36, 0.36, -2.1, -1.7), (2.0, 0.26, 0.26, -2.1, -1.7)], lambda span, _side: STEEL_LIGHT if span else STEEL, ends=(False, STEEL))
    s.tube([(-2.1, -1.7, 1.8), (-1.86, -1.94, 2.5), (-1.3, -2.1, 3.2), (-0.4, -1.9, 3.9), (0.7, -1.1, 4.6)], 0.17, 5, BLACK, (False, None))
    s.box((-1.4, -1.5, 0.2), (0.8, 1.0, 1.2), BLACK)
    return s


def rig_magnet():
    s = Solid("rig_magnet", "A magnet: a red horseshoe on the right hip, its poles ahead. Its origin is on the belt.")
    s.soft_box((0, 0.1, 0), (0.9, 0.5, 1.2), IRON, cut=0.16, axis="y")
    # The shoe, bent in an even round, its edges cut: each ring across it.
    path = [(0.52, 0.7), (-0.2, 0.7), (-0.68, 0.5), (-0.94, 0.0), (-0.68, -0.5), (-0.2, -0.7), (0.52, -0.7)]
    rings = []
    for k, (x, z) in enumerate(path):
        a, b = path[max(k - 1, 0)], path[min(k + 1, len(path) - 1)]
        dx, dz = b[0] - a[0], b[1] - a[1]
        long = math.hypot(dx, dz)
        nx, nz = -dz / long, dx / long
        half = 0.3 if k in (0, 1, 5, 6) else 0.35
        rings.append([(x + nx * u, 0.75 + y, z + nz * u) for u, y in cut_rect(half, 0.35, 0.12)])
    s.loft(rings, RED, (False, False))
    for z in (-0.7, 0.7):
        s.loft([[(x, 0.75 + y * k, z + u * k) for u, y in cut_rect(0.3, 0.35, 0.12)] for x, k in ((0.52, 1.0), (1.3, 1.0), (1.4, 0.84))], STEEL_LIGHT, (False, None))
    return s


def rig_muffler():
    s = Solid("rig_muffler", "A muffler: a ribbed can on the left hip. Its origin is on the belt.")
    s.soft_box((0, -0.1, 0), (0.9, 0.5, 1.0), IRON, cut=0.16, axis="y")
    # A can with a lit gap in its middle and two ribs each side of that.
    half = [(1.4, 0.44), (1.24, 0.75), (0.94, 0.78), (0.84, 0.64), (0.74, 0.78), (0.3, 0.78), (0.2, 0.62)]
    rings = [(-x, r) for x, r in half] + [(x, r) for x, r in reversed(half)]
    s.lathe([(x, r, r, -0.85, 0) for x, r in rings], 8, lambda span, _side: "6" if span == 6 else STEEL_DARK if span in (0, 12) else STEEL if span in (2, 3, 9, 10) else BLACK, phase=TAU / 16, ends=(STEEL, STEEL))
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
