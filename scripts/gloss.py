"""What each face of a solid is made of, for the light it mirrors (`mesh.py` writes
it as the last word of a triangle's line): `steel`, `paint`, `crystal` or nothing.

It goes by the file, the solid's name and the color, so a new model made of the
colors of `colors.py` is right with nothing to say; a thing of cloth, paper, flesh
or leaves goes in `SOFT` below. Glass, skin, wood, rubber, rope, rust, concrete,
rock and what grows mirror nothing.
"""

import re

# What people made.
MADE = {
    "models.mesh", "boat.mesh", "rig.mesh", "jetski.mesh", "marlin.mesh", "walker.mesh",
    "diver.mesh", "vessels.mesh", "base.mesh", "rooms.mesh", "dress.mesh",
}
# Of those, what mirrors nothing at all.
DULL = ("rope", "life_ring", "bubble", "blast", "speck", "chute")
# And what is soft, or alive: its steel alone is glossy, a hook or a rim.
SOFT = (
    "in_bunk", "in_medbay_2", "nook_seat", "nook_plant", "nook_palm", "nook_tank", "hang_fern",
    "hang_books", "hang_map", "hang_print", "hang_reef_print", "hang_jars", "hang_board", "hang_masks",
    "marlin_bait", "marlin_drum", "boat_desks", "rig_desks",
)

# Ore, but for the stone it stands in and the plates of the hulk.
ORE = ("shard_", "ore_", "crystal_")
METAL_ORE = ("shard_hull", "shard_iron", "ore_iron")

# A solid in one of the player's paints: `colors.py`'s TEAL is a glass's color.
COAT = re.compile(r"_(paint|trim|band|guard)_\d")

# Colors of things that are not paint, as keys and nudges, and the shades near them:
# wood, rust, the quilted suit, a diver's hair, the weed on the rig and chum.
NOT_PAINT = [
    ("q", -22, -12), ("r", -14, -8), ("p", -14, 2), ("q", -18, 2),
    ("v", 28, -4), ("v", 28, -9), ("w", 24, 0), ("q", -8, -9), ("g", 20, -4), ("f", 20, -4),
    ("v", -6, -14), ("v", 4, -4),
]


def gloss_of(file, name, key, nudge):
    """The word for a face of color `key`, moved by `nudge`, or None."""
    hue, light = nudge or (0, 0)
    nudged = (hue, light) != (0, 0)
    if key.endswith("*"):
        return None
    if name.startswith(METAL_ORE):
        return "steel" if key in "MNO" and not nudged else None
    if name.startswith(ORE):
        # K to N are the stone at its foot.
        return None if name.startswith("ore_base") or key in "KLMN" else "crystal"
    if file not in MADE or any(word in name for word in DULL):
        return None
    if COAT.search(name):
        return "paint"
    if key in "LMNO" and hue == 0:
        # Steel, and its shades. The ribbed suit's joints and gloves are rubber.
        return None if re.fullmatch(r"diver_(body|arm|fore|thigh|shin)_1", name) and key == "L" else "steel"
    if name.startswith(SOFT):
        return None
    if key in "LMNO":
        # Cream and white paint are a light stone's gray turned far round and made
        # paler; the rig's concrete and its shells are as gray as they were.
        return "paint" if abs(hue) >= 160 and light >= 8 else None
    if key in "56":
        # Plain, it is glass and screens: nudged, it is blue and teal paint.
        return "paint" if nudged else None
    if any(key == k and hue == h and abs(light - l) <= 4 for k, h, l in NOT_PAINT):
        return None
    return "paint" if key in "pqrstuvwx1234fghi8" else None
