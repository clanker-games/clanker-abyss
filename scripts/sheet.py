"""Puts pictures side by side: `python scripts/sheet.py OUT COLUMNS PNG...`.
Needs Pillow; the game does not use it."""

import sys

from PIL import Image

out, columns, names = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
pictures = [Image.open(name).convert("RGB") for name in names]
w, h = pictures[0].size
rows = (len(pictures) + columns - 1) // columns
sheet = Image.new("RGB", (w * columns, h * rows))
for n, picture in enumerate(pictures):
    sheet.paste(picture, (n % columns * w, n // columns * h))
sheet.save(out)
