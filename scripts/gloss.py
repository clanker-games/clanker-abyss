"""What each face of a solid is made of, for the light it mirrors (`mesh.py` writes
it as the last word of a triangle's line): `steel`, `paint`, `crystal` or nothing.

It goes by the file, the solid's name and the color, so a new model made of the
colors of `colors.py` is right with nothing to say. Glass, skin, wood, rubber,
rope, rock and what grows mirror nothing.
"""

# What people made.
MADE = {
    "models.mesh", "boat.mesh", "rig.mesh", "jetski.mesh", "marlin.mesh", "walker.mesh",
    "diver.mesh", "vessels.mesh", "base.mesh", "rooms.mesh", "dress.mesh",
}
# Of those, what is cloth, rope or paper, or no thing at all.
DULL = ("rope", "life_ring", "in_bunk", "bubble", "blast", "speck", "chute")

# Ore, but for the stone it stands in and the plates of the hulk.
ORE = ("shard_", "ore_", "crystal_")
NOT_ORE = ("ore_base", "shard_hull", "shard_iron", "ore_iron")


def gloss_of(file, name, key, nudge):
    """The word for a face of color `key`, moved by `nudge`, or None."""
    nudged = bool(nudge) and tuple(nudge) != (0, 0)
    if name.startswith(ORE) and not name.startswith(NOT_ORE):
        # The stone at its foot is of the rock's own colors, as they are.
        return None if key in "KLMN" and not nudged else "crystal"
    if name.startswith(("shard_hull", "shard_iron", "ore_iron")):
        return "steel" if key in "MNO" and not nudged else None
    if file not in MADE or any(word in name for word in DULL):
        return None
    if key in "LMNO":
        if not nudged:
            return "steel"
        # Cream and white paint are a light stone's gray turned far round.
        return "paint" if abs(nudge[0]) >= 160 else None
    if key in "56":
        # Plain, it is glass and screens: nudged, it is blue and teal paint.
        return "paint" if nudged else None
    return "paint" if key in "pqrstuvwx1234fghi8" else None
