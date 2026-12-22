"""The colors of what people built and what grew, by name, for the scripts.

A name is a palette key or a key and a nudge (`mesh.py`). One set for all, so
the boat, the subs, the bases, the suits and the pods read as one maker's.
"""

from mesh import shifted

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
LAMP = "7"
SCREEN = "6"
ORANGE = ("r", (-20, 2))
RUST = ("p", (-14, 2))
RUST_LIGHT = ("q", (-18, 2))
WOOD = ("b", (-10, -8))
RED = ("v", (12, 0))

# The colors a player can paint a hull or a suit, in the order of their
# numbers: each a turn of the hull's own ramp, or of the rock's for the two
# with no hue. The names are the game's to show.
PAINTS = [
    ("AMBER", lambda key: key),
    ("CORAL", lambda key: shifted(key, -38, 4)),
    ("ROSE", lambda key: shifted(key, -80, 6)),
    ("VIOLET", lambda key: shifted(key, -150, 4)),
    ("BLUE", lambda key: shifted(key, 172, 2)),
    ("TEAL", lambda key: shifted(key, 134, -6)),
    ("GREEN", lambda key: shifted(key, 86, -6)),
    ("WHITE", lambda key: {"p": ("M", (-170, 18)), "q": ("N", (-170, 16)), "r": ("O", (-170, 14)), "s": ("8", None), "t": ("8", None)}[key if isinstance(key, str) else key[0]]),
]


def paints(name, note, make):
    """A solid for each paint: `make(name, note, paint)` is given a function
    from a key of the hull's ramp to that paint's color."""
    return [make(f"{name}_{k}", f"{note} In {title.lower()}.", paint) for k, (title, paint) in enumerate(PAINTS)]
