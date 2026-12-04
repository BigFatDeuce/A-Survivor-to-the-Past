"""Shaco, tenue Monde des Tenebres : planche du skin a partir des images fournies par l'auteur du jeu
(assets/source/Custom - Shaco Dark World (League of Legends, frames).png, cases de 44 x 44 px, image en haut
a gauche de chaque case) :
  rangee 0 : repos face, profil droit, dos, profil gauche (32 x 32) ;
  rangees 1-3 : course face, dos, profil droit (8 images, 44 x 44).
Usage : python -I research/tools/gen_shaco_dark.py <racine du projet>

Le jeu dessine le profil de Shaco regardant a gauche et le retourne pour la droite (`side_faces_left`) ;
les images `*_side_flip` servent quand il est retourne. Le chapeau est mi-rouge mi-noir : vu de l'autre
cote, ses deux moities echangent leurs couleurs. Face et dos sont reduits aux 7/8 (voir `reduce`). La course a gauche est donc la course a droite en miroir,
chapeau echange ; le repos a gauche est celui de la planche."""
import os
import sys

import numpy as np
from PIL import Image

ROOT = sys.argv[1]
SRC = os.path.join(ROOT, "assets", "source")
SHEET = "Custom - Shaco Dark World (League of Legends, frames).png"
C = 44
# moitie rouge <-> moitie noire du chapeau (clair, fonce)
HAT = {(213, 45, 56): (61, 71, 84), (142, 24, 60): (25, 20, 49)}
HAT.update({v: k for k, v in HAT.items()})


def cell(img, r, c):
    return img[r * C:(r + 1) * C, c * C:(c + 1) * C]


def swap_hat(f):
    """Couleurs du chapeau echangees au-dessus du masque blanc."""
    o = f.copy()
    white = np.nonzero(((f[..., :3].astype(int).min(-1) > 240) & (f[..., 3] > 0)).any(1))[0]
    for y in range(white[0] if len(white) else f.shape[0] // 3):
        for x in range(f.shape[1]):
            c = tuple(int(v) for v in f[y, x, :3])
            if f[y, x, 3] and c in HAT:
                o[y, x, :3] = HAT[c]
    return o


def no_ribbon(f, left):
    """Repos de profil : retire le bout de ruban qui flotte derriere le chapeau (lignes 0-7 de la planche,
    au-dela du bord du chapeau ; le contour noir du chapeau reste)."""
    o = f.copy()
    if left:  # repos gauche : ruban a droite (x >= 22)
        o[:8, 22:] = 0
    else:  # repos droit : ruban a gauche (x <= 8, et la couleur en x = 9)
        o[:8, :9] = 0
        col = o[:8, 9]
        col[col[:, :3].max(-1) >= 12] = 0
    return o


def crop(frames):
    """Les images d'une animation recadrees sur leur boite commune (l'animation ne glisse pas)."""
    m = np.any([f[..., 3] > 0 for f in frames], axis=0)
    ys, xs = np.nonzero(m)
    return [f[ys.min():ys.max() + 1, xs.min():xs.max() + 1] for f in frames]


def reduce(frames, num=7, den=8):
    """Face et dos plus petits (le chapeau large et les deux dagues les faisaient plus gros que le profil) :
    on retire les lignes puis les colonnes les plus semblables a leur voisine, les memes pour toutes les
    images de l'animation (pas de tremblement), jamais deux a moins de 3 d'ecart ; le reste est intact."""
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
    img = np.array(Image.open(os.path.join(SRC, SHEET)).convert("RGBA"))
    run_right = [cell(img, 3, k) for k in range(8)]
    left = [f[:, ::-1] for f in run_right]
    anims = {
        "idle_down": [cell(img, 0, 0)],
        "walk_down": [cell(img, 1, k) for k in range(8)],
        "idle_up": [cell(img, 0, 2)],
        "walk_up": [cell(img, 2, k) for k in range(8)],
        "idle_side": [no_ribbon(cell(img, 0, 3), True)],
        "walk_side": [swap_hat(f) for f in left],
        # retournes par le jeu : on retrouve le profil droit de la planche
        "idle_side_flip": [no_ribbon(cell(img, 0, 1), False)[:, ::-1]],
        "walk_side_flip": left,
    }
    anims = {k: crop(v) for k, v in anims.items()}
    for k in ("idle_down", "walk_down", "idle_up", "walk_up"):
        anims[k] = reduce(anims[k])
    H = max(f.shape[0] for v in anims.values() for f in v)
    W = sum(f.shape[1] + 1 for v in anims.values() for f in v)
    sheet = np.zeros((H, W, 4), np.uint8)
    pos, x = {}, 0
    for k, v in anims.items():
        pos[k] = []
        for f in v:
            sheet[H - f.shape[0]:, x:x + f.shape[1]] = f
            pos[k].append((x, H - f.shape[0], f.shape[1], f.shape[0]))
            x += f.shape[1] + 1
    Image.fromarray(sheet).save(os.path.join(SRC, "Derived - shaco_dark.png"))
    lines = []
    for k, v in pos.items():
        fr = ", ".join(f"({a}, {b}, {c}, {d})" for a, b, c, d in v)
        fps = ", fps: 12" if len(v) > 1 else ""
        lines.append(f'                    "{k}": (frames: [{fr}]{fps}, pivot: (0, -1), align: Bottom),')
    ron = ("// Shaco, tenue Monde des Tenebres. Genere par research/tools/gen_shaco_dark.py, ne pas modifier.\n(\n"
           "    sheets: [\n        (\n            source: \"Derived - shaco_dark.png\",\n            sprites: {\n"
           "                \"shaco_dark\": {\n" + "\n".join(lines) + "\n                },\n            },\n        ),\n"
           "    ],\n)\n")
    with open(os.path.join(ROOT, "data", "sprites", "shaco_dark.ron"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(ron)
    print("ok", {k: v[0].shape[:2] for k, v in anims.items()})


if __name__ == "__main__":
    main()
