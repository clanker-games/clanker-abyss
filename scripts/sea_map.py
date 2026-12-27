"""Draws `assets/sea.land` seen from straight above, shaded by its depth and
slope, to `out/sea_map.png`: `python scripts/sea_map.py [X Y SIDE]`, the last
three a square of the sea in units. Needs numpy and Pillow; the game does not
use it."""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

root = Path(__file__).resolve().parent.parent
lines = (root / "assets/sea.land").read_text().split("\n")
first = next(n for n, line in enumerate(lines) if line.startswith("heights"))
across, down = (int(n) for n in lines[first].split()[1:3])
z = np.array([[int(v) for v in line.split()] for line in lines[first + 1 : first + 1 + down]], float)
stops = np.array([[-1100, 8, 10, 30], [-700, 20, 30, 80], [-350, 30, 80, 130], [-180, 50, 140, 170],
                  [-90, 110, 200, 200], [-45, 200, 230, 190], [-10, 250, 245, 200], [0, 230, 210, 150],
                  [200, 120, 110, 100]], float)
rgb = np.stack([np.interp(z, stops[:, 0], stops[:, c]) for c in (1, 2, 3)], -1)
dy, dx = np.gradient(z, 16.0)
shade = np.clip(1.0 - 0.35 * (dx + dy), 0.45, 1.5)
rgb = np.clip(rgb * shade[..., None], 0, 255).astype(np.uint8)
if len(sys.argv) == 4:
    x, y, side = (int(float(v) / 16) for v in sys.argv[1:])
    rgb = rgb[y : y + side, x : x + side]
picture = Image.fromarray(rgb)
scale = max(1, 1100 // picture.width)
picture = picture.resize((picture.width * scale, picture.height * scale), Image.NEAREST)
(root / "out").mkdir(exist_ok=True)
picture.save(root / "out/sea_map.png")
