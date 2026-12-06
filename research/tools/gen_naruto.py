"""Personnages de Naruto : planches fournies (assets/source/Custom - <nom> (Naruto, ...).png).

Trois dispositions :
- "tpl" (planches MOVEMENT / ATTACK / HIT / EXTRA, cases de 40 px tous les 48 px a partir de x 8, y 24) :
  rangees de MOVEMENT = dos, profil gauche, face, profil droit ; colonnes = repos, pas 1, pas 2.
- "grid" (3 x 3 cases de 40 px tous les 48 px a partir de 8, 8) : dos, profil, face ; repos, pas 1, pas 2.
- "amy" (planches d'amyrosesweetie, sprites libres sur fond uni, bloc 4 x 4 en haut a gauche) :
  face, profil gauche, profil droit, dos ; 4 images de marche (la 1re sert de repos).

Le fond de chaque planche (couleur unie de la case) devient transparent. Chaque animation est recadree sur
sa boite commune (pieds poses), puis reduite sans flou (lignes / colonnes les plus redondantes retirees, details isoles comme les yeux
proteges, les memes pour toutes les images d'une direction) a la taille du personnage dans l'anime : HEIGHT_CM x 0.152 px
(Naruto 145 cm -> 22 px, Kakashi 181 cm -> 28 px, Jiraiya 191 cm -> 29 px ; Link en fait 24).
Tous les profils de base regardent a gauche (`side_faces_left`). Quand la planche donne aussi le profil droit
(bandeau, sabre du bon cote), il sert de profil retourne (`*_side_flip`, range en miroir : le jeu le retourne).
Usage : python -I research/tools/gen_naruto.py .  ->  Derived - naruto.png + data/sprites/naruto.ron
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
SRC = ROOT / "assets/source"
OUT = SRC / "Derived - naruto.png"
RON = ROOT / "data/sprites/naruto.ron"
PX_PER_CM = 0.152
# pixels ajoutes apres la conversion (Sasuke paraissait un peu petit a cote de Naruto, demande du 06/12/2026)
BOOST = {"sasuke": 1, "sasuke_black": 1}

# sprite -> (planche, disposition, taille dans l'anime en cm)
CHARS = {
    "naruto": ("Naruto (Naruto, walk sheet)", "tpl", 145),
    "sasuke": ("Sasuke (Naruto, walk sheet)", "tpl", 153),
    "sasuke_black": ("Sasuke black outfit (Naruto, walk sheet)", "tpl", 153),
    "sakura": ("Sakura (Naruto, GBA sheet by amyrosesweetie)", "amy", 150),
    "kakashi": ("Kakashi (Naruto, walk sheet)", "tpl", 181),
    "gaara": ("Gaara (Naruto, walk sheet)", "grid", 148),
    "rock_lee": ("Rock Lee (Naruto, walk sheet)", "grid", 151),
    "might_guy": ("Might Guy (Naruto, walk sheet)", "grid", 184),
    "zabuza": ("Zabuza (Naruto, walk sheet)", "grid", 183),
    "jiraiya": ("Jiraiya (Naruto, walk sheet)", "grid", 191),
    "konohamaru": ("Konohamaru (Naruto, walk sheet)", "grid", 132),
}
# boites des sprites du bloc 4 x 4 des planches "amy" (rangees y, h ; colonnes x, l), mesurees sur la planche
AMY = {
    "sakura": ([(21, 30), (58, 30), (95, 30), (133, 30)],
               [[(14, 14), (34, 14), (52, 14), (70, 14)], [(16, 12), (36, 12), (54, 12), (72, 12)],
                [(16, 12), (36, 12), (54, 12), (73, 12)], [(15, 14), (36, 14), (54, 14), (71, 14)]]),
}


def keyed(img, x, y, w, h, bg):
    c = img[y:y + h, x:x + w].copy()
    c[(c[..., :3] == bg).all(-1)] = 0
    return c


def cells(name, sheet, layout):
    """{direction: [images]} avec la premiere image = repos."""
    img = np.array(Image.open(SRC / f"Custom - {sheet}.png").convert("RGBA"))
    if layout in ("tpl", "grid"):
        y0 = 24 if layout == "tpl" else 8
        rows = {"up": 0, "left": 1, "down": 2, "right": 3} if layout == "tpl" else {"up": 0, "side": 1, "down": 2}
        out = {}
        for d, j in rows.items():
            fr = []
            for i in range(3):
                x, y = 8 + 48 * i, y0 + 48 * j
                bg = img[y, x, :3].copy()
                c = keyed(img, x, y, 40, 40, bg)
                assert not (c[:, 0, 3].any() or c[:, -1, 3].any()), (name, d, i, "touche un cote de la case")
                if c[0, :, 3].any():
                    print(f"  {name} {d} {i} : touche le haut de la case ({int(c[0, :, 3].astype(bool).sum())} px)")
                fr.append(c)
            out[d] = fr
        return out
    bg = img[2, 2, :3].copy()
    rows, cols = AMY[name]
    out = {}
    for d, (y, h), cs in zip(("down", "left", "right", "up"), rows, cols):
        # chaque sprite dans sa propre boite (les voisins sont trop proches pour une boite commune),
        # pose au centre d'une case de la largeur de la rangee
        width = max(w for _, w in cs)
        fr = []
        for x, w in cs:
            c = np.zeros((h, width, 4), np.uint8)
            o = (width - w) // 2
            c[:, o:o + w] = keyed(img, x, y, w, h, bg)
            fr.append(c)
        out[d] = fr
    return out


def crop(frames):
    m = np.any([f[..., 3] > 0 for f in frames], axis=0)
    ys, xs = np.nonzero(m)
    return [f[ys.min():ys.max() + 1, xs.min():xs.max() + 1] for f in frames]


def reduce(frames, num, den):
    """Retire lignes puis colonnes les plus semblables a leur voisine (les memes pour toutes les images),
    ecartees d'au moins 3 (2, puis 1 si la reduction est forte) ; le reste est intact."""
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


def build(name):
    sheet, layout, cm = CHARS[name]
    dirs = {d: crop(fr) for d, fr in cells(name, sheet, layout).items()}
    native = dirs["down"][0].shape[0]
    target = round(cm * PX_PER_CM) + BOOST.get(name, 0)
    dirs = {d: reduce(fr, target, native) for d, fr in dirs.items()}
    walk = (lambda fr: [fr[1], fr[0], fr[2], fr[0]]) if layout != "amy" else (lambda fr: fr)
    anims = {"idle_down": [dirs["down"][0]], "walk_down": walk(dirs["down"]),
             "idle_up": [dirs["up"][0]], "walk_up": walk(dirs["up"])}
    if layout == "grid":
        anims["idle_side"] = [dirs["side"][0]]
        anims["walk_side"] = walk(dirs["side"])
    else:
        # profil de base : celui qui regarde a gauche ; le jeu dessine `*_side_flip` en miroir, donc le profil
        # droit y est range deja retourne (il reapparait a l'endroit a l'ecran)
        mirror = lambda fr: [f[:, ::-1] for f in fr]
        anims["idle_side"] = [dirs["left"][0]]
        anims["walk_side"] = walk(dirs["left"])
        anims["idle_side_flip"] = mirror([dirs["right"][0]])
        anims["walk_side_flip"] = mirror(walk(dirs["right"]))
    return anims, native, target


def main():
    strips, boxes, x = [], {}, 0
    for name in CHARS:
        anims, native, target = build(name)
        boxes[name] = {}
        for an, fr in anims.items():
            boxes[name][an] = []
            for f in fr:
                strips.append((x, f))
                boxes[name][an].append((x, 0, f.shape[1], f.shape[0]))
                x += f.shape[1] + 1
        print(f"{name:13s} {native} px -> {target} px", {a: v[0][3] for a, v in boxes[name].items() if a.startswith("idle")})
    sheet = np.zeros((max(f.shape[0] for _, f in strips), x, 4), np.uint8)
    for sx, f in strips:
        sheet[:f.shape[0], sx:sx + f.shape[1]] = f
    Image.fromarray(sheet).save(OUT)
    lines = ["// Personnages de Naruto. Genere par research/tools/gen_naruto.py, ne pas modifier.",
             "(", "    sheets: [", "        (", '            source: "Derived - naruto.png",', "            sprites: {"]
    for name, an in boxes.items():
        lines.append(f'                "{name}": {{')
        for a, bs in an.items():
            fr = ", ".join(f"({p}, {q}, {r}, {s})" for p, q, r, s in bs)
            fps = ", fps: 8" if len(bs) > 1 else ""
            lines.append(f'                    "{a}": (frames: [{fr}]{fps}, pivot: (0, -1), align: Bottom),')
        lines.append("                },")
    lines += ["            },", "        ),", "    ],", ")", ""]
    RON.write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
