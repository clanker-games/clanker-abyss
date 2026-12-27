"""The MARLIN, the armed fishing boat: in `assets/marlin.mesh`.

Her frame has its origin amidships on the waterline, the bow at +x and the
starboard side at +y: 122 long and 34 wide. `src/marlin.rs` has the places a
figure walks and where each gun stands: change both together.
"""

import math

from colors import *
from mesh import Solid, TAU

# (x, half her beam, the keel, the rail's top, the deck)
STATIONS = [
    (-58, 15.6, -7, 11.6, 7),
    (-30, 17.0, -9, 11.8, 7),
    (12, 17.0, -10, 12.6, 7),
    (34, 15.4, -10, 14.6, 7),
    (34.1, 15.4, -10, 14.6, 11),
    (48, 10.6, -8.5, 17.4, 11),
    (58, 5.2, -5, 19.8, 11),
    (65, 0.9, 3, 21.6, 11),
]


def station(x, b, keel, top, deck):
    side = max(b - 1.6, 0.4)
    flare = 1.0 if x < 30 else 0.86
    low = 2.6 if keel < 2 else 7.0
    water = -1.0 if keel < 2 else 4.0
    half = [(b, top), (b * 0.98 * flare, low + (top - low) * 0.35), (b * 0.94 * flare * flare, water), (b * 0.6 * flare * flare, keel * 0.7)]
    ring = [(x, -y, z) for y, z in half] + [(x, 0, keel)] + [(x, y, z) for y, z in reversed(half)]
    inner = deck if keel < 2 else top - 0.5
    return ring + [(x, side, top), (x, side, inner), (x, -side, inner), (x, -side, top)]


def hull_faces(solid, wanted, key):
    rings = [station(*s) for s in STATIONS]
    count = len(rings[0])
    for span in range(len(rings) - 1):
        near, far = rings[span], rings[span + 1]
        for side in range(count):
            if side in wanted:
                after = (side + 1) % count
                solid.quad(near[side], near[after], far[after], far[side], key, span, side)


PAINTED = (0, 7)
# Under the water: a solid of its own, as the TENDER's is.
WET = (2, 3, 4, 5)


def hull():
    s = Solid("marlin_hull", "The MARLIN's hull but her painted sides: decks, bulwarks and transom.")

    def key(span, side):
        if side in (1, 6):
            return CREAM
        if side == 10:
            return STEEL_DARK if span == 3 else DECK
        if side in (9, 11):
            return CREAM_DARK
        return STEEL

    hull_faces(s, [k for k in range(13) if k not in PAINTED and k not in WET], key)
    x, b, _, top, deck = STATIONS[0]
    ring = station(*STATIONS[0])
    s.fan([ring[2], ring[1], ring[0], ring[8], ring[7], ring[6]], CREAM)
    s.box((x + 0.9, 0, (deck + top) / 2), (1.8, 2 * b - 3.2, top - deck), CREAM_DARK, top=STEEL)
    # The rubber along her sides, and mats where the crew stands to a gun.
    for side in (-1, 1):
        s.tube([(-58, side * 16.0, 4.4), (-30, side * 17.3, 4.6), (12, side * 17.2, 5.2), (34, side * 14.8, 6.4), (48, side * 9.4, 8.4), (59, side * 4.0, 10.6)], 0.8, 4, RUBBER, phase=TAU / 8)
        s.box((-24, side * 7.6, 7.1), (10, 7, 0.3), BLACK)
    s.box((38.5, 0, 11.1), (7, 13, 0.3), BLACK)
    s.box((-38.5, 0, 7.1), (6, 11, 0.3), BLACK)
    # The hatch of the fish hold, amidships, bolted flush.
    s.box((-24, 0, 7.2), (14, 7.5, 0.5), STEEL, top=CREAM_DARK)
    s.box((-24, 0, 7.6), (1.0, 5, 0.4), HAZARD)
    return s


def keel():
    s = Solid("marlin_keel", "The MARLIN's hull under the water, her two screws' shafts and her rudders.")
    hull_faces(s, WET, lambda span, side: OXIDE if side in (3, 4) else shifted(OXIDE, 0, 5))
    ring = station(*STATIONS[0])
    s.fan([ring[2], ring[3], ring[4], ring[5], ring[6]], OXIDE)
    for side in (-1, 1):
        s.tube([(-38, side * 7, -7.4), (-55, side * 7, -9.6)], 0.8, 5, STEEL_DARK)
        s.prism([(-61, -4), (-57.4, -4), (-58, -13), (-61, -12)], side * 7 - 0.5, side * 7 + 0.5, IRON)
    return s


def paint(name, note, color):
    s = Solid(name, note)
    hull_faces(s, PAINTED, lambda span, side: color("r") if span not in (3, 4) else color("q"))
    # A bill along the bow: two pale slashes that run to her stem.
    for side in (-1, 1):
        s.quad((12, side * 17.16, 7.4), (12, side * 17.2, 9.4), (34, side * 15.5, 11.4), (34, side * 15.0, 8.4), color("t"))
        s.quad((34, side * 15.0, 8.8), (34, side * 15.5, 11.4), (50, side * 9.7, 14.6), (50, side * 9.3, 13.2), color("t"))
        s.quad((-52, side * 16.2, 8.2), (-52, side * 16.3, 9.8), (-34, side * 17.1, 9.8), (-37, side * 17.0, 8.2), color("t"))
    # The roof over her helm.
    s.soft_box((5, 0, 28.8), (30, 23, 1.6), color("r"), cut=3, axis="z")
    s.box((5, 0, 29.8), (20, 13, 0.5), color("q"))
    return s


def top():
    s = Solid("marlin_top", "The MARLIN's helm under its roof: the console, the seat with the pump in its back, the roof's posts, and the frame over her stern.")
    # The console, sloped to the helmsman, with two screens and the throttles.
    s.box((13.4, 0, 11.6), (9.2, 11.6, 9.2), CREAM, top=CREAM_DARK, taper=(0.92, 0.96))
    s.prism([(8.2, 15.6), (13, 15.6), (13, 18.6), (11, 18.6)], -5.6, 5.6, IRON)
    for y in (-3.0, 3.0):
        s.quad((8.6, y - 2.1, 16.0), (8.6, y + 2.1, 16.0), (10.7, y + 2.1, 18.3), (10.7, y - 2.1, 18.3), lit(("6", (0, 12))))
    for y in (4.4, 5.2):
        s.tube([(8.0, y, 15.4), (6.8, y, 17.4)], 0.3, 4, STEEL)
        s.gem((6.8, y, 17.6), 0.6, RED)
    # The seat one leans on, and in its back the pump and the tools.
    s.box((-4.6, 0, 10.0), (4.6, 10, 6), CREAM_DARK, top=RUBBER)
    s.box((-3.4, 0, 14.2), (1.6, 9.6, 2.8), RUBBER)
    s.box((-7.1, 0, 10.2), (0.8, 8.6, 5.0), IRON)
    with s.at(-7.6, -2.2, 10.4):
        s.lathe([(0, 1.7, 1.7), (-1.0, 1.7, 1.7), (-1.4, 0.9, 0.9)], 8, HAZARD, ends=(None, STEEL_LIGHT))
    s.box((-7.8, 2.4, 11.4), (0.7, 2.6, 1.6), RED)
    s.box((-7.8, 2.4, 9.0), (0.7, 2.6, 1.6), LAMP)
    # The roof's posts, off the console and off the seat, so that one walks by.
    for y in (-5.0, 5.0):
        s.tube([(16.6, y, 15.6), (17.0, y * 1.5, 28.2)], 0.65, 4, STEEL_LIGHT)
        s.tube([(9.6, y, 18.4), (8.0, y * 1.5, 28.2)], 0.5, 4, STEEL_LIGHT)
        s.tube([(-4.6, y, 12.8), (-6.4, y * 1.5, 28.2)], 0.65, 4, STEEL_LIGHT)
    # On the roof: a lamp ahead, one astern, and a whip aerial.
    for x, turn in ((19.4, 0), (-9.0, 180)):
        for y in (-5, 5):
            with s.at(x, y, 31.0, rz=turn):
                s.lathe([(-1.8, 1.0, 1.0), (1.8, 1.4, 1.4)], 6, IRON, ends=(None, LAMP))
    s.tube([(-4, 8, 29.4), (-6, 8.4, 47)], [0.35, 0.1], 3, STEEL_LIGHT)
    s.lathe([(29.6, 3.2, 3.2, 4, 0), (31.6, 2.6, 2.6, 4, 0), (32.4, 0, 0, 4, 0)], 8, CREAM, axis="z")
    return s


def frame():
    s = Solid("marlin_frame", "The frame over the MARLIN's stern that the call's line runs over, to a sheave at (-64, 0, 31), and the winch's cheeks.")
    for side in (-1, 1):
        s.tube([(-52, side * 12.6, 7), (-55.5, side * 10.4, 25), (-62, side * 5.4, 33)], [1.3, 1.1, 0.9], 5, HAZARD)
        s.tube([(-45, side * 13.4, 7), (-55.5, side * 10.4, 24)], 0.7, 4, STEEL)
        s.box((-52, side * 12.6, 7.5), (4.4, 4.4, 1.2), IRON)
        # The winch stands on two cheeks.
        s.prism([(-50.4, 7), (-44.4, 7), (-46, 13.4), (-49, 13.4)], side * 4.0 - 0.5, side * 4.0 + 0.5, IRON)
    s.tube([(-62, -6, 33), (-62, 6, 33)], 0.9, 5, HAZARD)
    with s.at(-63.6, 0, 31.4):
        s.lathe([(-1.0, 2.1, 2.1), (-0.4, 1.4, 1.4), (0.4, 1.4, 1.4), (1.0, 2.1, 2.1)], 8, IRON, axis="y")
    s.gem((-62, 5.4, 35.2), 1.1, LAMP)
    s.gem((-62, -5.4, 35.2), 1.1, ("v", (0, 10)))
    # What the winch is worked by: two levers and a dial that is lit.
    s.box((-43.4, 0, 9.8), (1.6, 7, 5.6), STEEL_DARK)
    s.quad((-42.5, -2.0, 11.0), (-42.5, 2.0, 11.0), (-43.0, 2.0, 13.2), (-43.0, -2.0, 13.2), lit(("6", (0, 12))))
    for y in (-2.8, 2.8):
        s.tube([(-43.0, y, 12.4), (-41.6, y, 15.0)], 0.3, 4, STEEL)
        s.gem((-41.6, y, 15.2), 0.6, HAZARD)
    return s


def rails():
    s = Solid("marlin_rails", "The MARLIN's rails round the bow, and the rods in their holders along her sides.")
    r = 0.45
    rail = [(36, 14.0, 21), (48, 10.0, 23.4), (57, 5.4, 25.6), (62.6, 0, 26.6)]
    for side in (-1, 1):
        s.tube([(x, side * y, z) for x, y, z in rail], r, 3, STEEL_LIGHT)
        for x, y, z in rail[:3]:
            s.tube([(x, side * y, z - 6), (x, side * y, z)], r, 3, STEEL_LIGHT)
        # Rods in their holders along the bulwark, their tips bent out.
        for x in (-6, 0, 6):
            s.tube([(x, side * 15.9, 11), (x - 2, side * 17.4, 17), (x - 6, side * 21, 31)], [0.5, 0.35, 0.1], 3, BLACK)
            s.gem((x - 0.6, side * 16.6, 14), 0.9, HAZARD)
    s.tube([(62.6, 0, 21), (62.6, 0, 26.6)], r, 3, STEEL_LIGHT)
    return s


def gear():
    s = Solid("marlin_gear", "What is fixed to the MARLIN's decks: the box of chum, the rack of the depth charges, cleats and the guns' stands.")
    for side in (-1, 1):
        s.box((26, side * 15.6, 13.4), (4, 1.0, 1.0), BLACK)
        # The stand of a repeater.
        s.lathe([(7, 2.4, 2.4, -24, side * 13.4), (8.4, 1.9, 1.9, -24, side * 13.4), (14.2, 1.2, 1.2, -24, side * 13.4)], 6, STEEL_DARK, axis="z", ends=(None, IRON))
    # The harpoon gun's, on the foredeck.
    s.lathe([(11, 3.6, 3.6, 44, 0), (12.6, 3.0, 3.0, 44, 0), (13.0, 1.9, 1.9, 44, 0), (18.4, 1.6, 1.6, 44, 0)], 8, STEEL_DARK, axis="z", ends=(None, IRON))
    # To starboard aft the box of chum, its lid propped open on what is in it.
    s.box((-49, 12.4, 9.4), (12, 4.6, 4.8), CREAM, top=("v", (-6, -14)))
    s.box((-49, 14.6, 13.4), (12, 0.8, 4.6), CREAM_DARK)
    for x, y in ((-52.4, 12.0), (-49, 12.8), (-46, 11.8)):
        s.gem((x, y, 12.0), (1.6, 1.3, 0.8), ("v", (4, -6)))
    # To port the rack the depth charges roll off by.
    for y in (-14.2, -10.2):
        s.box((-48, y, 8.4), (18, 0.8, 2.0), HAZARD)
    for x in (-41, -55):
        s.box((x, -12.2, 7.8), (0.9, 4.4, 1.0), IRON)
    return s


def glass():
    s = Solid("marlin_glass", "The screen before the MARLIN's helm.")
    s.quad((14.6, -5.8, 16.4), (14.6, 5.8, 16.4), (12.4, 5.2, 21.6), (12.4, -5.2, 21.6), GLASS_LIGHT)
    for side in (-1, 1):
        s.quad((14.6, side * 5.8, 16.4), (9.6, side * 6.0, 16.4), (9.0, side * 5.4, 19.8), (12.4, side * 5.2, 21.6), GLASS)
    return s


# As on the TENDER, what is under this is seen through the water alone.
WATERLINE = -1


def ladder(over):
    s = Solid("marlin_ladder_top", "What of the MARLIN's ladder is out of the water, over her side at +y. The other side's is this one turned half round.") if over else Solid("marlin_ladder", "The ladder over the MARLIN's side at +y: what of it is in the water.")
    for off in (-3.2, 3.2):
        path = [(off, 15.0, 10.4), (off, 15.0, 12.8), (off, 17.6, 12.8), (off, 18.4, 4.0), (off, 18.4, WATERLINE)]
        s.tube(path if over else [path[-1], (off, 18.4, -15)], 0.55, 3, HAZARD)
    for z in (-13.4 + k * 3.8 for k in range(7)):
        if (z > WATERLINE) == over:
            s.box((0, 18.4, z), (7.4, 1.1, 0.9), CREAM, bottom=STEEL_LIGHT)
    return s


def harpoon():
    s = Solid("marlin_harpoon", "The harpoon gun but its stand, its origin where it turns, at (44, 0, 20.4), its muzzle 13 ahead. A hand holds a grip at (-7.4, 2.2, -0.4) and at (-7.4, -2.2, -0.4).")
    # The yoke, the breech and the barrel, open along its top.
    for side in (-1, 1):
        s.prism([(-1.6, -2.0), (1.6, -2.0), (1.1, 1.2), (-1.1, 1.2)], side * 2.0 - 0.35, side * 2.0 + 0.35, IRON)
    s.box((-2.4, 0, 0.2), (6.4, 3.0, 3.0), STEEL_DARK, top=STEEL)
    s.lathe([(0.6, 1.5, 1.5), (9.6, 1.2, 1.2), (9.6, 1.6, 1.6), (12.4, 1.6, 1.6)], 6, STEEL, ends=(None, BLACK))
    s.box((5.2, 0, 1.6), (8.6, 0.7, 0.5), HAZARD)
    # The drum of line under the barrel.
    with s.at(4.6, 0, -2.2):
        s.lathe([(-1.9, 1.9, 1.9), (-1.5, 1.4, 1.4), (1.5, 1.4, 1.4), (1.9, 1.9, 1.9)], 8, lambda span, _side: CREAM if span == 1 else IRON, axis="y")
    # A plate before the gunner, with a slot to see by.
    for side in (-1, 1):
        s.prism([(-3.4, -2.2), (-2.8, -2.2), (-4.2, 5.4), (-4.8, 5.4)], side * 1.7, side * 5.4, STEEL_LIGHT)
        s.tube([(-5.0, side * 0.9, -0.2), (-6.4, side * 2.2, -0.4), (-8.0, side * 2.2, -0.4)], 0.42, 5, RUBBER)
    return s


def spear():
    s = Solid("marlin_spear", "A harpoon, loaded in the gun or on its way: its origin at its tail, its head 21 ahead.")
    s.tube([(0, 0, 0), (17.4, 0, 0)], 0.45, 5, STEEL_LIGHT)
    s.lathe([(16.6, 0.8, 0.8), (17.8, 1.0, 1.0), (21.6, 0, 0)], 4, HAZARD)
    for turn in (0, 90, 180, 270):
        with s.at(rx=turn + 45):
            s.flat((18.4, 0, 0.4), (14.6, 0, 2.3), (16.0, 0, 0.4), STEEL)
    s.hoop((1.0, 0, 0), 0.9, 0.18, 6, HAZARD, axis="y")
    return s


def repeater():
    s = Solid("marlin_repeater", "A repeating gun but its stand, its origin where it turns, at (-24, 13.4, 16) and the same to port, its muzzles 12 ahead. A hand holds a grip at (-5.8, 1.9, -0.2) and at (-5.8, -1.9, -0.2).")
    for side in (-1, 1):
        s.prism([(-1.2, -1.9), (1.2, -1.9), (0.8, 0.8), (-0.8, 0.8)], side * 2.3 - 0.3, side * 2.3 + 0.3, IRON)
        with s.at(0, side * 1.05, 0.5):
            s.lathe([(-3.2, 0.95, 0.95), (3.0, 0.95, 0.95), (3.2, 0.6, 0.6), (11.0, 0.5, 0.5), (11.0, 0.8, 0.8), (12.2, 0.8, 0.8)], 6, lambda span, _side: STEEL_DARK if span < 2 else STEEL, ends=(None, BLACK))
        s.tube([(-3.4, side * 0.8, 0), (-4.8, side * 1.9, -0.2), (-6.4, side * 1.9, -0.2)], 0.36, 5, RUBBER)
    s.box((-1.0, 0, 0.4), (4.6, 1.8, 2.2), IRON)
    # The belt's box on its left, and a small shield.
    s.box((-0.6, -3.7, 0.2), (3.6, 2.2, 3.2), ("i", (40, -10)), top=("i", (40, 0)))
    s.prism([(1.6, -1.6), (2.1, -1.6), (1.2, 4.0), (0.7, 4.0)], -4.6, -2.0, STEEL_LIGHT)
    s.prism([(1.6, -1.6), (2.1, -1.6), (1.2, 4.0), (0.7, 4.0)], 2.0, 4.6, STEEL_LIGHT)
    s.hoop((2.4, 0, 3.0), 1.0, 0.16, 6, HAZARD)
    return s


def drum():
    s = Solid("marlin_drum", "The winch's drum with its line, which the game turns about y, at (-47.4, 0, 11).")
    s.lathe([(-3.4, 2.7, 2.7), (-2.9, 2.0, 2.0), (2.9, 2.0, 2.0), (3.4, 2.7, 2.7)], 8, lambda span, side: (CREAM if side % 2 else CREAM_DARK) if span == 1 else HAZARD, axis="y")
    return s


def screw():
    s = Solid("marlin_screw", "One of the MARLIN's two screws, which the game spins about x, at (-55.6, 7, -9.7) and the same to port.")
    s.lathe([(-1.6, 0, 0), (-0.6, 0.9, 0.9), (1.2, 0.9, 0.9)], 5, RUST_LIGHT)
    for blade in range(3):
        with s.at(rx=120 * blade):
            s.quad((0.4, -0.3, 0.7), (-0.5, 0.4, 0.7), (-0.9, 1.7, 3.6), (0.8, -1.2, 3.8), RUST_LIGHT)
    return s


def pot():
    s = Solid("marlin_pot", "The call: a cage for chum round a beating drum, its origin where the line holds it. A lamp on its foot.")
    s.tube([(0, 0, 0), (0, 0, -2.2)], 0.4, 4, STEEL)
    s.lathe([(-2.0, 0.8, 0.8), (-3.0, 2.6, 2.6)], 8, IRON, axis="z", ends=(False, False))
    for k in range(8):
        angle = TAU * k / 8
        x, y = math.cos(angle) * 2.6, math.sin(angle) * 2.6
        s.tube([(x, y, -3.0), (x, y, -9.0)], 0.28, 3, HAZARD if k % 2 else STEEL_LIGHT)
    s.lathe([(-8.4, 1.8, 1.8), (-3.6, 1.8, 1.8)], 6, ("v", (-6, -14)), axis="z")
    s.lathe([(-10.0, 1.6, 1.6), (-9.0, 2.8, 2.8), (-8.6, 2.8, 2.8)], 8, IRON, axis="z")
    s.gem((0, 0, -10.6), 1.1, LAMP)
    return s


def bait():
    s = Solid("marlin_bait", "The big bait on its hook, a slab off something from the deep: its origin where the line holds it.")
    s.tube([(0, 0, 0), (0, 0, -9), (1.8, 0, -11.4), (4.2, 0, -10.4), (4.4, 0, -8.2)], [0.5, 0.5, 0.55, 0.45, 0.1], 4, STEEL_LIGHT)
    s.loft([
        [(-3.0, -1.2, -4.0), (0.4, -1.8, -3.2), (3.0, -1.0, -4.4), (3.0, 1.0, -4.4), (0.4, 1.8, -3.2), (-3.0, 1.2, -4.0)],
        [(-4.6, -2.0, -8.0), (0.2, -3.0, -8.0), (4.4, -1.8, -8.4), (4.4, 1.8, -8.4), (0.2, 3.0, -8.0), (-4.6, 2.0, -8.0)],
        [(-3.6, -1.6, -13.0), (0.0, -2.4, -13.6), (3.4, -1.4, -13.0), (3.4, 1.4, -13.0), (0.0, 2.4, -13.6), (-3.6, 1.6, -13.0)],
        [(-0.8, -0.4, -17.0), (0.0, -0.6, -17.4), (0.8, -0.4, -17.0), (0.8, 0.4, -17.0), (0.0, 0.6, -17.4), (-0.8, 0.4, -17.0)],
    ], lambda span, side: ("v", (0, -4)) if side in (0, 1) else (("w", (0, 6)) if side == 4 else ("1", (0, 6))))
    # The bone in it.
    s.lathe([(-3.6, 0.9, 0.9), (-2.4, 0.8, 0.8)], 6, CREAM, axis="z")
    s.mottle(2)
    return s


def charge():
    s = Solid("marlin_charge", "A depth charge: a drum on its side, its axis along y.")
    s.lathe([(-1.9, 1.5, 1.5), (-1.6, 1.8, 1.8), (-0.5, 1.8, 1.8), (0.5, 1.8, 1.8), (1.6, 1.8, 1.8), (1.9, 1.5, 1.5)], 8, lambda span, _side: RED if span == 2 else STEEL_DARK, axis="y", ends=(HAZARD, HAZARD))
    return s


SOLIDS = [
    hull(),
    keel(),
    *paints("marlin_paint", "The MARLIN's painted sides and the roof over her helm.", paint),
    top(),
    frame(),
    rails(),
    gear(),
    glass(),
    ladder(False),
    ladder(True),
    harpoon(),
    spear(),
    repeater(),
    drum(),
    screw(),
    pot(),
    bait(),
    charge(),
]
