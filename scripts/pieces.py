"""Cuts the solids that cast shadows near the eye into small pieces: reads the
mesh files `models.py` and `vessels.py` wrote, and writes `assets/pieces.mesh`
and the table in `src/pieces.rs`. Run it after either: `python scripts/pieces.py`.

Where a shadow's edge may lie, the engine tries every face of the solid that
casts it, a pixel at a time, so a solid of 400 faces a few steps off costs ten
times one of 40. Drawn as pieces that lie each in its own place, the picture is
the same and the deck of the boat takes half the time.
"""

import os
import re

from mesh import ASSETS, SRC

# The most triangles of a piece.
MOST = 32

# What is cut: the solids of these files whose names start so.
CUT = [
    ("boat.mesh", ("boat_",)),
    ("models.mesh", ("sub", "terminal", "bench", "locker", "cradle")),
    ("diver.mesh", ("diver_body", "diver_head")),
    ("vessels.mesh", ("grampus",)),
    ("base.mesh", ("base_",)),
    ("reef.mesh", ("rock", "boulder", "spire", "stack", "coral", "clam", "sponge", "scrap", "container")),
]


def solids(file):
    """Each solid of a mesh file: its name, its corners and its triangles."""
    found = []
    with open(os.path.join(ASSETS, file), encoding="utf-8") as lines:
        for line in lines:
            words = line.split()
            if not words or words[0].startswith("#"):
                continue
            if words[0] == "solid":
                found.append((words[1], {}, []))
            elif words[0] == "corner":
                found[-1][1][words[1]] = words[2:5]
            elif words[0] == "triangle":
                found[-1][2].append(words[1:])
    return found


def cut(places, faces):
    """The faces in runs of at most MOST, halved each time along their longest way."""
    if len(faces) <= MOST:
        return [faces]
    middles = [[sum(float(places[c][k]) for c in face[:3]) / 3 for k in range(3)] for face in faces]
    way = max(range(3), key=lambda k: max(m[k] for m in middles) - min(m[k] for m in middles))
    order = sorted(range(len(faces)), key=lambda n: (middles[n][way], n))
    half = len(order) // 2
    return cut(places, [faces[n] for n in order[:half]]) + cut(places, [faces[n] for n in order[half:]])


def main():
    out, table = [], []
    for file, starts in CUT:
        for name, places, faces in solids(file):
            if len(faces) <= MOST or not name.startswith(starts):
                continue
            names = []
            for number, piece in enumerate(cut(places, faces), 1):
                names.append(f"{name}__{number}")
                used = {}
                for face in piece:
                    for corner in face[:3]:
                        used.setdefault(corner, f"c{len(used)}")
                out.append(f"solid {names[-1]}")
                out += [f"corner {new} {' '.join(places[old])}" for old, new in used.items()]
                out += [" ".join(["triangle", *(used[c] for c in face[:3]), *face[3:]]) for face in piece]
                out.append("")
            table.append((name, names))
    with open(os.path.join(ASSETS, "pieces.mesh"), "w", newline="\n", encoding="utf-8") as mesh:
        mesh.write("# Solids cut into small pieces, written by `python scripts/pieces.py`.\n# Change that script, not this file.\n\n")
        mesh.write("\n".join(out))
    rows = "".join(f'    ("{name}", &[{", ".join(chr(34) + n + chr(34) for n in names)}]),\n' for name, names in sorted(table))
    path = os.path.join(SRC, "pieces.rs")
    with open(path, encoding="utf-8") as source:
        text = source.read()
    text = re.sub(r"(const PIECES: [^\n]*= &\[\n).*?(\];\n)", lambda m: m[1] + rows + m[2], text, flags=re.S)
    with open(path, "w", newline="\n", encoding="utf-8") as source:
        source.write(text)
    print(f"assets/pieces.mesh: {len(table)} solids in {sum(len(names) for _, names in table)} pieces")


if __name__ == "__main__":
    main()
