"""The rig, where a new crew begins and every craft is fitted out: `assets/rig.mesh`.

It looks like an oil rig and is none: the tower is the mast that talks to orbit, and it
runs on the wind. Its frame has its origin at the waterline, +x to the east and +y to the
south, and its measures are those of `src/rig.rs`: change both together. What is in the
water and what is out of it are solids apart, as the TENDER's keel and hull are.
"""

from art_boat import bent, eased, plate, raised, rung, sheave
from colors import *
from mesh import Solid, cut_rect
import math

DECK, UNDER, TOP, TOP_UNDER = 9, 4, 64, 60
PLATE = ("M", (-10, 4))
WATERLINE = -1
# Each leg: where it is, and the sea's floor there.
HIGH = [(-118, -80, -72), (-118, 80, -69), (-56, -80, -109), (-56, 80, -88)]
LOW = [
    (-2, -140, -115), (-2, -70, -133), (-2, 0, -128), (-2, 70, -122), (-2, 140, -116),
    (126, -140, -152), (126, -70, -147), (126, 0, -136), (126, 70, -133), (126, 140, -138),
]
BARS = [
    ((-118, -80, -16), (-56, -80, -16)), ((-118, 80, -16), (-56, 80, -16)),
    ((-56, -80, -16), (-2, -70, -16)), ((-56, 80, -16), (-2, 70, -16)),
    ((-2, -140, -16), (-2, 140, -16)), ((126, -140, -16), (126, 140, -16)),
    ((-2, -140, -78), (-2, -70, -20)), ((-2, 0, -78), (-2, -70, -20)),
    ((-2, 0, -78), (-2, 70, -20)), ((-2, 140, -78), (-2, 70, -20)),
    ((126, -140, -78), (126, -70, -20)), ((126, 0, -78), (126, -70, -20)),
    ((126, 0, -78), (126, 70, -20)), ((126, 140, -78), (126, 70, -20)),
]
# The ladders of rungs: the middle of one at its deck's edge, and the way out of it.
LADDERS = [(-130, -24, -1, 0), (-130, 10, -1, 0), (-17, 92, 0, 1), (8, -16, 1, 0), (8, -112, 1, 0), (8, 112, 1, 0), (118, -16, -1, 0), (134, -36, 1, 0)]
# The rung tops, over the water, as `haul::RUNGS` has them from the deck.
RUNGS = [DECK - 0.55 - 3.8 * k for k in range(8)]

PAINT = ("r", (-10, 4))
PAINT_DARK = ("q", (-8, 2))
WEED = ("g", (20, -4))
WEED_DARK = ("f", (20, -4))
SHELL = ("N", (-160, 4))
CONCRETE = ("N", (-170, 4))
CONCRETE_DARK = ("M", (-170, 4))


def bar(s, a, b, wide, key, sides=4):
    s.tube([a, b], wide * (1.414 if sides == 4 else 1.0), sides, key, phase=math.pi / 4 if sides == 4 else 0)


def legs_wet():
    s = Solid("rig_legs_wet", "The rig's fourteen legs, what of them is in the water, each on its foot, with weed near the surface.")
    keys = [CONCRETE_DARK, IRON, STEEL_DARK, WEED_DARK, SHELL]
    for x, y, floor in HIGH + LOW:
        rings = [(floor - 30, 12, 12), (floor + 5, 12, 12), (floor + 9, 7, 7), (-30, 7, 7), (-9, 7.8, 7.8), (WATERLINE + 1.5, 7.3, 7.3)]
        with s.at(x, y, 0):
            s.lathe(rings, 8, lambda span, side: keys[span], axis="z", ends=(False, False))
    return s


def bars_wet():
    s = Solid("rig_bars_wet", "The bars between the rig's legs under the water.")
    for k, (a, b) in enumerate(BARS):
        bar(s, a, b, 2.4 if k < 6 else 2.0, STEEL_DARK if k < 6 else IRON, 5)
    # Where they meet, a collar; and old weed that hangs from the upper ones.
    for x, y, _ in LOW:
        with s.at(x, y, -16):
            s.lathe([(-4, 9, 9), (4, 9, 9)], 8, PAINT_DARK, axis="z")
    for x in (-2, 126):
        for k in range(9):
            y = -120 + k * 31 + (k * 7) % 11
            if abs(y % 70) > 12:
                deep = 9 + (k * 5) % 8
                # It hangs in a wave and ends in a point.
                rows = [(2.6, -2.4, 2.4, 0.0), (3.0, -1.8, 2.2, 0.35), (2.8, -1.3, 1.4, 0.7)]
                for (a, l0, r0, d0), (b, l1, r1, d1) in zip(rows, rows[1:]):
                    s.quad((x + a, y + l0, -16 - deep * d0), (x + a, y + r0, -16 - deep * d0), (x + b, y + r1, -16 - deep * d1), (x + b, y + l1, -16 - deep * d1), WEED)
                s.flat((x + 2.8, y - 1.3, -16 - deep * 0.7), (x + 2.8, y + 1.4, -16 - deep * 0.7), (x + 3.0, y + 0.3, -16 - deep), WEED_DARK)
    return s


def ladders(top):
    s = Solid("rig_ladders", "What of the rig's ladders is out of the water.") if top else Solid("rig_ladders_wet", "What of the rig's ladders is in the water, so that a swimmer sees where to climb.")
    for x, y, ox, oy in LADDERS:
        # The ladder's own frame: +x out of the deck.
        with s.at(x, y, 0, rz=math.degrees(math.atan2(oy, ox))):
            for side in (-3.6, 3.6):
                over = [(-3.4, side, DECK), (-3.4, side, DECK + 6.8), (1.2, side, DECK + 6.8), (1.2, side, WATERLINE)]
                s.tube(bent(over, 1.3) if top else [over[-1], (1.2, side, -20)], 0.8, 4, HAZARD, ends=(False, False) if top else (False, None), phase=math.pi / 4)
            for z in RUNGS:
                if (z - 0.45 > WATERLINE) == top:
                    s.box((1.2, 0, z - 0.45), (1.2, 7.2, 0.9), STEEL_LIGHT)
    # A net to climb over the rail by in the north.
    for side in (-3.6, 3.6):
        s.tube([(-34 + side, -94, WATERLINE), (-34 + side, -94, 13.2), (-34 + side, -93.4, 14.4), (-34 + side, -92, 15)] if top else [(-34 + side, -94, WATERLINE), (-34 + side, -94, -18)], 0.65, 4, HAZARD, ends=(False, None), phase=math.pi / 4)
    for z in (12.4 - 3.8 * k for k in range(8)):
        if (z > WATERLINE) == top:
            s.box((-34, -94, z), (8.6, 1.2, 1.0), CREAM)
    return s


def legs():
    s = Solid("rig_legs", "The rig's legs out of the water, up to its decks, with the braces under the top deck.")
    for x, y, _ in LOW:
        with s.at(x, y, 0):
            s.lathe([(WATERLINE, 7.2, 7.2), (UNDER, 7, 7)], 8, STEEL_DARK, axis="z", ends=(False, False))
    keys = [STEEL_DARK, PAINT, CREAM, PAINT]
    for x, y, _ in HIGH:
        with s.at(x, y, 0):
            s.lathe([(WATERLINE, 7.2, 7.2), (UNDER, 7, 7)], 8, STEEL_DARK, axis="z", ends=(False, False))
            s.lathe([(DECK, 7, 7), (26, 7, 7), (33, 7, 7), (TOP_UNDER, 7, 7)], 10, lambda span, side: keys[span + 1], axis="z", ends=(False, False))
            # The foot, its edge cut.
            s.lathe([(DECK, 9, 9), (DECK + 1.4, 9, 9), (DECK + 2, 8.4, 8.4), (DECK + 2, 7, 7)], 10, STEEL_DARK, axis="z", ends=(False, False))
        ix, iy = (1 if x < -100 else -1), (1 if y < 0 else -1)
        bar(s, (x, y, 42), (x + ix * 17, y, TOP_UNDER), 1.7, PAINT_DARK)
        bar(s, (x, y, 42), (x, y + iy * 22, TOP_UNDER), 1.7, PAINT_DARK)
        if x > -100:
            bar(s, (x, y, 44), (x + 9, y, TOP_UNDER), 1.5, PAINT_DARK)
    return s


def tiles(s, x0, x1, y0, y1, z, nx, ny, keys):
    """The top of a deck, a tile a color."""
    for i in range(nx):
        for j in range(ny):
            a, b = x0 + (x1 - x0) * i / nx, x0 + (x1 - x0) * (i + 1) / nx
            c, d = y0 + (y1 - y0) * j / ny, y0 + (y1 - y0) * (j + 1) / ny
            s.quad((a, c, z), (b, c, z), (b, d, z), (a, d, z), keys[(i * 3 + j * 5 + (i * j) % 3) % len(keys)])


def skirt(s, x0, x1, y0, y1, low, high, key, under, east=True):
    s.quad((x0, y0, low), (x1, y0, low), (x1, y0, high), (x0, y0, high), key)
    s.quad((x0, y1, low), (x1, y1, low), (x1, y1, high), (x0, y1, high), key)
    s.quad((x0, y0, low), (x0, y1, low), (x0, y1, high), (x0, y0, high), key)
    if east:
        s.quad((x1, y0, low), (x1, y1, low), (x1, y1, high), (x1, y0, high), key)
    s.quad((x0, y0, low), (x1, y0, low), (x1, y1, low), (x0, y1, low), under)


def deck():
    s = Solid("rig_deck", "The rig's work deck, the quay along the drydock and the pier across from it.")
    plates = [PLATE, PLATE, ("M", (-10, 7)), PLATE, ("M", (-10, 1))]
    tiles(s, -130, -8, -92, 92, DECK, 6, 8, plates)
    tiles(s, -8, 8, -150, 150, DECK, 1, 12, [CONCRETE, CONCRETE, ("N", (-170, 0))])
    tiles(s, 118, 134, -150, 150, DECK, 1, 12, [CONCRETE, ("N", (-170, 0)), CONCRETE])
    skirt(s, -130, -8, -92, 92, UNDER, DECK, PAINT, IRON, east=False)
    skirt(s, -8, 8, -150, 150, UNDER, DECK, CONCRETE, CONCRETE_DARK)
    skirt(s, 118, 134, -150, 150, UNDER, DECK, CONCRETE, CONCRETE_DARK)
    # A stripe along the drydock's two edges, in blocks of yellow and black.
    for x, out in ((8, -1), (118, 1)):
        for k in range(20):
            # Its two upper edges cut, and no ends: each block goes on in the next.
            shape = [(0.0, 0.0), (0.0, 0.45), (0.3, 0.7), (1.7, 0.7), (2.0, 0.45), (2.0, 0.0)]
            ring = lambda y: [(x + out * a, y, DECK + b) for a, b in shape]
            s.loft([ring(-150 + 15 * k), ring(-135 + 15 * k)], HAZARD if k % 2 else BLACK, (None if k == 0 else False, None if k == 19 else False), closed=False)
    return s


def tires(name, x, out):
    s = Solid(name, "What keeps a hull off one side of the drydock: its tires.")
    for y in (-132, -88, -44, 0, 66, 88, 132):
        with s.at(x + out * 1.3, y, 3.6):
            s.lathe([(-out * 1.3, 3.8, 3.8), (out * 0.5, 3.8, 3.8), (out * 1.3, 3.0, 3.0), (out * 0.7, 1.9, 1.9)], 9, lambda span, _side: RUBBER if span < 2 else IRON, axis="x", ends=(False, BLACK))
    return s


def fenders():
    s = Solid("rig_fenders_2", "The bollards along the drydock, and the lamps of its mouth.")
    for x, out in ((8, 1), (118, -1)):
        for y in (-128, -60, 20, 100):
            with s.at(x - out * 5, y, DECK):
                s.lathe([(0, 1.9, 1.9), (2.3, 1.3, 1.3), (2.7, 2.3, 2.3), (3.6, 1.8, 1.8)], 7, IRON, axis="z", ends=(False, None))
    # At the mouth in the north, red to port and green to starboard as one comes in.
    for x, key in ((0, RED), (126, ("h", (20, 10)))):
        s.box((x, -146, DECK + 6), (2, 2, 12), STEEL, top=STEEL_DARK)
        s.box((x, -146, DECK + 13.4), (3.4, 3.4, 3), lit(key), top=IRON)
    return s


def rail(s, points, z, high, step, key=HAZARD):
    """A rail along places: posts, a bar on top and one halfway."""
    for a, b in zip(points, points[1:]):
        long = math.dist(a, b)
        count = max(1, round(long / step))
        for k in range(count + 1):
            x, y = (a[n] + (b[n] - a[n]) * k / count for n in range(2))
            s.tube([(x, y, z), (x, y, z + high - 0.2)], 0.6, 4, STEEL_LIGHT, ends=(False, False))
        # Round where the hand lies, and square halfway.
        for part, wide, sides in ((0.55, 0.5, 4), (1.0, 0.65, 6)):
            s.tube([(*a, z + high * part), (*b, z + high * part)], wide, sides, key)


def rails_low():
    s = Solid("rig_rails", "The rails of the rig's work deck, with a gate over the reef and one in the south.")
    rail(s, [(-129.1, -36), (-129.1, -91.1), (-8, -91.1)], DECK, 5.5, 14)
    rail(s, [(-129.1, 22), (-129.1, 91.1), (-26, 91.1)], DECK, 5.5, 14)
    # The gates' edges, painted.
    rung(s, (-129, -7, DECK + 0.3), (1.8, 56, 0.6), HAZARD)
    rung(s, (-17, 91, DECK + 0.3), (17, 1.8, 0.6), HAZARD, axis="x")
    return s


def rails_top():
    s = Solid("rig_rails_top", "The rails of the rig's top deck and of the landing of its stairs.")
    rail(s, [(-46.6, -54), (-46.6, -91.4), (-129.4, -91.4), (-129.4, 91.4), (-46.6, 91.4), (-46.6, -40)], TOP, 8, 17)
    rail(s, [(-34.6, -40), (-34.6, -53.4), (-46, -53.4)], TOP, 8, 14)
    return s


def stairs():
    s = Solid("rig_stairs", "The stairs from the rig's work deck to its top deck.")
    steps = 12
    long, high = 7.0, (TOP - DECK) / 12
    for n in range(steps):
        y = 44 - n * long
        z = DECK + (n + 1) * high
        # The last ends where the landing begins.
        less = 0.3 if n == steps - 1 else 0
        s.box((-40, y - (long + 1 - less) / 2, z - 0.6), (12, long - 0.4 - less, 1.2), STEEL, top=STEEL_LIGHT)
        # Its edge, which the foot feels for: cut, and darker.
        nose = [(y - 0.7, z - 1.2), (y + 0.3, z - 1.2), (y + 0.3, z - 0.4), (y - 0.1, z), (y - 0.7, z)]
        s.loft([[(x, *p) for p in nose] for x in (-46, -34)], STEEL_DARK, closed=False)
    for x in (-46.2, -33.8):
        a, b = (x, 45, DECK), (x, 44 - steps * long, TOP - 1)
        bar(s, a, b, 1.1, PAINT)
        up = lambda p: (p[0], p[1], p[2] + 8)
        s.tube([up((x, 45 - long, DECK + high)), up(b)], 0.65, 6, HAZARD)
        half = lambda p: (p[0], p[1], p[2] + 4.4)
        # Its head is in the post of the landing's rail.
        s.tube([half((x, 45 - long, DECK + high)), half((-46.6 if x < -40 else -34.6, b[1] + 0.3, b[2] - 0.2))], 0.45, 4, HAZARD)
        for n in range(1, steps, 2):
            y = 44 - n * long - long / 2
            z = DECK + (n + 1) * high
            s.tube([(x, y, z), (x, y, z + 6.8)], 0.55, 4, STEEL_LIGHT, ends=(False, False))
    return s


def top():
    s = Solid("rig_top", "The rig's top deck, with its beams under it, the landing of the stairs, and a ring painted for what lands.")
    tiles(s, -130, -46, -92, 92, TOP, 4, 8, [("N", (-10, -4)), ("N", (-10, 0)), ("N", (-10, -4))])
    # Whole under the tiles, which let a little sun through along their seams.
    s.quad((-130, -92, TOP - 1), (-46, -92, TOP - 1), (-46, 92, TOP - 1), (-130, 92, TOP - 1), STEEL_DARK)
    skirt(s, -130, -46, -92, 92, TOP_UNDER, TOP, CREAM, STEEL_DARK)
    s.box((-40, -47, 62), (12, 14, 4), CREAM, top=("N", (-10, 0)))
    for y in (-60, -30, 0, 30, 60):
        # A beam with a foot, as they are rolled.
        s.box((-88, y, TOP_UNDER - 1.1), (80, 1.1, 2.2), PAINT_DARK)
        s.box((-88, y, TOP_UNDER - 2.6), (80, 3, 0.8), PAINT_DARK)
    for x in (-118, -88, -58):
        s.box((x, 0, TOP_UNDER - 1.2), (3, 180, 2.4), PAINT_DARK)
    # A pad, clear of the crane, the mill and the mast.
    with s.at(-82, 34, TOP + 0.15):
        rim = [(20.2, -0.1), (20.2, 0.8), (19.8, 1.2), (18.2, 1.2), (17.8, 0.8), (17.8, -0.1)]
        turns = [math.tau * k / 24 for k in range(25)]
        s.loft([[(p * math.cos(a), p * math.sin(a), q) for p, q in rim] for a in turns], HAZARD, (False, False), closed=False)
        s.box((0, 0, 0.05), (16, 3, 0.3), CREAM)
        for x in (-6.5, 6.5):
            s.box((x, 0, 0.1), (3, 16, 0.3), CREAM)
    return s


def window(s, put, key):
    """A window: `put` gives the place of (along, up, out). A frame that stands out of
    the wall, and the pane set back in it."""
    rect = lambda a, b, out: [put(-a, -b, out), put(a, -b, out), put(a, b, out), put(-a, b, out)]
    s.loft([rect(4.0, 3.3, 0), rect(3.8, 3.1, 0.7), rect(3.2, 2.5, 0.35)], CREAM_DARK, (False, False))
    s.quad(*rect(3.2, 2.5, 0.35), key)


def cabins():
    s = Solid("rig_cabins", "Where the rig's hands lived: two floors of cabins along the west side of the top deck.")
    x0, x1, y0, y1 = -128, -104, -60, 26
    mid = ((x0 + x1) / 2, (y0 + y1) / 2)
    s.soft_box((*mid, 81), (x1 - x0, y1 - y0, 34), CREAM, cut=1.2, axis="z", ends=(False, False))
    eased(s, (*mid, 99), (x1 - x0 + 3, y1 - y0 + 3, 2), PAINT, top=("N", (-10, 0)), cut=0.7, round=1.6)
    s.soft_box((*mid, 81.6), (x1 - x0 + 1.4, y1 - y0 + 0.8, 2.4), PAINT, cut=1.3, axis="z")
    s.soft_box((*mid, 65), (x1 - x0 + 0.8, y1 - y0 + 0.8, 2), ("M", (-10, 4)), cut=1.3, axis="z", ends=(False, None))
    # Windows, a few of them lit, in two rows on both long sides.
    for row, z in enumerate((73.5, 90)):
        for k in range(6):
            y = y0 + 9 + k * 13.6
            for x, side in ((x1, 1), (x0, 0)):
                if row == 0 and side and k in (1, 4):
                    continue
                key = LAMP if (k * 5 + row * 3 + side) % 4 == 0 else GLASS
                out = 1 if side else -1
                window(s, lambda a, b, c: (x + out * c, y + a, z + b), key)
    # Two doors to the deck, each with a port in it, a handle and a roof of its own.
    for k in (1, 4):
        y = y0 + 9 + k * 13.6
        rect = lambda a, low, high, out: [(x1 + out, y - a, low), (x1 + out, y + a, low), (x1 + out, y + a, high), (x1 + out, y - a, high)]
        s.loft([rect(4.5, 64, 80, 0), rect(4.3, 64, 79.8, 1.1), rect(3.7, 64, 79, 1.1), rect(3.7, 64, 79, 0.6)], CREAM_DARK, (False, False))
        s.quad(*rect(3.7, 64, 79, 0.6), OXIDE)
        raised(s, *rect(2.9, 66, 71, 0.6), 0.3, 0.4, OXIDE)
        with s.at(x1 + 0.6, y, 75.2):
            s.lathe([(0, 1.9, 1.9), (0.5, 1.7, 1.7)], 8, STEEL, ends=(False, GLASS))
        s.box((x1 + 1.1, y + 2.9, 72.4), (0.6, 0.6, 1.8), STEEL_LIGHT)
        s.prism([(x1, 81.2), (x1 + 5.1, 80.2), (x1 + 5.1, 79.9), (x1, 80.1)], y - 4.5, y + 4.5, PAINT_DARK)
    # On the roof: an air plant, a tank and an aerial.
    eased(s, (-117, -44, 103), (12, 15, 6), STEEL, top=STEEL_DARK, cut=0.7, foot=False)
    s.lathe([(106, 4, 4, -117, -44), (106.7, 3.8, 3.8, -117, -44), (106.3, 3.3, 3.3, -117, -44)], 10, IRON, axis="z", ends=(False, BLACK))
    with s.at(-116, 6, 100):
        s.lathe([(0, 6, 6), (10.6, 6, 6), (12.3, 4.6, 4.6), (13, 2.4, 2.4)], 12, OXIDE, axis="z", ends=(False, None))
        s.lathe([(3.4, 6.25, 6.25), (4.4, 6.25, 6.25)], 12, OXIDE, axis="z", ends=(None, None))
    s.tube([(-124, -20, 100), (-124, -20, 104), (-124, -20, 122)], [0.8, 0.6, 0.25], 5, STEEL_LIGHT, ends=(False, None))
    return s


# The mast's feet and its head.
FEET, HEAD = ((-93, -45), (-65, -45), (-65, -17), (-93, -17)), (-79, -31)


def mast_at(k, z):
    """The corner of the mast at a height."""
    part = (z - TOP) / (214 - TOP) * 0.86
    x, y = FEET[k % 4]
    return (x + (HEAD[0] - x) * part, y + (HEAD[1] - y) * part, z)


def mast():
    s = Solid("rig_mast", "The rig's tower, where an oil rig has its derrick: the mast that talks to orbit, in bands of red and white.")
    heights = [TOP, 92, 118, 142, 164, 184, 202, 214]
    for span, (low, high) in enumerate(zip(heights, heights[1:])):
        key = PAINT if span % 2 == 0 else CREAM
        wide = 1.7 - span * 0.12
        for k in range(4):
            bar(s, mast_at(k, low), mast_at(k, high), wide, key)
            s.tube([mast_at(k, high), mast_at(k + 1, high)], 0.9, 3, STEEL, ends=(False, False))
            pair = (mast_at(k, low), mast_at(k + 1, high)) if (k + span) % 2 else (mast_at(k + 1, low), mast_at(k, high))
            s.tube(list(pair), 0.75, 3, STEEL_LIGHT, ends=(False, False))
    for k in range(4):
        x, y, _ = mast_at(k, TOP)
        eased(s, (x, y, TOP + 1.5), (6, 6, 3), CONCRETE, cut=0.7, foot=False)
    s.box((*HEAD, 214), (9, 9, 1.6), STEEL_DARK)
    # A plant between its feet, whose screens are lit, and the ladder up one side.
    eased(s, (-79, -31, 70), (14, 14, 12), OXIDE, top=STEEL_DARK, cut=0.8, foot=False)
    raised(s, (-72, -36, 68), (-72, -26, 68), (-72, -26, 74), (-72, -36, 74), 0.4, 0.3, IRON)
    s.quad((-71.5, -35, 69), (-71.5, -27, 69), (-71.5, -27, 73), (-71.5, -35, 73), SCREEN)
    for y in (-35.0, -33.0, -31.0):
        s.box((-71.9, y, 66), (0.5, 1.2, 0.8), HAZARD if y < -34 else STEEL_LIGHT)
    for z in (68, 70, 72, 74):
        s.box((-79, -24, z), (10, 0.6, 0.9), IRON)
    return s


def dish():
    s = Solid("rig_dish", "The dish on the rig's mast, which looks for orbit. It turns about its foot.")
    s.lathe([(0, 2.2, 2.2), (0.8, 1.5, 1.5), (7, 1.3, 1.3)], 8, STEEL, axis="z", ends=(None, False))
    with s.at(0, 0, 8, ry=-52):
        s.lathe([(-1, 2, 2), (-0.2, 4.6, 4.6), (1.7, 9.4, 9.4), (5.5, 15, 15)], 14, CREAM, axis="x", ends=(None, False))
        for turn in (0, 120, 240):
            c, d = math.cos(math.radians(turn)), math.sin(math.radians(turn))
            s.tube([(4.6, 11 * c, 11 * d), (15, 0, 0)], 0.4, 4, STEEL_LIGHT, ends=(False, False))
        s.lathe([(13.4, 0.8, 0.8), (14.2, 1.5, 1.5), (17, 0.9, 0.9)], 6, HAZARD, axis="x")
    s.box((0, 0, 19), (1.6, 1.6, 4), STEEL)
    s.ball((0, 0, 22.4), 2.0, lit(RED), sides=6, levels=2)
    return s


def crane():
    s = Solid("rig_crane", "The rig's crane, on its pedestal at the south end of the top deck, with its boom out over the quay.")
    with s.at(-55, 79, 0):
        s.lathe([(TOP, 5.6, 5.6), (TOP + 2, 5.6, 5.6), (TOP + 3, 4.9, 4.9), (90, 4.4, 4.4)], 10, STEEL, axis="z", ends=(False, False))
        s.lathe([(89, 5, 5), (90, 6.4, 6.4), (93, 6.4, 6.4)], 10, IRON, axis="z")
        with s.at(0, 0, 93, rz=-24):
            eased(s, (-4, 0, 7), (22, 13, 13), HAZARD, top=("s", (0, -8)), cut=0.9)
            # Its cab: a floor, a roof, and glass between four posts.
            s.box((8, -5, 8.5), (6.4, 5.4, 9), GLASS)
            eased(s, (8, -5, 13), (7.4, 6.4, 1.2), HAZARD, cut=0.4)
            s.box((8, -5, 5), (7, 6, 2.6), HAZARD)
            for a, b in ((11.1, -7.6), (11.1, -2.4)):
                s.box((a, b, 9.2), (0.8, 0.8, 7), HAZARD)
            eased(s, (-17, 0, 6), (6, 12, 9), IRON, cut=0.9)
            # The boom: three long bars and what ties them.
            tip = (86, 0, 46)
            roots = [(7, 4, 6), (7, -1, 6), (3, 1.5, 13)]
            ends = [(tip[0], 1, tip[2] - 1), (tip[0], -1, tip[2] - 1), (tip[0], 0, tip[2] + 1)]
            for a, b in zip(roots, ends):
                bar(s, a, b, 0.75, HAZARD)
            put = lambda k, t: tuple(roots[k][n] + (ends[k][n] - roots[k][n]) * t for n in range(3))
            for n in range(7):
                a, b = n / 7, (n + 1) / 7
                s.tube([put(0, a), put(2, b)], 0.45, 3, STEEL_LIGHT, ends=(False, False))
                s.tube([put(1, b), put(2, b)], 0.45, 3, STEEL_LIGHT, ends=(False, False))
            s.tube([(-10, 0, 13), (-8, 0, 30), tip], 0.4, 3, IRON)
            s.tube([(-14, 0, 9), (-8, 0, 30)], 0.8, 3, HAZARD)
            s.tube([tip, (tip[0], 0, -30)], 0.35, 3, IRON)
            s.lathe([(-34.5, 1.0, 1.0, tip[0], 0), (-33.2, 1.7, 1.7, tip[0], 0), (-30.8, 1.7, 1.7, tip[0], 0), (-29.5, 0.7, 0.7, tip[0], 0)], 8, HAZARD, axis="z")
            with s.at(tip[0], 0, tip[2]):
                sheave(s, 1.0, 2.2)
    return s


def gantry():
    s = Solid("rig_gantry", "The gantry over the south end of the drydock: four feet and the two rails its bridge goes to and fro on.")
    for x in (-2, 126):
        for y in (70, 140):
            s.loft([[(x + p, y + q, z) for p, q in cut_rect(wide, wide, 0.7)] for z, wide in ((DECK, 3), (98, 2.4))], PAINT, (False, False))
            eased(s, (x, y, DECK + 1.2), (8, 8, 2.4), CONCRETE, cut=0.6, foot=False)
        s.box((x, 105, 99), (7, 92, 5), HAZARD, top=IRON)
        bar(s, (x, 71, 60), (x, 90, 96), 1.4, PAINT_DARK)
        bar(s, (x, 139, 60), (x, 120, 96), 1.4, PAINT_DARK)
        s.tube([(x, 71, 34), (x, 139, 70)], 0.9, 5, STEEL_LIGHT, ends=(False, False))
        s.tube([(x, 139, 34), (x, 71, 70)], 0.9, 5, STEEL_LIGHT, ends=(False, False))
        s.box((x, 105, 52), (1.6, 5, 5), STEEL_DARK)
    # The frame at its south end stands firm.
    s.box((62, 150, 99), (131.2, 4, 5.2), PAINT)
    return s


def bridge():
    s = Solid("rig_bridge", "The bridge of the gantry, which rolls along its rails: two girders, a cab and lamps. Its origin is under its middle, on the water, x from the rig's.")
    for y in (-6, 6):
        s.box((62, y, 105), (138, 3, 6), HAZARD, top=("s", (0, -8)))
    for x in (-2, 126):
        eased(s, (x, 0, 103.2), (9, 20, 3.4), IRON, cut=0.8)
    for k in range(9):
        s.box((6 + 14 * k, 0, 105), (1.4, 10, 1.6), STEEL_DARK)
    eased(s, (14, 13, 100.8), (12, 11, 10.6), CREAM, bottom=IRON, cut=0.3, round=0.8)
    eased(s, (14, 13, 106.2), (12.6, 11.6, 0.8), PAINT, cut=0.3)
    for rect in (lambda a, b, out: [(14 + p * a, 18.5 + out, 101.6 + q * b) for p, q in ((1, -1), (-1, -1), (-1, 1), (1, 1))],
                 lambda a, b, out: [(20 + out, 13 + p * (a - 0.5), 101.6 + q * b) for p, q in ((-1, -1), (1, -1), (1, 1), (-1, 1))]):
        s.loft([rect(4.9, 3.4, 0), rect(4.7, 3.2, 0.6), rect(4.3, 2.8, 0.3)], CREAM_DARK, (False, GLASS))
    for x in (40, 86):
        s.box((x, 0, 100.4), (7, 5, 2), IRON, bottom=LAMP)
    return s


def hook():
    s = Solid("rig_hook", "The trolley of the gantry's bridge, with its hook on two ropes. Its origin is its block.")
    eased(s, (0, 0, 18), (10, 15, 4), STEEL_DARK, top=IRON, cut=0.8)
    for y in (-3, 3):
        s.tube([(0, y, 16), (0, y, -18)], 0.4, 4, IRON, ends=(False, False))
        with s.at(0, y, -18.6):
            s.lathe([(-0.9, 2.2, 2.2), (0.9, 2.2, 2.2)], 8, STEEL, axis="y")
    plate(s, [(-4.5, -19.4), (-3.3, -18), (3.3, -18), (4.5, -19.4), (4.5, -22.4), (2.0, -24), (-2.0, -24), (-4.5, -22.4)], -3, 3, HAZARD, axis="x", cut=0.7)
    # The hook: thick in its bend, and a point.
    turns = [0.62, 0.72, 0.83, 0.94, 1.05, 1.16, 1.27, 1.38]
    way = [(0, 3.4 * math.cos(math.tau * a), -28 + 3.4 * math.sin(math.tau * a)) for a in turns]
    s.tube([(0, 0, -23.5), (0, 0, -24.8)], 1.1, 6, STEEL, ends=(False, False))
    s.tube(way, [0.45, 0.75, 1.0, 1.1, 1.05, 1.0, 0.95, 0.9], 6, STEEL_LIGHT)
    return s


def mill():
    s = Solid("rig_mill", "The three blades of the rig's windmill, which turn about y.")
    s.lathe([(-4, 0, 0), (-3.4, 1.9, 1.9), (-2, 3.3, 3.3), (3, 3.4, 3.4)], 9, STEEL, axis="y")
    for turn in (0, 120, 240):
        with s.at(ry=turn):
            s.loft([
                [(-1.0, -0.8, 3), (1.0, -0.8, 3), (1.0, 0.8, 3), (-1.0, 0.8, 3)],
                [(-1.2, -0.9, 7), (2.6, -0.2, 7), (2.6, 0.9, 7), (-1.2, 0.6, 7)],
                [(-1.2, -0.9, 12), (4.6, 0.6, 12), (4.6, 1.2, 12), (-1.2, 0.2, 12)],
                [(-1.1, -0.7, 27), (3.3, 0.3, 27), (3.3, 0.8, 27), (-1.1, 0.1, 27)],
                [(-0.5, -0.3, 46), (0.7, 0.0, 46), (0.7, 0.3, 46), (-0.5, 0.1, 46)],
            ], lambda span, side: CREAM if span < 2 else ("O", (-170, 12)), ends=(None, PAINT))
    return s


def crate(s, center, size, key, doors):
    """A shipping crate: a box with ribs along its sides, its corners' posts, and doors
    with their bars at the end that `doors` says."""
    x, y, z = center
    a, b, c = size
    s.box(center, (a - 0.6, b - 0.6, c), key, top=shifted(key, 0, -6))
    for side in (-1, 1):
        for k in range(5):
            # A rib, its two edges sloped.
            y0, half = y - b / 2 + b * (k + 0.5) / 5, b / 11
            at = lambda off, out, up: (x + side * (a / 2 - 0.3 + out), y0 + off, z + up)
            for high in (c / 2 - 1.2,):
                shape = ((-half * 0.8, 0), (-half * 0.5, 0.6), (half * 0.5, 0.6), (half * 0.8, 0))
                s.loft([[at(off, out, up) for off, out in shape] for up in (-high, high)], shifted(key, 0, -9), closed=False)
        for end in (-1, 1):
            s.box((x + side * (a / 2 - 0.35), y + end * (b / 2 - 0.77), z), (1.5, 1.5, c + 0.2), shifted(key, 0, 4))
        s.box((x + side * (a / 2 - 0.35), y, z + c / 2 - 0.5), (1.4, b - 2, 1.1), shifted(key, 0, 4))
    wall = y + doors * (b / 2 - 0.3)
    s.box((x, wall, z), (0.5, 0.5, c - 1), BLACK)
    for off in (-7.5, -2.5, 2.5, 7.5):
        s.tube([(x + off, wall + doors * 0.4, z - c / 2 + 1), (x + off, wall + doors * 0.4, z + c / 2 - 1)], 0.35, 4, STEEL_LIGHT)


def gear():
    s = Solid("rig_gear", "What stands on the rig's work deck: crates, a tank, the power plant, and the lamps under the top deck.")
    crate(s, (-113, 33, 18), (26, 22, 18), OXIDE, -1)
    crate(s, (-113, 55, 18), (26, 22, 18), ("5", (30, -6)), 1)
    # A tank on its side.
    with s.at(-84, 38, 15.5):
        s.lathe([(-13, 3.4, 3.4), (-12.2, 5.4, 5.4), (-10.3, 7, 7), (10.3, 7, 7), (12.2, 5.4, 5.4), (13, 3.4, 3.4)], 12, CREAM, axis="y")
        for y in (-7, 7):
            s.box((0, y, -5), (12, 3, 3), IRON)
            s.lathe([(y - 0.5, 7.2, 7.2), (y + 0.5, 7.2, 7.2)], 12, STEEL_DARK, axis="y", ends=(None, None))
        # Its lid, its valve and the pipe that runs down to the deck.
        s.lathe([(6.4, 2.2, 2.2), (7.4, 2.0, 2.0)], 8, STEEL, axis="z", ends=(False, IRON))
        s.tube(bent([(0, -12.6, -2), (0, -14.4, -2), (0, -14.4, -6.5)], 1.0), 0.6, 5, STEEL, ends=(False, False))
        s.gem((0, -14.4, -3.6), (1.2, 1.2, 0.5), RED)
    # The power plant, with a grille and a stack.
    plant = ("h", (30, -4))
    eased(s, (-82, 78, 15.5), (24, 20, 13), plant, top=STEEL_DARK, cut=0.9, foot=False)
    s.box((-82, 78, 9.6), (25, 21, 1.2), IRON)
    raised(s, (-92, 68, 11), (-79, 68, 11), (-79, 68, 19.4), (-92, 68, 19.4), 0.3, 0.3, IRON)
    for k in range(5):
        # A louver: what slopes out of the grille, and its lip.
        z = 12.0 + k * 1.5
        s.loft([[(x, 67.75, z + 1.0), (x, 67.0, z + 0.3), (x, 67.0, z), (x, 67.75, z)] for x in (-91.2, -79.8)], STEEL_DARK, closed=False)
    raised(s, (-77, 68, 11), (-71.5, 68, 11), (-71.5, 68, 20), (-77, 68, 20), 0.3, 0.4, shifted(plant, 0, 5))
    s.box((-76, 67.4, 15.5), (0.6, 0.6, 1.8), STEEL_LIGHT)
    s.tube([(-74, 78, 21.5), (-74, 78, 32), (-74.6, 78, 33.4), (-76, 78, 34)], 1.6, 8, IRON, ends=(False, BLACK))
    s.lathe([(21.6, 2.8, 2.8, -74, 78), (22.8, 2.4, 2.4, -74, 78)], 8, STEEL_DARK, axis="z", ends=(False, None))
    # Lamps under the top deck, and a post of them on the open deck.
    for x, y in ((-86, -40), (-86, 40), (-60, 0)):
        s.box((x, y, TOP_UNDER - 4), (9, 4, 2.6), STEEL_DARK, bottom=LAMP)
        s.box((x, y, TOP_UNDER - 1.6), (1.4, 1.4, 2.4), IRON)
    for y in (-88, 56):
        s.lathe([(DECK, 2.2, 2.2, -13, y), (DECK + 1, 2.0, 2.0, -13, y)], 7, STEEL_DARK, axis="z", ends=(False, None))
        s.tube([(-13, y, DECK), (-13, y, 44.6), (-13.6, y, 46.6), (-15.2, y, 47.9), (-19, y, 49)], [1.1, 0.9, 0.9, 0.85, 0.8], 7, STEEL, ends=(False, None))
        eased(s, (-21, y, 48.4), (6, 4, 2), IRON, bottom=LAMP, cut=0.5)
    return s


def desks():
    s = Solid("rig_desks", "Where one works on the rig: the chart table with its lamp, and the console of the drydock, which looks out over it.")
    # The table: a slab on a chest with two drawers to each long side.
    s.box((-84, -11, 11.5), (12, 8, 5), WOOD)
    eased(s, (-84, -11, 15), (14, 10, 2), WOOD, top=("c", (-10, 0)), cut=0.4)
    for side in (-1, 1):
        for x in (-87, -81):
            y = -11 + side * 4
            rect = [(x + side * 2.6, y, 10.2), (x - side * 2.6, y, 10.2), (x - side * 2.6, y, 13.4), (x + side * 2.6, y, 13.4)]
            raised(s, *rect, 0.3, 0.25, WOOD)
            s.box((x, y + side * 0.4, 12), (1.8, 0.4, 0.5), STEEL_LIGHT)
    s.box((-84, -11, 16.1), (12.4, 8.6, 0.3), "8")
    for k, ((x, y, wide, long), key) in enumerate((((-84, -9, 8.2, 3.0), "6"), ((-86, -11.4, 6.6, 2.2), "5"), ((-82, -13, 7, 2.0), ("5", (18, -16))))):
        s.box((x, y, 16.35), (wide, long, 0.25 + 0.08 * k), key)
    # The lamp on its arm, and its shade.
    s.lathe([(16, 1.0, 1.0, -90, -15), (16.6, 0.8, 0.8, -90, -15)], 7, IRON, axis="z", ends=(False, None))
    s.tube([(-90, -15, 16.4), (-90, -15, 25.6), (-89.2, -14.6, 27.2), (-86, -13, 28)], 0.45, 5, IRON, ends=(False, False))
    s.box((-85.4, -12.6, 27.4), (4, 3.4, 1.4), HAZARD, bottom=LAMP, taper=(0.6, 0.6))
    # The console: its sloped front to the west, where one stands, two screens and a row
    # of handles.
    s.box((2.2, -32, 9.5), (5.2, 11.4, 1.0), BLACK)
    plate(s, [(-1, 10), (5, 10), (5, 18), (3.2, 18), (-1, 14.6)], -38, -26, IRON, cut=0.35, ends=(STEEL_DARK, STEEL_DARK))
    slope = lambda t, y, up=0.0: (-1 + 4.2 * t - up * 0.63, y, 14.6 + 3.4 * t + up * 0.78)
    for y, key in ((-34.7, lit(("6", (0, 12)))), (-29.3, lit(("i", (0, 6))))):
        raised(s, slope(0.95, y + 2.5), slope(0.03, y + 2.5), slope(0.03, y - 2.5), slope(0.95, y - 2.5), 0.3, 0.25, STEEL_DARK)
        s.quad(slope(0.1, y - 2.1, 0.37), slope(0.1, y + 2.1, 0.37), slope(0.88, y + 2.1, 0.37), slope(0.88, y - 2.1, 0.37), key)
    for k in range(4):
        y = -36 + k * 2.8
        s.box((-1.1, y, 13.0), (0.4, 1.4, 2.2), STEEL_DARK)
        s.tube([(-1.1, y, 12.6), (-1.9, y, 13.9)], [0.3, 0.45], 5, RED if k == 0 else HAZARD, ends=(False, None))
    plate(s, [(-37.5, 18), (-26.5, 18), (-26.5, 26), (-37.5, 26)], 3.8, 5.0, STEEL_DARK, axis="x", cut=0.3)
    s.box((3.7, -32, 22), (0.3, 9.4, 6.2), SCREEN)
    return s


def post():
    s = Solid("rig_post", "The tower of the rig's windmill.")
    with s.at(-118, 78, 0):
        s.lathe([(TOP, 4, 4), (TOP + 2.4, 4, 4), (TOP + 3, 3.4, 3.4), (150, 2, 2)], 9, CREAM, axis="z", ends=(False, None))
        # The head, rounder toward its tail.
        s.loft([[(p * k, y, 152 + q * k) for p, q in cut_rect(2.5, 2.5, 0.8)] for y, k in ((-9.5, 0.85), (-8.6, 1.0), (1.4, 1.0), (3.5, 0.6))], CREAM)
        # A door at its foot, toward the deck.
        raised(s, (3.3, 1.3, TOP + 3.4), (3.3, -1.3, TOP + 3.4), (3.2, -1.3, TOP + 10), (3.2, 1.3, TOP + 10), -0.35, 0.2, CREAM_DARK)
    return s


# One that has more corners than the engine takes is cut in two: `NAME` and `NAME_2`.
SOLIDS = [part for whole in (
    legs_wet(), bars_wet(), ladders(False), legs(), ladders(True), deck(), tires("rig_fenders", 8, 1), fenders(), tires("rig_fenders_3", 118, -1), rails_low(), rails_top(), stairs(), top(), cabins(), mast(), dish(), crane(),
    gantry(), bridge(), hook(), post(), mill(), gear(), desks(),
) for part in pieces(whole.name, whole.note, whole.faces)]
