"""Noob Saibot (Mortal Kombat) : planche fournie (assets/source/Custom - Noob Saibot (Mortal Kombat, frames).png,
cases de 36 px (repos fournis en 28 px, centres) ; rangee 0 : repos sud, sud-est, est, nord-est, nord, nord-ouest, ouest, sud-ouest ; rangees 1-3 :
course sud, est et nord, 8 images ; la course ouest fournie etait le miroir exact de l'est, le jeu la retourne).

- Couleurs du vrai personnage : les accents bleu nuit deviennent gris fonce, la peau (visage, mains) devient
  le masque integral et les gants noirs (gris tres fonce, nuances gardees) ; les yeux (pixels sombres entre deux
  pixels de peau ; de profil, le pixel de peau le plus en avant en haut) deviennent blancs, comme le masque de Noob Saibot.
- Taille gardee telle quelle : 24 px de haut au repos, comme Link.
Usage : python -I research/tools/gen_noob.py .  ->  Derived - noob_saibot.png + data/sprites/noob_saibot.ron
"""
import colorsys
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
SRC = ROOT / "assets/source/Custom - Noob Saibot (Mortal Kombat, frames).png"
OUT = ROOT / "assets/source/Derived - noob_saibot.png"
RON = ROOT / "data/sprites/noob_saibot.ron"
CELL = 36
EYE = (236, 236, 246)


def recolor(f, side=False):
    f = f.copy()
    h, w = f.shape[:2]
    rgb = f[..., :3].astype(int)
    op = f[..., 3] > 0
    skin = op & (rgb[..., 0] > 140)
    out = rgb.copy()
    for y in range(h):
        for x in range(w):
            if not op[y, x]:
                continue
            r, g, b = rgb[y, x]
            lum = 0.3 * r + 0.59 * g + 0.11 * b
            if skin[y, x]:
                v = round(lum * 0.36)                      # masque et gants : gris tres fonce
                out[y, x] = (v, v, v + 7)
            else:
                hh, s, vv = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
                if 0.55 < hh < 0.7 and s > 0.4 and b > 30:  # bleu nuit -> gris fonce
                    v = round(lum * 0.85)
                    out[y, x] = (v, v, v + 5)
    # yeux : pixel sombre pris entre deux pixels de peau sur la meme ligne
    for y in range(h):
        for x in range(1, w - 1):
            if op[y, x] and not skin[y, x] and skin[y, x - 1] and skin[y, x + 1]:
                out[y, x] = EYE
    # de profil : un seul oeil, le pixel de peau le plus en avant de la ligne de peau la plus haute
    if side and skin.any():
        y = np.nonzero(skin.any(1))[0][0]
        out[y, np.nonzero(skin[y])[0][-1]] = EYE
    f[..., :3] = out.astype(np.uint8)
    return f


def crop(frames):
    """Les images d'une animation recadrees sur leur boite commune (l'animation ne glisse pas)."""
    m = np.any([f[..., 3] > 0 for f in frames], axis=0)
    ys, xs = np.nonzero(m)
    return [f[ys.min():ys.max() + 1, xs.min():xs.max() + 1] for f in frames]


def main():
    img = np.array(Image.open(SRC).convert("RGBA"))
    cell = lambda r, c: recolor(img[r * CELL:(r + 1) * CELL, c * CELL:(c + 1) * CELL], side=r == 2 or (r, c) == (0, 2))
    back = cell(0, 4)
    anims = {
        "idle_down": [cell(0, 0)],
        "walk_down": [cell(1, k) for k in range(8)],
        "idle_up": [back],
        "walk_up": [cell(3, k) for k in range(8)],
        "idle_side": [cell(0, 2)],
        "walk_side": [cell(2, k) for k in range(8)],
    }
    anims = {k: crop(v) for k, v in anims.items()}
    boxes, strips, x = {}, [], 0
    for name, fr in anims.items():
        boxes[name] = []
        for f in fr:
            strips.append((x, f))
            boxes[name].append((x, 0, f.shape[1], f.shape[0]))
            x += f.shape[1] + 1
    sheet = np.zeros((max(f.shape[0] for _, f in strips), x, 4), np.uint8)
    for sx, f in strips:
        sheet[:f.shape[0], sx:sx + f.shape[1]] = f
    Image.fromarray(sheet).save(OUT)
    lines = ["// Noob Saibot (Mortal Kombat). Genere par research/tools/gen_noob.py, ne pas modifier.",
             "(", "    sheets: [", "        (", '            source: "Derived - noob_saibot.png",',
             "            sprites: {", '                "noob_saibot": {']
    for name, bs in boxes.items():
        fr = ", ".join(f"({a}, {b}, {c}, {d})" for a, b, c, d in bs)
        fps = ", fps: 12" if len(bs) > 1 else ""
        lines.append(f'                    "{name}": (frames: [{fr}]{fps}, pivot: (0, -1), align: Bottom),')
    lines += ["                },", "            },", "        ),", "    ],", ")", ""]
    RON.write_text("\n".join(lines), encoding="utf-8")
    print("ok", {k: (v[0].shape[0], v[0].shape[1]) for k, v in anims.items()})


if __name__ == "__main__":
    main()
