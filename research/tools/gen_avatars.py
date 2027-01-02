"""Portraits des profils (1.3.3) : les 86 portraits de la planche « Smash Bros. portraits » faite par OMEGA
(assets/source/Custom - Smash Bros. portraits (by OMEGA).png, cases de 114 x 134 sur un fond bleu, 9 par
rangee). Chaque portrait est reduit une fois pour toutes en quatre tailles nettes (pas de mise a l'echelle
floue en jeu) : `big` 56 x 66, `mid` 38 x 44, `card` 28 x 34 (cartes de joueur)
et `small` 18 x 22.
L'ordre est celui de la planche ; l'indice est garde dans le profil (les 30 premiers remplacent les PNJ d'avant).
Le 87e est Magikarp (1.5.0, planche de Pokemon Donjon Mystere) : son portrait de 40 x 40, qui remplit le cadre.
Usage : python -I research/tools/gen_avatars.py .  ->  Derived - avatars.png + data/sprites/avatars.ron
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
SRC = ROOT / "assets/source/Custom - Smash Bros. portraits (by OMEGA).png"
OUT = ROOT / "assets/source/Derived - avatars.png"
RON = ROOT / "data/sprites/avatars.ron"
COUNT, COLS = 86, 9
# premiere case et pas de la grille (bordure de 1 px entre les cases)
X0, Y0, DX, DY, W, H = 7, 9, 115, 135, 114, 134
# tailles paires : le centre tombe sur un pixel entier (portrait centre au pixel pres dans sa case)
SIZES = [("big", 56, 66), ("mid", 38, 44), ("card", 28, 34), ("small", 18, 22)]
# cadre d'origine de chaque case (1 px noir + 2 px blancs, absent sur quelques-unes) : retire, puis un cadre
# net de 1 px, le meme partout, est redessine autour de l'image reduite
INSET = 3
# (assez clair pour que la forge ne le prenne pas pour un contour a harmoniser : il changeait d'un portrait a l'autre)
EDGE = (54, 54, 58, 255)
CARP = ROOT / "assets/source/Custom - Magikarp (Pokemon Mystery Dungeon).png"
CARP_BOX = (4, 4, 44, 44)
# fond uni de chaque portrait : semi-transparent (le decor se voit au travers, le personnage reste opaque)
BG_ALPHA = 0.4


def framed(tile, w, h):
    """Image reduite a (w - 2) x (h - 2) dans un cadre sombre de 1 px."""
    out = Image.new("RGBA", (w, h), EDGE)
    # reduction en alpha premultiplie : le bord du personnage ne prend pas la couleur du fond
    small = tile.convert("RGBa").resize((w - 2, h - 2), Image.LANCZOS).convert("RGBA")
    out.paste(small, (1, 1))
    return out


def see_through(tile):
    """Fond uni (couleur la plus courante du bord de l'image) rendu semi-transparent, a pleine taille."""
    im = tile.convert("RGBA")
    px = im.load()
    w, h = im.size
    rim = [px[x, y][:3] for x in range(w) for y in (0, h - 1)] + [px[x, y][:3] for y in range(h) for x in (0, w - 1)]
    bg = max(set(rim), key=rim.count)
    a = round(255 * BG_ALPHA)
    for y in range(h):
        for x in range(w):
            if max(abs(c - d) for c, d in zip(px[x, y][:3], bg)) <= 6:
                px[x, y] = bg + (a,)
    return im


def carp(w, h):
    """Magikarp : il remplit tout le cadre, comme les autres (1.5.2) ; rogne a droite, ou il n'y a que le bout d'une moustache."""
    face = Image.open(CARP).convert("RGB").crop(CARP_BOX)
    rw, rh = w - 2, h - 2
    if rw == 36:
        # presque a sa taille : pixels d'origine, premiere et derniere lignes doublees
        out = Image.new("RGB", (rw, rh))
        for dy in (0, rh - 40, (rh - 40) // 2):
            out.paste(face.crop((0, 0, rw, 40)), (0, dy))
    else:
        cut = round(40 * rw / rh)
        out = face.crop((0, 0, cut, 40)).resize((cut * 8, 320), Image.NEAREST).resize((rw, rh), Image.BOX if rw > 40 else Image.LANCZOS)
    full = Image.new("RGBA", (w, h), EDGE)
    full.paste(out, (1, 1))
    return full


def main():
    sheet = Image.open(SRC).convert("RGB")
    assert sheet.size == (1044, 1361), sheet.size
    tiles = []
    for k in range(COUNT):
        x, y = X0 + (k % COLS) * DX, Y0 + (k // COLS) * DY
        tiles.append(see_through(sheet.crop((x + INSET, y + INSET, x + W - INSET, y + H - INSET))))
    rows = [(name, w, h, [framed(t, w, h) for t in tiles] + [carp(w, h)]) for name, w, h in SIZES]
    out = Image.new("RGBA", ((COUNT + 1) * (56 + 1), sum(h + 1 for _, _, h, _ in rows)), (0, 0, 0, 0))
    lines = ["// Portraits des profils (planche de OMEGA). Genere par research/tools/gen_avatars.py, ne pas modifier.",
             "(", "    sheets: [", "        (", '            source: "Derived - avatars.png",', "            sprites: {"]
    y, rects = 0, {}
    for name, w, h, imgs in rows:
        for k, im in enumerate(imgs):
            out.paste(im, (k * (w + 1), y))
            rects.setdefault(k, []).append((name, k * (w + 1), y, w, h))
        y += h + 1
    out.save(OUT, optimize=True)
    for k in range(COUNT + 1):
        anims = ", ".join(f'"{n}": (frames: [({x}, {y}, {w}, {h})], pivot: (0, {h // 2}), align: Top)' for n, x, y, w, h in rects[k])
        lines.append(f'                "avatar_{k:02}": {{ {anims} }},')
    lines += ["            },", "        ),", "    ],", ")", ""]
    RON.write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
