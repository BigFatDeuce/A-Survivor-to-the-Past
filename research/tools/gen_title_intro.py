"""Version 1.5.0 : introduction du logo de l'ecran titre, avec les images de l'introduction d'ALttP (planche
« Title Screen ») : triangle d'or qui tourne en approchant (171 images), Z, Epee de legende, eclats ; reflet de la lame
decoupe dans l'epee. Les triangles se posent aux memes pixels que ceux de title_logo.png.

    python research/tools/gen_title_intro.py
Puis : cargo run --release -p forge -- sprites"""
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets/source"
SHEET = "SNES - The Legend of Zelda_ A Link to the Past - Miscellaneous - Title Screen.png"
GREEN = (0, 158, 0)
ROWS = [(0, 75), (75, 140), (140, 205), (205, 265), (265, 330), (330, 395)]
BAND = 14  # hauteur d'une image du reflet
STEP = 6  # pixels parcourus par image

sheet = np.array(Image.open(SRC / SHEET).convert("RGB")).astype(int)
solid = np.abs(sheet - GREEN).sum(2) > 12


def blobs(x0, y0, x1, y1, least):
    """Blocs de pixels d'un seul tenant de la zone : (x, y, l, h)."""
    seen, out = set(), []
    for y in range(y0, y1):
        for x in range(x0, x1):
            if not solid[y, x] or (x, y) in seen:
                continue
            seen.add((x, y))
            st, comp = [(x, y)], []
            while st:
                a, b = st.pop()
                comp.append((a, b))
                for q in [(a + i, b + j) for i in (-1, 0, 1) for j in (-1, 0, 1)]:
                    if x0 <= q[0] < x1 and y0 <= q[1] < y1 and solid[q[1], q[0]] and q not in seen:
                        seen.add(q)
                        st.append(q)
            if len(comp) >= least:
                xs, ys = [c[0] for c in comp], [c[1] for c in comp]
                out.append((min(xs), min(ys), max(xs) - min(xs) + 1, max(ys) - min(ys) + 1))
    return out


every = blobs(0, 0, 1056, 330, 9) + blobs(0, 330, 795, 395, 9)
tri = [b for a, z in ROWS for b in sorted(b for b in every if a <= b[1] < z)]
assert len(tri) == 171, len(tri)
sword = max(blobs(495, 398, 534, 530, 200), key=lambda b: b[3])
zsheet = min(blobs(300, 430, 346, 500, 200))

# --- logo du jeu : ce qui n'est pas dore (Z et epee), Z seul (trou laisse par l'epee comble avec la planche)
logo = np.array(Image.open(SRC / "title/title_logo.png").convert("RGBA")).astype(int)
H, W = logo.shape[:2]


def near(c, refs, tol):
    return min(abs(np.array(refs) - c).sum(1)) <= tol


GOLD = [(249, 208, 2), (104, 80, 5), (246, 206, 21), (96, 81, 20), (250, 200, 36)]
RED = [(163, 26, 26), (75, 3, 2), (119, 14, 5), (165, 26, 16), (252, 236, 196), (246, 136, 102), (219, 58, 34), (150, 33, 16), (229, 54, 28)]
front = logo.copy()
zed = np.zeros_like(logo)
for y in range(H):
    for x in range(W):
        c = logo[y, x, :3]
        if not logo[y, x, 3]:
            continue
        around = logo[max(y - 1, 0) : y + 2, max(x - 1, 0) : x + 2]
        if near(c, GOLD, 24):
            front[y, x] = 0
        elif sum(1 for p in around.reshape(-1, 4) if p[3] and not near(p[:3], GOLD, 24)) <= 2 and 2 < y < H - 3:
            front[y, x] = 0  # pixel parasite isole
        elif y >= 40 and near(c, RED, 24):
            zed[y, x] = logo[y, x]
# recalage du Z de la planche : le plus de pixels rouges en commun
best = max(((sum(np.abs(sheet[y - dy, x - dx] - zed[y, x, :3]).sum() < 60 for y in range(41, 104, 3) for x in range(20, 60) if zed[y, x, 3]), dx, dy) for dx in range(-290, -275) for dy in range(-400, -385)))
_, dx, dy = best
sx = W // 2 - 5
for y in range(40, 106):
    for x in range(sx - 1, sx + 12):
        if not zed[y, x, 3] and solid[y - dy, x - dx]:
            zed[y, x] = (*sheet[y - dy, x - dx], 255)
# petits trous du Z, et deux pixels du decor restes colles au logo
for y in range(41, 105):
    for x in range(1, W - 1):
        if not zed[y, x, 3] and solid[y - dy, x - dx] and zed[y, x - 1, 3] and zed[y, x + 1, 3] and zed[y - 1, x, 3] and zed[y + 1, x, 3]:
            zed[y, x] = (*sheet[y - dy, x - dx], 255)
for x, y in [(23, 42), (60, 47)]:
    front[y, x] = 0
print("Z recale", best, "epee", sword, "Z planche", zsheet)

# --- reflet : bande blanche en biais, seulement sur les pixels d'epee visibles
blade = (front[:, :, 3] > 0) & (zed[:, :, 3] == 0)
for y in range(40, 106):
    for x in range(W):
        if front[y, x, 3] and near(front[y, x, :3], RED, 24):
            blade[y, x] = False
x0, x1 = W // 2 - 16, W // 2 + 16
gleams = []
for k in range(0, H - BAND + STEP, STEP):
    g = np.zeros((BAND, x1 - x0, 4), int)
    for j in range(BAND):
        for i in range(x1 - x0):
            y = k + j
            d = j - (BAND - 5) + (i - (x1 - x0) / 2) * 0.5
            if y < H and blade[y, x0 + i] and abs(d) <= 3 and front[y, x0 + i, :3].sum() > 190:
                g[j, i] = (255, 255, 255, 255 if abs(d) <= 1.5 else 130)
    gleams.append(g)

out = np.zeros((H + BAND * ((len(gleams) + 7) // 8), max(W * 2, 8 * (x1 - x0)), 4), int)
out[:H, :W], out[:H, W : 2 * W] = front, zed
boxes = []
for n, g in enumerate(gleams):
    a, b = n % 8 * (x1 - x0), H + n // 8 * BAND
    out[b : b + BAND, a : a + x1 - x0] = g
    boxes.append((a, b, x1 - x0, BAND))
Image.fromarray(out.astype(np.uint8)).save(SRC / "Derived - title_intro.png")

plus = sorted(b for b in blobs(312, 512, 384, 534, 3))
cross = [((b[0] - 317) // 16, b) for b in blobs(312, 534, 384, 546, 1)]
cells = {}
for c, b in cross:
    o = cells.get(c, (b[0], b[1], b[0] + b[2], b[1] + b[3]))
    cells[c] = (min(o[0], b[0]), min(o[1], b[1]), max(o[2], b[0] + b[2]), max(o[3], b[1] + b[3]))
cross = [(a, b, c - a, d - b) for a, b, c, d in (cells[k] for k in sorted(cells))]
print("eclats", plus, cross)
assert len(plus) == 4 and len(cross) == 4
pulse = lambda f: [f[3], f[2], f[1], f[0], f[0], f[1], f[2], f[3]]
fr = lambda l: ", ".join(str(tuple(int(v) for v in b)) for b in l)
line = lambda n, l, more="": f'                "{n}": {{ "0": (frames: [{fr(l)}], {more}pivot: (0, 0), align: Center) }},\n'
(ROOT / "data/sprites/v150_title.ron").write_text(
    "// Introduction du logo (ecran titre). Genere par research/tools/gen_title_intro.py, ne pas modifier.\n(\n    sheets: [\n"
    f'        (\n            source: "{SHEET.split(" - ", 2)[2]}",\n            transparent: ["#009e00"],\n            sprites: {{\n'
    + line("title_tri", tri, "fps: 50, mode: Once, ")
    + line("title_sword", [sword])
    + line("title_glint", pulse(plus), "fps: 15, mode: Once, ")
    + line("title_glint_x", pulse(cross), "fps: 15, mode: Once, ")
    + '            },\n        ),\n        (\n            source: "Derived - title_intro.png",\n            sprites: {\n'
    + line("title_front", [(0, 0, W, H)])
    + line("title_z", [(W, 0, W, H)])
    + line("title_gleam", boxes)
    + "            },\n        ),\n    ],\n)\n",
    encoding="utf8", newline="\n",
)
