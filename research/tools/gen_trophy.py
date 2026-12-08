"""Triforce Trophy (personnage secret) : planche fournie assets/source/Custom - Triforce Trophy (frames).png,
cases de 36 px ; rangees sud, est, nord ; colonne 0 : repos (fourni en 28 px, centre), colonnes 1-8 : marche.
Le profil regarde a droite (le jeu le retourne pour la gauche). Contours adoucis comme gen_leaders.py ; taille
d'origine gardee (coupe de 23 px, Link en fait 24). Usage : python -I research/tools/gen_trophy.py .
->  Derived - triforce_trophy.png + data/sprites/triforce_trophy.ron
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
from gen_leaders import crop, soften  # noqa: E402

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
SRC = ROOT / "assets/source"
OUT = SRC / "Derived - triforce_trophy.png"
RON = ROOT / "data/sprites/triforce_trophy.ron"
CELL = 36


def main():
    img = np.array(Image.open(SRC / "Custom - Triforce Trophy (frames).png").convert("RGBA"))
    cell = lambda r, c: soften(img[r * CELL:(r + 1) * CELL, c * CELL:(c + 1) * CELL])
    anims = {}
    for r, d in enumerate(("down", "side", "up")):
        anims[f"idle_{d}"] = crop([cell(r, 0)])
        # meme cadre pour toutes les images de la marche : le pied de la coupe ne saute pas
        anims[f"walk_{d}"] = crop([cell(r, k) for k in range(1, 9)])
    strips, boxes, x = [], {}, 0
    for an, frames in anims.items():
        boxes[an] = []
        for f in frames:
            strips.append((x, f))
            boxes[an].append((x, 0, f.shape[1], f.shape[0]))
            x += f.shape[1] + 1
    sheet = np.zeros((max(f.shape[0] for _, f in strips), x, 4), np.uint8)
    for sx, f in strips:
        sheet[:f.shape[0], sx:sx + f.shape[1]] = f
    Image.fromarray(sheet).save(OUT)
    lines = ["// Triforce Trophy. Genere par research/tools/gen_trophy.py, ne pas modifier.",
             "(", "    sheets: [", "        (", '            source: "Derived - triforce_trophy.png",', "            sprites: {",
             '                "triforce_trophy": {']
    for a, bs in boxes.items():
        fr = ", ".join(f"({p}, {q}, {r}, {s})" for p, q, r, s in bs)
        fps = ", fps: 10" if len(bs) > 1 else ""
        lines.append(f'                    "{a}": (frames: [{fr}]{fps}, pivot: (0, -1), align: Bottom),')
    lines += ["                },", "            },", "        ),", "    ],", ")", ""]
    RON.write_text("\n".join(lines), encoding="utf-8")
    print({a: (v[0][2], v[0][3]) for a, v in boxes.items()})


if __name__ == "__main__":
    main()
