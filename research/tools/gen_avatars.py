"""Avatars des profils : 30 PNJ d'A Link to the Past jamais utilises ailleurs dans le jeu, de face, une seule
image (jamais animes), un personnage chacun (pas de variante de couleur d'un meme PNJ).
Cases relevees sur les planches de PNJ (assets/source/SNES - ... - Non-Playable Characters - <planche>.png) ;
le fond de la planche devient transparent.
Usage : python -I research/tools/gen_avatars.py .  ->  Derived - avatars.png + data/sprites/avatars.ron
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
SRC = ROOT / "assets/source"
OUT = SRC / "Derived - avatars.png"
RON = ROOT / "data/sprites/avatars.ron"
PRE = "SNES - The Legend of Zelda_ A Link to the Past - Non-Playable Characters - "
DW, KK, LW, AN, ZM = ("Dark World NPCs", "Kakariko NPCs", "Other Light World NPCs",
                      "Light World Animals, King Zora & Mad Batter", "Princess Zelda, Maidens & Fairies")
# (planche, x, y, l, h) ; l'ordre est celui de la grille du choix d'avatar (l'indice est garde dans le profil)
AVATARS = [
    (LW, 406, 21, 16, 25),   # Sahasrahla
    (ZM, 11, 366, 20, 25),   # Princesse Zelda
    (LW, 568, 328, 32, 32),  # le roi d'Hyrule
    (ZM, 9, 516, 22, 27),    # la Grande Fee
    (AN, 207, 200, 32, 32),  # le roi Zora
    (ZM, 11, 25, 14, 23),    # une des jeunes filles
    (LW, 590, 223, 16, 26),  # l'oncle de Link
    (LW, 568, 113, 28, 28),  # chevalier d'Hyrule
    (LW, 869, 134, 16, 22),  # le vieil homme perdu
    (LW, 758, 135, 16, 21),
    (KK, 9, 57, 14, 26),
    (LW, 499, 21, 16, 25),
    (DW, 438, 43, 16, 22),
    (KK, 28, 92, 16, 26),
    (LW, 454, 87, 14, 23),
    (LW, 102, 189, 16, 25),
    (KK, 50, 240, 16, 25),
    (KK, 77, 61, 14, 22),
    (KK, 8, 143, 16, 25),
    (KK, 73, 143, 16, 24),
    (KK, 168, 156, 12, 16),
    (KK, 51, 194, 16, 24),
    (KK, 9, 273, 16, 24),
    (KK, 9, 307, 16, 23),
    (KK, 8, 193, 16, 25),
    (KK, 8, 445, 16, 27),
    (DW, 162, 40, 16, 27),
    (DW, 569, 41, 16, 25),
    (DW, 567, 147, 17, 23),  # habitant de la Montagne de la Mort (1.1.1 : remplace le marchand de bombes, vu de dos)
    (DW, 9, 65, 16, 17),
]


def main():
    sheets, strips, x = {}, [], 0
    for sheet, sx, sy, w, h in AVATARS:
        if sheet not in sheets:
            sheets[sheet] = np.array(Image.open(SRC / f"{PRE}{sheet}.png").convert("RGBA"))
        img = sheets[sheet]
        c = img[sy:sy + h, sx:sx + w].copy()
        c[(c[..., :3] == img[0, 0, :3]).all(-1)] = 0
        strips.append((x, c))
        x += w + 1
    sheet = np.zeros((max(c.shape[0] for _, c in strips), x, 4), np.uint8)
    for sx, c in strips:
        sheet[:c.shape[0], sx:sx + c.shape[1]] = c
    Image.fromarray(sheet).save(OUT)
    lines = ["// Avatars des profils (PNJ d'A Link to the Past). Genere par research/tools/gen_avatars.py, ne pas modifier.",
             "(", "    sheets: [", "        (", '            source: "Derived - avatars.png",', "            sprites: {"]
    for k, (sx, c) in enumerate(strips):
        lines.append(f'                "avatar_{k:02}": {{ "idle": (frames: [({sx}, 0, {c.shape[1]}, {c.shape[0]})], pivot: (0, -1), align: Bottom) }},')
    lines += ["            },", "        ),", "    ],", ")", ""]
    RON.write_text("\n".join(lines), encoding="utf-8")
    assert len(strips) == 30


if __name__ == "__main__":
    main()
