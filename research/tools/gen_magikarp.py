"""1.5.0 : Magikarp (planche Pokemon Donjon Mystere fournie par l'auteur du jeu).

    python research/tools/gen_magikarp.py <racine du depot>

Il fretille au lieu de marcher : les 4 premieres rangees « Movement/Attack » (sud, nord, ouest, est ; 3 images)
sont jouees en aller-retour (1 2 3 2) avec un petit bond ; au repos, les 2 images des rangees « Idle ». L'est a son
propre dessin (ce n'est pas le miroir de l'ouest) : range retourne dans « *_side_flip », que le moteur retourne.
Ecrit « Derived - magikarp.png » et data/sprites/magikarp.ron. Puis : cargo run --release -p forge -- sprites"""
import os
import sys

from PIL import Image

root = sys.argv[1] if len(sys.argv) > 1 else "."
sheet = Image.open(os.path.join(root, "assets/source/Custom - Magikarp (Pokemon Mystery Dungeon).png")).convert("RGBA")
px = sheet.load()
for y in range(sheet.height):
    for x in range(sheet.width):
        if px[x, y][:3] == (0, 128, 128):
            px[x, y] = (0, 0, 0, 0)

# rangee : (x de la premiere case, pas entre deux cases, bas des images, largeur) ; bas commun a toute la rangee
MOVE = {"down": (141, 24, 56, 22), "up": (141, 24, 81, 22), "side": (133, 29, 103, 27), "side_flip": (134, 29, 127, 27)}
IDLE = {"down": (75, 24, 40, 22), "up": (75, 24, 65, 22), "side": (70, 29, 87, 27), "side_flip": (70, 29, 110, 27)}
HOP = [0, 2, 5, 2]  # hauteur du bond, image par image
H = 30

cells, anims = [], []
for name in ["down", "up", "side", "side_flip"]:
    for kind, rows, order, hop in (("idle", IDLE, [0, 1], [0, 0]), ("walk", MOVE, [0, 1, 2, 1], HOP)):
        x, step, bottom, w = rows[name]
        frames = []
        for k, up in zip(order, hop):
            cell = Image.new("RGBA", (w, H), (0, 0, 0, 0))
            # 24 px au-dessus du bas : la plus haute image, sans mordre sur la rangee du dessus
            top = {("walk", "side"): 20, ("walk", "side_flip"): 22, ("idle", "side"): 20, ("idle", "side_flip"): 21}.get((kind, name), 24)
            top = min(top, 23) if name == "up" else top
            im = sheet.crop((x + k * step, bottom - top, x + k * step + w, bottom))
            cell.alpha_composite(im, (0, H - top - up))
            if name == "side_flip":
                cell = cell.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            frames.append(len(cells))
            cells.append(cell)
        anims.append((f"{kind}_{name}", frames, 3 if kind == "idle" else 9))

out = Image.new("RGBA", (sum(c.width + 1 for c in cells), 41), (0, 0, 0, 0))
rects, x = [], 0
for c in cells:
    out.alpha_composite(c, (x, 0))
    rects.append(f"({x}, 0, {c.width}, {H})")
    x += c.width + 1
face = Image.new("RGBA", (x + 41, 41), (0, 0, 0, 0))
face.alpha_composite(out, (0, 0))
face.alpha_composite(sheet.crop((4, 4, 44, 44)), (x, 0))
face.save(os.path.join(root, "assets/source/Derived - magikarp.png"))

lines = "".join(f'                    "{n}": (frames: [{", ".join(rects[k] for k in f)}], fps: {fps}, pivot: (0, -1), align: Bottom),\n' for n, f, fps in anims)
ron = f"""// Magikarp (Pokemon Donjon Mystere). Genere par research/tools/gen_magikarp.py, ne pas modifier.
(
    sheets: [
        (
            source: "Derived - magikarp.png",
            sprites: {{
                "magikarp": {{
{lines}                }},
                // portrait de la scene de deblocage
                "magikarp_face": {{ "0": (frames: [({x}, 0, 40, 40)], pivot: (0, 0), align: Center) }},
            }},
        ),
    ],
)
"""
open(os.path.join(root, "data/sprites/magikarp.ron"), "w", encoding="utf-8", newline="\n").write(ron)
