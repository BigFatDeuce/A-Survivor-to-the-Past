"""Stormtrooper (Star Wars) : planche fournie (assets/source/Custom - Stormtrooper (Star Wars, frames).png,
cases de 32 px ; rangee 0 : repos sud, sud-est, est, nord-est, nord, nord-ouest, ouest, sud-ouest ; rangees 1-4 :
course sud, nord, est, ouest, 8 images). Taille gardee telle quelle (~22 px de haut, Link en fait 24).

Nettoyage demande : trous transparents a l'interieur bouches (couleur dominante des voisins), contour complete
la ou l'armure blanche touchait le vide, tout le noir (contour, combinaison, visiere) en gris tres fonce.
Usage : python -I research/tools/gen_stormtrooper.py .  ->  Derived - stormtrooper.png + data/sprites/stormtrooper.ron
"""
import sys
from collections import Counter
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
SRC = ROOT / "assets/source/Custom - Stormtrooper (Star Wars, frames).png"
OUT = ROOT / "assets/source/Derived - stormtrooper.png"
RON = ROOT / "data/sprites/stormtrooper.ron"
CELL = 32
OUTLINE = (52, 52, 60, 255)
N8 = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
N4 = [(-1, 0), (1, 0), (0, -1), (0, 1)]


def outside(op):
    """Pixels transparents relies au bord de la case (le reste du vide est un trou interieur)."""
    h, w = op.shape
    out = np.zeros_like(op)
    st = [(y, x) for y in range(h) for x in (0, w - 1)] + [(y, x) for x in range(w) for y in (0, h - 1)]
    st = [(y, x) for y, x in st if not op[y, x]]
    for y, x in st:
        out[y, x] = True
    while st:
        y, x = st.pop()
        for dy, dx in N4:
            v, u = y + dy, x + dx
            if 0 <= v < h and 0 <= u < w and not op[v, u] and not out[v, u]:
                out[v, u] = True
                st.append((v, u))
    return out


def clean(f):
    f = f.copy()
    h, w = f.shape[:2]
    op = f[..., 3] > 0
    out = outside(op)
    # trous interieurs : couleur la plus frequente parmi les voisins opaques, de proche en proche
    holes = ~op & ~out
    while holes.any():
        done = []
        for y, x in zip(*np.nonzero(holes)):
            c = Counter(tuple(f[y + dy, x + dx]) for dy, dx in N8
                        if 0 <= y + dy < h and 0 <= x + dx < w and f[y + dy, x + dx, 3] > 0)
            if c:
                done.append((y, x, c.most_common(1)[0][0]))
        if not done:
            break
        for y, x, c in done:
            f[y, x] = c
            holes[y, x] = False
    op = f[..., 3] > 0
    dark = op & (f[..., :3].astype(int).sum(-1) < 90)
    # contour manquant : un pixel clair qui touche le vide recoit un pixel de contour dehors
    add = np.zeros_like(op)
    for y, x in zip(*np.nonzero(out)):
        if any(0 <= y + dy < h and 0 <= x + dx < w and op[y + dy, x + dx] and not dark[y + dy, x + dx] for dy, dx in N4):
            add[y, x] = True
    f[add] = OUTLINE
    # plus aucun noir pur : contour, combinaison et visiere en gris tres fonce
    f[op & (f[..., :3].astype(int).sum(-1) < 90)] = OUTLINE
    return f


def main():
    img = np.array(Image.open(SRC).convert("RGBA"))
    cell = lambda r, c: clean(img[r * CELL:(r + 1) * CELL, c * CELL:(c + 1) * CELL])
    anims = {
        "idle_down": [cell(0, 0)],
        "walk_down": [cell(1, k) for k in range(8)],
        "idle_up": [cell(0, 4)],
        "walk_up": [cell(2, k) for k in range(8)],
        "idle_side": [cell(0, 2)],
        "walk_side": [cell(3, k) for k in range(8)],
    }
    # 1.5.2 : la planche aligne les images par la tete ; pieds au sol, c'est la tete qui rebondit
    low = lambda f: np.nonzero(f[..., 3].any(axis=1))[0].max()
    anims = {k: [np.roll(f, max(map(low, fr)) - low(f), axis=0) for f in fr] for k, fr in anims.items()}
    # une boite commune par animation
    boxes, x = {}, 0
    strips = []
    for name, fr in anims.items():
        m = np.any([f[..., 3] > 0 for f in fr], axis=0)
        ys, xs = np.nonzero(m)
        y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
        boxes[name] = []
        for f in fr:
            strips.append((x, f[y0:y1, x0:x1]))
            boxes[name].append((x, 0, int(x1 - x0), int(y1 - y0)))
            x += x1 - x0 + 1
    sheet = np.zeros((CELL, x, 4), np.uint8)
    for sx, s in strips:
        sheet[:s.shape[0], sx:sx + s.shape[1]] = s
    out = sheet[:max(b[3] for bs in boxes.values() for b in bs)]
    Image.fromarray(out).save(OUT)
    lines = ["// Stormtrooper (Star Wars). Genere par research/tools/gen_stormtrooper.py, ne pas modifier.",
             "(", "    sheets: [", "        (", '            source: "Derived - stormtrooper.png",',
             "            sprites: {", '                "stormtrooper": {']
    for name, bs in boxes.items():
        fr = ", ".join(f"({a}, {b}, {c}, {d})" for a, b, c, d in bs)
        fps = ", fps: 12" if len(bs) > 1 else ""
        lines.append(f'                    "{name}": (frames: [{fr}]{fps}, pivot: (0, -1), align: Bottom),')
    lines += ["                },", "            },", "        ),", "    ],", ")", ""]
    RON.write_text("\n".join(lines), encoding="utf-8")
    print("ok", {k: (v[0][3], v[0][2]) for k, v in boxes.items()})


if __name__ == "__main__":
    main()
