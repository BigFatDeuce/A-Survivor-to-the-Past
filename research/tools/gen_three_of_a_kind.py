"""Three-of-a-kind (Link's Awakening) : planche de JulioTanaka (assets/source/Custom - Three-of-a-kind (Link's
Awakening, sheet by JulioTanaka).png). Colonne « Move » : 4 cartes (coeur, pique, carreau, trefle), 2 images chacune,
pieds alignes ; deja a la taille du jeu (21 px). La carte n'a pas de dos ni de profil : la meme marche dans les quatre
directions. Le fond vert de la planche devient transparent.
Usage : python -I research/tools/gen_three_of_a_kind.py .  ->  Derived - three_of_a_kind.png + data/sprites/three_of_a_kind.ron
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
SRC = ROOT / "assets/source/Custom - Three-of-a-kind (Link's Awakening, sheet by JulioTanaka).png"
OUT = ROOT / "assets/source/Derived - three_of_a_kind.png"
RON = ROOT / "data/sprites/three_of_a_kind.ron"
# sprite -> haut de la rangee (les deux images : x 64 et 88, 17 x 21, bas commun)
SUITS = {"three_of_a_kind": 124, "three_of_a_kind_spade": 148, "three_of_a_kind_diamond": 172,
         "three_of_a_kind_club": 196}


def main():
    img = np.array(Image.open(SRC).convert("RGBA"))
    bg = img[100, 5, :3].copy()
    strips, boxes, x = [], {}, 0
    for name, y in SUITS.items():
        boxes[name] = []
        for sx in (64, 88):
            c = img[y:y + 21, sx:sx + 17].copy()
            c[(c[..., :3] == bg).all(-1)] = 0
            strips.append((x, c))
            boxes[name].append((x, 0, 17, 21))
            x += 18
    sheet = np.zeros((21, x, 4), np.uint8)
    for sx, c in strips:
        sheet[:, sx:sx + 17] = c
    Image.fromarray(sheet).save(OUT)
    lines = ["// Three-of-a-kind (Link's Awakening). Genere par research/tools/gen_three_of_a_kind.py, ne pas modifier.",
             "(", "    sheets: [", "        (", '            source: "Derived - three_of_a_kind.png",', "            sprites: {"]
    for name, bs in boxes.items():
        one = f"(frames: [{', '.join(f'({p}, {q}, {r}, {s})' for p, q, r, s in bs[:1])}], pivot: (0, -1), align: Bottom)"
        walk = f"(frames: [{', '.join(f'({p}, {q}, {r}, {s})' for p, q, r, s in bs)}], fps: 6, pivot: (0, -1), align: Bottom)"
        lines.append(f'                "{name}": {{')
        for d in ("down", "side", "up"):
            lines.append(f'                    "idle_{d}": {one},')
            lines.append(f'                    "walk_{d}": {walk},')
        lines.append("                },")
    lines += ["            },", "        ),", "    ],", ")", ""]
    RON.write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
