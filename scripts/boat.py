"""Writes assets/boat.mesh: the TENDER, the boat the crew starts on.

Run it from the game's folder: `python scripts/boat.py`. The measures are those
of `src/boat.rs`, whose boxes are what a diver walks on: change both together.
+x is the bow, +y starboard, z up from the water. What is under the water is a
solid of its own, since a camera over the water draws it through the water.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import models  # noqa: E402

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "boat.mesh")

DECK = 11.0


class Solid(models.Solid):
    """A solid whose faces share the corners they meet at: a solid may have at
    most 256."""

    def corner(self, x, y, z):
        at = (round(x, 2), round(y, 2), round(z, 2))
        if at in self.corners:
            return self.corners.index(at)
        self.corners.append(at)
        return len(self.corners) - 1


# The hull's half width at stations along it: at the deck, at the water, at
# the bilge, and the height of the bilge.
RIBS = [
    (-70, 24, 22.5, 17, -8.0),
    (-30, 24, 23, 19, -10.0),
    (10, 24, 22.5, 18, -10.0),
    (40, 20.5, 17.5, 12, -9.0),
    (60, 11.5, 8.0, 4.5, -7.5),
]
BOW = [(78, DECK + 1.5), (73, 0.0), (66, -6.5)]


def quad(s, a, b, c, d, key, nudge=None):
    ids = [s.corner(*p) for p in (a, b, c, d)]
    s.tri(ids[0], ids[1], ids[2], key, nudge)
    s.tri(ids[0], ids[2], ids[3], key, nudge)


def box(s, x, y, z, key, top=None, nudge=None):
    (x0, x1), (y0, y1), (z0, z1) = x, y, z
    top = top or key
    quad(s, (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1), top, nudge)
    quad(s, (x0, y0, z0), (x0, y1, z0), (x1, y1, z0), (x1, y0, z0), key, nudge)
    quad(s, (x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1), key, nudge)
    quad(s, (x0, y1, z0), (x0, y1, z1), (x1, y1, z1), (x1, y1, z0), key, nudge)
    quad(s, (x0, y0, z0), (x0, y0, z1), (x0, y1, z1), (x0, y1, z0), key, nudge)
    quad(s, (x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1), key, nudge)


def sides(s, low, high, key, stripe=None):
    """The hull's plates between two of its lines, each (rib) -> (y, z)."""
    for side in (-1, 1):
        for one, two in zip(RIBS, RIBS[1:]):
            (ya, za), (yb, zb) = low(one), low(two)
            (yc, zc), (yd, zd) = high(two), high(one)
            quad(
                s,
                (one[0], side * ya, za),
                (two[0], side * yb, zb),
                (two[0], side * yc, zc),
                (one[0], side * yd, zd),
                key,
            )


def under():
    s = Solid("tender_under", "The boat's hull under the water.")
    water = lambda rib: (rib[2], 0.6)
    bilge = lambda rib: (rib[3], rib[4])
    keel = lambda rib: (0.0, rib[4] - 1.5)
    sides(s, bilge, water, "u")
    sides(s, keel, bilge, "u")
    last = RIBS[-1]
    for side in (-1, 1):
        s.flat((60, side * last[2], 0.6), (73, 0, 0.6), (66, 0, -6.5), "u")
        s.flat((60, side * last[2], 0.6), (66, 0, -6.5), (60, side * last[3], last[4]), "u")
        s.flat((60, side * last[3], last[4]), (66, 0, -6.5), (60, 0, last[4] - 1.5), "u")
    first = RIBS[0]
    quad(s, (-70, -first[2], 0.6), (-70, first[2], 0.6), (-70, first[3], -8), (-70, -first[3], -8), "u")
    s.flat((-70, -first[3], -8), (-70, first[3], -8), (-70, 0, -9.5), "u")
    # Rudders, and the ladder that hangs from the platform.
    for y in (-10, 10):
        quad(s, (-74, y, -3), (-79, y, -3), (-80, y, -12), (-75, y, -12), "M")
    for y in (-4, 4):
        box(s, (-86, -84.6), (y - 0.6, y + 0.6), (-14, 2), "N")
    for z in (-12, -8, -4):
        box(s, (-85.8, -84.8), (-4, 4), (z, z + 1), "O")
    return s


def hull():
    s = Solid("tender_hull", "The boat's sides over the water, its bow and its stern platform.")
    water = lambda rib: (rib[2], -0.4)
    line = lambda rib: (rib[2] + (rib[1] - rib[2]) * 0.55, 5.0)
    deck = lambda rib: (rib[1], DECK)
    rail = lambda rib: (rib[1] - 0.2, 18.0)
    sides(s, water, line, "K")
    sides(s, line, deck, "8")
    sides(s, deck, rail, "r")
    last = RIBS[-1]
    for side in (-1, 1):
        a, b, c = last[2], line(last)[0], last[1]
        s.flat((60, side * a, -0.4), (73, 0, -0.4), (75, 0, 5), "K")
        s.flat((60, side * a, -0.4), (75, 0, 5), (60, side * b, 5), "K")
        s.flat((60, side * b, 5), (75, 0, 5), (78, 0, DECK + 1), "8")
        s.flat((60, side * b, 5), (78, 0, DECK + 1), (60, side * c, DECK), "8")
        s.flat((60, side * c, DECK), (78, 0, DECK + 1), (79.5, 0, 19.5), "r")
        s.flat((60, side * c, DECK), (79.5, 0, 19.5), (60, side * (c - 0.2), 18), "r")
        # The rail's cap inside.
        s.flat((60, side * (c - 0.2), 18), (79.5, 0, 19.5), (60, side * (c - 1.8), 18), "s")
        for one, two in zip(RIBS, RIBS[1:]):
            quad(
                s,
                (one[0], side * (one[1] - 0.2), 18),
                (two[0], side * (two[1] - 0.2), 18),
                (two[0], side * (two[1] - 1.9), 18),
                (one[0], side * (one[1] - 1.9), 18),
                "s",
            )
            quad(
                s,
                (one[0], side * (one[1] - 1.9), 18),
                (two[0], side * (two[1] - 1.9), 18),
                (two[0], side * (two[1] - 1.9), DECK),
                (one[0], side * (one[1] - 1.9), DECK),
                "q",
            )
        # The transom's rail, open in the middle.
        box(s, (-70, -68.5), (min(side * 9, side * 24), max(side * 9, side * 24)), (DECK, 18), "r", "s")
    first = RIBS[0]
    quad(s, (-70, -first[2], -0.4), (-70, first[2], -0.4), (-70, 24, DECK), (-70, -24, DECK), "8")
    box(s, (-84, -70), (-18, 18), (-1.5, 2), "N", "M")
    box(s, (-76, -70), (-8, 8), (2, 6.5), "N", "O")
    return s


def deck():
    s = Solid("tender_deck", "The boat's deck and what stands on it.")
    # Planks across, in two tones, each as wide as the hull there.
    edges = [(-70, 22), (-30, 22), (10, 22), (40, 18.6), (60, 9.7)]

    def wide(x):
        for (x0, w0), (x1, w1) in zip(edges, edges[1:]):
            if x <= x1:
                return w0 + (w1 - w0) * (x - x0) / (x1 - x0)
        return max(0.0, 9.7 * (77 - x) / 17)

    x = -70
    at = 0
    while x < 76:
        to = min(x + 10, 76)
        a, b = wide(x), wide(to)
        key = "c" if at % 2 else "b"
        quad(s, (x, -a, DECK), (to, -b, DECK), (to, b, DECK), (x, a, DECK), key)
        x, at = to, at + 1
    # The store's locker, its lid, and crates lashed by it.
    box(s, (-24, -10), (-21.5, -13), (DECK, 19), "h", "i")
    box(s, (-24.6, -9.4), (-22, -12.5), (19, 20), "O")
    box(s, (-18.5, -15.5), (-13, -12.4), (15, 18), "8")
    box(s, (-52, -43), (-21, -13), (DECK, 19), "b", "c")
    box(s, (-50, -44), (-20, -14), (19, 24), "c", "d")
    # The order console: a desk, its slanted face and a lit panel.
    box(s, (-20, -11), (15, 21.5), (DECK, 23), "M", "N")
    quad(s, (-20, 13, 17), (-11, 13, 17), (-11, 16, 22), (-20, 16, 22), "7")
    box(s, (-20, -11), (13, 16), (DECK, 17), "L", "M")
    # The winch: a post, an arm out over the stern quarter, and its hook.
    box(s, (-58, -54), (17, 21), (DECK, 36), "r", "s")
    box(s, (-82, -53), (17.8, 20.2), (34, 37), "r", "s")
    box(s, (-80.4, -79.6), (18.6, 19.4), (22, 34), "K")
    box(s, (-81.2, -78.8), (18, 20), (20, 22.4), "O")
    # Tanks in a rack against the wheelhouse.
    for y in (-10, -6.5, 6.5, 10):
        s.lathe([(0, 0, 0), (0.6, 1.5, 1.5), (8.5, 1.5, 1.5), (10.5, 0, 0)], 6, "6", axis="z", at=(-2.4, y, DECK))
    # Bits on the foredeck: a hatch and a cleat.
    box(s, (42, 54), (-6, 6), (DECK, 13), "O", "N")
    box(s, (64, 67), (-1.2, 1.2), (DECK, 13.4), "K")
    return s


def house():
    s = Solid("tender_house", "The wheelhouse: posts, windows, a roof, a mast and the wheel.")
    # A dado all round, open aft for the door, and posts up to the roof.
    dado = 20.0
    for y in ((-14, -12.5), (12.5, 14)):
        box(s, (0, 34), y, (DECK, dado), "8", "O")
    box(s, (32.5, 34), (-14, 14), (DECK, dado), "8", "O")
    for y in ((-14, -6.5), (6.5, 14)):
        box(s, (0, 1.5), y, (DECK, 33), "8")
    for x in (10.5, 21.5, 32.5):
        for y in ((-14, -12.5), (12.5, 14)):
            box(s, (x, x + 1.5), y, (dado, 33), "8")
    box(s, (32.5, 34), (-5, -4), (dado, 33), "8")
    box(s, (32.5, 34), (4, 5), (dado, 33), "8")
    box(s, (-2, 37), (-15.5, 15.5), (33, 35), "r", "s")
    box(s, (4, 30), (-10, 10), (35, 36), "q", "r")
    # The wheel's console with its lit dials, and the wheel.
    box(s, (28, 32.5), (-9, 9), (DECK, 20), "L", "M")
    quad(s, (28, -8, 20.1), (32.5, -8, 21.6), (32.5, 8, 21.6), (28, 8, 20.1), "6")
    s.lathe([(0, 0, 0), (0.4, 3, 3), (1.0, 3, 3), (1.4, 0, 0)], 8, "K", at=(26.4, 0, 20.5))
    # The mast and its yard.
    box(s, (11.2, 12.8), (-0.8, 0.8), (36, 54), "N")
    box(s, (11.5, 12.5), (-7, 7), (47, 48), "N")
    # A lamp each side of the roof's front.
    for y in (-9, 9):
        s.gem((37.5, y, 36.4), 1.6, 1.6, 1.4, "t")
    return s


def dish():
    s = Solid("tender_dish", "The order console's dish, which the game turns.")
    box(s, (-0.6, 0.6), (-0.6, 0.6), (0, 4), "N")
    s.lathe([(0, 0, 0), (1.2, 3, 3), (2.6, 4.6, 4.6)], 8, "8", at=(0.4, 0, 6.5))
    s.gem((3.4, 0, 6.5), 0.8, 0.8, 0.8, "7")
    return s


def screw():
    s = Solid("tender_screw", "One of the boat's screws, which the game turns.")
    s.gem((0, 0, 0), 1.6, 1.0, 1.0, "O")
    for y, z in ((1, 0), (-0.5, 0.87), (-0.5, -0.87)):
        s.flat((0.6, 0, 0), (-0.6, y * 4 - z, z * 4 + y), (0.6, y * 4 + z, z * 4 - y), "r")
    return s


def lamp():
    s = Solid("tender_lamp", "The masthead lamp, lit.")
    s.gem((0, 0, 0), 1.4, 1.4, 1.6, "t")
    return s


SOLIDS = [under(), hull(), deck(), house(), dish(), screw(), lamp()]


def main():
    head = (
        "# The TENDER, the crew's first boat, written by `python scripts/boat.py`.\n"
        "# Change that script, not this file.\n\n"
    )
    with open(OUT, "w", newline="\n") as out:
        out.write(head + "\n".join(solid.text() for solid in SOLIDS))
    for solid in SOLIDS:
        assert len(solid.corners) <= 256, f"{solid.name}: {len(solid.corners)} corners"
    faces = sum(len(solid.triangles) for solid in SOLIDS)
    print(f"{os.path.normpath(OUT)}: {len(SOLIDS)} solids, {faces} triangles")


if __name__ == "__main__":
    main()
