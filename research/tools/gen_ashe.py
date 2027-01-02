"""Ashe (League of Legends) : planche (assets/source/Custom - Ashe (League of Legends, frames).png,
cases de 44 px ; rangee 0 : repos sud, sud-est, est, nord-est, nord, nord-ouest, ouest, sud-ouest ; rangees 1-3 :
course sud, est et nord, 8 images ; la course ouest de la planche est le miroir exact de l'est, le jeu la retourne :
l'arc passe donc dans la main gauche quand elle court vers la gauche).

- Couleurs du vrai personnage (artwork officiel) : cape et tenue noires, bordures et jambieres dorees, cheveux
  blancs, arc bleu glace (les reflets violets deviennent bleus). Chaque couleur suit la couleur source la
  plus proche de la table RECOLOR (decalage garde : les nuances restent).
- Taille : ~30 px de haut (capuche et arc), reduite aux 7/8 comme les autres (~26 px, Shaco 28, Link 24) en
  retirant les lignes / colonnes les plus redondantes (pas de flou).
Usage : python -I research/tools/gen_ashe.py .  ->  Derived - ashe.png + data/sprites/ashe.ron
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
SRC = ROOT / "assets/source/Custom - Ashe (League of Legends, frames).png"
OUT = ROOT / "assets/source/Derived - ashe.png"
RON = ROOT / "data/sprites/ashe.ron"
CELL = 44

# couleur de la planche -> couleur du personnage
RECOLOR = {
    # cape (bleu-vert) -> noir bleute
    (21, 31, 42): (26, 24, 30), (30, 53, 74): (40, 38, 46), (40, 81, 117): (48, 46, 56),
    (52, 79, 88): (58, 56, 64), (70, 106, 108): (74, 72, 80), (81, 120, 123): (86, 84, 92),
    # bordure de fourrure creme -> or
    (242, 235, 204): (244, 206, 104), (233, 212, 178): (218, 174, 76),
    (144, 132, 147): (178, 138, 62), (128, 117, 129): (158, 120, 52), (115, 104, 120): (138, 102, 46),
    (100, 89, 105): (114, 84, 40), (90, 79, 98): (96, 72, 36), (75, 62, 85): (74, 56, 32),
    # cheveux roux -> blancs
    (253, 202, 67): (250, 250, 255), (249, 181, 67): (238, 238, 246), (226, 137, 56): (210, 210, 226),
    (199, 91, 40): (176, 176, 198), (173, 77, 42): (142, 142, 168),
    # tenue et bottes rouges -> noir, liseres or
    (51, 5, 50): (28, 24, 32), (66, 15, 35): (34, 30, 38), (86, 24, 33): (46, 42, 50),
    (138, 20, 34): (56, 52, 60), (123, 39, 33): (64, 60, 68), (143, 52, 36): (72, 68, 76),
    (185, 40, 50): (196, 152, 64),
    # arc : violet -> bleu glace
    (222, 146, 249): (126, 212, 252), (157, 140, 238): (76, 150, 236), (25, 16, 57): (20, 30, 62),
    # peau, contours, bleus de l'arc : inchanges
    (251, 200, 163): (251, 200, 163), (209, 181, 151): (209, 181, 151), (189, 159, 137): (189, 159, 137),
    (12, 4, 29): (12, 4, 29), (1, 0, 12): (1, 0, 12), (6, 10, 24): (6, 10, 24), (27, 13, 34): (27, 13, 34),
    (166, 234, 247): (166, 234, 247), (226, 255, 252): (226, 255, 252), (89, 232, 254): (89, 232, 254),
    (148, 200, 243): (148, 200, 243),
}


def recolor(f):
    src = np.array(list(RECOLOR.keys()), int)
    dst = np.array(list(RECOLOR.values()), int)
    f = f.copy()
    op = f[..., 3] > 0
    px = f[op][:, :3].astype(int)
    k = np.abs(px[:, None, :] - src[None, :, :]).sum(-1).argmin(1)
    f[op, :3] = np.clip(px - src[k] + dst[k], 0, 255).astype(np.uint8)
    return f


def crop(frames):
    """Les images d'une animation recadrees sur leur boite commune (l'animation ne glisse pas)."""
    m = np.any([f[..., 3] > 0 for f in frames], axis=0)
    ys, xs = np.nonzero(m)
    return [f[ys.min():ys.max() + 1, xs.min():xs.max() + 1] for f in frames]


def reduce(frames, num=7, den=8):
    """Retire les lignes puis les colonnes les plus semblables a leur voisine, les memes pour toutes les images
    de l'animation (pas de tremblement), jamais deux a moins de 3 d'ecart ; le reste est intact."""
    for ax in (0, 1):
        fs = [np.moveaxis(f, ax, 0) for f in frames]
        n = fs[0].shape[0]
        k = n - round(n * num / den)
        diff = [sum(int(((f[i, :, 3] > 0) != (f[i - 1, :, 3] > 0)).sum()
                        + (np.abs(f[i, :, :3].astype(int) - f[i - 1, :, :3]).sum(-1) > 40).sum()) for f in fs)
                for i in range(1, n)]
        drop = []
        for i in sorted(range(1, n - 1), key=lambda i: (diff[i - 1], abs(i - n / 2))):
            if len(drop) == k:
                break
            if all(abs(i - j) >= 3 for j in drop):
                drop.append(i)
        frames = [np.moveaxis(np.delete(f, drop, 0), 0, ax) for f in fs]
    return frames


def main():
    img = np.array(Image.open(SRC).convert("RGBA"))
    cell = lambda r, c: recolor(img[r * CELL:(r + 1) * CELL, c * CELL:(c + 1) * CELL])
    anims = {
        "idle_down": [cell(0, 0)],
        "walk_down": [cell(1, k) for k in range(8)],
        "idle_up": [cell(0, 4)],
        "walk_up": [cell(3, k) for k in range(8)],
        "idle_side": [cell(0, 2)],
        "walk_side": [cell(2, k) for k in range(8)],
    }
    anims = {k: crop(v) for k, v in anims.items()}
    # la course de dos de la planche est plus grande que les autres (rebond, arc leve) : ramenee a la hauteur de
    # la course de face, le reste aux 7/8
    anims = {k: reduce(v, len(anims["walk_down"][0]) * 7 // 8, len(v[0])) if k == "walk_up" else reduce(v)
             for k, v in anims.items()}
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
    lines = ["// Ashe (League of Legends). Genere par research/tools/gen_ashe.py, ne pas modifier.",
             "(", "    sheets: [", "        (", '            source: "Derived - ashe.png",',
             "            sprites: {", '                "ashe": {']
    for name, bs in boxes.items():
        fr = ", ".join(f"({a}, {b}, {c}, {d})" for a, b, c, d in bs)
        fps = ", fps: 12" if len(bs) > 1 else ""
        lines.append(f'                    "{name}": (frames: [{fr}]{fps}, pivot: (0, -1), align: Bottom),')
    lines += ["                },", "            },", "        ),", "    ],", ")", ""]
    RON.write_text("\n".join(lines), encoding="utf-8")
    print("ok", {k: (v[0].shape[0], v[0].shape[1]) for k, v in anims.items()})


if __name__ == "__main__":
    main()
