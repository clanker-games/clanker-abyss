"""What people made that is not the boat or a diver: the PIKE, the pods that
fall from orbit, stations, stores and what the sub fires: in
`assets/models.mesh`."""

import math

from colors import *
from mesh import Solid, TAU, cut_rect, section

EIGHTH = TAU / 16


# The PIKE, the first sub: 34 long, its nose at (15, 0, -3).


def pike_ring(x, wide, high, dz=0.0, cut=0.42):
    return section(x, cut_rect(wide, high, min(wide, high) * cut), 0, dz)


PIKE = [
    pike_ring(16.2, 1.6, 0.9, -2.6),
    pike_ring(13.0, 3.4, 2.4, -1.9),
    pike_ring(7.5, 5.2, 4.6, -0.6),
    pike_ring(1.0, 6.0, 5.6, 0.0),
    pike_ring(-6.0, 5.6, 5.2, 0.1),
    pike_ring(-11.5, 3.8, 3.8, 0.3),
    pike_ring(-15.5, 1.9, 1.9, 0.4),
]
# The hull's eight sides, by the ring's corners: 0 starboard, 1 the upper cut,
# 2 the top, 3, 4 port, 5 the lower cut, 6 the bottom, 7.
PIKE_PAINT = (1, 2, 3)


def pike_side(solid, spans, wanted, key):
    for span in spans:
        near, far = PIKE[span], PIKE[span + 1]
        for side in range(8):
            if side in wanted:
                after = (side + 1) % 8
                solid.quad(near[side], near[after], far[after], far[side], key, span, side)


def sub():
    s = Solid("sub", "The PIKE's hull but its painted plates, and its canopy. Its nose is at +x and its screw at (-17.2, 0, 0.4).")

    def key(span, side):
        if span == 0:
            return STEEL_DARK
        if side in (0, 4):
            return CREAM if span < 5 else STEEL
        return STEEL_DARK if span % 2 else STEEL

    pike_side(s, range(6), (0, 4, 5, 6, 7), key)
    pike_side(s, (0, 5), PIKE_PAINT, STEEL)
    s.fan(PIKE[0], IRON)
    s.fan(PIKE[-1], IRON)
    # The canopy: a long cockpit let into the back, its frame dark.
    rail = [(12.2, 0.9, 0.7), (9.2, 2.5, 2.9), (4.0, 3.2, 5.2), (-1.0, 3.0, 5.4), (-4.2, 1.7, 4.8)]
    top = [(11.6, 0.0, 1.4), (8.0, 1.2, 6.2), (3.4, 1.7, 8.7), (-0.8, 1.5, 8.5), (-4.0, 0.7, 5.6)]
    for k in range(4):
        a, b, c, e = rail[k], rail[k + 1], top[k], top[k + 1]
        for side in (-1, 1):
            shade = GLASS_LIGHT if (k + (side > 0)) % 2 else GLASS
            s.quad((a[0], side * a[1], a[2]), (b[0], side * b[1], b[2]), (e[0], side * e[1], e[2]), (c[0], side * c[1], c[2]), shade)
        s.quad((c[0], c[1], c[2]), (e[0], e[1], e[2]), (e[0], -e[1], e[2]), (c[0], -c[1], c[2]), "7" if k == 1 else GLASS_LIGHT)
    s.quad((-4.2, 1.7, 4.8), (-4.0, 0.7, 5.6), (-4.0, -0.7, 5.6), (-4.2, -1.7, 4.8), IRON)
    for x, y, z, u, v, w in ((8.6, 2.9, 3.4, 8.0, 1.4, 6.4), (3.9, 3.4, 5.3, 3.4, 1.9, 8.9)):
        s.tube([(x, y, z), (u, v, w), (u, -v, w), (x, -y, z)], 0.38, 4, IRON)
    # The cutter's muzzle under the nose.
    s.lathe([(16.8, 0.6, 0.6, 0, -4.4), (12.0, 0.8, 0.8, 0, -4.4), (9.0, 1.1, 1.1, 0, -4.0)], 6, STEEL_LIGHT, ends=("7", None))
    return s


def sub_pods():
    s = Solid("sub_pods", "The PIKE's pods, skids and lamps, and the duct round its screw.")
    # Pods on their pylons: a duct ahead, a cone behind.
    for side in (-1, 1):
        with s.at(-4.5, side * 9.4, -0.8):
            s.lathe([(6.0, 1.5, 1.5), (5.4, 2.4, 2.4), (-3.5, 2.4, 2.4), (-6.8, 1.3, 1.3)], 8, lambda span, _side: HAZARD if span == 0 else (STEEL if span == 1 else IRON), phase=EIGHTH, ends=(BLACK, BLACK))
        s.prism([(-1.5, -0.2), (-7.0, 0.0), (-7.0, -1.4), (-1.5, -1.6)], side * 5.0, side * 7.4, STEEL_DARK)
        # Skids.
        s.tube([(8.6, side * 2.6, -4.6), (7.2, side * 4.0, -7.6), (-7.5, side * 4.0, -7.6), (-9.4, side * 3.0, -6.4)], 0.65, 4, BLACK)
        for x in (4.5, -5.0):
            s.box((x, side * 3.7, -6.2), (1.4, 0.8, 3.0), IRON, lean=(0, -side * 0.6))
        # Lamps in the jaw.
        with s.at(12.9, side * 3.6, -1.3):
            s.lathe([(-1.6, 0.8, 0.8), (1.0, 1.15, 1.15)], 6, IRON, ends=(None, LAMP))
    # A duct round the screw, on four stays.
    s.hoop((-17.0, 0, 0.4), 5.3, 0.55, 10, HAZARD)
    for k in range(4):
        with s.at(-14.6, 0, 0.4, rx=45 + 90 * k):
            s.box((-1.2, 3.2, 0), (2.4, 4.0, 0.6), STEEL_DARK)
    return s


def sub_paint(name, note, color):
    s = Solid(name, note)
    pike_side(s, range(1, 5), PIKE_PAINT, lambda span, side: color("r") if span != 3 else color("q"))
    # The back fin and the tail's planes.
    s.prism([(-5.5, 5.0), (-13.2, 3.6), (-14.6, 9.8), (-11.6, 9.8)], -0.45, 0.45, color("r"), ends=(None, None))
    for side in (-1, 1):
        s.prism([(-9.5, side * 4.2), (-14.0, side * 2.8), (-14.4, side * 8.2), (-12.2, side * 8.2)], 0.0, 0.8, color("q"), axis="z")
        s.quad((3.5, side * 6.02, 1.6), (0.5, side * 6.12, 1.6), (-2.0, side * 6.0, -2.2), (1.0, side * 6.1, -2.2), color("r"))
    return s


def sub_plate():
    s = Solid("sub_plate", "Plating for the PIKE, fitted over its flanks and its nose.")
    for side in (-1, 1):
        s.prism([(8.0, -3.0), (9.0, 0.4), (5.0, 2.0), (-7.0, 2.0), (-9.5, -0.4), (-7.0, -3.2)], side * 5.6, side * 7.0, STEEL_LIGHT)
        for x in (5, -1, -6):
            s.box((x, side * 7.1, -0.5), (0.8, 0.3, 0.8), IRON)
    s.prism([(12.0, -4.6), (17.4, -3.8), (17.2, -2.4), (12.4, -1.0)], -3.4, 3.4, STEEL_LIGHT)
    return s


def sub_hold():
    s = Solid("sub_hold", "The PIKE's hold: two baskets slung between its skids.")
    for x in (3.4, -4.6):
        s.box((x, 0, -7.4), (7.0, 6.4, 3.4), RUST_LIGHT, taper=(1.0, 0.8), top=STEEL_DARK)
        s.box((x, 0, -7.2), (0.8, 6.8, 3.8), HAZARD, taper=(1.0, 0.82))
    return s


def sub_gun():
    s = Solid("sub_gun", "The PIKE's rivet gun: a drum and two barrels on a mount under its nose. Its muzzles are at (17.6, 0.9 and -0.9, -6.4).")
    s.box((8.0, 0, -5.4), (4.2, 2.6, 1.4), IRON)
    s.soft_box((8.2, 0, -6.6), (6.4, 3.2, 2.0), HAZARD, cut=0.35)
    for side in (-1, 1):
        s.lathe([(11.0, 0.55, 0.55, side * 0.9, -6.4), (17.6, 0.45, 0.45, side * 0.9, -6.4)], 6, STEEL_LIGHT, ends=(None, BLACK))
        s.lathe([(12.4, 0.8, 0.8, side * 0.9, -6.4), (14.6, 0.8, 0.8, side * 0.9, -6.4)], 6, IRON)
    s.lathe([(6.0, 1.6, 1.6, 0, -8.0), (8.8, 1.6, 1.6, 0, -8.0)], 8, STEEL, ends=(STEEL_LIGHT, STEEL_LIGHT))
    return s


def sub_prop():
    s = Solid("sub_prop", "The PIKE's screw, five blades that the game spins about x.")
    s.lathe([(-1.8, 0, 0), (-0.4, 1.1, 1.1), (1.2, 1.1, 1.1)], 5, IRON)
    for blade in range(5):
        with s.at(rx=72 * blade):
            s.quad((0.6, -0.6, 0.9), (-0.7, 0.6, 0.9), (-1.0, 1.2, 4.4), (0.9, -1.0, 4.4), STEEL_LIGHT)
    return s


def torpedo():
    s = Solid("torpedo", "A torpedo: a red nose, a hazard band and four fins.")
    s.lathe([(7.0, 0, 0), (6.2, 0.9, 0.9), (4.4, 1.4, 1.4), (2.2, 1.4, 1.4), (1.2, 1.4, 1.4), (-4, 1.4, 1.4), (-6, 0.7, 0.7)], 6, lambda span, _side: [RED, RED, STEEL_LIGHT, HAZARD, STEEL, IRON][span])
    for k in range(4):
        with s.at(rx=45 + 90 * k):
            s.prism([(-3.0, 1.2), (-6.4, 0.6), (-7.2, 2.9), (-5.6, 2.9)], -0.18, 0.18, HAZARD)
    return s


# From orbit.


def pod(name, note, opened):
    s = Solid(name, note)
    # A blunt shield below, a barrel of four doors, a cap. 16 tall.
    s.lathe([(-7.6, 2.0, 2.0), (-6.6, 5.2, 5.2), (-5.0, 6.2, 6.2)], 8, lambda span, _side: BLACK if span == 0 else RUST, axis="z", phase=EIGHTH)
    if opened:
        s.lathe([(-5.0, 5.2, 5.2), (4.6, 4.4, 4.4)], 8, lambda _span, side: IRON if side % 2 else BLACK, axis="z", phase=EIGHTH)
        # What it carried, behind the doors that have dropped open.
        for k in range(4):
            with s.at(rz=90 * k):
                s.box((4.7, 0, -2.2), (2.4, 4.2, 4.6), [("i", (40, -10)), WOOD, HAZARD, CREAM][k])
                s.prism([(5.4, -5.0), (6.2, -5.2), (13.4, -3.6), (13.0, -2.8)], -2.9, 2.9, CREAM if k % 2 else ORANGE, ends=(STEEL, STEEL))
    else:
        s.lathe([(-5.0, 5.9, 5.9), (0.5, 5.6, 5.6), (4.6, 4.6, 4.6)], 8, lambda span, side: ORANGE if (side // 2) % 2 else CREAM, axis="z", phase=EIGHTH)
        for k in range(4):
            with s.at(rz=90 * k + 45):
                s.box((5.5, 0, -0.4), (0.9, 0.9, 9.6), IRON, lean=(-1.0, 0))
                s.box((5.9, 2.5, -2.2), (0.7, 1.2, 0.8), STEEL_LIGHT)
    s.lathe([(4.6, 4.9, 4.9), (5.6, 4.7, 4.7), (7.2, 2.4, 2.4), (8.4, 2.0, 2.0)], 8, lambda span, _side: HAZARD if span == 0 else STEEL, axis="z", phase=EIGHTH)
    s.gem((0, 0, 9.0), (0.9, 0.9, 1.1), LAMP)
    # The collar that keeps it afloat.
    if not opened:
        s.lathe([(1.6, 5.4, 5.4), (2.2, 7.4, 7.4), (3.8, 7.4, 7.4), (4.4, 5.0, 5.0)], 8, lambda _span, side: RED if side % 2 else CREAM, axis="z", phase=EIGHTH, ends=(False, False))
    return s


def chute():
    s = Solid("chute", "A pod's canopy, 24 wide, its lines meeting at its origin, under it.")
    rings = [(14.0, 12.0, 12.0), (19.0, 10.4, 10.4), (22.4, 6.0, 6.0), (23.6, 0, 0)]
    s.lathe(rings, 10, lambda _span, side: ORANGE if side % 2 else CREAM, axis="z", ends=(False, False))
    for k in range(5):
        angle = TAU * k / 5
        c, n = math.cos(angle) * 11.9, math.sin(angle) * 11.9
        s.tube([(0, 0, 0), (c, n, 14.2)], 0.14, 3, CREAM)
    return s


def beacon():
    s = Solid("beacon", "A buoy with a lamp mast that calls a drop down, floating with its origin at the waterline.")
    s.lathe([(-4.5, 0, 0), (-3.4, 1.4, 1.4), (-1.6, 3.2, 3.2), (1.4, 3.2, 3.2), (2.2, 2.2, 2.2)], 8, lambda span, _side: IRON if span < 2 else (ORANGE if span == 2 else HAZARD), axis="z", phase=EIGHTH)
    for k in range(3):
        angle = TAU * k / 3
        c, n = math.cos(angle), math.sin(angle)
        s.tube([(2.0 * c, 2.0 * n, 2.0), (0.5 * c, 0.5 * n, 9.0)], 0.28, 3, STEEL_LIGHT)
    s.box((0, 0, 9.2), (2.0, 2.0, 0.5), IRON)
    s.gem((0, 0, 10.8), (1.1, 1.1, 1.5), LAMP)
    s.lathe([(5.0, 1.4, 1.4), (6.4, 1.4, 1.4)], 4, CREAM, axis="z")
    return s


def uplink_float():
    s = Solid("uplink_float", "The float of a base's uplink, 22 wide: a ring on the water and a dish that looks up, its cable from its middle down. Its origin is at the waterline.")
    s.lathe([(-3.6, 7.4, 7.4), (-2.6, 10.4, 10.4), (1.0, 11.0, 11.0), (2.6, 9.4, 9.4), (2.6, 6.4, 6.4), (-3.6, 6.4, 6.4)], 12, lambda span, side: STEEL_DARK if span > 2 or span == 0 else (ORANGE if (side // 2) % 2 else CREAM), axis="z", ends=(False, False))
    for k in range(3):
        with s.at(rz=120 * k + 30):
            s.box((4.6, 0, 1.0), (6.4, 1.4, 1.2), IRON)
            s.tube([(7.6, 0, 2.2), (1.4, 0, 11.6)], 0.5, 4, STEEL_LIGHT)
    s.lathe([(-4.4, 1.0, 1.0), (-1.0, 2.2, 2.2), (2.4, 2.2, 2.2)], 6, IRON, axis="z", ends=(BLACK, STEEL))
    # The dish, and the mast of its lamp.
    with s.at(0, 0, 12.4, ry=-24):
        s.lathe([(-1.6, 1.2, 1.2), (0, 2.0, 2.0), (2.6, 6.4, 6.4)], 10, CREAM_DARK, axis="z", ends=(IRON, False))
        s.lathe([(2.7, 6.4, 6.4), (0.4, 1.6, 1.6)], 10, CREAM, axis="z", ends=(False, STEEL))
        s.tube([(0, 0, 0.4), (0, 0, 5.6)], 0.35, 4, STEEL_LIGHT)
        s.gem((0, 0, 6.0), (0.8, 0.8, 0.8), HAZARD)
    s.tube([(-7.6, 0, 2.4), (-7.6, 0, 22.0)], 0.4, 4, STEEL_LIGHT)
    s.gem((-7.6, 0, 23.0), (1.2, 1.2, 1.6), LAMP)
    return s


def trade_float():
    s = Solid("trade_float", "The large sub's float, which takes goods up: two bags of air over a net of crates, 26 tall, its origin in its middle.")
    for y in (-4.2, 4.2):
        s.ball((0, y, 8.0), (4.6, 4.4, 5.4), ORANGE if y < 0 else HAZARD, sides=8, levels=4)
        s.lathe([(6.6, 4.9, 4.7, 0, y), (8.0, 5.0, 4.8, 0, y)], 8, CREAM, axis="z")
    s.box((0, 0, 1.4), (8.0, 10.0, 1.2), IRON)
    for x, y in ((3.4, 4.4), (3.4, -4.4), (-3.4, 4.4), (-3.4, -4.4)):
        s.tube([(x, y, 1.4), (x * 1.2, y * 1.1, -11.0)], 0.32, 4, STEEL_LIGHT)
    s.box((0, 0, -11.4), (10.4, 12.0, 1.0), STEEL_DARK)
    s.box((-0.8, -2.6, -8.0), (6.4, 5.0, 5.8), ("i", (40, -10)), top=("i", (40, 2)))
    s.box((0.8, 3.0, -8.6), (6.0, 4.6, 4.6), RUST_LIGHT, top=ORANGE)
    s.box((0.4, 0.4, -3.6), (4.6, 5.0, 3.0), CREAM_DARK, top=CREAM)
    # What hums: the lamp and its horn under the bags.
    s.gem((0, 0, 14.6), (1.2, 1.2, 1.8), LAMP)
    s.lathe([(0, 1.2, 1.2), (3.2, 2.4, 2.4)], 6, STEEL_LIGHT, axis="z", ends=(None, BLACK))
    return s


def cradle():
    s = Solid("cradle", "The frame that carries a vessel down from orbit: 60 long, open below, four rockets at its corners.")
    for side in (-1, 1):
        s.box((0, side * 13, 12), (60, 2.4, 2.4), HAZARD)
        for x in (-28, 0, 28):
            s.tube([(x, side * 13, 12), (x, side * 13, -8), (x, side * 9, -12)], 1.0, 4, STEEL_DARK)
        for x in (-28, 28):
            with s.at(x, side * 13, 14.5):
                s.lathe([(-6.6, 2.6, 2.6), (-3.4, 1.4, 1.4), (-2.0, 2.4, 2.4), (5.0, 2.4, 2.4), (8.0, 0, 0)], 6, lambda span, _side: BLACK if span == 0 else (STEEL if span == 1 else (CREAM if span == 2 else ORANGE)), axis="z")
    for x in (-28, 0, 28):
        s.box((x, 0, 12), (2.4, 26, 2.4), STEEL_DARK)
    s.prism([(-9, 13.2), (9, 13.2), (6, 17), (-6, 17)], -5, 5, CREAM)
    s.gem((0, 0, 18.0), 1.4, LAMP)
    return s


def lifter():
    s = Solid("lifter", "A small rocket that takes goods up to orbit, 14 tall, standing on its fins with its origin at its foot.")
    s.lathe([(0.8, 1.7, 1.7), (2.2, 0.9, 0.9), (2.6, 2.1, 2.1), (8.4, 2.1, 2.1), (9.2, 2.1, 2.1), (12.2, 1.2, 1.2), (14.0, 0, 0)], 8, lambda span, _side: [BLACK, IRON, CREAM, HAZARD, ORANGE, ORANGE][span], axis="z", phase=EIGHTH)
    for k in range(4):
        with s.at(rz=90 * k):
            s.prism([(1.8, 5.2), (1.8, 2.4), (4.4, 0.0), (4.4, 1.8)], -0.25, 0.25, ORANGE)
    s.box((2.05, 0, 6.2), (0.4, 1.6, 2.4), IRON)
    return s


# Stations and stores: each stands on the ground with its front to +x.


def terminal():
    s = Solid("terminal", "The order terminal: a stand with a sloped screen and a dish, its front to +x.")
    s.box((-0.4, 0, 0.6), (5.6, 6.4, 1.2), IRON)
    s.prism([(-2.4, 1.2), (1.6, 1.2), (1.2, 8.2), (-2.4, 11.4)], -2.6, 2.6, CREAM)
    s.quad((1.56, -2.0, 8.3), (1.56, 2.0, 8.3), (-1.6, 2.0, 11.1), (-1.6, -2.0, 11.1), lit(("6", (0, 12))))
    s.prism([(1.3, 6.8), (3.0, 7.3), (3.0, 7.8), (1.3, 7.9)], -2.4, 2.4, STEEL_DARK)
    for side in (-1, 1):
        s.prism([(-2.6, 1.2), (1.9, 1.2), (1.5, 8.2), (-2.4, 11.9)], side * 2.6, side * 3.1, ORANGE)
    s.box((1.55, 0, 3.6), (0.5, 3.4, 2.8), IRON)
    s.tube([(-2.0, 1.6, 11), (-2.0, 1.6, 15.4)], 0.3, 4, STEEL_LIGHT)
    with s.at(-1.6, 1.6, 15.6, ry=-35):
        s.lathe([(0.0, 0.5, 0.5), (1.2, 2.2, 2.2)], 8, CREAM, ends=(None, STEEL))
        s.tube([(1.0, 0, 0), (2.6, 0, 0)], 0.18, 3, RED)
    return s


def bench():
    s = Solid("bench", "The crafting bench: a table with a press over it, a vise and drawers, its front to +x.")
    s.box((0, 0, 6.8), (7.0, 13.0, 1.2), STEEL, top=STEEL_LIGHT)
    for y in (-5.4, 5.4):
        s.box((0, y, 3.1), (5.8, 1.6, 6.2), IRON)
    s.box((0.2, -2.6, 3.8), (5.4, 4.2, 4.6), ORANGE)
    for z in (2.6, 4.4):
        s.box((3.0, -2.6, z), (0.4, 2.0, 0.5), STEEL_LIGHT)
    # The press: an arch, and a head with a lit ring.
    for y in (0.6, 5.2):
        s.box((-1.6, y, 10.4), (1.6, 0.9, 6.2), HAZARD)
    s.box((-1.0, 2.9, 14.0), (3.6, 6.0, 1.6), HAZARD)
    s.lathe([(9.6, 0.5, 0.5, -0.4, 2.9), (10.6, 1.3, 1.3, -0.4, 2.9), (13.2, 1.3, 1.3, -0.4, 2.9)], 6, STEEL_DARK, axis="z", ends=(LAMP, None))
    s.box((-0.4, 2.9, 7.7), (3.4, 3.4, 0.6), IRON, top="6")
    # A vise and a back board of tools.
    s.box((2.2, -4.6, 8.2), (2.2, 1.6, 1.6), IRON)
    s.box((-3.1, -2.8, 10.4), (0.5, 6.2, 5.4), CREAM_DARK)
    for y, key in ((-4.8, RED), (-3.4, STEEL_LIGHT), (-2.0, HAZARD), (-0.8, "6")):
        s.box((-2.7, y, 10.6), (0.5, 0.6, 3.0), key)
    return s


def locker():
    s = Solid("locker", "A locker of two doors, 14 tall, its front to +x.")
    s.box((0, 0, 7.2), (4.6, 8.0, 13.6), CREAM_DARK, top=STEEL)
    s.box((0, 0, 0.4), (5.0, 8.4, 0.8), IRON)
    for y in (-2.0, 2.0):
        s.box((2.45, y, 7.3), (0.5, 3.6, 12.2), CREAM)
        s.box((2.8, y * 0.35, 7.4), (0.4, 0.4, 2.4), IRON)
        for z in (11.2, 12.2):
            s.box((2.75, y, z), (0.2, 2.2, 0.4), IRON)
    s.box((2.76, 0, 3.0), (0.2, 7.4, 1.0), HAZARD)
    return s


def crate(name, note, key, light):
    s = Solid(name, note)
    s.box((0, 0, 3), (7, 5.6, 5.2), key, top=light)
    for x in (-3.1, 3.1):
        s.box((x, 0, 3), (1.0, 6.0, 5.8), IRON)
        s.box((x * 1.17, 0, 3), (0.2, 4.4, 4.2), key)
    for x in (-1.0, 1.0):
        s.box((x, 2.9, 4.4), (0.5, 0.4, 1.6), STEEL_LIGHT)
    s.quad((-1.6, 2.82, 1.0), (1.6, 2.82, 1.0), (1.6, 2.82, 3.2), (-1.6, 2.82, 3.2), CREAM)
    return s


def anchor():
    s = Solid("boat_anchor", "The boat's anchor, 14 tall, hung by its ring, which is at its origin.")
    s.hoop((0, 0, 0), 1.1, 0.3, 6, IRON, axis="y")
    s.box((0, 0, -6.6), (1.2, 1.0, 11), IRON)
    s.box((0, 0, -2.8), (1.0, 6.0, 0.9), IRON)
    s.tube([(-5.0, 0, -9.0), (-3.4, 0, -12.0), (0, 0, -13.2), (3.4, 0, -12.0), (5.0, 0, -9.0)], [0.3, 0.8, 1.0, 0.8, 0.3], 4, IRON)
    for side in (-1, 1):
        s.flat((side * 5.4, 0, -7.6), (side * 3.0, 1.4, -10.0), (side * 3.0, -1.4, -10.0), IRON)
    return s


def flag():
    s = Solid("marker", "A small marker flag on a pole, 10 tall, to mark a place on the seabed.")
    s.tube([(0, 0, -1), (0, 0, 10)], 0.3, 4, STEEL_LIGHT)
    s.flat((0, 0, 10), (0, 0, 6.6), (5.0, 0, 8.3), ORANGE)
    s.gem((0, 0, 10.6), 0.6, LAMP)
    return s


# Things to pick up, craft and carry: 3 to 5 units, each on the ground.


def ingot(name, note, key, light):
    s = Solid(name, note)
    for x, y, z in ((0, -1.0, 0.6), (0, 1.0, 0.6), (0, 0, 1.7)):
        s.box((x, y, z), (4.2, 1.7, 1.1), key, top=light, taper=(0.86, 0.7))
    return s


def plate_stack():
    s = Solid("item_plate", "Plates of steel, stacked.")
    for k in range(3):
        with s.at(0, 0, 0.3 + k * 0.6, rz=k * 9):
            s.box((0, 0, 0), (4.6, 3.6, 0.45), STEEL if k % 2 else STEEL_LIGHT)
    return s


def wire():
    s = Solid("item_wire", "A reel of wire.")
    with s.at(0, 0, 1.6):
        s.lathe([(-1.4, 1.6, 1.6), (-1.1, 1.6, 1.6), (-1.1, 1.1, 1.1), (1.1, 1.1, 1.1), (1.1, 1.6, 1.6), (1.4, 1.6, 1.6)], 8, lambda span, _side: ("r", (-16, 0)) if span == 2 else IRON, axis="y")
    return s


def circuit():
    s = Solid("item_circuit", "A circuit board.")
    s.box((0, 0, 0.3), (4.0, 3.0, 0.4), "h", top="i")
    s.box((0.4, 0.2, 0.8), (1.4, 1.4, 0.6), BLACK)
    for x, y in ((-1.4, 0.9), (-1.4, -0.9), (1.5, -1.0)):
        s.box((x, y, 0.7), (0.5, 0.7, 0.5), HAZARD)
    return s


def battery():
    s = Solid("item_battery", "A battery with a lit gauge.")
    s.soft_box((0, 0, 1.4), (4.2, 2.4, 2.4), HAZARD, cut=0.5)
    for x in (-2.1, 2.1):
        s.soft_box((x, 0, 1.4), (0.8, 2.7, 2.7), IRON, cut=0.55)
    s.box((0, 0, 2.65), (2.2, 0.8, 0.2), LAMP)
    return s


def glass_pane():
    s = Solid("item_glass", "Two panes of glass leaning on each other.")
    with s.at(0, 0, 0, ry=18):
        s.box((0, 0, 1.9), (0.35, 3.4, 3.8), GLASS_LIGHT)
    with s.at(0.4, 0.3, 0, ry=-22):
        s.box((0, 0, 1.6), (0.35, 2.8, 3.2), "7")
    return s


def sealant():
    s = Solid("item_sealant", "A can of sealant.")
    s.lathe([(0, 1.3, 1.3), (0.8, 1.35, 1.35), (2.4, 1.35, 1.35), (3.2, 1.3, 1.3), (3.8, 0.5, 0.5), (4.6, 0.3, 0.3)], 8, lambda span, _side: ORANGE if span == 1 else CREAM, axis="z")
    return s


def medkit():
    s = Solid("item_medkit", "A medical kit.")
    s.soft_box((0, 0, 1.5), (4.0, 1.8, 2.8), CREAM, cut=0.4)
    for side in (-1, 1):
        s.box((0, side * 0.95, 1.5), (0.6, 0.15, 1.8), ("i", (10, 0)))
        s.box((0, side * 0.95, 1.5), (1.8, 0.15, 0.6), ("i", (10, 0)))
    s.box((0, 0, 3.2), (1.6, 0.4, 0.6), IRON)
    return s


def canister():
    s = Solid("item_canister", "A canister of gas or air.")
    s.lathe([(0, 1.1, 1.1), (0.5, 1.4, 1.4), (3.4, 1.4, 1.4), (4.2, 0.7, 0.7), (4.8, 0.5, 0.5)], 6, lambda span, _side: IRON if span in (0, 3) else (STEEL_LIGHT if span == 2 else "h"), axis="z")
    return s


def core():
    s = Solid("item_core", "A lumen core: the trench's ore in a cage, for deep machines.")
    s.gem((0, 0, 2.2), (1.2, 1.2, 1.9), LAMP)
    for z in (0.3, 4.1):
        s.lathe([(z - 0.3, 1.6, 1.6), (z + 0.3, 1.6, 1.6)], 6, IRON, axis="z")
    for k in range(3):
        with s.at(rz=120 * k):
            s.box((1.45, 0, 2.2), (0.35, 0.35, 3.8), STEEL_LIGHT)
    return s


def salvage():
    s = Solid("item_salvage", "A bundle of scrap from a wreck.")
    with s.at(0, 0, 0.9, rz=20, ry=8):
        s.box((0, 0, 0), (4.4, 1.2, 0.8), RUST_LIGHT)
    with s.at(0.3, 0.6, 1.3, rz=-40, ry=-14):
        s.box((0, 0, 0), (3.8, 0.8, 0.8), IRON)
    with s.at(-0.4, -0.7, 1.2, rz=70):
        s.box((0, 0, 0), (2.6, 1.8, 0.3), RUST)
    s.lathe([(0.6, 0.8, 0.8, 1.2, -0.9), (1.4, 0.8, 0.8, 1.2, -0.9)], 6, STEEL, axis="z")
    return s


def simple_gem(name, note, key):
    s = Solid(name, note)
    s.gem((0, 0, 0), 1, key)
    return s


def bubble():
    s = Solid("bubble", "A bubble.")
    s.ball((0, 0, 0), 1, lambda span, _side: "7" if span > 0 else "6", sides=5, levels=2)
    return s


def blast(name, note, ball, points):
    s = Solid(name, note)
    s.ball((0, 0, 0), 0.8, ball, sides=7, levels=3)
    for x, y, z in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)):
        s.gem((x * 0.62, y * 0.62, z * 0.62), (0.38 if x else 0.3, 0.38 if y else 0.3, 0.38 if z else 0.3), points)
    return s


SOLIDS = [
    sub(),
    sub_pods(),
    *paints("sub_paint", "The PIKE's painted plates and fins.", sub_paint),
    sub_plate(),
    sub_hold(),
    sub_gun(),
    sub_prop(),
    torpedo(),
    pod("pod", "A supply pod from orbit, shut and floating: 16 tall, its origin in its middle.", False),
    pod("pod_open", "The pod with its four doors down.", True),
    chute(),
    beacon(),
    uplink_float(),
    trade_float(),
    cradle(),
    lifter(),
    terminal(),
    bench(),
    locker(),
    crate("crate_a", "A crate of stores.", ("i", (40, -10)), ("i", (40, 2))),
    crate("crate_b", "A crate of ore.", RUST_LIGHT, ORANGE),
    crate("crate_c", "A crate from orbit.", CREAM_DARK, CREAM),
    anchor(),
    flag(),
    ingot("item_copper", "Ingots of copper.", ("q", (-20, 2)), ("s", (-20, 0))),
    ingot("item_cobalt", "Ingots of cobalt.", ("5", (44, 0)), ("6", (44, -4))),
    ingot("item_steel", "Ingots of steel.", STEEL, STEEL_LIGHT),
    plate_stack(),
    wire(),
    circuit(),
    battery(),
    glass_pane(),
    sealant(),
    medkit(),
    canister(),
    core(),
    salvage(),
    blast("blast", "A lump of a blast's fire, which the game grows, at its hottest.", "t", "8"),
    blast("blast_warm", "The same as it cools.", ("s", (-14, -2)), ("s", (-4, 4))),
    blast("blast_low", "The same as it goes out.", ("v", (14, -4)), ("r", (-24, -4))),
    blast("blast_core", "The flash a blast begins with.", "8", "8"),
    bubble(),
    simple_gem("speck", "A speck adrift in the water, which the game makes small.", "O"),
]
