"""Cuts the solids that cast shadows near the eye into small pieces: reads the
mesh files `models.py` and `vessels.py` wrote, and writes `assets/pieces.mesh`
and the tables in `src/pieces.rs`. Run it after either: `python scripts/pieces.py`.

Where a shadow's edge may lie, the engine tries every face of the solid that
casts it, a pixel at a time, so a solid of 400 faces a few steps off costs ten
times one of 40. Drawn as pieces that lie each in its own place, the picture is
the same and the deck of the boat takes half the time.
"""

import os
import re

from mesh import ASSETS, SRC

# The most triangles of a piece: 32 until the models were given about twice the
# triangles, which would have doubled the solids a frame has to draw.
MOST = 64

# What is cut: the solids of these files whose names start so.
CUT = [
    ("boat.mesh", ("boat_",)),
    ("rig.mesh", ("rig_",)),
    ("jetski.mesh", ("jetski",)),
    ("marlin.mesh", ("marlin",)),
    ("walker.mesh", ("walker", "walker_pack")),
    ("models.mesh", ("sub", "terminal", "bench", "locker", "cradle")),
    ("diver.mesh", ("diver_body", "diver_head")),
    ("vessels.mesh", ("grampus",)),
    ("base.mesh", ("base_",)),
    ("reef.mesh", ("rock", "boulder", "spire", "stack", "coral", "clam", "sponge", "scrap", "container", "glass_sponge", "black_coral", "hulk", "net")),
    ("atoll.mesh", ("rose", "candle", "elk", "moon", "lighthouse", "keeper_hut")),
    ("giants.mesh", ("fan_giant", "shelf")),
]

# What casts no shadow and is drawn whole.
NOT_CUT = ("rig_mast", "rig_rails_top")

# The heights a small sub's solids are cut at, in its own frame, and which they are:
# afloat it is drawn whole under the water and only its slabs over these out of it.
SLABS = [-1.0, 2.0, 5.0]
FLOATS = ("sub",)
SPINS = ("sub_prop",)

# What has a plainer twin for far off, `NAME_far`: every solid of the reef with
# more triangles than this but those too big or too few to need one.
PLAIN = 90
WHOLE = ("wreck", "ribs", "reef_arch", "rock_arch", "cave_column", "container", "kelp", "crystal", "glow", "weed", "lantern", "anchor", "crate", "cay", "light", "gorgon", "net", "droop", "keeper_hut", "coral_fan", "coral_shelf", "tube_anemone", "vent", "rock_spire", "sea_whip")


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


# What has a twin made by hand in its place.
MADE = {"kelp": "kelp_plain"}


def cut(places, faces):
    """The faces in runs of at most MOST, halved each time along their longest way."""
    if len(faces) <= MOST:
        return [faces]
    middles = [[sum(float(places[c][k]) for c in face[:3]) / 3 for k in range(3)] for face in faces]
    way = max(range(3), key=lambda k: max(m[k] for m in middles) - min(m[k] for m in middles))
    order = sorted(range(len(faces)), key=lambda n: (middles[n][way], n))
    half = len(order) // 2
    return cut(places, [faces[n] for n in order[:half]]) + cut(places, [faces[n] for n in order[half:]])


def between(places, faces, low, high):
    """What of the faces lies between two heights, those that reach over either cut
    there: its corners and its triangles."""
    spots, left = {}, []

    def corner(at):
        return spots.setdefault(tuple(at), f"k{len(spots)}")

    def clip(shape, height, side):
        out = []
        for a, b in zip(shape, shape[1:] + shape[:1]):
            over = [(at[2] - height) * side for at in (a, b)]
            if over[0] >= 0:
                out.append(a)
            if over[0] * over[1] < 0:
                share = over[0] / (over[0] - over[1])
                out.append([a[k] + (b[k] - a[k]) * share for k in range(2)] + [height])
        return out

    for face in faces:
        shape = clip([[float(v) for v in places[c]] for c in face[:3]], low, 1)
        shape = clip(shape, high, -1) if shape and high is not None else shape
        shape = [[round(v, 2) + 0.0 for v in at] for at in shape]
        shape = [at for n, at in enumerate(shape) if at != shape[n - 1]]
        for b, c in zip(shape[1:], shape[2:]):
            a = shape[0]
            one, two = ([p[k] - a[k] for k in range(3)] for p in (b, c))
            wide = [one[1] * two[2] - one[2] * two[1], one[2] * two[0] - one[0] * two[2], one[0] * two[1] - one[1] * two[0]]
            if sum(v * v for v in wide) > 1e-4:
                left.append([corner(a), corner(b), corner(c), *face[3:]])
    return {name: [f"{v:g}" for v in at] for at, name in spots.items()}, left


def spots_of(places, face):
    """Where a face's corners are, each as the file has it."""
    return tuple(tuple(places[corner]) for corner in face[:3])


def write(out, name, places, faces, whole=()):
    """Adds a solid of these faces to the lines of a mesh file. `whole` is where the
    faces are of all it was cut from: those that touch a steel or a painted face of
    the piece are named as beside it, so that the light runs on over the cut."""
    glossy = {at for face in faces if face[-1] in ("steel", "paint") for at in spots_of(places, face)}
    own = {frozenset(spots_of(places, face)) for face in faces}
    near = [spots for spots in whole if frozenset(spots) not in own and not glossy.isdisjoint(spots)]
    used = {}
    for face in faces:
        for corner in face[:3]:
            used.setdefault(corner, f"c{len(used)}")
    out.append(f"solid {name}")
    out += [f"corner {new} {' '.join(places[old])}" for old, new in used.items()]
    out += [" ".join(["triangle", *(used[c] for c in face[:3]), *face[3:]]) for face in faces]
    names = {tuple(places[old]): new for old, new in used.items()}
    for spots in near:
        for at in spots:
            if at not in names:
                names[at] = f"b{len(names)}"
                out.append(f"corner {names[at]} {' '.join(at)}")
    out += [f"beside {' '.join(names[at] for at in spots)}" for spots in near]
    out.append("")


def dry(out):
    """Adds the slabs of the small sub's solids to the mesh file, and gives their
    rows of the table."""
    rows = []
    for name, places, faces in solids("models.mesh"):
        if not name.startswith(FLOATS) or name in SPINS:
            continue
        slabs = []
        parts = [between(places, faces, low, high) for low, high in zip([-1e6, *SLABS], [*SLABS, None])]
        whole = [spots_of(spots, face) for spots, left in parts for face in left]
        for low, (spots, left) in zip(SLABS, parts[1:]):
            names = []
            for number, piece in enumerate(cut(spots, left), 1) if left else []:
                names.append(f"{name}__over{len(slabs) + 1}_{number}")
                write(out, names[-1], spots, piece, whole)
            slabs.append((low, names))
        slabs = ", ".join(f"({low}, &[{', '.join(chr(34) + n + chr(34) for n in names)}])" for low, names in slabs if names)
        rows.append(f'    ("{name}", &[{slabs}]),\n')
    return "".join(sorted(rows))


def plainer(places, faces):
    """The faces with corners that lie near each other made one, in cells a
    sixth of the solid's size: what is left of it from far off."""
    spots = {name: tuple(float(v) for v in at) for name, at in places.items()}
    used = {corner for face in faces for corner in face[:3]}
    lamps = {corner for face in faces if face[-1] == "shine" for corner in face[:3]}
    low = [min(spots[c][k] for c in used) for k in range(3)]
    size = max(max(spots[c][k] for c in used) - low[k] for k in range(3))
    best = None
    for parts in (9, 8, 7, 6, 5):
        cell = size / parts
        held = {}
        for corner in sorted(used):
            held.setdefault(tuple(int((spots[corner][k] - low[k]) / cell) for k in range(3)), []).append(corner)
        # A cell's corner is the one of its own nearest their middle, so edges stay sharp.
        # What gives light stays as it is: a lamp must not go out as its twin takes over.
        into = {}
        for corners in held.values():
            middle = [sum(spots[c][k] for c in corners) / len(corners) for k in range(3)]
            chosen = max(corners, key=lambda c: (sum((spots[c][k] - low[k] - size / 2) ** 2 for k in range(3)) - 2 * sum((spots[c][k] - middle[k]) ** 2 for k in range(3)), c))
            into.update({corner: corner if corner in lamps else chosen for corner in corners})
        left, known = [], set()
        for face in faces:
            a, b, c = (into[corner] for corner in face[:3])
            if len({a, b, c}) == 3 and frozenset((a, b, c)) not in known:
                known.add(frozenset((a, b, c)))
                left.append([a, b, c, *face[3:]])
        best = left
        if len(left) <= max(36, len(faces) * 0.42):
            break
    return best


def far():
    """Writes `assets/far.mesh` and gives its rows of the table."""
    out, before, after = [], 0, 0
    rows = [f'    ("{name}", "{twin}"),\n' for name, twin in MADE.items()]
    for name, places, faces in solids("reef.mesh") + solids("atoll.mesh"):
        if len(faces) <= PLAIN or name.startswith(WHOLE):
            continue
        left = plainer(places, faces)
        if len(left) * 3 >= len(faces) * 2:
            continue
        used = {}
        for face in left:
            for corner in face[:3]:
                used.setdefault(corner, f"c{len(used)}")
        out.append(f"solid {name}_far")
        out += [f"corner {new} {' '.join(places[old])}" for old, new in used.items()]
        out += [" ".join(["triangle", *(used[c] for c in face[:3]), *face[3:]]) for face in left]
        out.append("")
        rows.append(f'    ("{name}", "{name}_far"),\n')
        before, after = before + len(faces), after + len(left)
    with open(os.path.join(ASSETS, "far.mesh"), "w", newline="\n", encoding="utf-8") as mesh:
        mesh.write("# Plainer solids for far off, written by `python scripts/pieces.py`.\n# Change that script, not this file.\n\n")
        mesh.write("\n".join(out))
    print(f"assets/far.mesh: {len(rows)} solids, {after} triangles for {before}")
    return "".join(sorted(rows))


def lit():
    """The rows of the table of what gives light: every solid of the assets with
    a triangle marked `shine`, and the middle of its lit corners."""
    rows = []
    for file in os.listdir(ASSETS):
        for name, places, faces in solids(file) if file.endswith(".mesh") else []:
            corners = {corner for face in faces if face[-1] == "shine" for corner in face[:3]}
            if corners:
                middle = [round(sum(float(places[c][k]) for c in corners) / len(corners), 1) + 0.0 for k in range(3)]
                rows.append(f'    ("{name}", vec3({middle[0]}, {middle[1]}, {middle[2]})),\n')
    print(f"{len(rows)} solids give light")
    return "".join(sorted(rows))


def main():
    out, table = [], []
    for file, starts in CUT:
        for name, places, faces in solids(file):
            if len(faces) <= MOST or not name.startswith(starts) or name.startswith(NOT_CUT):
                continue
            names = []
            for number, piece in enumerate(cut(places, faces), 1):
                names.append(f"{name}__{number}")
                write(out, names[-1], places, piece, [spots_of(places, face) for face in faces])
            table.append((name, names))
    slabs = dry(out)
    with open(os.path.join(ASSETS, "pieces.mesh"), "w", newline="\n", encoding="utf-8") as mesh:
        mesh.write("# Solids cut into small pieces, written by `python scripts/pieces.py`.\n# Change that script, not this file.\n\n")
        mesh.write("\n".join(out))
    rows = "".join(f'    ("{name}", &[{", ".join(chr(34) + n + chr(34) for n in names)}]),\n' for name, names in sorted(table))
    path = os.path.join(SRC, "pieces.rs")
    with open(path, encoding="utf-8") as source:
        text = source.read()
    text = re.sub(r"(const PIECES: [^\n]*= &\[\n).*?(\];\n)", lambda m: m[1] + rows + m[2], text, flags=re.S)
    text = re.sub(r"(const DRY: [^\n]*= &\[\n).*?(\];\n)", lambda m: m[1] + slabs + m[2], text, flags=re.S)
    text = re.sub(r"(const FAR: [^\n]*= &\[\n).*?(\];\n)", lambda m: m[1] + far() + m[2], text, flags=re.S)
    text = re.sub(r"(const LIT: [^\n]*= &\[\n).*?(\];\n)", lambda m: m[1] + lit() + m[2], text, flags=re.S)
    with open(path, "w", newline="\n", encoding="utf-8") as source:
        source.write(text)
    print(f"assets/pieces.mesh: {len(table)} solids in {sum(len(names) for _, names in table)} pieces, {slabs.count('__over')} of slabs")


if __name__ == "__main__":
    main()
