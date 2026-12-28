"""What stands in the rooms of a sub or a base: `assets/rooms.mesh`.

Each stands on its floor with its origin in its middle and its front to +x,
and comes twice: as it is with the lamps on, and `NAME_dark`, on the emergency
lamps. `draw_stand` in `src/craft/interior.rs` places them.
"""

import math

import art_gear
from colors import *
from mesh import Solid, TAU, color_of, cut_rect

EIGHTH = TAU / 16

DOWN = {"8": "N", "O": "M", "N": "L", "M": "L", "L": "K", "K": "K", "t": "q", "s": "q", "r": "p", "q": "p", "p": "p", "e": "b", "d": "b", "c": "a", "b": "a", "a": "a", "x": "v", "w": "u", "v": "u", "u": "u", "i": "g", "h": "f", "g": "f", "f": "f", "7": "K", "6": "K", "5": "K"}


def darkened(solid):
    """The same with no power: every color down its ramp, what was lit out."""
    out = Solid(f"{solid.name}_dark", f"`{solid.name}` with no power.")
    for p, q, r, key, nudge in solid.faces:
        key = key.rstrip("*")
        hue, light = nudge or (0, 0)
        hue = 0 if abs(hue) == 170 else hue
        out.faces.append((p, q, r, DOWN.get(key, key), (hue if key not in "567" else 0, max(-30, min(light, 0) - 7))))
    return out


# A lit pane that faces up, which the room's lamps make lighter.
FACING_UP = lit(("6", (0, 12)))


def screen(s, x, y, z, wide, high, key=SCREEN, lean=0.0):
    """A lit pane facing +x, with a line or two of what it shows."""
    s.quad((x + lean, y - wide / 2, z), (x + lean, y + wide / 2, z), (x, y + wide / 2, z + high), (x, y - wide / 2, z + high), lit(key))
    # Lit as the pane is, so that no lamp of the room makes the two alike.
    dark = lit(("5", (0, -25))) if key != "5" else lit("7")
    for k in range(2):
        f = 0.28 + k * 0.34
        px = x + lean * (1 - f) + 0.06
        s.quad((px, y - wide * 0.36, z + high * f), (px, y + wide * (0.1 + 0.2 * k), z + high * f), (px, y + wide * (0.1 + 0.2 * k), z + high * (f + 0.12)), (px, y - wide * 0.36, z + high * (f + 0.12)), dark)


def console():
    s = Solid("in_console", "A console, 12 long and 6 deep: a sloped desk under three screens.")
    s.prism([(-3, 0), (1.6, 0), (2.2, 1.2), (2.2, 6.6), (-3, 8.4)], -6, 6, STEEL, ends=(CREAM, CREAM))
    s.prism([(-1.4, 7.9), (3.0, 6.3), (3.0, 7.0), (-1.4, 8.7)], -5.7, 5.7, STEEL_DARK)
    s.box((2.25, 0, 3.4), (0.4, 7.6, 3.4), IRON)
    s.prism([(-3, 8.2), (-1.6, 8.2), (-2.2, 16.2), (-3, 16.2)], -6, 6, IRON)
    screen(s, -2.1, -3.6, 9.4, 4.0, 5.4, "5", 0.45)
    screen(s, -2.1, 0.9, 9.4, 4.0, 5.4, SCREEN, 0.45)
    screen(s, -2.1, 4.5, 9.4, 2.2, 5.4, HAZARD, 0.45)
    for y, key in ((-4.6, RED), (-3.4, HAZARD), (-2.2, LAMP), (0.6, LAMP), (1.8, HAZARD), (4.0, LAMP)):
        s.box((1.4, y, 7.7), (0.8, 0.8, 0.6), key)
    s.box((0.0, 2.9, 8.5), (1.2, 0.5, 1.6), BLACK)
    return s


def helm():
    s = Solid("in_helm", "The large sub's helm, 20 long and 6 deep, low under the window; its wheel is `in_yoke`.")
    s.prism([(-3, 0), (1.0, 0), (2.0, 1.4), (2.6, 6.2), (-3, 7.8)], -10, 10, STEEL, ends=(CREAM, CREAM))
    s.prism([(-3, 7.6), (2.9, 5.9), (2.9, 6.7), (-3, 8.8)], -9.8, 9.8, IRON)
    for side in (-1, 1):
        s.prism([(-3, 0), (4.4, 0), (4.4, 5.8), (-3, 7.6)], side * 8.4, side * 10, CREAM)
        s.box((3.0, side * 7.4, 8.0), (0.7, 0.7, 3), STEEL_LIGHT, lean=(0.8, 0))
        s.box((3.8, side * 7.4, 9.8), (1.2, 1.4, 1.2), RED)
    for y, wide, key in ((-6.0, 3.6, SCREEN), (0, 5.2, FACING_UP), (6.0, 3.6, SCREEN)):
        s.quad((1.8, y - wide / 2, 7.2), (1.8, y + wide / 2, 7.2), (-2.4, y + wide / 2, 8.8), (-2.4, y - wide / 2, 8.8), key)
        s.quad((0.9, y - wide * 0.3, 7.65), (0.9, y + wide * 0.3, 7.65), (0.2, y + wide * 0.3, 7.95), (0.2, y - wide * 0.3, 7.95), LAMP)
    return s


def yoke():
    s = Solid("in_yoke", "The large sub's wheel, a yoke that the game turns about x, its column behind it.")
    s.tube([(-4.4, 0, 0), (0, 0, 0)], 0.5, 5, STEEL_LIGHT)
    s.hoop((0, 0, 0), 2.7, 0.35, 8, BLACK)
    s.box((0, 0, 0), (0.6, 5, 0.6), HAZARD)
    s.box((0.2, 0, 0), (0.8, 1.2, 1.2), IRON)
    return s


def chart():
    s = Solid("in_chart", "The chart table, 16 a side: a lit sea under glass, its floor in steps.")
    s.lathe([(0, 6.4, 6.4), (1.0, 6.0, 6.0), (1.4, 3.4, 3.4), (5.0, 3.4, 3.4)], 8, lambda span, _side: STEEL_DARK if span < 2 else CREAM, axis="z", phase=EIGHTH)
    shape = [(8, -4.6), (8, 4.6), (4.6, 8), (-4.6, 8), (-8, 4.6), (-8, -4.6), (-4.6, -8), (4.6, -8)]
    s.prism(shape, 4.8, 6.9, STEEL, axis="z", ends=(IRON, "5"))
    s.loft([[(x * 1.02, y * 1.02, 6.2) for x, y in shape], [(x * 1.02, y * 1.02, 7.4) for x, y in shape], [(x * 0.88, y * 0.88, 7.4) for x, y in shape]], HAZARD, ends=(False, False))
    # The slope, the shelf and a seamount, in light.
    s.prism([(6.6, 0.4), (6.6, 4.0), (3.8, 6.6), (-3.8, 6.6), (-6.6, 4.0), (-6.6, 1.4), (-2, 2.4), (2.4, 0.2)], 6.9, 7.7, "5", axis="z", ends=(None, "6"))
    s.prism([(5.8, 2.6), (5.8, 4.0), (3.6, 6.0), (-3.6, 6.0), (-4.8, 4.8), (0.4, 4.4)], 7.7, 8.4, "6", axis="z", ends=(None, "7"))
    s.lathe([(6.9, 2.0, 1.8, -2.8, -3.4), (8.2, 1.0, 0.9, -2.8, -3.2), (8.9, 0, 0, -2.8, -3.2)], 6, "6", axis="z")
    return s


def workbench():
    s = Solid("in_workbench", "A workbench, 24 long and 6 deep: a press, a vise, drawers and a board of tools.")
    s.box((0, 0, 7.0), (6.4, 24, 1.2), STEEL, top=STEEL_LIGHT)
    for y in (-11, 11):
        s.box((0, y, 3.2), (5.6, 1.4, 6.4), IRON)
    for y in (-6.6, 5.6):
        s.box((-0.2, y, 3.9), (5.2, 6.4, 5.0), ORANGE)
        for z in (2.6, 4.8):
            s.box((2.5, y, z), (0.4, 3.0, 0.6), STEEL_LIGHT)
    # The board and its tools.
    s.box((-2.9, 0, 9.2), (0.5, 22, 3.2), CREAM_DARK)
    for k, (y, key, high) in enumerate(((-9, RED, 2.6), (-7.2, STEEL_LIGHT, 2.8), (-5.4, HAZARD, 2.0), (-3.6, STEEL, 2.8), (-1.8, BLACK, 2.3))):
        s.box((-2.4, y, 10.4 - high / 2), (0.6, 0.8, high), key)
        s.box((-2.4, y, 10.5), (0.7, 1.3, 0.5), IRON)
    screen(s, -2.55, 8.4, 7.8, 4.4, 2.8)
    # The press.
    for y in (0.8, 5.4):
        s.box((-1.2, y, 10.4), (1.6, 0.9, 5.8), HAZARD)
    s.box((-0.6, 3.1, 13.8), (3.6, 5.8, 1.6), HAZARD)
    s.lathe([(9.8, 0.5, 0.5, 0, 3.1), (10.8, 1.2, 1.2, 0, 3.1), (13.0, 1.2, 1.2, 0, 3.1)], 6, STEEL_DARK, axis="z", ends=(LAMP, None))
    s.box((0, 3.1, 7.9), (3.4, 3.4, 0.6), IRON, top="6")
    s.box((1.8, -8.6, 8.4), (2.2, 1.8, 1.6), IRON)
    s.box((1.8, -5.0, 7.9), (1.4, 3.0, 0.6), ("q", (-18, 0)))
    return s


def suits():
    s = Solid("in_suits", "A rack of suits, 14 long and 6 deep: three hung under their helmets, a box of masks beside.")
    s.box((-2.6, 0, 8.4), (0.7, 14, 16.8), CREAM_DARK)
    s.box((-0.4, 0, 0.5), (5.0, 14, 1.0), IRON)
    s.box((-0.2, 0, 12.9), (4.6, 14, 0.6), STEEL, top=STEEL_LIGHT)
    for y in (-6.8, 6.8):
        s.box((-0.4, y, 7.0), (5.0, 0.5, 12.4), STEEL)
    for y, main, light in ((-4.6, "K", "L"), (-1.0, "N", "O"), (2.6, ("v", (28, -2)), ("w", (24, 0)))):
        s.lathe([(11.6, 0.5, 0.9, 0, y), (10.8, 1.0, 1.5, 0, y), (6.6, 1.0, 1.2, 0, y)], 5, main, axis="z")
        for side in (-1, 1):
            s.tube([(0, y + side * 1.35, 10.6), (0.2, y + side * 1.6, 8.2), (0.5, y + side * 1.5, 6.2)], [0.55, 0.5, 0.35], 3, light)
            s.tube([(0, y + side * 0.6, 6.8), (0.3, y + side * 0.6, 1.4)], [0.65, 0.5], 4, main)
        s.ball((0.2, y, 14.6), (1.35, 1.3, 1.4), light, sides=5, levels=2)
        s.quad((1.45, y - 0.7, 14.0), (1.45, y + 0.7, 14.0), (1.2, y + 0.7, 15.2), (1.2, y - 0.7, 15.2), "6")
    s.box((0, 5.3, 4.0), (2.6, 1.8, 6.0), ORANGE, top=STEEL_LIGHT)
    return s


def bunk():
    s = Solid("in_bunk", "Two bunks, 28 long and 10 deep, one over the other, with a ladder at its front.")
    for y in (-13.7, 13.7):
        s.box((0, y, 9.4), (9.6, 0.7, 18.8), CREAM_DARK)
    s.box((-4.7, 0, 9.4), (0.5, 27, 18.8), CREAM)
    for z, blanket in ((2.8, ("5", (40, -14))), (11.6, ("v", (20, -6)))):
        s.box((0, 0, z), (9.4, 27, 1.0), STEEL_DARK)
        s.box((0.1, 0, z + 1.3), (8.4, 26, 1.6), CREAM)
        s.box((0.2, 3.6, z + 1.6), (8.8, 18, 1.6), blanket)
        s.box((0.0, -10.4, z + 2.6), (6.0, 4.0, 1.4), "8", taper=(0.8, 0.7))
        s.box((4.5, 0, z + 1.0), (0.5, 27, 1.8), HAZARD)
        s.box((-4.2, -10.4, z + 5.6), (0.6, 2.4, 1.0), LAMP)
    for y in (8.8, 12.2):
        s.box((5.2, y, 9.0), (0.6, 0.6, 17), STEEL_LIGHT)
    for z in (3, 6.2, 9.4, 12.6, 15.8):
        s.box((5.2, 10.5, z), (0.6, 3.4, 0.6), STEEL_LIGHT)
    return s


def core():
    s = Solid("in_core", "The power room's column, 16 a side and 22 high: a cage, its glass drawn by the game.")
    s.lathe([(0, 8.4, 8.4), (2.2, 8.4, 8.4), (3.4, 6.4, 6.4)], 8, lambda span, _side: IRON if span == 0 else HAZARD, axis="z", phase=EIGHTH)
    s.lathe([(22, 8.4, 8.4), (20, 8.4, 8.4), (18.8, 6.4, 6.4)], 8, lambda span, _side: IRON if span == 0 else HAZARD, axis="z", phase=EIGHTH)
    for k in range(4):
        with s.at(rz=90 * k + 45):
            s.prism([(5.6, 3), (8.0, 1.6), (7.2, 11), (8.0, 20.4), (5.6, 19)], -0.8, 0.8, STEEL)
            s.tube([(7.0, 2.2, 2), (7.2, 2.2, 20)], 0.4, 4, STEEL_LIGHT)
    for z in (7.4, 14.6):
        s.hoop((0, 0, z), 6.4, 0.5, 8, STEEL_DARK, axis="z")
    return s


def engine():
    s = Solid("in_engine", "An engine, 44 long along y and 14 deep, its front to +x: its tappets are the game's.")
    s.box((0, 0, 1.8), (14, 44, 3.6), IRON, taper=(0.94, 0.98))
    s.soft_box((-0.4, 0, 8.0), (10.4, 38, 9.4), STEEL, cut=2.4, axis="y", ends=(STEEL_DARK, STEEL_DARK))
    s.box((-0.4, 0, 12.9), (6.0, 36, 1.0), ORANGE)
    for k in range(5):
        y = -15 + k * 7.5
        s.lathe([(4.6, 1.8, 1.8, y, 8.2), (5.9, 1.5, 1.5, y, 8.2)], 6, STEEL_DARK, ends=(None, HAZARD))
        s.tube([(4.4, y + 3, 11.4), (6.4, y + 3, 11.0), (6.6, y + 3, 4.0)], 0.6, 4, ("q", (-18, 0)))
    s.tube([(6.6, -18, 4.2), (6.6, 19, 4.2)], 0.9, 5, ("q", (-18, 0)))
    s.lathe([(19, 4.6, 4.6, -0.4, 8.0), (22, 4.6, 4.6, -0.4, 8.0)], 10, IRON, axis="y", ends=(None, STEEL_LIGHT))
    s.lathe([(22, 1.2, 1.2, -0.4, 8.0), (23.2, 1.0, 1.0, -0.4, 8.0)], 6, HAZARD, axis="y")
    s.tube([(-2, -18, 12), (-2, -18, 17), (-5, -18, 21.6)], 2.2, 6, STEEL_LIGHT)
    s.box((5.2, -20.4, 8.4), (1.4, 3.0, 5.0), CREAM)
    s.quad((5.95, -21.4, 8.6), (5.95, -19.4, 8.6), (5.95, -19.4, 10.2), (5.95, -21.4, 10.2), SCREEN)
    return s


def pump():
    s = Solid("in_pump", "A bilge pump, 16 long and 12 deep: a drum, a motor and pipes to floor and ceiling.")
    s.box((0, 0, 1.4), (11.4, 15.6, 2.8), IRON, taper=(0.94, 0.96))
    s.lathe([(-6.6, 3.0, 3.0, 0, 6.6), (-5.6, 4.0, 4.0, 0, 6.6), (1.4, 4.0, 4.0, 0, 6.6), (2.4, 3.0, 3.0, 0, 6.6)], 8, lambda span, _side: ("h", (40, -6)) if span == 1 else ("g", (40, -6)), axis="y", phase=EIGHTH)
    s.lathe([(2.4, 1.0, 1.0, 0, 6.6), (3.4, 2.7, 2.7, 0, 6.6), (7.2, 2.7, 2.7, 0, 6.6)], 8, STEEL, axis="y", phase=EIGHTH, ends=(None, STEEL_DARK))
    s.tube([(-0.6, -3, 9.6), (-0.6, -3, 21.8)], 1.5, 6, STEEL_LIGHT)
    s.tube([(3.6, -3, 6.0), (5.4, -3, 5.4), (5.4, -3, 0)], 1.3, 6, STEEL_LIGHT)
    s.hoop((-0.6, -3, 14.4), 2.7, 0.45, 7, RED, axis="x")
    s.box((-0.6, -3, 14.4), (3.6, 0.7, 0.7), RED)
    s.lathe([(3.4, 1.3, 1.3, 5.2, 8.6), (3.9, 1.3, 1.3, 5.2, 8.6)], 8, CREAM, ends=(None, "8"))
    return s


# The deep teal of a blanket and a sign.
TEAL_DARK = ("5", (0, -6))


def medbay():
    s = Solid("in_medbay", "The medbay, 28 long and 10 deep: a bed under a scanning arch, and a cabinet with a screen.")
    s.box((-4.7, 0, 7.0), (0.5, 27.6, 14.0), CREAM_DARK)
    # The bed on its two feet, its blanket and its pillow.
    for y in (-10.0, 1.6):
        s.box((0, y, 1.8), (5.6, 2.4, 3.6), IRON)
    s.soft_box((0, -4.2, 4.4), (8.0, 18.6, 1.6), CREAM, cut=0.5, axis="y")
    s.box((0.1, -2.2, 5.5), (7.4, 12.4, 0.8), TEAL_DARK, top="6")
    s.box((0, -11.2, 5.8), (5.2, 3.2, 1.2), "8", taper=(0.85, 0.8))
    # The arch that goes over a diver, lit under.
    for x in (-4.0, 4.2):
        s.box((x, -3.2, 6.2), (0.9, 2.6, 12.4), HAZARD if x > 0 else STEEL)
    s.box((0.1, -3.2, 12.8), (9.2, 3.2, 1.6), HAZARD)
    s.box((0.1, -3.2, 11.9), (6.4, 1.6, 0.3), LAMP)
    # The cabinet: drawers, a screen, and a plus on its door.
    s.box((-0.6, 10.2, 5.2), (7.6, 6.6, 10.4), CREAM, top=STEEL_LIGHT)
    s.box((3.25, 10.2, 5.2), (0.3, 5.8, 9.2), CREAM_DARK)
    s.box((3.5, 10.2, 5.8), (0.3, 1.1, 3.6), TEAL_DARK)
    s.box((3.5, 10.2, 5.8), (0.3, 3.6, 1.1), TEAL_DARK)
    s.box((-3.0, 10.2, 12.4), (1.0, 5.6, 3.6), IRON)
    s.quad((-2.45, 7.8, 11.0), (-2.45, 12.6, 11.0), (-2.45, 12.6, 13.8), (-2.45, 7.8, 13.8), SCREEN)
    for y, key in ((8.6, RED), (10.0, ORANGE), (11.4, TEAL_DARK)):
        s.lathe([(10.4, 0.5, 0.5, 1.6, y), (12.0, 0.5, 0.5, 1.6, y), (12.5, 0.25, 0.25, 1.6, y)], 5, key, axis="z", ends=(None, CREAM))
    return s


def rig():
    s = Solid("in_rig", "The rig of a suit bay: a footplate, two bars to hold at (1.6, 5.2, 9) to each side, and a mast 10 behind. Its arms are drawn by the game.")
    s.lathe([(0, 6.6, 6.6), (0.3, 6.4, 6.4)], 12, lambda span, side: HAZARD if side % 2 == 0 else BLACK, axis="z", ends=(None, STEEL_DARK))
    # Where the feet go.
    for y in (-1.5, 1.5):
        s.box((0.4, y, 0.4), (3.6, 1.5, 0.12), CREAM)
    for y in (-5.2, 5.2):
        s.lathe([(0, 1.0, 1.0, 1.6, y), (0.6, 0.8, 0.8, 1.6, y)], 6, IRON, axis="z", ends=(None, IRON))
        s.tube([(1.6, y, 0.4), (1.6, y, 10.2)], 0.34, 5, STEEL_LIGHT, ends=(None, STEEL_LIGHT))
        s.tube([(1.6, y, 8.1), (1.6, y, 9.9)], 0.52, 6, BLACK, ends=(BLACK, HAZARD))
    # The mast in the corner, and what its arms ride on.
    s.box((-10.2, 0, 9.4), (2.6, 5.4, 18.8), CREAM, top=STEEL)
    s.box((-8.8, 0, 9.0), (0.5, 2.6, 16.0), IRON)
    for z in (3.0, 6.0, 9.0, 12.0):
        s.box((-8.5, 0, z), (0.3, 2.0, 0.6), HAZARD)
    screen(s, -8.4, 0, 13.6, 2.2, 1.8)
    s.box((-9.0, 0, 15.0), (2.2, 10.6, 1.8), HAZARD, top=STEEL_LIGHT)
    for y in (-4.6, 4.6):
        s.ball((-8.0, y, 15.0), (1.3, 1.2, 1.2), STEEL, sides=6, levels=2)
    return s


def rig_ring():
    s = Solid("in_rig_ring", "The ring of light over the footplate of `in_rig`, on an arm from its mast. Its origin is the footplate's.")
    s.prism([(-10.6, 18.2), (-4.6, 18.6), (-4.6, 19.4), (-10.6, 20.4)], -1.2, 1.2, STEEL)
    s.hoop((0, 0, 19.0), 5.0, 0.6, 12, CREAM, axis="z")
    s.hoop((0, 0, 18.4), 4.9, 0.3, 12, LAMP, axis="z")
    return s


def uplink():
    s = Solid("in_uplink", "A base's uplink, 13 long and 6 deep: a desk with a screen, and beside it the drum of the cable, which goes up through the roof.")
    s.prism([(-3, 0), (1.6, 0), (2.2, 1.2), (2.2, 6.4), (-3, 8.0)], -6.4, 0.6, STEEL, ends=(CREAM, CREAM))
    s.prism([(-1.4, 7.5), (3.0, 6.0), (3.0, 6.7), (-1.4, 8.3)], -6.0, 0.4, STEEL_DARK)
    s.prism([(-3, 7.8), (-1.6, 7.8), (-2.2, 16.4), (-3, 16.4)], -6.4, 0.6, IRON)
    screen(s, -2.1, -2.9, 9.0, 5.6, 6.2, SCREEN, 0.45)
    for y, key in ((-4.8, LAMP), (-3.6, HAZARD), (-1.0, RED)):
        s.box((1.4, y, 7.4), (0.8, 0.8, 0.6), key)
    # The drum on its stand, wound with cable, and the cable up to a collar in the roof.
    for y in (1.3, 6.1):
        s.prism([(-2.8, 0), (2.4, 0), (0.7, 7.6), (-0.9, 7.6)], y - 0.35, y + 0.35, HAZARD)
    with s.at(-0.1, 3.7, 7.0, rz=90):
        s.lathe([(-2.0, 3.6, 3.6), (-1.5, 3.6, 3.6)], 10, STEEL_LIGHT, ends=(STEEL, STEEL))
        s.lathe([(-1.5, 2.7, 2.7), (1.5, 2.7, 2.7)], 10, lambda _span, side: BLACK if side % 2 else RUBBER)
        s.lathe([(1.5, 3.6, 3.6), (2.0, 3.6, 3.6)], 10, STEEL_LIGHT, ends=(STEEL, STEEL))
    s.tube([(-2.5, 3.7, 7.6), (-2.5, 3.7, 21.8)], 0.42, 5, BLACK)
    s.lathe([(19.6, 1.3, 1.3, -1.7, 3.7), (21.9, 1.3, 1.3, -1.7, 3.7)], 6, HAZARD, axis="z")
    return s


def hatch():
    s = Solid("in_hatch", "The large sub's top hatch from inside: a ladder 22 high, its rungs at x 0, y 0.35 from the floor's 2.2 up, 3 apart, and over who climbs it, at y 3.65, a round lid with its wheel in a collar.")
    # The rails and the rungs, where a climber's hands and feet take them.
    for x in (-2.3, 2.3):
        s.tube([(x, 0.35, 0), (x, 0.35, 21.6)], 0.4, 5, STEEL_LIGHT)
        s.box((x, 0.35, 0.3), (1.6, 1.6, 0.6), IRON)
    for k in range(7):
        s.box((0, 0.35, 2.2 + 3 * k), (4.4, 0.6, 0.45), HAZARD if k in (0, 6) else STEEL)
    # Where one stands to climb.
    s.hoop((0, 3.65, 0.06), 3.6, 0.32, 6, HAZARD, axis="z")
    # The collar in the ceiling, its bolts, the lid and its wheel.
    s.lathe([(22, 7.4, 7.4, 0, 3.65), (20.9, 7.4, 7.4, 0, 3.65), (20.3, 6.8, 6.8, 0, 3.65), (20.3, 5.4, 5.4, 0, 3.65), (21.4, 5.2, 5.2, 0, 3.65)], 10, lambda span, _side: (CREAM, HAZARD, STEEL_DARK, IRON)[span], axis="z", ends=(False, STEEL))
    for k in range(4):
        a = TAU * (k + 0.5) / 4
        s.box((6.1 * math.cos(a), 3.65 + 6.1 * math.sin(a), 20.1), (0.7, 0.7, 0.4), STEEL_LIGHT)
    s.hoop((0, 3.65, 20.2), 2.2, 0.28, 6, RED, axis="z")
    s.box((0, 3.65, 20.3), (4.2, 0.45, 0.4), RED)
    s.box((0, 3.65, 20.8), (0.9, 0.9, 1.4), STEEL_LIGHT)
    # A lamp to each side, that says where the way out is.
    for x in (-7.3, 7.3):
        s.box((x, 3.65, 20.6), (0.7, 5.0, 1.1), lit("7"))
    return s


# What stands aboard and on the boat too: only the dark ones are made here.
SHARED = [art_gear.bench(), art_gear.locker()] + [solid for solid in art_gear.SOLIDS if solid.name.startswith("crate_")]

MADE = [console(), helm(), yoke(), chart(), workbench(), suits(), bunk(), core(), engine(), pump(), medbay(), rig(), rig_ring(), uplink(), hatch()]
SOLIDS = [one for solid in MADE for one in (solid, darkened(solid))] + [darkened(solid) for solid in SHARED]
