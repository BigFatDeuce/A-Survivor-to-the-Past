"""Outil de developpement : personnages de Clair Obscur (planches 4 x 4 fournies, pixel art agrandi).

Usage : python research/tools/gen_clair_obscur.py <dossier des planches>
  planche <Nom>.png : rangees bas, haut, gauche, droite ; colonnes repos, pas 1, pas 2, attaque.
Ecrit :
  assets/source/clair_obscur/<id>.png   repos et pas de chaque direction, a la taille du jeu
                                        (et les memes poses levees d'un pixel : rebond de la marche)
  data/sprites/clair_obscur.ron         animations idle_* / walk_* (comme les autres personnages)

Marche : 8 images a 16 i/s comme les sprites Randomizer (pas 1, intermediaire leve, repos leve, repos,
pas 2...) ; poses intermediaires faites ici (haut du corps au repos, jambes du pas), images calees sur la tete ;
chaque direction est centree sur le corps (pas sur le cadre, que le baton ou la lanterne elargit) :
le personnage ne se decale pas quand il se retourne.
Puis : cargo run -p forge -- sprites

Noirs remontes au niveau du contour d'ALttP (40,40,40) : `soften_darks`.

Reduction : le pixel art d'origine n'a pas une grille reguliere ; chaque pixel du jeu prend la couleur
la plus frequente de son bloc (pas de melange de couleurs), opaque si la moitie du bloc l'est. Les trois
images d'une direction sont decoupees dans le meme cadre (pas de tremblement pendant la marche).
"""
import sys
from collections import Counter
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
OUT_PNG = ROOT / "assets" / "source" / "clair_obscur"
OUT_RON = ROOT / "data" / "sprites" / "clair_obscur.ron"

# planche, identifiant, hauteur a l'ecran (pixels du jeu : Link en fait 24) ; Esquie est un geant
CHARS = [
    ("Gustave", "co_gustave", 28),
    ("Maelle", "co_maelle", 26),
    ("Lune", "co_lune", 27),
    ("Sciel", "co_sciel", 27),
    ("Monoco", "co_monoco", 28),
    ("Verso", "co_verso", 28),
    ("Esquie", "co_esquie", 34),
]
ROWS = {"down": 0, "up": 1, "side": 2}  # rangee 2 : regarde a gauche (side_faces_left)
COLS = 3  # repos, pas 1, pas 2 (l'attaque n'est pas utilisee)


def cells(img):
    a = np.array(img.convert("RGBA"))
    c = a.shape[1] / 4
    for r in range(4):
        for col in range(4):
            keep_body(a[int(r * c):int((r + 1) * c), int(col * c):int((col + 1) * c)])
    return a, c


def keep_body(cell):
    """Efface les morceaux detaches (bouts de la case voisine) : garde le plus grand ensemble de pixels
    opaques et ceux d'au moins un cinquieme de sa taille (arme tenue a part)."""
    s = 4
    m = cell[::s, ::s, 3] > 128
    lab = np.zeros(m.shape, int)
    sizes = [0]
    for y0, x0 in zip(*np.where(m)):
        if lab[y0, x0]:
            continue
        n = len(sizes)
        lab[y0, x0] = n
        todo, count = [(y0, x0)], 0
        while todo:
            y, x = todo.pop()
            count += 1
            for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                v, u = y + dy, x + dx
                if 0 <= v < m.shape[0] and 0 <= u < m.shape[1] and m[v, u] and not lab[v, u]:
                    lab[v, u] = n
                    todo.append((v, u))
        sizes.append(count)
    if len(sizes) <= 2:
        return
    big = max(sizes)
    drop = [k for k, n in enumerate(sizes) if k and n * 5 < big]
    full = np.kron(np.isin(lab, drop), np.ones((s, s), bool))[:cell.shape[0], :cell.shape[1]]
    cell[full, 3] = 0


def union_box(a, c, row):
    """Cadre commun (x0, y0, x1, y1) des images repos / pas d'une rangee, en coordonnees de cellule."""
    box = None
    for col in range(COLS):
        cell = a[int(row * c):int((row + 1) * c), int(col * c):int((col + 1) * c)]
        ys, xs = np.where(cell[:, :, 3] > 128)
        b = (xs.min(), ys.min(), xs.max() + 1, ys.max() + 1)
        box = b if box is None else (min(box[0], b[0]), min(box[1], b[1]), max(box[2], b[2]), max(box[3], b[3]))
    return box


def reduce(block_img, f):
    """Reduction par la couleur majoritaire de chaque bloc (f : pixels d'origine par pixel du jeu)."""
    h, w = block_img.shape[:2]
    ow, oh = max(1, round(w / f)), max(1, round(h / f))
    out = np.zeros((oh, ow, 4), np.uint8)
    for y in range(oh):
        y0, y1 = int(y * h / oh), max(int(y * h / oh) + 1, int((y + 1) * h / oh))
        for x in range(ow):
            x0, x1 = int(x * w / ow), max(int(x * w / ow) + 1, int((x + 1) * w / ow))
            blk = block_img[y0:y1, x0:x1].reshape(-1, 4)
            solid = blk[blk[:, 3] > 128]
            if len(solid) * 2 < len(blk):
                continue
            # couleurs proches regroupees (bruit de compression), puis la plus frequente
            q = Counter(tuple((p[:3] // 8).tolist()) for p in solid).most_common(1)[0][0]
            pick = solid[np.all(solid[:, :3] // 8 == q, axis=1)]
            # reflet clair (blanc des yeux) present sur un quart du bloc : garde, sinon le contour sombre
            # l'emportait et les yeux devenaient des points noirs
            bright = solid[solid[:, :3].min(axis=1) > 190]
            if len(bright) * 4 >= len(solid) and pick[:, :3].max() < 120:
                pick = bright
            out[y, x, :3] = np.median(pick[:, :3], axis=0).astype(np.uint8)
            out[y, x, 3] = 255
    return out


def body_center(img):
    """Abscisse du corps : mediane des colonnes des pixels opaques (un baton ou une lanterne tenus a
    cote ne la deplacent presque pas)."""
    xs = np.where(img[:, :, 3] > 0)[1]
    return float(np.median(xs)) + 0.5


def centered(imgs):
    """Images d'une direction rognees a leurs pixels (le cadre de la planche compte des poussieres que la
    reduction efface : sans cela le personnage flottait au-dessus du sol), puis memes colonnes vides
    ajoutees a gauche ou a droite pour que le corps (de l'image de repos) tombe au milieu du cadre."""
    solid = np.any([i[:, :, 3] > 0 for i in imgs], axis=0)
    ys, xs = np.where(solid)
    imgs = [i[ys.min():ys.max() + 1, xs.min():xs.max() + 1] for i in imgs]
    w = imgs[0].shape[1]
    shift = round(2 * body_center(imgs[0]) - w)
    # corps a droite du milieu (shift > 0) : colonnes ajoutees a droite, et inversement
    left, right = (0, shift) if shift > 0 else (-shift, 0)
    return [np.pad(i, ((0, 0), (left, right), (0, 0))) for i in imgs]


def lifted(img):
    """La meme pose levee d'un pixel (ligne vide en bas : les sprites sont alignes par le bas)."""
    return np.pad(img, ((0, 1), (0, 0), (0, 0)))


def head_x(img):
    """Abscisse de la tete (moyenne des 6 premieres lignes opaques)."""
    ys, xs = np.where(img[:, :, 3] > 0)
    return xs[ys < ys.min() + 6].mean()


def registered(imgs):
    """Images calees sur la tete de l'image de repos : sur les planches, le personnage n'est pas dessine
    au meme endroit d'une case a l'autre (jusqu'a 3 pixels), il sautait de gauche a droite en marchant."""
    m = 4
    imgs = [np.pad(i, ((0, 0), (m, m), (0, 0))) for i in imgs]
    ref = head_x(imgs[0])
    return [np.roll(i, round(ref - head_x(i)), axis=1) for i in imgs]


def mixed(idle, step, cut=0.55):
    """Pose intermediaire : haut du corps au repos, jambes du pas (bras revenus, pas encore fini)."""
    out = idle.copy()
    y = int(idle.shape[0] * cut)
    out[y:] = step[y:]
    return out


def frames_of(sheet, target_h):
    a, c = cells(Image.open(sheet))
    # echelle commune a tout le personnage : hauteur de l'image de repos de face
    d = union_box(a, c, ROWS["down"])
    f = (d[3] - d[1]) / target_h
    out = {}
    for name, row in ROWS.items():
        x0, y0, x1, y1 = union_box(a, c, row)
        imgs = []
        for col in range(COLS):
            cell = a[int(row * c):int((row + 1) * c), int(col * c):int((col + 1) * c)]
            imgs.append(reduce(cell[y0:y1, x0:x1], f))
        imgs = registered(imgs)
        # repos, pas 1, pas 2, puis les deux poses intermediaires
        out[name] = centered(imgs + [mixed(imgs[0], imgs[1]), mixed(imgs[0], imgs[2])])
    return out


# Contour des sprites d'A Link to the Past (et des sprites Randomizer) : gris tres sombre 40,40,40.
OUTLINE = 40
DARK = 80


def soften_darks(a):
    """Noirs des planches (contour presque noir) remontes au niveau du contour d'ALttP : les couleurs
    sombres (canaux < DARK) sont ramenees dans [OUTLINE, DARK], ordre et teinte gardes ; le reste ne
    change pas. Sinon ces personnages ressortent bien plus que les autres."""
    rgb = a[..., :3].astype(np.float32)
    dark = (rgb.max(axis=2) < DARK) & (a[..., 3] > 0)
    rgb[dark] = OUTLINE + rgb[dark] * (DARK - OUTLINE) / DARK
    out = a.copy()
    out[..., :3] = np.round(rgb).astype(np.uint8)
    return out


def main(src):
    OUT_PNG.mkdir(parents=True, exist_ok=True)
    lines = ["// Personnages de Clair Obscur : genere par research/tools/gen_clair_obscur.py (ne pas modifier a la main).", "(", "    sheets: ["]
    for sheet, cid, h in CHARS:
        fr = frames_of(Path(src) / f"{sheet}.png", h)
        # une rangee : repos, pas 1, pas 2, intermediaires 1 et 2 de chaque direction, puis repos et
        # intermediaires leves (5, 6, 7), 1 pixel d'ecart
        flat = [(d, k, img) for d in ROWS for k, img in enumerate(fr[d] + [lifted(fr[d][i]) for i in (0, 3, 4)])]
        width = sum(img.shape[1] + 1 for _, _, img in flat)
        height = max(img.shape[0] for _, _, img in flat)
        canvas = np.zeros((height, width, 4), np.uint8)
        rects = {}
        x = 0
        for d, k, img in flat:
            ih, iw = img.shape[:2]
            canvas[height - ih:height, x:x + iw] = img
            rects[(d, k)] = (x, height - ih, iw, ih)
            x += iw + 1
        Image.fromarray(soften_darks(canvas)).save(OUT_PNG / f"{cid}.png")
        r = lambda d, k: "({}, {}, {}, {})".format(*rects[(d, k)])
        lines += [f"        // {sheet}", "        (", f'            source: "clair_obscur/{cid}.png",', "            sprites: {", f'                "{cid}": {{']
        for d in ROWS:
            lines.append(f'                    "idle_{d}": (frames: [{r(d, 0)}], pivot: (0, -1), align: Bottom),')
            # pas 1, intermediaire 1 leve, repos leve, repos, pas 2, intermediaire 2 leve, repos leve, repos
            walk = ", ".join(r(d, k) for k in (1, 6, 5, 0, 2, 7, 5, 0))
            lines.append(f'                    "walk_{d}": (frames: [{walk}], fps: 16, pivot: (0, -1), align: Bottom),')
        lines += ["                },", "            },", "        ),"]
        print(cid, "hauteur", height, "largeur de face", fr["down"][0].shape[1])
    lines += ["    ],", ")", ""]
    OUT_RON.write_text("\n".join(lines), encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main(sys.argv[1])
