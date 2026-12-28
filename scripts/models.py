"""Writes every mesh file of the game's assets but the seabed's and those of
`scripts/vessels.py`. Run it from the game's folder: `python scripts/models.py`.

The shapes are in `mesh.py`, the colors in `colors.py`, and the solids in a
file for each kind of thing: `art_gear.py`, `art_boat.py`, `art_rig.py`, `art_diver.py`,
`art_life.py`, `art_rooms.py`, `art_dress.py`,
`art_reef.py`, `art_atoll.py` and `art_giants.py`. `docs/art.md` is written too: every solid's
name, its size and what it is.
"""

import os

import art_atoll
import art_boat
import art_diver
import art_dress
import art_gear
import art_giants
import art_jetski
import art_life
import art_marlin
import art_reef
import art_rig
import art_rooms
import art_walker
from mesh import write

FILES = [
    ("models.mesh", "Abyss Miner's gear, pods, stations, items and the PIKE", art_gear),
    ("boat.mesh", "Abyss Miner's boat, the TENDER", art_boat),
    ("rig.mesh", "The rig of Abyss Miner, where a crew begins", art_rig),
    ("jetski.mesh", "Abyss Miner's JETSKI", art_jetski),
    ("marlin.mesh", "Abyss Miner's fishing boat, the MARLIN", art_marlin),
    ("walker.mesh", "Abyss Miner's GURNARD, the walking suit", art_walker),
    ("diver.mesh", "Abyss Miner's divers and what they hold", art_diver),
    ("life.mesh", "Abyss Miner's creatures", art_life),
    ("rooms.mesh", "What stands in the rooms of Abyss Miner's subs and bases", art_rooms),
    ("dress.mesh", "What makes the rooms of Abyss Miner's subs and bases lived in", art_dress),
    ("reef.mesh", "What stands on Abyss Miner's seabed", art_reef),
    ("atoll.mesh", "What the second reef of Abyss Miner has of its own", art_atoll),
    ("giants.mesh", "What is giant in the deep of Abyss Miner", art_giants),
]


def main():
    lists = []
    for file, title, module in FILES:
        write(file, title, "models.py", module.SOLIDS)
        rows = ["| Solid | Size, x y z | Lowest z | What it is |", "| --- | --- | --- | --- |"]
        for solid in module.SOLIDS:
            low, high = solid.bounds()
            size = " x ".join(f"{high[n] - low[n]:.0f}" for n in range(3))
            if solid.name.endswith("_dark"):
                continue
            rows.append(f"| `{solid.name}` | {size} | {low[2]:.0f} | {solid.note} |")
        lists.append(f"## {file}\n\n{title}.\n\n" + "\n".join(rows) + "\n")
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, "art_notes.md"), encoding="utf-8") as notes:
        head = notes.read()
    with open(os.path.join(here, "..", "docs", "art.md"), "w", newline="\n", encoding="utf-8") as out:
        out.write(head + "\n" + "\n".join(lists))


if __name__ == "__main__":
    main()
