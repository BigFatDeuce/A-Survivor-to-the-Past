"""Adolf, Joseph et Emperor : planches fournies (assets/source/Custom - <Nom> (frames).png, cases de 40 px ;
rangee 0 : repos sud, sud-est, est, nord-est, nord, nord-ouest, ouest, sud-ouest (fournis en 28 px, centres) ;
rangees 1-3 : marche sud, est, nord, 8 images ; la marche ouest fournie etait le miroir de l'est, le jeu la retourne).

- Contours : le noir pur devient le gris tres fonce des sprites d'A Link to the Past (40, 40, 40).
- Emperor : couleurs de l'empereur Hirohito en grand uniforme (photo fournie) : cheveux noirs, tunique bleu
  nuit, echarpe rose, lunettes cerclees d'or ; dorures, gants et sabre inchanges.
- Taille : reduits sans flou (lignes / colonnes les plus redondantes retirees, les details isoles comme les
  yeux proteges) a HEIGHT px de haut au repos.
Usage : python -I research/tools/gen_leaders.py .  ->  Derived - leaders.png + data/sprites/leaders.ron
"""
import colorsys
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
SRC = ROOT / "assets/source"
OUT = SRC / "Derived - leaders.png"
RON = ROOT / "data/sprites/leaders.ron"
CELL = 40
OUTLINE = (40, 40, 40)
# sprite -> (planche, hauteur au repos en px)
CHARS = {"adolf": ("Adolf", 25), "joseph": ("Joseph", 24), "emperor": ("Emperor", 24)}


def soften(f):
    """Noir pur (somme RGB < 45) -> gris tres fonce des contours d'ALttP."""
    f = f.copy()
    m = (f[..., 3] > 0) & (f[..., :3].astype(int).sum(-1) < 45)
    f[m, :3] = OUTLINE
    return f


def hsv(r, g, b):
    return colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)


def rgb(h, s, v):
    return tuple(int(round(min(1, max(0, c)) * 255)) for c in colorsys.hsv_to_rgb(h % 1, s, v))


def emperor(f):
    """Couleurs d'Hirohito. Les gris du haut de la tete sont les cheveux (le sabre est plus bas)."""
    f = f.copy()
    op = f[..., 3] > 0
    ys = np.nonzero(op.any(1))[0]
    top = ys.min() if len(ys) else 0
    for y, x in zip(*np.nonzero(op)):
        r, g, b = (int(c) for c in f[y, x, :3])
        h, s, v = hsv(r, g, b)
        if top + 4 <= y <= top + 7 and v > 0.85 and s < 0.1:      # verres blancs -> peau (verres fins)
            f[y, x, :3] = (243, 177, 136)
        elif top + 4 <= y <= top + 7 and 0.5 < h < 0.6 and v > 0.85:  # reflet cyan -> oeil
            f[y, x, :3] = (58, 46, 46)
        elif top + 4 <= y <= top + 7 and 0.55 < h < 0.7 and s < 0.3 and 0.3 < v < 0.6:  # monture -> or
            f[y, x, :3] = (206, 166, 72)
        elif s < 0.06 and 0.3 < v < 0.86 and y < top + 8:          # cheveux gris -> noirs
            f[y, x, :3] = rgb(0.7, 0.15, 0.12 + (v - 0.3) * 0.35)
        elif 0.6 < h < 0.8 and s > 0.08 and v < 0.36:             # tunique gris-violet -> bleu nuit
            f[y, x, :3] = rgb(0.62, 0.55, v * 1.08)
        elif 0.55 < h < 0.65 and 0.1 < s < 0.25 and v > 0.55:     # verres bleutes -> cercles d'or pale
            f[y, x, :3] = rgb(0.13, 0.35, min(1, v * 1.15))
        elif (h > 0.93 or h < 0.04) and s > 0.6 and v < 0.8:      # rouge -> echarpe rose
            f[y, x, :3] = rgb(0.97, 0.42, min(1, v * 1.45))
    return f


def crop(frames):
    m = np.any([f[..., 3] > 0 for f in frames], axis=0)
    ys, xs = np.nonzero(m)
    return [f[ys.min():ys.max() + 1, xs.min():xs.max() + 1] for f in frames]


def reduce(frames, num, den):
    """Retire lignes puis colonnes les plus semblables a leur voisine (les memes pour toutes les images),
    ecartees d'au moins 3 (puis 2, 1 si besoin) ; le reste est intact."""
    for ax in (0, 1):
        fs = [np.moveaxis(f, ax, 0) for f in frames]
        n = fs[0].shape[0]
        k = n - round(n * num / den)
        def differ(f, i, j):
            return ((f[i, :, 3] > 0) != (f[j, :, 3] > 0)) | (np.abs(f[i, :, :3].astype(int) - f[j, :, :3]).sum(-1) > 40)
        # un detail present sur cette seule ligne (un oeil) ne doit pas disparaitre : il pese beaucoup plus
        cost = {i: sum(int(differ(f, i, i - 1).sum() + 10 * (differ(f, i, i - 1) & differ(f, i, i + 1)).sum()) for f in fs)
                for i in range(1, n - 1)}
        order = sorted(range(1, n - 1), key=lambda i: (cost[i], abs(i - n / 2)))
        drop = []
        for gap in (3, 2, 1):
            for i in order:
                if len(drop) == k:
                    break
                if i not in drop and all(abs(i - j) >= gap for j in drop):
                    drop.append(i)
        frames = [np.moveaxis(np.delete(f, drop, 0), 0, ax) for f in fs]
    return frames


def adolf_eye(f):
    """De face, l'oeil gauche touche la meche et se confond avec les cheveux : il passe un pixel vers le centre."""
    f = f.copy()
    dark = lambda x, y: f[y, x, 3] > 0 and int(f[y, x, :3].astype(int).sum()) < 130
    skin = lambda x, y: f[y, x, 3] > 0 and f[y, x, 0] > 150
    for y in range(6, 18):
        if dark(18, y) and skin(19, y) and skin(20, y) and dark(21, y) and dark(18, y - 1):
            f[y, 19] = f[y, 18]
            f[y, 18] = f[y, 17]
            break
    return f


def build(name):
    sheet, height = CHARS[name]
    img = np.array(Image.open(SRC / f"Custom - {sheet} (frames).png").convert("RGBA"))
    fix = (lambda f: soften(emperor(f))) if name == "emperor" else soften
    cell = lambda r, c: fix(img[r * CELL:(r + 1) * CELL, c * CELL:(c + 1) * CELL])
    # repos + marche d'une direction ensemble : memes lignes retirees, meme echelle
    if name == "adolf":
        cell = (lambda c: lambda r, k: adolf_eye(c(r, k)) if r == 1 or (r, k) == (0, 0) else c(r, k))(cell)
    groups = {"down": [cell(0, 0)] + [cell(1, k) for k in range(8)],
              "side": [cell(0, 2)] + [cell(2, k) for k in range(8)],
              "up": [cell(0, 4)] + [cell(3, k) for k in range(8)]}
    native = crop(groups["down"][:1])[0].shape[0]
    anims = {}
    for d, fr in groups.items():
        idle, walk = crop(fr[:1]), crop(fr[1:])
        idle, walk = reduce(idle, height, native), reduce(walk, height, native)
        anims[f"idle_{d}"] = idle
        anims[f"walk_{d}"] = walk
    return anims, native


def main():
    strips, boxes, x = [], {}, 0
    for name in CHARS:
        anims, native = build(name)
        boxes[name] = {}
        for an in ("idle_down", "walk_down", "idle_up", "walk_up", "idle_side", "walk_side"):
            boxes[name][an] = []
            for f in anims[an]:
                strips.append((x, f))
                boxes[name][an].append((x, 0, f.shape[1], f.shape[0]))
                x += f.shape[1] + 1
        print(f"{name:8s} {native} px ->", {a: (v[0][3], v[0][2]) for a, v in boxes[name].items()})
    sheet = np.zeros((max(f.shape[0] for _, f in strips), x, 4), np.uint8)
    for sx, f in strips:
        sheet[:f.shape[0], sx:sx + f.shape[1]] = f
    Image.fromarray(sheet).save(OUT)
    lines = ["// Adolf, Joseph, Emperor. Genere par research/tools/gen_leaders.py, ne pas modifier.",
             "(", "    sheets: [", "        (", '            source: "Derived - leaders.png",', "            sprites: {"]
    for name, an in boxes.items():
        lines.append(f'                "{name}": {{')
        for a, bs in an.items():
            fr = ", ".join(f"({p}, {q}, {r}, {s})" for p, q, r, s in bs)
            fps = ", fps: 10" if len(bs) > 1 else ""
            lines.append(f'                    "{a}": (frames: [{fr}]{fps}, pivot: (0, -1), align: Bottom),')
        lines.append("                },")
    lines += ["            },", "        ),", "    ],", ")", ""]
    RON.write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
