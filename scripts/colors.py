"""The colors of what people built and what grew, by name, for the scripts.

A name is a palette key or a key and a nudge (`mesh.py`). One set for all, so
the boat, the subs, the bases, the suits and the pods read as one maker's.
"""

from mesh import MAX_CORNERS, MAX_TRIANGLES, Solid, color_of, num, shifted

STEEL = "N"
STEEL_LIGHT = "O"
STEEL_DARK = "M"
IRON = "L"
BLACK = "K"
RUBBER = ("K", (0, -5))
CREAM = ("O", (-170, 16))
CREAM_DARK = ("N", (-170, 16))
DECK = ("M", (-10, 4))
OXIDE = ("u", (8, 0))
HAZARD = "s"
AMBER = ("s", (-6, 4))
GLASS = "5"
GLASS_LIGHT = "6"
LAMP = "7*"
SCREEN = "6*"
ORANGE = ("r", (-20, 2))
RUST = ("p", (-14, 2))
RUST_LIGHT = ("q", (-18, 2))
WOOD = ("b", (-10, -8))
RED = ("v", (12, 0))


def lit(key):
    """A color as what gives light has it (`mesh.py`): a lamp, a crystal's tip."""
    k, nudge = color_of(key)
    return (k.rstrip("*") + "*", nudge)


# The colors a player can paint a hull or a suit, in the order of
# `figure::PAINTS` and of `Paint` in `src/craft/look.rs`. Each gives, for a key
# of the hull's ramp, p dark to t light, that paint's own color.


def ramped(p, q, r, s, t):
    return lambda key: {"p": p, "q": q, "r": r, "s": s, "t": t}[color_of(key)[0]]


PAINTS = [
    ("AMBER", lambda key: key),
    ("CORAL", ramped(("p", (-22, 0)), ("q", (-25, 2)), ("r", (-28, 4)), ("s", (-26, 0)), ("s", (-24, 8)))),
    ("ROSE", ramped("u", "v", ("v", (0, 8)), "w", "x")),
    ("VIOLET", ramped("1", "2", "3", "4", ("4", (0, 14)))),
    ("BLUE", ramped(("5", (40, -18)), ("5", (38, -10)), ("5", (38, 0)), ("6", (36, -10)), ("6", (30, 2)))),
    ("TEAL", ramped(("5", (0, -16)), ("5", (0, -7)), "5", ("5", (0, 9)), "6")),
    ("GREEN", ramped("f", "g", "h", "i", ("i", (0, 14)))),
    ("WHITE", ramped(("M", (-170, 18)), ("N", (-170, 16)), ("O", (-170, 15)), "8", "8")),
]


def paints(name, note, make):
    """A solid for each paint: `make(name, note, paint)` is given a function
    from a key of the hull's ramp to that paint's color."""
    return [make(f"{name}_{k}", f"{note} In {title.lower()}.", paint) for k, (title, paint) in enumerate(PAINTS)]


def coats(name, note, solid, file):
    """A solid whose faces are plain keys or `paint` or `trim`, the last two
    with `+` or `-` for a shade up or down, cut into `NAME`, the plain ones,
    and `NAME_paint_N` and `NAME_trim_N` for each paint. The plain part is
    `NAME`, `NAME_2` and on where it has more corners than a solid holds."""
    shade = {"": "r", "+": "s", "-": "q"}
    out = pieces(name, note, [face for face in solid.faces if not face[3].startswith(("paint", "trim"))])
    for coat in ("paint", "trim"):
        faces = [face for face in solid.faces if face[3].startswith(coat)]
        if not faces:
            continue
        for number, (title, paint) in enumerate(PAINTS):
            made = Solid(f"{name}_{coat}_{number}", f"The {coat} of `{name}`, {title.lower()}.")
            for p, q, r, key, _ in faces:
                k, nudge = color_of(paint(shade[key[len(coat):]]))
                made.faces.append((p, q, r, k, nudge))
            out.append(made)
    file.extend(out)


def pieces(name, note, faces):
    """Faces as one solid, or as many as their corners need."""
    out, places = [], set()
    for face in faces:
        spots = {tuple(num(v) for v in corner) for corner in face[:3]}
        full = out and (len(places | spots) > MAX_CORNERS or len(out[-1].faces) >= MAX_TRIANGLES)
        if not out or full:
            out.append(Solid(name if not out else f"{name}_{len(out) + 1}", note))
            places = set()
        places |= spots
        out[-1].faces.append(face)
    return out
