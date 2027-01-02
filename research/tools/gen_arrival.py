"""Arrivee en debut de partie (1.3.0) : effets tires des planches de A Link to the Past.
Usage : python -I research/tools/gen_arrival.py <racine du projet>

- fx_appear : « Appearing SFX » (planche des animaux du monde de la lumiere), 4 images : un petit nuage,
  l'eclat magique, les bulles en couronne, l'anneau qui s'ouvre ;
- fx_twinkle : « Small Fairy Revive SFX » (planche de Zelda, des Vierges et des fees), premiere rangee,
  8 images : les etincelles de fee qui scintillent tout autour ;
- npc_merchant : le marchand des boutiques (« Merchant », planche des PNJ du monde des tenebres), 2 images ;
  il vend une autre arme de depart pendant les 15 premieres secondes.
Les cases de la planche (fond rose clair) et le fond magenta deviennent transparents.
Ecrit assets/source/Derived - arrival.png et data/sprites/v124_arrival.ron."""
import os
import sys
import numpy as np
from PIL import Image

ROOT = sys.argv[1]
SRC = os.path.join(ROOT, "assets", "source")
ANIMALS = "SNES - The Legend of Zelda_ A Link to the Past - Non-Playable Characters - Light World Animals, King Zora & Mad Batter.png"
DARK = "SNES - The Legend of Zelda_ A Link to the Past - Non-Playable Characters - Dark World NPCs.png"
FAIRIES = "SNES - The Legend of Zelda_ A Link to the Past - Non-Playable Characters - Princess Zelda, Maidens & Fairies.png"
MAGENTA = (255, 0, 255)
CELL = (248, 128, 248)


def load(name):
    return np.array(Image.open(os.path.join(SRC, name)).convert("RGBA"))


def cells(img, x0, y0, x1, y1):
    """Cases (fond rose clair) d'une rangee de la planche, de gauche a droite : (x, y, w, h)."""
    m = (img[y0:y1, x0:x1, :3] == CELL).all(-1)
    cols = np.where(m.any(0))[0]
    out = []
    start = prev = None
    for c in list(cols) + [None]:
        if c is not None and prev is not None and c == prev + 1:
            prev = c
            continue
        if start is not None:
            rows = np.where(m[:, start:prev + 1].any(1))[0]
            out.append((x0 + start, y0 + rows.min(), prev - start + 1, rows.max() - rows.min() + 1))
        start = prev = c
    return out


def cut(img, box):
    x, y, w, h = box
    c = img[y:y + h, x:x + w].copy()
    c[(c[..., :3] == MAGENTA).all(-1) | (c[..., :3] == CELL).all(-1)] = 0
    return c


def main():
    an, fa, dk = load(ANIMALS), load(FAIRIES), load(DARK)
    appear = cells(an, 0, 195, 180, 242)
    twinkle = cells(fa, 0, 584, 200, 608)
    assert len(appear) == 4 and len(twinkle) == 8, (appear, twinkle)
    groups = {
        "fx_appear": ([cut(an, b) for b in appear], 14),
        "fx_twinkle": ([cut(fa, b) for b in twinkle], 10),
        "npc_merchant": ([cut(dk, (7, 300, 17, 17)), cut(dk, (28, 300, 17, 17))], 3),
    }
    cw = max(f.shape[1] for fs, _ in groups.values() for f in fs) + 2
    ch = max(f.shape[0] for fs, _ in groups.values() for f in fs) + 2
    W = cw * max(len(fs) for fs, _ in groups.values())
    sheet = np.zeros((ch * len(groups), W, 4), np.uint8)
    spec = []
    for r, (name, (frames, fps)) in enumerate(groups.items()):
        boxes = []
        for k, f in enumerate(frames):
            h, w = f.shape[:2]
            x, y = cw * k + 1, ch * r + 1
            sheet[y:y + h, x:x + w] = f
            boxes.append(f"({x}, {y}, {w}, {h})")
        # le marchand est un PNJ : pieds sur le point d'ancrage, en boucle
        tail = "pivot: (0, 0), align: Bottom" if name.startswith("npc_") else "mode: Once, pivot: (0, 0), align: Center"
        spec.append(f'                "{name}": {{ "0": (frames: [{", ".join(boxes)}], fps: {fps}, {tail}) }},')
    Image.fromarray(sheet).save(os.path.join(SRC, "Derived - arrival.png"))
    ron = ["// Arrivee en debut de partie (1.3.0). Genere par research/tools/gen_arrival.py, ne pas modifier.",
           "(", "    sheets: [", "        (", '            source: "Derived - arrival.png",', "            sprites: {",
           *spec, "            },", "        ),", "    ],", ")", ""]
    with open(os.path.join(ROOT, "data", "sprites", "v124_arrival.ron"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(ron))


if __name__ == "__main__":
    main()
