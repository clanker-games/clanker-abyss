"""The TENDER, the boat the crew starts on: `assets/boat.mesh`.

Its frame has its origin amidships on the waterline, the bow at +x and the
starboard side at +y. `docs/art.md` has the places a figure walks.
"""

from colors import *
from mesh import Solid, TAU, cut_rect
import math

# (x, half its beam, the keel, the rail's top, the deck)
STATIONS = [
    (-96, 24.0, -10, 14, 9),
    (-64, 26.0, -13, 14, 9),
    (0, 26.0, -14, 14.5, 9),
    (42, 24.0, -14, 17, 9),
    (42.1, 24.0, -14, 17, 15),
    (58, 17.5, -13, 20, 15),
    (70, 9.0, -9, 22.5, 15),
    (78, 1.6, 2, 24.5, 15),
]


def station(x, b, keel, top, deck):
    side = max(b - 1.8, 0.5)
    lean = 1.0 if x < 42 else 0.9
    low = 3.5 if keel < 2 else 7.0
    water = -1.0 if keel < 2 else 3.5
    half = [(b, top), (b * 0.985 * lean, low), (b * 0.93 * lean * lean, water), (b * 0.62 * lean * lean, keel * 0.72)]
    ring = [(x, -y, z) for y, z in half] + [(x, 0, keel)] + [(x, y, z) for y, z in reversed(half)]
    inner = deck if keel < 2 else top - 0.5
    ring += [(x, side, top), (x, side, inner), (x, -side, inner), (x, -side, top)]
    return ring


def hull_faces(solid, wanted, key):
    """The hull's loft, only the sides of its ring that `wanted` holds."""
    rings = [station(*s) for s in STATIONS]
    count = len(rings[0])
    for span in range(len(rings) - 1):
        near, far = rings[span], rings[span + 1]
        for side in range(count):
            if side in wanted:
                after = (side + 1) % count
                solid.quad(near[side], near[after], far[after], far[side], key, span, side)


PAINTED = (0, 7)
# Under the waterline: a solid of its own, since a camera over the water draws
# what is under it through the water and what is over it after.
WET = (2, 3, 4, 5)


def hull():
    s = Solid("boat_hull", "The TENDER's hull but its painted sides: bottom, decks, bulwarks and swim platform.")

    def key(span, side):
        if side in (1, 6):
            return CREAM
        if side == 10:
            return DECK if span < 3 else (STEEL_DARK if span == 3 else DECK)
        if side in (9, 11):
            return CREAM_DARK
        return STEEL

    hull_faces(s, [k for k in range(13) if k not in PAINTED and k not in WET], key)
    # The transom, open in its middle over the deck.
    x, b, keel, top, deck = STATIONS[0]
    ring = station(*STATIONS[0])
    s.fan([ring[2], ring[1], (x, -b * 0.99, deck), (x, b * 0.99, deck), ring[7], ring[6]], CREAM)
    for side in (-1, 1):
        s.box((x + 0.9, side * 15.2, (deck + top) / 2), (1.8, 17.2, top - deck), CREAM_DARK, top=STEEL)
    # The swim platform and the two steps up to the deck.
    s.box((-102, 0, 1.3), (12.5, 33, 1.8), DECK, bottom=IRON)
    for side in (-1, 1):
        s.box((-107.6, side * 10.5, 2.5), (1.2, 12, 0.7), HAZARD)
        s.box((-101, side * 11, -1.2), (9, 1.5, 3.4), IRON, taper=(1.3, 1.0))
    s.box((-97.6, 0, 3.9), (4.2, 12, 3.4), CREAM_DARK, top=STEEL)
    s.box((-96.7, 0, 7.0), (2.4, 12, 2.8), CREAM_DARK, top=STEEL)
    # Rubbing strake.
    for side in (-1, 1):
        s.tube([(-96, side * 24.4, 4.2), (-64, side * 26.3, 4.2), (0, side * 26.3, 4.2), (42, side * 24, 5.0), (58, side * 16.4, 6.5), (70, side * 8.4, 8.2)], 0.9, 4, RUBBER, phase=TAU / 8)
    return s


def keel():
    s = Solid("boat_keel", "The TENDER's hull under the water.")
    hull_faces(s, WET, lambda span, side: OXIDE)
    ring = station(*STATIONS[0])
    s.fan([ring[2], ring[3], ring[4], ring[5], ring[6]], OXIDE)
    return s


def paint(name, note, color):
    s = Solid(name, note)
    hull_faces(s, PAINTED, lambda span, side: color("r") if span % 2 == 0 else color("r"))
    # A slash of the lighter shade by the bow, and the roof's band.
    for side in (-1, 1):
        s.quad((10, side * 26.12, 5.4), (16, side * 25.9, 5.4), (24, side * 25.75, 13.6), (18, side * 25.95, 13.6), color("t"))
        s.quad((19, side * 25.75, 5.4), (22, side * 25.6, 5.4), (30, side * 25.45, 13.8), (27, side * 25.6, 13.8), color("t"))
    s.soft_box((23, 0, 33.6), (43, 37, 1.6), color("r"), cut=3, axis="z")
    return s


HOUSE = (4.0, 42.0, 16.0, 9.0, 31.0)


def house():
    s = Solid("boat_house", "The wheelhouse, open inside: walls with their windows cut, and the roof.")
    x0, x1, w, z0, z1 = HOUSE
    sill, head = 18.0, 27.0
    wall = CREAM
    # Side walls: under the window, over it, and the posts between.
    for side in (-1, 1):
        y = side * (w - 0.6)
        s.box(((x0 + x1) / 2, y, (z0 + sill) / 2), (x1 - x0, 1.2, sill - z0), wall)
        s.box(((x0 + x1) / 2, y, (head + z1) / 2), (x1 - x0, 1.2, z1 - head), wall)
        for x, wide in ((x0 + 3.5, 7.0), (22.5, 2.0), (x1 - 1.0, 2.0)):
            s.box((x, y, (sill + head) / 2), (wide, 1.2, head - sill), wall)
    # The front, its glass leaning ahead over the foredeck.
    s.box((x1 - 0.6, 0, (z0 + sill) / 2), (1.2, 2 * w - 2.4, sill - z0), wall)
    s.box((x1 - 0.6, 0, (head + z1) / 2), (1.2, 2 * w - 2.4, z1 - head), wall)
    for y in (-w + 1.7, -5, 5, w - 1.7):
        s.box((x1 - 0.6, y, (sill + head) / 2), (1.2, 1.2, head - sill), wall)
    # The aft wall, with the door 10 wide and 17 high.
    for side in (-1, 1):
        s.box((x0 + 0.6, side * (w + 5) / 2, (z0 + z1) / 2), (1.2, w - 5, z1 - z0), wall)
        s.box((x0 - 0.2, side * 5.3, z0 + 8.8), (1.0, 0.9, 17.6), STEEL_DARK)
    s.box((x0 + 0.6, 0, (z0 + 17 + z1) / 2), (1.2, 10, z1 - z0 - 17), wall)
    s.box((x0 - 0.2, 0, z0 + 17.5), (1.0, 11.4, 1.0), STEEL_DARK)
    # Floor and roof.
    s.box(((x0 + x1) / 2, 0, z0 + 0.1), (x1 - x0 - 2.4, 2 * w - 2.4, 0.4), IRON)
    s.soft_box((23, 0, 32), (45, 38, 1.8), CREAM_DARK, cut=3, axis="z")
    return s


def desks():
    s = Solid("boat_desks", "What stands in the wheelhouse: the helm's desk, the chart table with its chart, a seat, and the refit console under the starboard window.")
    # The helm: a desk, a sloped panel and two screens; then the chart table and a seat.
    s.box((38.4, 0, 13.4), (4.8, 22, 8.8), IRON)
    s.prism([(35.4, 17.6), (41, 17.6), (41, 20.2)], -11, 11, STEEL_DARK)
    for y in (-7.4, 7.4):
        s.quad((36.2, y - 2.6, 18.2), (36.2, y + 2.6, 18.2), (39.6, y + 2.6, 19.8), (39.6, y - 2.6, 19.8), lit(("6", (0, 12))))
    s.box((9.5, -12, 12.5), (8, 5, 7), WOOD, top=("c", (-10, 0)))
    # The chart on it: a pale sheet, the sea in three blues from the shallows to the deep.
    s.box((9.5, -12, 16.1), (7, 4, 0.3), "8")
    for (x, y, wide, long), key in (((9.6, -11.1, 4.4, 1.5), "6"), ((8.6, -12.2, 3.6, 1.1), "5"), ((10.4, -13.1, 3.8, 1.0), ("5", (18, -16)))):
        s.box((x, y, 16.3), (wide, long, 0.25), key)
    s.box((9.5, 12.6, 11), (9, 4, 4), ("h", (40, -8)))
    s.box((9.5, 14.3, 14.6), (9, 0.9, 4), ("h", (40, -8)))
    # The refit console under the starboard window, sloped to the aisle.
    s.prism([(11.9, 9), (14.8, 9), (14.8, 17), (11.2, 15.4), (11.2, 14.2)], 18, 26, IRON, axis="x", ends=(STEEL_DARK, STEEL_DARK))
    s.quad((23.4, 11.8, 15.85), (18.8, 11.8, 15.85), (18.8, 14.4, 17.0), (23.4, 14.4, 17.0), lit(("6", (0, 12))))
    for y in (12.3, 13.9):
        s.box((24.7, y, 15.4 + (y - 11.2) * 0.444 + 0.1), (1.0, 0.9, 0.5), RED if y < 13 else HAZARD)
    return s


def glass():
    s = Solid("boat_glass", "The wheelhouse's panes. Draw them only while the eye is outside: the engine has no clear glass.")
    x0, x1, w, _, _ = HOUSE
    for side in (-1, 1):
        y = side * (w - 0.3)
        for a, b in ((x0 + 7, 21.5), (23.5, x1 - 2)):
            third = a + (b - a) * 0.62
            s.quad((a, y, 18), (third, y, 18), (third + 3, y, 27), (a, y, 27), GLASS)
            s.quad((third, y, 18), (b, y, 18), (b, y, 27), (third + 3, y, 27), GLASS_LIGHT)
    for a, b in ((-13.7, -5.6), (-4.4, 4.4), (5.6, 13.7)):
        third = a + (b - a) * 0.55
        s.quad((x1 - 0.3, a, 18), (x1 - 0.3, third, 18), (x1 - 0.3, third + 2, 27), (x1 - 0.3, a, 27), GLASS)
        s.quad((x1 - 0.3, third, 18), (x1 - 0.3, b, 18), (x1 - 0.3, b, 27), (x1 - 0.3, third + 2, 27), GLASS_LIGHT)
    return s


def rails():
    s = Solid("boat_rails", "The TENDER's rails: round the bow, along the stern, and the ladder to the roof.")
    r = 0.55
    top = [(44, 23.2, 24), (58, 16.8, 27), (69, 8.6, 29.4), (75, 0, 30.6)]
    for side in (-1, 1):
        s.tube([(x, side * y, z) for x, y, z in top], r, 3, STEEL_LIGHT)
        for x, y, low, high in ((44, 23.2, 17, 24), (58, 16.8, 20, 27), (69, 8.6, 22.4, 29.4)):
            s.tube([(x, side * y, low), (x, side * y, high)], r, 3, STEEL_LIGHT)
    s.tube([(75, 0, 24), (75, 0, 30.6)], r, 3, STEEL_LIGHT)
    # The stern's rail, either side of the opening.
    for side in (-1, 1):
        s.tube([(-95.2, side * 7, 9), (-95.2, side * 7, 19), (-95.2, side * 22.6, 19), (-95.2, side * 22.6, 14)], r, 3, STEEL_LIGHT)
    # The rungs up the wheelhouse's aft wall to its roof.
    for k in range(6):
        s.box((2.6, 11.5, 13 + k * 3.6), (0.9, 5, 0.8), STEEL_LIGHT)
    for y in (9, 14):
        s.tube([(2.6, y, 10), (2.6, y, 36.5), (5.4, y, 36.5), (5.4, y, 33)], 0.45, 3, STEEL_LIGHT)
    return s


# Where her ladders are cut in two: what is under it is seen through the water alone, as
# her keel is, or it would be drawn over a sub that floats before it.
WATERLINE = -1


def ladder(top):
    s = Solid("boat_ladder_top", "What of the TENDER's stern ladder is out of the water, hung on her platform.") if top else Solid("boat_ladder", "The ladder at the TENDER's stern, what of it is in the water. It is a solid of its own so that a swimmer under the water sees it.")
    for side in (-1, 1):
        over = [(-106, side * 3.6, 2), (-106, side * 3.6, 9), (-108.6, side * 3.6, 9), (-108.6, side * 3.6, WATERLINE)]
        s.tube(over if top else [over[-1], (-108.6, side * 3.6, -20)], 0.7, 3, HAZARD)
    for z in (-14 + k * 3.8 for k in range(-1, 5)):
        if (z > WATERLINE) == top:
            s.box((-108.6, 0, z), (1.2, 7.2, 0.9), STEEL_LIGHT)
    return s


def rope(top):
    s = Solid("boat_rope_top", "What of a ladder of rope is out of the water, over the TENDER's side at +y from her bulwark. The other side's is this one turned half round.") if top else Solid("boat_rope", "A ladder of rope at the TENDER's side at +y, where one climbs aboard: what of it is in the water. The other side's is this one turned half round.")
    for off in (-3.6, 3.6):
        over = [(off, 24.4, 12.4), (off, 24.4, 14.9), (off, 26.8, 14.9), (off, 27.7, 4.2), (off, 27.7, WATERLINE)]
        s.tube(over if top else [over[-1], (off, 27.7, -19)], 0.6, 3, HAZARD)
    for z in (-17.6 + k * 3.8 for k in range(8)):
        if (z > WATERLINE) == top:
            s.box((0, 27.7, z), (8.6, 1.2, 1.0), CREAM, bottom=STEEL_LIGHT)
    return s


def gear():
    s = Solid("boat_gear", "What is fixed to the TENDER's roof and foredeck: mast, lamps, panels, hatch and winch.")
    # The mast on the roof, with a yard, two lamps and an aerial.
    s.prism([(10, 34), (17, 34), (14.4, 50), (12.4, 50)], -1.3, 1.3, STEEL_DARK)
    s.box((13.4, 0, 45), (1.2, 16, 1.0), STEEL)
    s.tube([(13.4, 6.5, 45), (13.4, 7, 61)], [0.45, 0.2], 3, STEEL_LIGHT)
    s.gem((13.4, -7.4, 46.4), 1.3, RED)
    s.gem((13.4, 0, 51.4), 1.5, LAMP)
    for y in (-13, 13):
        with s.at(41.5, y, 36.6):
            s.lathe([(-2, 1.6, 1.6), (2.4, 2.5, 2.5)], 6, STEEL_DARK, ends=(None, LAMP))
            s.box((0, 0, -2.4), (1.2, 1.2, 2), IRON)
    # Panels that drink the sun, and a vent.
    for x in (24.5, 33.5):
        s.box((x, 0, 35.2), (7.6, 19, 0.8), BLACK, top=("5", (60, -26)))
    s.soft_box((8, 11, 36.2), (4, 4, 4), CREAM_DARK, axis="z")
    # The foredeck: a round hatch, a winch, an anchor's line and bollards.
    s.lathe([(15, 5.4, 5.4, 53, 0), (16.6, 5.0, 5.0, 53, 0)], 8, STEEL, axis="z", ends=(None, STEEL_LIGHT))
    s.box((53, 0, 17), (6, 1.2, 0.8), HAZARD)
    with s.at(64.5, 0, 17.2):
        s.lathe([(-3.4, 2.6, 2.6), (-2.8, 1.5, 1.5), (2.8, 1.5, 1.5), (3.4, 2.6, 2.6)], 6, IRON, axis="y")
    return s


def stores():
    s = Solid("boat_stores", "What lies on the TENDER's aft deck: bollards, air bottles, crates and the lines round where drops land.")
    for x, y, z in ((-90, 21, 9), (-90, -21, 9), (47, 17, 15), (47, -17, 15)):
        s.lathe([(z, 1.2, 1.2, x, y), (z + 2.4, 1.2, 1.2, x, y), (z + 2.6, 1.9, 1.9, x, y), (z + 3.6, 1.7, 1.7, x, y)], 5, BLACK, axis="z")
    # Air bottles racked against the port bulwark, and stores.
    for k in range(4):
        x = -26 - k * 4.4
        s.lathe([(9, 1.8, 1.8, x, -21), (17, 1.8, 1.8, x, -21), (18.6, 0.9, 0.9, x, -21), (20, 0.9, 0.9, x, -21)], 6, ORANGE if k % 2 else HAZARD, axis="z")
    s.box((-32.6, -21, 15), (18.6, 4.6, 0.9), IRON)
    s.box((-58, 18.5, 12.5), (10, 8, 7), ("i", (40, -10)), top=("i", (40, 0)))
    s.box((-58, 18.5, 13), (2, 8.4, 7.4), IRON)
    s.box((-49, 20, 11.5), (6, 6, 5), WOOD, top=("c", (-10, 0)))
    # Lines painted on the aft deck where drops are landed.
    for a, b in (((-56, -9), (-20, -9)), ((-56, 9), (-20, 9))):
        s.box(((a[0] + b[0]) / 2, a[1], 9.1), (36, 1.2, 0.3), HAZARD)
    # Where one stands by the PIKE that hangs over the starboard side, and boards her.
    s.box((-80, 21.8, 9.1), (13, 2.0, 0.3), HAZARD)
    for x in (-56, -20):
        s.box((x, 0, 9.1), (1.2, 19.2, 0.3), HAZARD)
    return s


def ring():
    s = Solid("life_ring", "A life ring, flat to y: two hang on the wheelhouse, at (7.5, 16.8, 22.5) and (7.5, -16.8, 22.5).")
    s.hoop((0, 0, 0), 2.7, 0.75, 8, lambda span, _side: RED if span % 2 else CREAM, axis="y")
    return s


def screw():
    s = Solid("boat_screw", "The TENDER's screw, which the game spins about x, at (-90, 0, -8).")
    s.lathe([(-2.4, 0, 0), (-1, 1.2, 1.2), (1.6, 1.2, 1.2)], 5, RUST_LIGHT)
    for blade in range(4):
        with s.at(rx=90 * blade):
            s.quad((0.6, -0.4, 1), (-0.8, 0.6, 1), (-1.4, 2.6, 5.4), (1.2, -1.8, 5.8), RUST_LIGHT)
    return s


def radar():
    s = Solid("boat_radar", "The mast's radar bar, which the game turns about z, at (13.4, 0, 53.5).")
    s.box((0, 0, 0.8), (1.6, 13, 1.8), CREAM, taper=(0.7, 1.0))
    s.box((0, 0, -0.6), (1.4, 1.4, 1.6), IRON)
    return s


def wheel():
    s = Solid("boat_wheel", "The helm's wheel, which the game turns about x, at (35, 0, 19).")
    s.hoop((0, 0, 0), 2.6, 0.4, 8, BLACK)
    for k in range(3):
        with s.at(rx=60 * k):
            s.box((0, 0, 0), (0.6, 0.6, 5), STEEL)
    return s


def crane():
    s = Solid("boat_crane", "The aft deck's crane, its foot on the deck, its arm along +x: the game turns it about z.")
    s.lathe([(0, 3.4, 3.4), (1.6, 3.0, 3.0), (2, 1.9, 1.9), (17, 1.6, 1.6)], 6, HAZARD, axis="z")
    s.box((0, 0, 9.5), (4.6, 4.6, 3), IRON)
    s.prism([(-4, 16), (1, 15.4), (30, 25.4), (30, 27.2), (-4, 19)], -1.4, 1.4, HAZARD)
    s.box((-4.5, 0, 17), (4, 5, 4.6), IRON)
    s.box((-4.5, 0, 19.5), (4.4, 1.4, 0.7), HAZARD)
    s.tube([(3, 0, 10.5), (14, 0, 20)], 0.8, 4, STEEL_LIGHT)
    with s.at(29.5, 0, 25.6):
        s.lathe([(-1.8, 1.7, 1.7), (1.8, 1.7, 1.7)], 6, IRON, axis="y")
    return s


def davit():
    s = Solid("boat_davit", "The davit that a PIKE hangs from, its foot on the aft deck, its arm along +x to a sheave 28 out and 33 up, with a lamp on its head: the game turns it over the starboard side.")
    s.lathe([(0, 3.0, 3.0), (1.6, 2.8, 2.8), (1.6, 2.6, 2.6), (24, 2.2, 2.2)], 6, HAZARD, axis="z", ends=(None, HAZARD))
    s.box((0, 0, 7), (6, 6, 6), IRON, top=STEEL_DARK)
    s.box((0, 0, 22), (5.4, 5.4, 3.4), STEEL_DARK)
    # The arm and the brace under it. Nothing of it reaches over the deck behind the
    # column: the eye of one who stands amidships is there.
    s.prism([(-2.4, 19.6), (0, 19.6), (28, 32.0), (28, 34.0), (-1, 25.4), (-2.4, 24.6)], -1.5, 1.5, HAZARD)
    s.tube([(2.2, 0, 11), (15, 0, 26)], 0.9, 4, STEEL_LIGHT)
    with s.at(27.6, 0, 32.6):
        s.lathe([(-2.0, 2.0, 2.0), (2.0, 2.0, 2.0)], 6, IRON, axis="y")
    # Its lamp, over the deck and what hangs there.
    s.box((0, 0, 27), (1.0, 1.0, 12), STEEL)
    s.gem((0, 0, 35), 1.7, LAMP)
    return s


def hook():
    s = Solid("boat_hook", "A crane's hook, its origin where the line holds it.")
    s.box((0, 0, -1.6), (2, 1.6, 2.6), HAZARD)
    s.tube([(0, 0, -2.6), (0, 0, -4.4), (1.4, 0, -5.8), (2.6, 0, -4.6)], [0.5, 0.6, 0.5, 0.15], 4, STEEL)
    return s


SOLIDS = [hull(), keel(), *paints("boat_paint", "The TENDER's painted sides and roof.", paint), house(), desks(), glass(), rails(), ladder(False), ladder(True), rope(False), rope(True), gear(), stores(), ring(), screw(), radar(), wheel(), crane(), davit(), hook()]
