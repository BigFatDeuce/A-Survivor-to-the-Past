"""Flute (arme), Grand Envol (sa fusion) et Cocotte (objet) : sprites tires des planches de A Link to the Past.
Usage : python -I research/tools/gen_flute.py <racine du projet>

- oiseau : le canard de Cocorico (planche des animaux du monde de la lumiere), 2 images ; celui qui porte
  Link a les pattes cachees par sa main ;
- cocotte : la poule de Cocorico qui marche (2 images) ; en vol, les memes images (la planche n'a pas
  d'images de vol sans ombre) ;
- icone de la flute : l'ecran de statut (fond de case noir retire, contour gris fonce ajoute) ;
- icone du Grand Envol : la premiere image de l'oiseau.
Ecrit assets/source/Derived - flute.png et data/sprites/v103_flute.ron."""
import os
import sys
import numpy as np
from PIL import Image

ROOT = sys.argv[1]
SRC = os.path.join(ROOT, "assets", "source")
ANIMALS = "SNES - The Legend of Zelda_ A Link to the Past - Non-Playable Characters - Light World Animals, King Zora & Mad Batter.png"
STATUS = "SNES - The Legend of Zelda_ A Link to the Past - Miscellaneous - Status Screen (JPN _ USA).png"
OUTLINE = (40, 40, 40)


def load(name):
    return np.array(Image.open(os.path.join(SRC, name)).convert("RGBA"))


def cut(img, x, y, w, h, bg):
    """Morceau de planche, fond rendu transparent."""
    c = img[y:y + h, x:x + w].copy()
    c[(c[..., :3] == bg).all(-1)] = 0
    return c


def trim(c):
    a = c[..., 3] > 0
    ys, xs = np.where(a)
    return c[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


def bird_frames(an):
    """Le canard seul (Cocorico), pattes comprises."""
    bg = (255, 0, 255)
    return [trim(cut(an, 12, 111, 16, 13, bg)), trim(cut(an, 34, 112, 16, 12, bg))]


def flute_icon(st):
    """Icone de l'ecran de statut : la case noire disparait, le contour devient gris fonce."""
    c = st[848:864, 404:420].copy()
    ink = ~((c[..., :3] < 16).all(-1))
    o = np.zeros_like(c)
    o[ink] = c[ink]
    pad = np.pad(ink, 1)
    near = pad[:-2, 1:-1] | pad[2:, 1:-1] | pad[1:-1, :-2] | pad[1:-1, 2:]
    o[near & ~ink] = (*OUTLINE, 255)
    return trim(o)


def main():
    an, st = load(ANIMALS), load(STATUS)
    mg = (255, 0, 255)
    groups = {
        "fx_flute_bird": bird_frames(an),
        "fx_cucco": [trim(cut(an, 13, 22, 15, 16, mg)), trim(cut(an, 36, 22, 16, 16, mg))],
        "fx_cucco_fly": [trim(cut(an, 13, 22, 15, 16, mg)), trim(cut(an, 36, 22, 16, 16, mg))],
        "icon_flute": [flute_icon(st)],
        "icon_cucco": [trim(cut(an, 13, 22, 15, 16, mg))],
        "icon_great_flight": bird_frames(an)[:1],
    }
    # la cocotte marche au sol : pieds sur le point d'ancrage ; le reste est centre
    feet = {"fx_cucco", "fx_cucco_fly"}
    # une ligne par animation, cases de 18 x 18
    W = 18 * max(len(v) for v in groups.values())
    sheet = np.zeros((18 * len(groups), W, 4), np.uint8)
    spec = []
    for r, (name, frames) in enumerate(groups.items()):
        cells = []
        for k, f in enumerate(frames):
            h, w = f.shape[:2]
            x, y = 18 * k + (18 - w) // 2, 18 * r + (18 - h) // 2
            sheet[y:y + h, x:x + w] = f
            cells.append(f"({x}, {y}, {w}, {h})")
        fps = ", fps: 8" if len(frames) > 1 else ""
        align = "Bottom" if name in feet else "Center"
        spec.append(f'                "{name}": {{ "0": (frames: [{", ".join(cells)}]{fps}, pivot: (0, 0), align: {align}) }},')
    Image.fromarray(sheet).save(os.path.join(SRC, "Derived - flute.png"))
    ron = ["// Flute, Grand Envol et Cocotte (1.0.3). Genere par research/tools/gen_flute.py, ne pas modifier.",
           "(", "    sheets: [", "        (", '            source: "Derived - flute.png",', "            sprites: {",
           *spec, "            },", "        ),", "    ],", ")", ""]
    with open(os.path.join(ROOT, "data", "sprites", "v103_flute.ron"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(ron))


if __name__ == "__main__":
    main()
