"""Print the centre of the main button in a screenshot of the desktop window, or nothing.

    find-primary.py IMAGE RRGGBB

The main button of each step is the lowest button-shaped area filled with the accent colour
(the navigation sits under the content, which may use the same colour). Used by
walkthrough.sh to press it whatever the layout of the step; coordinates are window pixels.
"""

import sys

from PIL import Image

image = Image.open(sys.argv[1]).convert("RGB")
target = tuple(int(sys.argv[2][i : i + 2], 16) for i in (0, 2, 4))
# Work on a grid of 2 × 2 pixel cells: fast enough in pure Python, precise enough to click.
step = 2
w, h = image.size
px = image.load()
cols, rows = w // step, h // step
hit = bytearray(cols * rows)
for y in range(rows):
    for x in range(cols):
        r, g, b = px[x * step, y * step]
        if abs(r - target[0]) <= 14 and abs(g - target[1]) <= 14 and abs(b - target[2]) <= 14:
            hit[y * cols + x] = 1

best = None
seen = bytearray(cols * rows)
for start in range(cols * rows):
    if not hit[start] or seen[start]:
        continue
    stack, cells = [start], []
    seen[start] = 1
    while stack:
        i = stack.pop()
        cells.append(i)
        x, y = i % cols, i // cols
        for j in (i - 1 if x > 0 else -1, i + 1 if x + 1 < cols else -1, i - cols, i + cols):
            if 0 <= j < cols * rows and hit[j] and not seen[j]:
                seen[j] = 1
                stack.append(j)
    xs = [i % cols for i in cells]
    ys = [i // cols for i in cells]
    width, height = max(xs) - min(xs) + 1, max(ys) - min(ys) + 1
    # A button is wider than tall and big enough to hold a label.
    if width < 2 * height or len(cells) < 400:
        continue
    centre = ((min(xs) + max(xs)) * step // 2, (min(ys) + max(ys)) * step // 2)
    if best is None or centre[1] > best[1][1]:
        best = (len(cells), centre)

if best:
    print(*best[1])
