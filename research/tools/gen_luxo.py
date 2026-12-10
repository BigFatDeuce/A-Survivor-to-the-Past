"""Luxo Jr. (Pixar) : images fournies par l'auteur du jeu (course vers le sud et l'est, une pose vers le nord).

    python research/tools/gen_luxo.py <racine du depot> [dossier des images fournies]

Avec le dossier (animations/Running/{south,east...,north...}, rotations/), assemble d'abord la planche
source « Custom - Luxo Jr. (Pixar, frames).png » : rang 0 sud, rang 1 est, rang 2 nord (cases de 32 px).
Puis, depuis la planche :
- est : cadre elargi de 2 px (l'abat-jour touchait le bord droit et perdait son contour, refermé ici) ;
  l'ouest est le miroir (le moteur retourne les vues de cote) ;
- nord : la seule pose fournie, animee comme le sud : la tete et le cou descendent du meme nombre de pixels
  a chaque image (le cou rentre dans le pied) et le pied prend la forme ecrasee du sud de la meme image.
Ecrit « Derived - luxo.png » et data/sprites/luxo.ron. Puis : cargo run --release -p forge -- sprites"""
import os
import re
import sys

from PIL import Image

root = sys.argv[1] if len(sys.argv) > 1 else "."
SHEET = os.path.join(root, "assets/source/Custom - Luxo Jr. (Pixar, frames).png")
C = 32

if len(sys.argv) > 2:
    d = sys.argv[2]
    run = os.path.join(d, "animations", "Running")
    dirs = {n.split(" ")[0]: os.path.join(run, n) for n in os.listdir(run)}
    sheet = Image.new("RGBA", (8 * C, 3 * C), (0, 0, 0, 0))
    for r, name in enumerate(["south", "east", "north"]):
        for k, f in enumerate(sorted(os.listdir(dirs[name]))):
            sheet.alpha_composite(Image.open(os.path.join(dirs[name], f)).convert("RGBA"), (k * C, r * C))
    sheet.save(SHEET)

sheet = Image.open(SHEET).convert("RGBA")


def frame(r, k):
    return sheet.crop((k * C, r * C, (k + 1) * C, (r + 1) * C))


def width(im, y):
    xs = [x for x in range(im.width) if im.getpixel((x, y))[3]]
    return (xs[-1] - xs[0] + 1) if xs else 0


def base_top(im):
    """Haut du pied : en remontant depuis le bas, derniere ligne d'au moins 5 pixels."""
    y = im.getbbox()[3] - 1
    while y > 0 and width(im, y - 1) >= 5:
        y -= 1
    return y


south = [frame(0, k) for k in range(8)]
east = [frame(1, k) for k in range(8)]
north0 = frame(2, 0)

# est : 2 px de plus a droite, contour referme la ou l'image touchait le bord
OUTLINE = min((p for p in east[0].get_flattened_data() if p[3]), key=lambda p: sum(p[:3]))
east2 = []
for im in east:
    big = Image.new("RGBA", (C + 2, C), (0, 0, 0, 0))
    big.alpha_composite(im, (0, 0))
    for y in range(C):
        p = big.getpixel((C - 1, y))
        if p[3] and sum(p[:3]) > sum(OUTLINE[:3]) + 30:
            big.putpixel((C, y), OUTLINE)
    east2.append(big)

# nord anime sur le sud
top0 = south[0].getbbox()[1]
nb = base_top(north0)
north = []
for s in south:
    dy = s.getbbox()[1] - top0
    out = Image.new("RGBA", (C, C), (0, 0, 0, 0))
    out.alpha_composite(north0.crop((0, 0, C, nb)), (0, dy))
    sb = base_top(s)
    foot = s.crop((0, sb, C, C))
    # le pied cache le bas du cou ; rien ne doit depasser sous le pied
    for y in range(sb, C):
        for x in range(C):
            if foot.getpixel((x, y - sb))[3] or y >= s.getbbox()[3]:
                out.putpixel((x, y), (0, 0, 0, 0))
    out.alpha_composite(foot, (0, sb))
    north.append(out)


def box(frames):
    bs = [f.getbbox() for f in frames]
    return (min(b[0] for b in bs), min(b[1] for b in bs), max(b[2] for b in bs), max(b[3] for b in bs))


rows = {"down": south, "up": north, "side": east2}
x = 0
parts, lines = [], []
for d, frames in rows.items():
    b = box(frames)
    w, h = b[2] - b[0], b[3] - b[1]
    rects = []
    for f in frames:
        parts.append((f.crop(b), x))
        rects.append(f"({x}, 0, {w}, {h})")
        x += w + 1
    lines.append(f'                    "idle_{d}": (frames: [{rects[0]}], pivot: (0, -1), align: Bottom),')
    lines.append(f'                    "walk_{d}": (frames: [{", ".join(rects)}], fps: 12, pivot: (0, -1), align: Bottom),')
H = max(p[0].height for p in parts)
out = Image.new("RGBA", (x, H), (0, 0, 0, 0))
for im, px in parts:
    out.alpha_composite(im, (px, H - im.height))
out.save(os.path.join(root, "assets/source/Derived - luxo.png"))
# images collees en bas de la planche (pieds alignes)
fixed = []
for ln in lines:
    fixed.append(re.sub(r"\((\d+), 0, (\d+), (\d+)\)", lambda m: f"({m.group(1)}, {H - int(m.group(3))}, {m.group(2)}, {m.group(3)})", ln))
ron = """// Luxo Jr. (Pixar). Genere par research/tools/gen_luxo.py, ne pas modifier.
(
    sheets: [
        (
            source: "Derived - luxo.png",
            sprites: {
                "luxo": {
""" + "\n".join(fixed) + """
                },
            },
        ),
    ],
)
"""
open(os.path.join(root, "data/sprites/luxo.ron"), "w", newline="\n").write(ron)
print("ok", out.size)
