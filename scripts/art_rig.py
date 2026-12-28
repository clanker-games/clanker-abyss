"""The rig, where a new crew begins and every craft is fitted out: `assets/rig.mesh`.

It looks like an oil rig and is none: the tower is the mast that talks to orbit, and it
runs on the wind. Its frame has its origin at the waterline, +x to the east and +y to the
south, and its measures are those of `src/rig.rs`: change both together. What is in the
water and what is out of it are solids apart, as the TENDER's keel and hull are.
"""

from colors import *
from mesh import Solid
import math

DECK, UNDER, TOP, TOP_UNDER = 9, 4, 64, 60
PLATE = ("M", (-10, 4))
WATERLINE = -1
# Each leg: where it is, and the sea's floor there.
HIGH = [(-118, -80, -43), (-118, 80, -37), (-56, -80, -99), (-56, 80, -67)]
LOW = [
    (-2, -140, -104), (-2, -70, -133), (-2, 0, -128), (-2, 70, -118), (-2, 140, -110),
    (126, -140, -152), (126, -70, -147), (126, 0, -135), (126, 70, -132), (126, 140, -138),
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
            s.lathe(rings, 6, lambda span, side: keys[span], axis="z", ends=(False, False))
    return s


def bars_wet():
    s = Solid("rig_bars_wet", "The bars between the rig's legs under the water.")
    for k, (a, b) in enumerate(BARS):
        bar(s, a, b, 2.4 if k < 6 else 2.0, STEEL_DARK if k < 6 else IRON, 5)
    # Where they meet, a collar; and old weed that hangs from the upper ones.
    for x, y, _ in LOW:
        with s.at(x, y, -16):
            s.lathe([(-4, 9, 9), (4, 9, 9)], 6, PAINT_DARK, axis="z")
    for x in (-2, 126):
        for k in range(9):
            y = -120 + k * 31 + (k * 7) % 11
            if abs(y % 70) > 12:
                deep = 9 + (k * 5) % 8
                s.quad((x + 2.6, y - 2.4, -16), (x + 2.6, y + 2.4, -16), (x + 3.2, y + 1.4, -16 - deep), (x + 3.2, y - 1.0, -16 - deep), WEED)
    return s


def ladders(top):
    s = Solid("rig_ladders", "What of the rig's ladders is out of the water.") if top else Solid("rig_ladders_wet", "What of the rig's ladders is in the water, so that a swimmer sees where to climb.")
    for x, y, ox, oy in LADDERS:
        # The ladder's own frame: +x out of the deck.
        with s.at(x, y, 0, rz=math.degrees(math.atan2(oy, ox))):
            for side in (-3.6, 3.6):
                over = [(-3.4, side, DECK), (-3.4, side, DECK + 6.8), (1.2, side, DECK + 6.8), (1.2, side, WATERLINE)]
                s.tube(over if top else [over[-1], (1.2, side, -20)], 0.7, 3, HAZARD)
            for z in RUNGS:
                if (z - 0.45 > WATERLINE) == top:
                    s.box((1.2, 0, z - 0.45), (1.2, 7.2, 0.9), STEEL_LIGHT)
    # A net to climb over the rail by in the north.
    for side in (-3.6, 3.6):
        s.tube([(-34 + side, -92, 15), (-34 + side, -93.6, 14), (-34 + side, -94, WATERLINE)] if top else [(-34 + side, -94, WATERLINE), (-34 + side, -94, -18)], 0.6, 3, HAZARD)
    for z in (12.4 - 3.8 * k for k in range(8)):
        if (z > WATERLINE) == top:
            s.box((-34, -94, z), (8.6, 1.2, 1.0), CREAM)
    return s


def legs():
    s = Solid("rig_legs", "The rig's legs out of the water, up to its decks, with the braces under the top deck.")
    for x, y, _ in LOW:
        with s.at(x, y, 0):
            s.lathe([(WATERLINE, 7.2, 7.2), (UNDER, 7, 7)], 6, STEEL_DARK, axis="z", ends=(False, False))
    keys = [STEEL_DARK, PAINT, CREAM, PAINT]
    for x, y, _ in HIGH:
        with s.at(x, y, 0):
            s.lathe([(WATERLINE, 7.2, 7.2), (UNDER, 7, 7)], 6, STEEL_DARK, axis="z", ends=(False, False))
            s.lathe([(DECK, 7, 7), (26, 7, 7), (33, 7, 7), (TOP_UNDER, 7, 7)], 6, lambda span, side: keys[span + 1], axis="z", ends=(False, False))
            s.lathe([(DECK, 9, 9), (DECK + 2, 9, 9)], 6, STEEL_DARK, axis="z")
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
            y = -150 + 15 * k
            s.box((x + out * 1.0, y + 7.5, DECK + 0.35), (2.0, 15, 0.7), HAZARD if k % 2 else BLACK)
    return s


def fenders():
    s = Solid("rig_fenders", "What keeps a hull off the drydock's sides: tires, bollards and the lamps of its mouth.")
    for x, out in ((8, 1), (118, -1)):
        for y in (-132, -88, -44, 0, 66, 88, 132):
            with s.at(x + out * 1.3, y, 3.6):
                s.lathe([(-1.3, 3.8, 3.8), (1.3, 3.8, 3.8)], 8, RUBBER, axis="x", ends=(IRON, IRON))
        for y in (-128, -60, 20, 100):
            with s.at(x - out * 5, y, DECK):
                s.lathe([(0, 1.8, 1.8), (2.4, 1.3, 1.3), (2.6, 2.3, 2.3), (3.6, 2.0, 2.0)], 6, IRON, axis="z")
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
            s.tube([(x, y, z), (x, y, z + high)], 0.6, 3, STEEL_LIGHT, ends=(False, None))
        for part in (0.55, 1.0):
            s.tube([(*a, z + high * part), (*b, z + high * part)], 0.65, 3, key)


def rails_low():
    s = Solid("rig_rails", "The rails of the rig's work deck, with a gate over the reef and one in the south.")
    rail(s, [(-129.1, -36), (-129.1, -91.1), (-8, -91.1)], DECK, 5.5, 14)
    rail(s, [(-129.1, 22), (-129.1, 91.1), (-26, 91.1)], DECK, 5.5, 14)
    # The gates' edges, painted.
    s.box((-129, -7, DECK + 0.3), (1.8, 56, 0.6), HAZARD)
    s.box((-17, 91, DECK + 0.3), (17, 1.8, 0.6), HAZARD)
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
        s.box((-40, y - long / 2, z - 0.6), (12, long + 0.6, 1.2), STEEL, top=STEEL_LIGHT)
    for x in (-46.2, -33.8):
        a, b = (x, 45, DECK), (x, 44 - steps * long, TOP - 1)
        bar(s, a, b, 1.1, PAINT)
        up = lambda p: (p[0], p[1], p[2] + 8)
        s.tube([up((x, 45 - long, DECK + high)), up(b)], 0.65, 3, HAZARD)
        for n in range(1, steps, 2):
            y = 44 - n * long - long / 2
            z = DECK + (n + 1) * high
            s.tube([(x, y, z), (x, y, z + 6.8)], 0.55, 3, STEEL_LIGHT, ends=(False, False))
    return s


def top():
    s = Solid("rig_top", "The rig's top deck, with its beams under it, the landing of the stairs, and a ring painted for what lands.")
    tiles(s, -130, -46, -92, 92, TOP, 4, 8, [("N", (-10, -4)), ("N", (-10, 0)), ("N", (-10, -4))])
    # Whole under the tiles, which let a little sun through along their seams.
    s.quad((-130, -92, TOP - 1), (-46, -92, TOP - 1), (-46, 92, TOP - 1), (-130, 92, TOP - 1), STEEL_DARK)
    skirt(s, -130, -46, -92, 92, TOP_UNDER, TOP, CREAM, STEEL_DARK)
    s.box((-40, -47, 62), (12, 14, 4), CREAM, top=("N", (-10, 0)))
    for y in (-60, -30, 0, 30, 60):
        s.box((-88, y, TOP_UNDER - 1.5), (80, 3, 3), PAINT_DARK)
    for x in (-118, -88, -58):
        s.box((x, 0, TOP_UNDER - 1.2), (3, 180, 2.4), PAINT_DARK)
    # A pad, clear of the crane, the mill and the mast.
    with s.at(-82, 34, TOP + 0.15):
        s.hoop((0, 0, 0), 19, 1.2, 14, HAZARD, axis="z")
        s.box((0, 0, 0.05), (16, 3, 0.3), CREAM)
        for x in (-6.5, 6.5):
            s.box((x, 0, 0.1), (3, 16, 0.3), CREAM)
    return s


def cabins():
    s = Solid("rig_cabins", "Where the rig's hands lived: two floors of cabins along the west side of the top deck.")
    x0, x1, y0, y1 = -128, -104, -60, 26
    s.box(((x0 + x1) / 2, (y0 + y1) / 2, 81), (x1 - x0, y1 - y0, 34), CREAM, top=CREAM_DARK)
    s.box(((x0 + x1) / 2, (y0 + y1) / 2, 99), (x1 - x0 + 3, y1 - y0 + 3, 2), PAINT, top=("N", (-10, 0)))
    s.box((x1 + 0.3, (y0 + y1) / 2, 81.6), (0.8, y1 - y0, 2.4), PAINT)
    s.box((x0 - 0.3, (y0 + y1) / 2, 81.6), (0.8, y1 - y0, 2.4), PAINT)
    # Windows, a few of them lit, in two rows on both long sides.
    for row, z in enumerate((73.5, 90)):
        for k in range(6):
            y = y0 + 9 + k * 13.6
            for x, side in ((x1 + 0.45, 1), (x0 - 0.45, 0)):
                if row == 0 and side and k in (1, 4):
                    continue
                key = LAMP if (k * 5 + row * 3 + side) % 4 == 0 else GLASS
                s.box((x, y, z), (0.6, 7, 5.6), key)
    # Two doors to the deck.
    for k in (1, 4):
        y = y0 + 9 + k * 13.6
        s.box((x1 + 0.5, y, 71.5), (0.8, 7.4, 15), OXIDE)
        s.box((x1 + 2.6, y, 80.4), (5, 9, 0.8), PAINT_DARK)
    # On the roof: an air plant, a tank and an aerial.
    s.box((-117, -44, 103), (12, 15, 6), STEEL, top=STEEL_DARK)
    s.box((-117, -44, 106.3), (7, 9, 0.8), IRON)
    with s.at(-116, 6, 100):
        s.lathe([(0, 6, 6), (11, 6, 6), (13, 3, 3)], 8, OXIDE, axis="z")
    s.tube([(-124, -20, 100), (-124, -20, 122)], [0.7, 0.3], 3, STEEL_LIGHT)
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
        s.box((x, y, TOP + 1.5), (6, 6, 3), CONCRETE)
    s.box((*HEAD, 214), (9, 9, 1.6), STEEL_DARK)
    # A plant between its feet, whose screens are lit, and the ladder up one side.
    s.box((-79, -31, 70), (14, 14, 12), OXIDE, top=STEEL_DARK)
    s.box((-71.8, -31, 71), (0.6, 8, 4), SCREEN)
    return s


def dish():
    s = Solid("rig_dish", "The dish on the rig's mast, which looks for orbit. It turns about its foot.")
    s.tube([(0, 0, 0), (0, 0, 7)], 1.4, 5, STEEL)
    with s.at(0, 0, 8, ry=-52):
        s.lathe([(-1, 2, 2), (1.5, 9, 9), (5.5, 15, 15)], 10, CREAM, axis="x", ends=(None, False))
        for turn in (0, 120, 240):
            c, d = math.cos(math.radians(turn)), math.sin(math.radians(turn))
            s.tube([(4.6, 11 * c, 11 * d), (15, 0, 0)], 0.4, 3, STEEL_LIGHT, ends=(False, False))
        s.gem((15.4, 0, 0), 1.6, HAZARD)
    s.box((0, 0, 19), (1.6, 1.6, 4), STEEL)
    s.gem((0, 0, 22.4), 2.0, lit(RED))
    return s


def crane():
    s = Solid("rig_crane", "The rig's crane, on its pedestal at the south end of the top deck, with its boom out over the quay.")
    with s.at(-55, 79, 0):
        s.lathe([(TOP, 5.6, 5.6), (TOP + 3, 5, 5), (90, 4.4, 4.4)], 8, STEEL, axis="z")
        s.lathe([(90, 6.4, 6.4), (93, 6.4, 6.4)], 8, IRON, axis="z")
        with s.at(0, 0, 93, rz=-24):
            s.box((-4, 0, 7), (22, 13, 13), HAZARD, top=("s", (0, -8)))
            s.box((8, -5, 8.5), (7, 6, 9), GLASS, top=HAZARD)
            s.box((-17, 0, 6), (6, 12, 9), IRON)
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
            s.box((tip[0], 0, -32), (3, 3, 5), HAZARD)
    return s


def gantry():
    s = Solid("rig_gantry", "The gantry over the south end of the drydock: four feet and the two rails its bridge goes to and fro on.")
    for x in (-2, 126):
        for y in (70, 140):
            s.box((x, y, 53.5), (6, 6, 89), PAINT, taper=(0.8, 0.8))
            s.box((x, y, DECK + 1.2), (8, 8, 2.4), CONCRETE)
        s.box((x, 105, 99), (7, 92, 5), HAZARD, top=IRON)
        bar(s, (x, 71, 60), (x, 90, 96), 1.4, PAINT_DARK)
        bar(s, (x, 139, 60), (x, 120, 96), 1.4, PAINT_DARK)
        s.tube([(x, 71, 34), (x, 139, 70)], 1.0, 3, STEEL_LIGHT)
        s.tube([(x, 139, 34), (x, 71, 70)], 1.0, 3, STEEL_LIGHT)
    # The frame at its south end stands firm.
    s.box((62, 150, 99), (131, 4, 5), PAINT)
    return s


def bridge():
    s = Solid("rig_bridge", "The bridge of the gantry, which rolls along its rails: two girders, a cab and lamps. Its origin is under its middle, on the water, x from the rig's.")
    for y in (-6, 6):
        s.box((62, y, 105), (138, 3, 6), HAZARD, top=("s", (0, -8)))
    for x in (-2, 126):
        s.box((x, 0, 103.2), (9, 20, 3.4), IRON)
    for k in range(9):
        s.box((6 + 14 * k, 0, 105), (1.4, 10, 1.6), STEEL_DARK)
    s.box((14, 13, 101), (12, 11, 11), CREAM, top=PAINT, bottom=IRON)
    s.box((14, 18.8, 101.6), (9, 0.6, 6), GLASS)
    s.box((20.3, 13, 101.6), (0.6, 8, 6), GLASS)
    for x in (40, 86):
        s.box((x, 0, 100.4), (7, 5, 2), IRON, bottom=LAMP)
    return s


def hook():
    s = Solid("rig_hook", "The trolley of the gantry's bridge, with its hook on two ropes. Its origin is its block.")
    s.box((0, 0, 18), (10, 15, 4), STEEL_DARK, top=IRON)
    for y in (-3, 3):
        s.tube([(0, y, 16), (0, y, -18)], 0.4, 3, IRON, ends=(False, False))
    s.box((0, 0, -21), (6, 9, 6), HAZARD)
    s.hoop((0, 0, -28), 3.4, 0.9, 8, STEEL_LIGHT, axis="x", start=0.62, end=1.38)
    return s


def mill():
    s = Solid("rig_mill", "The three blades of the rig's windmill, which turn about y.")
    s.lathe([(-4, 0, 0), (-2, 3.4, 3.4), (3, 3.4, 3.4)], 6, STEEL, axis="y")
    for turn in (0, 120, 240):
        with s.at(ry=turn):
            s.loft([
                [(-1.0, -0.8, 3), (1.0, -0.8, 3), (1.0, 0.8, 3), (-1.0, 0.8, 3)],
                [(-1.2, -0.9, 12), (4.6, 0.6, 12), (4.6, 1.2, 12), (-1.2, 0.2, 12)],
                [(-0.8, -0.4, 46), (1.6, 0.0, 46), (1.6, 0.4, 46), (-0.8, 0.1, 46)],
            ], lambda span, side: CREAM if span == 0 else ("O", (-170, 12)), ends=(None, PAINT))
    return s


def crate(s, center, size, key, ends):
    """A shipping crate: a box with ribs along its sides."""
    x, y, z = center
    a, b, c = size
    s.box(center, size, key, top=shifted(key, 0, -6))
    for side in (-1, 1):
        for k in range(5):
            s.box((x + side * (a / 2 + 0.25), y - b / 2 + b * (k + 0.5) / 5, z), (0.5, b / 11, c - 2), shifted(key, 0, -9))


def gear():
    s = Solid("rig_gear", "What stands on the rig's work deck: crates, a tank, the power plant, and the lamps under the top deck.")
    crate(s, (-113, 33, 18), (26, 22, 18), OXIDE, None)
    crate(s, (-113, 55, 18), (26, 22, 18), ("5", (30, -6)), None)
    # A tank on its side.
    with s.at(-84, 38, 15.5):
        s.lathe([(-13, 5, 5), (-10.5, 7, 7), (10.5, 7, 7), (13, 5, 5)], 8, CREAM, axis="y")
        for y in (-7, 7):
            s.box((0, y, -5), (12, 3, 3), IRON)
    # The power plant, with a grille and a stack.
    s.box((-82, 78, 15.5), (24, 20, 13), ("h", (30, -4)), top=STEEL_DARK)
    for k in range(5):
        s.box((-90 + k * 4, 67.7, 15), (2, 0.6, 7), IRON)
    s.tube([(-74, 78, 22), (-74, 78, 34)], 1.8, 6, IRON)
    # Lamps under the top deck, and a post of them on the open deck.
    for x, y in ((-86, -40), (-86, 40), (-60, 0)):
        s.box((x, y, TOP_UNDER - 4), (9, 4, 2.6), STEEL_DARK, bottom=LAMP)
    for y in (-88, 56):
        s.tube([(-13, y, DECK), (-13, y, 46), (-19, y, 49)], 1.0, 5, STEEL)
        s.box((-21, y, 48.4), (6, 4, 2), IRON, bottom=LAMP)
    return s


def desks():
    s = Solid("rig_desks", "Where one works on the rig: the chart table with its lamp, and the console of the drydock, which looks out over it.")
    s.box((-84, -11, 11.5), (12, 8, 5), WOOD)
    s.box((-84, -11, 15), (14, 10, 2), WOOD, top=("c", (-10, 0)))
    s.box((-84, -11, 16.1), (12.4, 8.6, 0.3), "8")
    for (x, y, wide, long), key in (((-84, -9, 8.2, 3.0), "6"), ((-86, -11.4, 6.6, 2.2), "5"), ((-82, -13, 7, 2.0), ("5", (18, -16)))):
        s.box((x, y, 16.35), (wide, long, 0.25), key)
    s.tube([(-90, -15, 16), (-90, -15, 27), (-86, -13, 28)], 0.6, 3, IRON)
    s.box((-85.4, -12.6, 27.4), (4, 3.4, 1.4), HAZARD, bottom=LAMP)
    # The console: its sloped front to the west, where one stands, two screens and a row
    # of handles.
    s.prism([(-1, 9), (5, 9), (5, 18), (3.2, 18), (-1, 14.6)], -38, -26, IRON, axis="y", ends=(STEEL_DARK, STEEL_DARK))
    s.quad((-0.7, -37, 15.05), (-0.7, -32.6, 15.05), (2.9, -32.6, 17.95), (2.9, -37, 17.95), lit(("6", (0, 12))))
    s.quad((-0.7, -31.6, 15.05), (-0.7, -27, 15.05), (2.9, -27, 17.95), (2.9, -31.6, 17.95), lit(("i", (0, 6))))
    for k in range(4):
        s.box((-1.4, -36 + k * 2.8, 13.4), (1.0, 0.8, 1.6), RED if k == 0 else HAZARD)
    s.box((4.4, -32, 22), (1.2, 11, 8), STEEL_DARK)
    s.box((3.7, -32, 22), (0.3, 9.4, 6.2), SCREEN)
    return s


def post():
    s = Solid("rig_post", "The tower of the rig's windmill.")
    with s.at(-118, 78, 0):
        s.lathe([(TOP, 4, 4), (TOP + 3, 3.4, 3.4), (150, 2, 2)], 6, CREAM, axis="z")
        s.box((0, -3, 152), (5, 13, 5), CREAM, top=PAINT)
    return s


# One that has more corners than the engine takes is cut in two: `NAME` and `NAME_2`.
SOLIDS = [part for whole in (
    legs_wet(), bars_wet(), ladders(False), legs(), ladders(True), deck(), fenders(), rails_low(), rails_top(), stairs(), top(), cabins(), mast(), dish(), crane(),
    gantry(), bridge(), hook(), post(), mill(), gear(), desks(),
) for part in pieces(whole.name, whole.note, whole.faces)]
