"""Sols sans couture du desert, du marais, de la montagne et du Palais des Tenebres.

Leurs tuiles de detail de la planche ALttP sont des morceaux d'objets plus grands (dunes, fissures) :
posees seules, elles font des coupures nettes. Ici chaque tuile = la tuile de base + les seuls pixels
d'un detail entier pris dans la planche (couleurs absentes de la tuile de base, sans toucher le bord).

Ecrit assets/source/Derived - ground_tiles.png (une rangee de 7 tuiles 16 x 16 par sol, dans l'ordre
de SETS), utilisee par data/sprites/stages.ron. Verification : research/tools/check_tiles.py.
"""
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
PRE = "SNES - The Legend of Zelda_ A Link to the Past - "
# (sol, planche, tuile de base, tuiles dont on prend le detail : 1-3 discretes, 4-5 details, 6 rare)
SETS = [
    ("desert", "Overworld - Light World.png", (520, 4748),
     [(40, 3608), (56, 3608), (2464, 4968), (2368, 4848), (2320, 5008), (2376, 4856)]),
    ("swamp", "Overworld - Dark World.png", (192, 3280),
     [(560, 3520), (816, 3552), (560, 3520), (816, 3552), (560, 3520), (816, 3552)]),
    # pas de grosse pierre verte : elle ressemble trop a la pierre cassable du stage
    ("mountain", "Overworld - Light World.png", (1624, 1068),
     [(2664, 1228), (1640, 1116), (1800, 1116), (1640, 1116), (1800, 1116), (2664, 1228)]),
    # Palais des Tenebres : quelques points de texture debordaient sur le bord
    ("dark_palace", "Overworld - Dark World.png", (3280, 1712),
     [(3280, 1728), (3600, 1744), (3280, 1728), (3600, 1744), (3280, 1728), (3600, 1744)]),
]


def detail(base, tile):
    """Pixels de `tile` absents de la palette de `base`, sans les details coupes par le bord
    (tout groupe de pixels, 8 voisins, qui touche le bord est retire)."""
    pal = {tuple(p) for p in base.reshape(-1, 3)}
    mask = np.array([[tuple(tile[i, j]) not in pal for j in range(16)] for i in range(16)])
    stack = [(i, j) for i in range(16) for j in range(16) if mask[i, j] and (i in (0, 15) or j in (0, 15))]
    for i, j in stack:
        mask[i, j] = False
    while stack:
        i, j = stack.pop()
        for u in range(max(i - 1, 0), min(i + 2, 16)):
            for v in range(max(j - 1, 0), min(j + 2, 16)):
                if mask[u, v]:
                    mask[u, v] = False
                    stack.append((u, v))
    assert mask.sum() >= 4, "tuile sans detail entier"
    out = base.copy()
    out[mask] = tile[mask]
    return out


def main():
    sheets = {}
    out = Image.new("RGB", (16 * 7, 16 * len(SETS)))
    for row, (name, src, (bx, by), others) in enumerate(SETS):
        a = sheets.setdefault(src, np.array(Image.open(ROOT / "assets/source" / (PRE + src)).convert("RGB")))
        base = a[by:by + 16, bx:bx + 16]
        tiles = [base] + [detail(base, a[y:y + 16, x:x + 16]) for x, y in others]
        for k, t in enumerate(tiles):
            out.paste(Image.fromarray(t), (16 * k, 16 * row))
        print(f"{name} : {len(tiles)} tuiles")
    out.save(ROOT / "assets/source/Derived - ground_tiles.png")


if __name__ == "__main__":
    main()
