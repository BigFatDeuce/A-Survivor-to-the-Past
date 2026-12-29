"""Sprites de The Minish Cap (stages du « DLC »), decoupes, remontes et ranges dans une seule planche.

    python research/tools/gen_minish.py [controle.png]

Lit assets/source/Minish Cap - *.png (planches de The Spriters Resource, voir CREDITS.md), ecrit
assets/source/Derived - Minish Cap.png et data/sprites/v160_minish.ron ; ensuite : cargo run -q -p forge.
Chaque planche a ses vraies couleurs de fond (BG), verifiees une a une : en retirer une autre ferait des trous.
L'ombre au sol des planches est retiree : le jeu dessine la sienne."""
import sys
from collections import OrderedDict
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets/source"
W_, G_, D_ = "ffffff", "40b088", "108058"
BG = {"Octorok": ["ff00ff"], "Chuchu": ["000000"], "Spear Moblin": ["c0c0c0"], "Spiked Beetle": [W_], "Peahat": [W_, G_], "Acrobandits": ["f3f3f3"],
      "Crow": [W_, G_, D_], "Royal Guards": [W_], "Ghini": [W_, "008000"], "Eyegore Statue": [], "Lakitu": [D_, G_], "Keaton": ["0080ff"],
      "Witch's Hut": ["00c0c0"], "Big Blue Chuchu": [W_, G_], "South Hyrule Field": [], "Lon Lon Ranch": [], "Miscellaneous Objects": [W_], "Bob-omb": [W_], "Beetle": [W_, G_],
      "Puffstool": [W_, G_], "Sluggula": [W_, "0080ff"], "Pesto": [W_, G_], "Deku Scrub": [W_], "Big Octorok": [], "Minish Village": [], "Minish Forest Path": [],
      "Tektike": ["ff00ff"], "Rollobite": [W_, G_], "Keese": [W_, G_], "Wisp": [W_, G_, D_], "Spark": [W_, G_, D_], "Gleerok": ["2f9110"], "Melari's Mine": [],
      "Leever": [W_, G_], "Like Like": [W_, G_], "Rupee Like": [W_, G_], "Moldorms": [W_], "Moldworm": [W_, G_], "Stalfos": [W_, G_], "Floormaster": [W_, "a349a4"],
      "Mazaal": ["33a579"], "Castor Wilds": [], "Royal Valley": ["a7a7ff"], "Royal Valley NPCs": [], "Vaati Sorcerer": ["008000", G_], "Darknut": ["b8b8d8", G_],
      "Wind Shrine": [], "Home of the Wind Tribe": [], "Cloud Piranha": [W_], "Gyorg Pair": [W_, D_], "Hyrule Castle": [], "Vaati Reborn": ["002851", "00172f"],
      "Royal Crypt": [], "Vaati Transfigured": [W_], "Vaati's Wrath": ["1895f0", "0d6aab"], "Title Screen": ["70d8f8"]}
FLOOD = {"Chuchu"}  # fond noir : seulement celui relie au bord (les contours noirs restent)
SHADOW = {(0x40, 0x88, 0x70), (0x48, 0x80, 0x70), (0x30, 0x20, 0x38), (0x18, 0x78, 0x18), (0x18, 0x68, 0x18)}  # ombres peintes
TIGHT = {"Spiked Beetle", "Spear Moblin", "Bob-omb", "Puffstool", "Pesto", "Deku Scrub", "Leever", "Like Like", "Rupee Like", "Floormaster", "Mazaal", "Darknut", "Vaati Reborn", "Vaati Transfigured", "Vaati's Wrath",
         "Gyorg Pair", "Cloud Piranha"}  # voisins a un pixel : pas de regroupement
# herbe de la plaine : base, brins, fleurs (0 base, 1-3 variantes discretes, 4-5 details, 6 rare : stages::ground_index)
GRASS = ((113, 161), (289, 193), (561, 129), (369, 65), (369, 49), (385, 65), (369, 49))
_cache = {}


def sheet(m):
    a = np.array(Image.open(SRC / f"Minish Cap - {m}.png").convert("RGBA"))
    k = (a[..., 0].astype(int) << 16) | (a[..., 1].astype(int) << 8) | a[..., 2]
    bg = np.isin(k, [int(c, 16) for c in BG[m]]) | (a[..., 3] == 0)
    if m in FLOOD:
        o = np.zeros_like(bg)
        o[0], o[-1], o[:, 0], o[:, -1] = bg[0], bg[-1], bg[:, 0], bg[:, -1]
        while True:
            q = o.copy()
            q[1:] |= o[:-1]; q[:-1] |= o[1:]; q[:, 1:] |= o[:, :-1]; q[:, :-1] |= o[:, 1:]
            q &= bg
            if (q == o).all():
                break
            o = q
        bg = o
    a[bg] = 0
    return a


def cut(m):
    """Morceaux separes de la planche, dans l'ordre de lecture (haut du morceau)."""
    if m not in _cache:
        a = sheet(m)
        gap = 0 if m in TIGHT else 1
        mask = a[..., 3] > 0
        todo, out = mask.copy(), []
        h, w = mask.shape
        near = [(y, x) for y in range(-gap - 1, gap + 2) for x in range(-gap - 1, gap + 2)]
        for y0, x0 in zip(*np.nonzero(mask)):
            if not todo[y0, x0]:
                continue
            todo[y0, x0] = False
            st, y1, y2, x1, x2 = [(y0, x0)], y0, y0, x0, x0
            while st:
                y, x = st.pop()
                y1, y2, x1, x2 = min(y1, y), max(y2, y), min(x1, x), max(x2, x)
                for dy, dx in near:
                    v, u = y + dy, x + dx
                    if 0 <= v < h and 0 <= u < w and todo[v, u]:
                        todo[v, u] = False
                        st.append((v, u))
            s = a[y1:y2 + 1, x1:x2 + 1]
            if (s[..., 3] > 0).sum() >= 30:
                out.append(Image.fromarray(s))
                out[-1].info["at"] = (x1, y1)
        _cache[m] = out
    return _cache[m]


def body(im, foot=None):
    """Image sans son ombre, et le point des pieds : sous le milieu de l'ombre (sinon le milieu de l'image)."""
    a = np.array(im)
    sh = np.zeros(a.shape[:2], bool)
    for c in SHADOW:
        sh |= (a[..., :3] == c).all(-1) & (a[..., 3] > 0)
    cx = None
    if sh.sum() >= 12:
        xs = np.nonzero(sh.any(0))[0]
        cx = (xs[0] + xs[-1] + 1) / 2
    a[sh] = 0
    ys, xs = np.nonzero(a[..., 3])
    x0, x1, y0, y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
    cx = (x0 + x1) / 2 if cx is None else cx
    return Image.fromarray(a[y0:y1, x0:x1]), foot if foot is not None else int(round(cx - x0))


def alone(im):
    """Le plus gros morceau d'un seul tenant : les eclats et miettes de la planche s'en vont."""
    a = np.array(im)
    left, best = a[..., 3] > 0, None
    while left.any():
        o = np.zeros_like(left)
        o[tuple(np.argwhere(left)[0])] = True
        while True:
            q = o.copy()
            q[1:] |= o[:-1]; q[:-1] |= o[1:]; q[:, 1:] |= o[:, :-1]; q[:, :-1] |= o[:, 1:]
            q &= left
            if (q == o).all():
                break
            o = q
        left &= ~o
        best = o if best is None or o.sum() > best.sum() else best
    a[~best] = 0
    return Image.fromarray(a)


def prop(img, box, grass):
    """Element du decor pris dans une carte : l'herbe reliee au bord du cadre s'en va."""
    a = np.array(img.crop(box))
    g = (a[..., None, :3] == np.array(sorted(grass))).all(-1).any(-1)
    o = np.zeros_like(g)
    o[0], o[-1], o[:, 0], o[:, -1] = g[0], g[-1], g[:, 0], g[:, -1]
    while True:
        q = o.copy()
        q[1:] |= o[:-1]; q[:-1] |= o[1:]; q[:, 1:] |= o[:, :-1]; q[:, :-1] |= o[:, 1:]
        q &= g
        if (q == o).all():
            break
        o = q
    a[o] = 0
    im = alone(Image.fromarray(a))
    im = im.crop(im.getbbox())
    return [(im, im.width // 2, 0)]


def colors(img, box):
    return {tuple(int(v) for v in c) for c in np.array(img.crop(box))[..., :3].reshape(-1, 3)}


def frame(m, i, dy=0, flip=False):
    im, fx = body(alone(cut(m)[i]) if m == "Eyegore Statue" else cut(m)[i])
    if flip:
        im, fx = im.transpose(Image.FLIP_LEFT_RIGHT), im.width - fx
    return im, fx, dy


def grounded(m, i, dip=0):
    """Le sol au milieu de l'ombre peinte : une lance plus basse que les pieds ne souleve plus le monstre. L'ombre entiere (26 x 8,
    celle de l'image 55) est reposee la ou elle couvre le mieux celle de la planche, en partie cachee par le monstre."""
    a = sheet(m)
    sh = np.zeros(a.shape[:2], bool)
    for c in SHADOW:
        sh |= (a[..., :3] == c).all(-1) & (a[..., 3] > 0)
    empty = a[..., 3] == 0

    def near(k):
        im = cut(m)[k]
        x, y = im.info["at"]
        return x, y, im.width, im.height
    if "shadow" not in _cache:
        x, y, w, h = near(55)
        ys, xs = np.nonzero(sh[y + h - 9:y + h + 6, x + w - 32:x + w + 4])
        o = np.zeros((ys.max() - ys.min() + 1, xs.max() - xs.min() + 1), bool)
        for r in range(o.shape[0]):
            q = xs[ys == ys.min() + r]
            o[r, q.min() - xs.min():q.max() - xs.min() + 1] = True
        _cache["shadow"] = o
    e = _cache["shadow"]
    x, y, w, h = near(i)
    best = max(((int((sh[v:v + e.shape[0], u:u + e.shape[1]] & e).sum()) - 2 * int((empty[v:v + e.shape[0], u:u + e.shape[1]] & e).sum()), u, v)
                for v in range(y + h - 22, y + h + 4) for u in range(x - 14, x + w - 8)))
    cx, cy = best[1] + e.shape[1] / 2, best[2] + e.shape[0] / 2
    b = np.array(cut(m)[i])
    for c in SHADOW:
        b[(b[..., :3] == c).all(-1)] = 0
    ys, xs = np.nonzero(b[..., 3])
    im = Image.fromarray(b[ys.min():ys.max() + 1, xs.min():xs.max() + 1])
    # les pieds touchent le milieu de l'ombre du jeu, `dip` points sous celle de la planche
    return im, int(round(cx - x - xs.min())), int(round(cy - dip - (y + ys.max() + 1)))


def seat(big, small, rows=99):
    """Ou poser `small` sur `big` pour que le plus de points se ressemblent (`rows` : le haut de `small` seulement)."""
    a, b = np.array(big).astype(int), np.array(small).astype(int)[:rows]
    p = np.pad(a, ((12, 12), (12, 12), (0, 0)))
    h, w = b.shape[:2]
    on = b[..., 3] > 0
    return max((int(((p[y:y + h, x:x + w] == b).all(-1) & on).sum()), x - 12, y - 12) for y in range(p.shape[0] - h) for x in range(p.shape[1] - w))[1:]


def guard(k, stand, step):
    """Garde a la lance `k` ; `stand` : le meme sans lance ; `step` : un pas sans lance, a qui sa lance et sa main sont rendues."""
    c = cut("Royal Guards")
    big, bare, leg = c[k], c[stand], c[step]
    x, y = seat(big, bare)
    im, dx, dy = big, x, y
    if step != stand:
        a, o = np.array(big), np.zeros((big.height + 24, big.width + 24, 4), np.uint8)
        b = np.zeros_like(a)
        Y, X = max(0, -y), max(0, -x)
        part = np.array(bare)[Y:Y + a.shape[0] - max(y, 0), X:X + a.shape[1] - max(x, 0)]
        b[max(y, 0):max(y, 0) + part.shape[0], max(x, 0):max(x, 0) + part.shape[1]] = part
        a[(a == b).all(-1)] = 0
        u, v = seat(bare, leg, 14)
        dx, dy = x + u, y + v
        out = Image.fromarray(o)
        out.alpha_composite(leg, (12 + dx, 12 + dy))
        out.alpha_composite(Image.fromarray(a), (12, 12))
        l, t, *_ = box = out.getbbox()
        im, dx, dy = out.crop(box), dx + 12 - l, dy + 12 - t
    # au milieu du casque, pieds au sol : ni la lance ni un pas ne le decalent
    return im, dx + leg.width // 2, dy + leg.height - im.height


def spear(x, up, up0):
    """Coup de lance d'un garde (`x` : decalage de sa moitie de planche) : il la leve, l'abat, et avance lance basse. La planche ne
    le montre que vers le bas et la gauche ; de dos (`up` avec lance, `up0` sans), la meme lance recule puis part vers l'avant."""
    a = Image.fromarray(sheet("Royal Guards"))

    def one(l, t, r, b, mid, feet):
        im = a.crop((x + l, t, x + r, b))
        l2, t2, r2, b2 = im.getbbox()
        return im.crop((l2, t2, r2, b2)), mid - l - l2, feet - t - b2
    raised = one(54, 49, 79, 87, 70, 86)
    blows = [one(85, 52, 104, 91, 96, 79), one(105, 52, 125, 87, 116, 79), one(127, 52, 147, 87, 138, 79)]
    c = cut("Royal Guards")
    big, bare = c[up], c[up0]
    u, v = seat(big, bare)
    p = np.array(big)
    on = np.array(bare)[..., 3] > 0
    for y, q in np.argwhere(on):
        if 0 <= y + v < p.shape[0] and 0 <= q + u < p.shape[1] and (p[y + v, q + u] == np.array(bare)[y, q]).all():
            p[y + v, q + u] = 0
    back = []
    for d in (3, -6, -9):
        o = Image.new("RGBA", (big.width + 24, big.height + 24))
        o.alpha_composite(bare, (12 + u, 12 + v))
        o.alpha_composite(Image.fromarray(p), (12, 12 + d))
        l, t, r, b = o.getbbox()
        back.append((o.crop((l, t, r, b)), 12 + u + bare.width // 2 - l, 12 + v + bare.height - b))
    return raised, blows, back


def crop(im, box):
    im = im.crop(box)
    return im.crop(im.getbbox())


def without(im, *gone):
    """Sans ces couleurs, meme enfermees dans le dessin (sol vu entre deux branches, ombre au sol)."""
    a = np.array(im)
    a[(a[..., None, :3] == np.array(gone)).all(-1).any(-1)] = 0
    im = Image.fromarray(a)
    return im.crop(im.getbbox())


def outlined(im, edge):
    """Contour noir perdu dans le fond noir de la planche : rendu partout ou il manque (`edge` : bord deja la)."""
    a = np.array(im)
    a = np.pad(a, ((1, 1), (1, 1), (0, 0)))
    full = a[..., 3] > 0
    inner = full & (a[..., :3] != np.array(edge)).any(-1)
    o = np.zeros_like(full)
    o[1:] |= inner[:-1]; o[:-1] |= inner[1:]; o[:, 1:] |= inner[:, :-1]; o[:, :-1] |= inner[:, 1:]
    a[o & ~full] = (0, 0, 0, 255)
    im = Image.fromarray(a)
    return im.crop(im.getbbox())


def stack(*parts):
    """Pieces (image, x du milieu, y du haut) collees dans l'ordre."""
    x0 = min(x - im.width // 2 for im, x, _ in parts)
    y0 = min(y for *_, y in parts)
    w = max(x - im.width // 2 + im.width for im, x, _ in parts) - x0
    h = max(y + im.height for im, _, y in parts) - y0
    o = Image.new("RGBA", (w, h))
    for im, x, y in parts:
        o.alpha_composite(im, (x - im.width // 2 - x0, y - y0))
    return o, -x0, 0


# ---- Bois Minish : le village vu a la taille d'un Minish
# couleurs du chemin (terre, mousse, fentes)
PATH = [0xd0b860, 0xb0c040, 0xc0a058, 0xa0b040, 0xa88030, 0x888840, 0x986828, 0x885828]


def rgb24(a):
    return (a[..., 0].astype(int) << 16) | (a[..., 1].astype(int) << 8) | a[..., 2]


def outside(free):
    """Ce qui est relie au bord du cadre a travers `free` : le reste est le dessin, trous compris."""
    o = np.zeros_like(free)
    o[0], o[-1], o[:, 0], o[:, -1] = free[0], free[-1], free[:, 0], free[:, -1]
    while True:
        q = o.copy()
        q[1:] |= o[:-1]; q[:-1] |= o[1:]; q[:, 1:] |= o[:, :-1]; q[:, :-1] |= o[:, 1:]
        q &= free
        if (q == o).all():
            return o
        o = q


def keep(a, mask):
    a = a.copy()
    a[~mask] = 0
    im = alone(Image.fromarray(a))
    return im.crop(im.getbbox())


def motif(village):
    """Le sol du chemin, sans rien dessus : il se repete tous les 192 points, et chaque bande de 48 decale la suivante de 48.
    La bande large au nord du village montre chaque point plusieurs fois ; le plus vu gagne."""
    k = rgb24(village)
    seen = {}
    for y in range(186, 268):
        for x in range(494, 752):
            if k[y, x] in PATH:
                n, r = divmod(y, 48)
                c = seen.setdefault((r, (x - 48 * n) % 192), {})
                c[k[y, x]] = c.get(k[y, x], 0) + 1
    o = np.zeros((48, 192), int)
    for (r, x), c in seen.items():
        o[r, x] = max(c, key=c.get)
    assert (o > 0).all(), f"{(o == 0).sum()} points du sol jamais vus"
    m = np.vstack([np.roll(o, 48 * n, 1) for n in range(4)])
    im = Image.fromarray(np.dstack([m >> 16, m >> 8 & 255, m & 255]).astype(np.uint8)).convert("RGBA")
    return [im.crop((x, y, x + 16, y + 16)) for y in range(0, 192, 16) for x in range(0, 192, 16)]


def clover(village):
    """Un massif de trefles entier : le bas du long massif, et le haut (libre) du meme, 192 points plus haut."""
    a = village[448:556, 516:634].copy()
    a[:26, :106] = village[256:282, 516:622]
    a[:16, 96:] = (0xd0, 0xb8, 0x60, 255)  # sauf ce qui deborde du massif voisin
    c = a[..., :3].astype(int)
    green = (c[..., 1] > c[..., 0]) & (c[..., 1] > c[..., 2]) & ~np.isin(rgb24(a), PATH)
    return keep(a, ~outside(~green))


def pompon(village, x, y, pink):
    """Fleur de trefle, en boule."""
    a = village[y - 20:y + 20, x - 20:x + 20]
    c = a[..., :3].astype(int)
    on = (c[..., 0] > c[..., 1] + 24) & (c[..., 2] > c[..., 1]) if pink else c.min(-1) > 0x98
    return keep(a, ~outside(~on))


def piece(m, x, y):
    """Le morceau de la planche dont le cadre contient ce point."""
    return min((im for im in cut(m) if im.info["at"][0] <= x < im.info["at"][0] + im.width and im.info["at"][1] <= y < im.info["at"][1] + im.height),
               key=lambda im: im.width * im.height)


def cap(im):
    """Milieu du chapeau (le haut de l'image) : un pied tendu ne decale pas le champignon."""
    xs = np.nonzero(np.array(im)[:14, :, 3].any(0))[0]
    return im, int(round((xs[0] + xs[-1] + 1) / 2)), 0


def scrub(im, hair):
    """Peste Mojo de profil ou de dos : la planche la couvre de feuilles qui volent ; on garde le corps, et la touffe d'une autre image."""
    def split(p):
        a = np.array(body(p)[0])
        c = a[..., :3].astype(int)
        g = (c[..., 1] > c[..., 0] + 30) & (c[..., 1] > c[..., 2] + 30) & (a[..., 3] > 0)
        b, h = a.copy(), a.copy()
        b[g], h[~g] = 0, 0
        ys, _ = np.nonzero(b[..., 3])
        xs = np.nonzero(b[ys.min():ys.min() + 4, :, 3].any(0))[0]
        return b, h, (xs[0] + xs[-1]) // 2, ys.min()
    b, _, x, y = split(im)
    _, h, u, v = split(hair)
    o = Image.new("RGBA", (b.shape[1] + 24, b.shape[0] + 24))
    o.alpha_composite(Image.fromarray(b), (12, 12))
    o.alpha_composite(Image.fromarray(h), (12 + x - u, 13 + y - v))
    box = alone(o).getbbox()
    o = alone(o).crop(box)
    return o, 12 + x - box[0], 0


def octo(k, nose, turn):
    """Gros Octorok vu de dessus : pattes, corps, groin, queue et sa fleur. `k` : pas ; `nose` : longueur du groin ;
    `turn` : quarts de tour (0 vers le bas, 1 vers la droite, 2 vers le haut), comme sur la GBA."""
    m = "Big Octorok"
    head, leg, snout = piece(m, 32, 30), piece(m, 93, 47), piece(m, 145, 40)
    ball, flower = piece(m, 179, 40), piece(m, 230, 50)
    o = Image.new("RGBA", (120, 120))
    x, y = 28, 24
    s = (0, 2, 0, -2)[k]
    for up in (0, 1):
        for left in (0, 1):
            p = leg
            if up:
                p = p.transpose(Image.FLIP_TOP_BOTTOM)
            if left:
                p = p.transpose(Image.FLIP_LEFT_RIGHT)
            d = s if up == left else -s
            o.alpha_composite(p, (x + (-6 - d if left else 32 + d), y + (4 if up else 31) + (d if up else -d) // 2))
    o.alpha_composite(snout.crop((0, snout.height - nose, snout.width, snout.height)), (x + 32 - snout.width // 2, y + 60))
    o.alpha_composite(head, (x, y))
    w = (0, 1, 0, -1)[k]
    for n in range(4):
        o.alpha_composite(ball, (x + 25 + w * (3 - n) // 2, y - 8 + 4 * n))
    o.alpha_composite(flower, (x + 32 - flower.width // 2 + w, y + 6))
    c = 24 + 32
    # le milieu du corps ne bouge pas quand il tourne : 34 points au-dessus du sol
    o = {0: o, 1: o.transpose(Image.ROTATE_90), 2: o.transpose(Image.ROTATE_180)}[turn]
    cx, cy = {0: (60, c), 1: (c, 60), 2: (60, 120 - c)}[turn]
    l, t, r, b = o.getbbox()
    return o.crop((l, t, r, b)), cx - l, 34 - (b - cy)


# ---- Mine de Melari
# le sol du couloir de gauche (terre, creux, fond des creux) ; ailleurs dans la mine il est plus clair ou plus sombre
DIRT = (0xc07028, 0xb05820, 0x904010)


def dirt(mine):
    """Le sol : la carte pose ses deux dessins (grand rond, cailloux) au hasard ; ici aussi, dans un carre qui se repete."""
    k = rgb24(mine)
    tones = {0xc06830: 1, 0xa85818: 2}

    def stamp(x0, y0, x1, y1, drop=()):
        s = np.vectorize(lambda c: tones.get(c, 0))(k[y0:y1, x0:x1])
        for a, b, c, d in drop:
            s[b - y0:d - y0, a - x0:c - x0] = 0
        return s
    ring = stamp(256, 465, 306, 516, [(256, 503, 260, 512)])
    pebbles = stamp(351, 474, 386, 499)
    o = np.zeros((192, 192), int)
    for s, at in ((ring, ((4, 2), (92, 26), (40, 66), (142, 84), (0, 126), (88, 136))), (pebbles, ((56, 14), (152, 36), (2, 84), (100, 96), (52, 146), (148, 150)))):
        for x, y in at:
            for v, u in np.argwhere(s > 0):
                o[(y + v) % 192, (x + u) % 192] = s[v, u]
    m = np.array(DIRT)[o]
    im = Image.fromarray(np.dstack([m >> 16, m >> 8 & 255, m & 255]).astype(np.uint8)).convert("RGBA")
    return [im.crop((x, y, x + 16, y + 16)) for y in range(0, 192, 16) for x in range(0, 192, 16)]


def mined(mine, box, holes=(), pale=False):
    """Objet pose dans la mine : le sol relie au bord (ou aux points `holes`) s'en va, son ombre peinte reste, au ton du sol du stage."""
    x0, y0, x1, y1 = box
    a = mine[y0:y1, x0:x1].copy()
    k = rgb24(a)
    floor = np.isin(k, [0xc07028, 0xb05820] if pale else [0xb05820])
    o = outside(floor)
    for x, y in holes:
        q = np.zeros_like(o)
        q[y - y0, x - x0] = True
        while True:
            n = q.copy()
            n[1:] |= q[:-1]; n[:-1] |= q[1:]; n[:, 1:] |= q[:, :-1]; n[:, :-1] |= q[:, 1:]
            n &= floor
            if (n == q).all():
                break
            q = n
        o |= q
    a[k == 0x803010, :3] = (0x90, 0x40, 0x10)
    return keep(a, ~o)


def gleerok(k, side, bite):
    """Gleerok : la carapace, et le cou qui en sort anneau par anneau. `side` : ou va la tete ; `bite` : gueule ouverte, cou tendu."""
    m = "Gleerok"
    shell, ring = piece(m, 46, 450), piece(m, 463, 300)
    head = {"down": (54, 178), "side": (128, 176), "up": (320, 262)}[side]
    if bite:
        head = {"down": (87, 145), "side": (92, 220), "up": (320, 262)}[side]
    head = piece(m, *head)
    o = Image.new("RGBA", (200, 200))
    bx, by = 76, 70
    hx, hy = bx + 24, by + 46
    sway = (0, 1, 0, -1)[k % 4]
    step = 10 if bite else 8

    def put(im, x, y):
        o.alpha_composite(im, (int(x - im.width // 2), int(y - im.height // 2)))
    if side == "up":
        for n in range(4):
            put(ring, hx + sway * n // 2, by + 14 - n * step)
        put(head, hx + sway * 2, by + 14 - 3 * step - 14)
        o.alpha_composite(shell, (bx, by))
    else:
        o.alpha_composite(shell, (bx, by))
        turn = ring.transpose(Image.ROTATE_90) if side == "side" else ring
        for n in range(3):
            put(turn, hx + (2 + n * step if side == "side" else sway * n // 2), hy + (n * 3 + sway * n // 2 if side == "side" else n * step))
        if side == "side":
            put(head, hx + 3 * step + 9, hy + 6 + sway)
        else:
            put(head, hx + sway * 2, hy + 3 * step + 8)
    l, t, r, b = o.getbbox()
    return o.crop((l, t, r, b)), hx - l, by + shell.height - b


# ---- Marais de Castor
def blots(k, base):
    """Ce que la carte a seme sur une seule couleur `base` (entier dans le cadre), sans doublon, du plus grand au plus petit."""
    todo, found = k != base, []
    while todo.any():
        o = np.zeros_like(todo)
        o[tuple(np.argwhere(todo)[0])] = True
        while True:
            q = np.pad(o, 1)
            q = (q[1:-1, 1:-1] | q[:-2, 1:-1] | q[2:, 1:-1] | q[1:-1, :-2] | q[1:-1, 2:] | q[:-2, :-2] | q[2:, 2:] | q[:-2, 2:] | q[2:, :-2]) & todo
            if (q == o).all():
                break
            o = q
        todo &= ~o
        ys, xs = np.nonzero(o)
        y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
        if y0 and x0 and y1 < k.shape[0] and x1 < k.shape[1]:
            found.append(np.where(o, k, 0)[y0:y1, x0:x1])
    seen, pics = set(), []
    for s in sorted(found, key=lambda s: -(s > 0).sum()):
        if s.tobytes() not in seen:
            seen.add(s.tobytes())
            pics.append(s)
    return pics


def strew(o, pics, seed, free=None):
    """Pose les dessins (dessin, place autour) dans le carre `o`, qui se repete ; `free` : ou c'est permis."""
    rng, busy = np.random.default_rng(seed), np.zeros((192, 192), bool) if free is None else ~free
    for s, room in pics:
        h, w = s.shape
        for _ in range(400):
            y, x = rng.integers(192, size=2)
            Y, X = np.ix_(np.arange(y - room, y + h + room) % 192, np.arange(x - room, x + w + room) % 192)
            if not busy[Y, X].any():
                Y, X = np.ix_(np.arange(y, y + h) % 192, np.arange(x, x + w) % 192)
                o[Y, X] = np.where(s > 0, s, o[Y, X])
                busy[Y, X] = True
                break
    return o


def squares(o):
    """Le carre de 192 points, en 144 tuiles."""
    im = Image.fromarray(np.dstack([o >> 16, o >> 8 & 255, o & 255]).astype(np.uint8)).convert("RGBA")
    return [im.crop((x, y, x + 16, y + 16)) for y in range(0, 192, 16) for x in range(0, 192, 16)]


def only(s, *tones):
    return set(np.unique(s)) <= {0, *tones}


def marsh(wild):
    """Le sol : la carte seme ses flaques et ses touffes sur une seule couleur ; ici aussi, dans un carre qui se repete."""
    base = 0xa0b018
    pics = [s for s in blots(rgb24(wild)[340:620, 16:160], base) if only(s, 0x40b8b0, 0x48c8e0, 0x68e0f0, 0x68b070, 0x88a830)]
    water = [s for s in pics if 0x40b8b0 in s]
    mud = [s for s in pics if 0x40b8b0 not in s and 0x68b070 in s]
    tufts = [s for s in pics if (s > 0).sum() >= 8 and only(s, 0x88a830)]
    return squares(strew(np.full((192, 192), base), [(s, 5) for s in water[:9]] + [(s, 4) for s in mud[:4]] + [(tufts[i % len(tufts)], 3) for i in range(26)], 4))


# ---- Vallee des Rois, Ruines du Vent, Chateau des Tenebres
def valley(val):
    """Le sol violet et ses touffes, rouges ou mauves."""
    base = 0x8048a0
    pics = [s for s in blots(rgb24(val)[846:1000, 346:466], base) if 5 <= (s > 0).sum() <= 60]
    red, blue = [s for s in pics if 0x803058 in s or 0x702848 in s], [s for s in pics if 0x803058 not in s and 0x702848 not in s]
    return squares(strew(np.full((192, 192), base), [(red[i % len(red)], 6) for i in range(14)] + [(blue[i % len(blue)], 4) for i in range(26)], 5))


def shrine(im):
    """Herbe et terre battue aux bords herisses, avec ce qui reste du pave ; les tons, les paves et les creux sont ceux de la carte."""
    k = rgb24(im)
    grass, sand, brick = 0xa8c028, 0xe0c078, 0xe0a878
    rng, o = np.random.default_rng(11), np.full((192, 192), grass)
    # des plaques sans forme : trois ondes qui se referment sur le carre
    yy, xx = np.mgrid[:192, :192] * (2 * np.pi / 192)
    wave = np.sin(xx + yy + .4) + np.sin(2 * xx - yy + 2.1) + .8 * np.sin(xx - 2 * yy + .7) + .5 * np.sin(3 * xx + 2 * yy)
    flat = wave > .75
    dry = flat.copy()
    # leurs bords : des pointes couchees sur les cotes, dressees en haut et en bas
    for axis in (0, 1):
        for back in (1, -1):
            spikes = []
            while len(spikes) < 192:
                step, long = int(rng.integers(3, 7)), int(rng.integers(3, 9))
                spikes += [long * (i + 1) // step for i in range(step)]
            for n, far in enumerate(spikes[:192]):
                line = flat[n] if axis == 0 else flat[:, n]
                out = line.copy()
                for d in range(1, far + 1):
                    out |= np.roll(line, back * d)
                if axis == 0:
                    dry[n] |= out
                else:
                    dry[:, n] |= out
    o[dry] = sand
    inner = dry.copy()
    for d, x in ((1, 0), (-1, 0), (1, 1), (-1, 1)):
        inner &= np.roll(dry, d, x)
    o[dry & ~inner] = brick
    deep = dry.copy()
    for _ in range(3):
        for d, x in ((1, 0), (-1, 0), (1, 1), (-1, 1)):
            deep &= np.roll(deep, d, x)
    # le pave : deux morceaux de la carte, la ou la terre est assez large
    for n in range(9):
        x0, y0, x1, y1 = ((95, 96, 124, 129), (125, 144, 176, 194))[n % 2]
        cy, cx = np.argwhere(deep)[int(rng.integers(deep.sum()))]
        s = np.where(k[y0:y1, x0:x1] == brick, brick, 0)
        for v, u in np.argwhere(s > 0):
            y, x = (cy - s.shape[0] // 2 + v) % 192, (cx - s.shape[1] // 2 + u) % 192
            if deep[y, x]:
                o[y, x] = brick
    pics = [s for b in ((206, 262, 286, 318), (77, 60, 110, 130), (36, 244, 120, 320)) for s in blots(np.where(np.isin(k[b[1]:b[3], b[0]:b[2]], [0xa8c028, 0x98a820, 0x889818, 0x789018]),
            k[b[1]:b[3], b[0]:b[2]], grass), grass) if 6 <= (s > 0).sum() <= 120]
    assert pics
    return squares(strew(o, [(pics[i % len(pics)], 4) for i in range(16)], 6, ~dry))


def castle(hall):
    """Le dallage bleu du chateau : ses losanges sombres, semes comme dans la grande salle."""
    base = 0x6888b0
    k = rgb24(hall)[1229:1362, 95:405]
    pics = [s for s in blots(np.where(np.isin(k, [0x607098, 0x486888]), k, base), base) if (s > 0).sum() >= 60 and s.shape[1] < 60]
    assert len(pics) >= 3, len(pics)
    # le meme dallage, dans la penombre
    dim = {0x6888b0: 0x4c5c88, 0x607098: 0x444a78, 0x486888: 0x38486c}
    o = strew(np.full((192, 192), base), [(pics[i % len(pics)], 7) for i in range(12)], 8)
    return squares(np.vectorize(dim.get)(o))


def skull(im):
    """Tete du Moldworm : le milieu et le bas de sa boule rouge (14 points), sans compter la gueule."""
    c = rgb24(np.array(im))
    ys, xs = np.nonzero(np.isin(c, [0xf87050, 0xd04830, 0xa02000]))
    return im, int(round((xs.min() + xs.max() + 1) / 2)), int(ys.min()) + 14 - im.height


def moldorm(d, k):
    """Moldorm : tete, deux anneaux et la pince, a la queue leu leu ; `k` : ondulation."""
    m, (dx, dy) = "Moldorms", {"side": (1, 0), "down": (0, -1), "up": (0, 1)}[d]
    # la planche range chaque morceau en cercle : on prend celui du bon cote (tete vers l'avant, pince vers l'arriere)
    parts = [piece(m, *{"side": (12, 44), "down": (45, 70), "up": (45, 12)}[d]), piece(m, 117, 21), piece(m, 170, 25),
             piece(m, *{"side": (236, 44), "down": (218, 26), "up": (218, 61)}[d])]
    o = Image.new("RGBA", (90, 90))
    for n in (3, 2, 1, 0):
        im, far = parts[n], (0, 10, 18, 24)[n]
        s = 0 if n == 0 else round(2 * np.sin(k * np.pi / 2 + n * 1.2))
        x, y = 45 + dx * far + (s if dx == 0 else 0), 45 + dy * far + (s if dy == 0 else 0)
        if n == 0:  # les antennes et l'oeil depassent de la boule, vers l'avant
            x, y = x + {"side": -3, "down": 0, "up": 0}[d], y + {"side": 0, "down": 3, "up": -3}[d]
        o.alpha_composite(im, (x - im.width // 2, y - im.height // 2))
    l, t, r, b = o.getbbox()
    return o.crop((l, t, r, b)), 45 - l, 45 + 8 - b


def lure(im, gem):
    """Rubis-Like : un rubis pend au bout de son crochet."""
    a = np.array(im)[:12, :, 3] > 0
    x = int(np.nonzero(a.any(0))[0][0])
    y = int(np.nonzero(a[:, x])[0][-1]) + 1
    pad = max(0, gem.width // 2 - x)
    o = Image.new("RGBA", (im.width + pad, im.height))
    o.alpha_composite(gem, (x + pad - gem.width // 2, y))
    o.alpha_composite(im, (pad, 0))
    return o, pad + im.width // 2, 0


def frame_of(im):
    im, fx = body(im)
    return im, fx, 0


def build():
    S = OrderedDict()

    def anim(s, a, frames, fps, mode="Loop"):
        S.setdefault(s, OrderedDict())[a] = (frames, fps, mode)

    f = lambda m, ids, **k: [frame(m, i, **k) for i in ids]
    # Octorok : marche, puis bouche fermee et tir
    o = "Octorok"
    for d, w, s in (("down", [7, 8], [5, 9]), ("side", [14, 15], [13, 16]), ("up", [32, 34], [35, 33])):
        anim("mc_octorok", f"walk_{d}", f(o, w), 6)
        anim("mc_octorok", f"shoot_{d}", f(o, s), 4)
    c = "Chuchu"
    anim("mc_chuchu", "idle", f(c, [5, 7, 9, 11, 13, 15]), 9)
    anim("mc_chuchu", "jump", f(c, [31, 33, 34, 35]), 9)
    anim("mc_chuchu_red", "idle", f(c, [64, 66, 68, 70, 72, 74]), 9)
    anim("mc_chuchu_red", "jump", f(c, [90, 92, 93, 94]), 9)
    m = "Spear Moblin"
    for n, k in (("mc_moblin", 0), ("mc_moblin_blue", 1)):
        s = lambda ids, *dip: [grounded(m, i, *dip) for i in ids]
        # un pas sur deux ; de cote, la planche a perdu les jambes de la marche : celles de la charge, plus lentes
        side = [[51, 53, 52, 54], [55, 57, 56, 58]][k]
        anim(n, "walk_down", s([[24, 25, 27, 26], [28, 29, 31, 30]][k], 1), 6)
        anim(n, "walk_side", s(side), 6)
        anim(n, "walk_up", s([[0, 1, 3, 2], [4, 5, 7, 6]][k]), 6)
        anim(n, "strike_down", s([[67, 69, 68, 70], [71, 73, 72, 74]][k], 1), 10)
        anim(n, "strike_side", s(side), 10)
        anim(n, "strike_up", s([[41, 43, 42, 44], [46, 48, 47, 49]][k]), 10)
    b = "Spiked Beetle"
    anim("mc_spiked", "walk_down", f(b, [1, 2, 3, 4]), 7)
    anim("mc_spiked", "walk_side", f(b, [5, 6, 7]), 7)
    anim("mc_spiked", "walk_up", f(b, [8, 9, 10, 11]), 7)
    # Peahat : la fleur tourne au-dessus du corps
    p = cut("Peahat")
    anim("mc_peahat", "fly", [stack((p[18], 0, 5), (p[k], 0, 0)) for k in (0, 2, 6, 3)], 14)
    a = "Acrobandits"
    anim("mc_acrobandits", "walk", f(a, [4, 5, 6, 7]), 5)
    # petit scarabee rouge : quatre pas, dans des cases de 16
    t = Image.fromarray(sheet("Beetle"))
    anim("mc_beetle", "walk", [(im := t.crop((x, 20, x + 16, 36)).crop((0, 0, 16, 13)), 8, 0) for x in (2, 19, 36, 53)], 9)
    anim("mc_crow", "fly", f("Crow", [0, 1, 2, 4]), 9)
    # Gardes : debout, un pas, debout, l'autre pas ; la planche n'a la lance que sur une partie des pas
    for n, d, dp, s, sp, u, up in (("mc_guard_blue", 3, (42, 34, 42, 41), (1, 4, 11, 4), (40, 39, 38, 39), 7, (43, 32, 43, 35)),
                                   ("mc_guard_gold", 5, (48, 36, 48, 47), (2, 6, 12, 6), (46, 45, 44, 45), 9, (49, 33, 49, 37))):
        anim(n, "walk_down", [guard(d, dp[0], k) for k in dp], 7)
        anim(n, "walk_side", [guard(a, b, b) for a, b in zip(s, sp)], 7)
        anim(n, "walk_up", [guard(u, up[0], k) for k in up], 7)
        raised, blows, back = spear(0 if n == "mc_guard_blue" else 230, u, up[0])
        for w in ("down", "side"):
            anim(n, f"raise_{w}", [raised], 1)
            anim(n, f"strike_{w}", [blows[0], blows[1], blows[2], blows[1]], 10, "Once")
        anim(n, "raise_up", [back[0]], 1)
        anim(n, "strike_up", [back[1], back[2], back[2], back[1]], 10, "Once")
    h = "Ghini"
    anim("mc_ghini", "idle", f(h, [6]), 4)
    anim("mc_ghini", "jump", f(h, [5]), 4)
    e = "Eyegore Statue"
    anim("mc_eyegore", "walk_down", f(e, [6, 13]), 5)
    anim("mc_eyegore", "walk_side", f(e, [35, 37]), 5)
    anim("mc_eyegore", "walk_up", f(e, [23, 24]), 5)
    anim("mc_eyegore", "spin", f(e, [0, 4, 5, 6]), 12)
    anim("mc_eyegore", "sleep", f(e, [4]), 1)
    # la crypte ou il dort (a la place de la caverne du Mad Batter) : trappe fermee puis ouverte, salle, brasero
    v = Image.fromarray(sheet("Royal Valley"))
    for a, box in (("closed", (217, 230, 251, 267)), ("open", (73, 118, 107, 155))):
        anim("mc_trapdoor", a, prop(v, box, {(0x80, 0x48, 0xa0), (0x60, 0x40, 0x80)}), 1)
    v = Image.fromarray(sheet("Royal Crypt"))
    anim("mc_crypt", "0", [(v.crop((176, 1584, 416, 1744)), 120, 0)], 1)
    anim("mc_brazier", "0", [(v.crop((x, 1242, x + 16, 1258)), 8, 0) for x in (521, 539, 557, 576)], 8)
    # Lakitu : assis dans son nuage, qui ondule
    k = cut("Lakitu")
    anim("mc_lakitu", "walk", [stack((k[i], 0, 0), (k[n], 0, k[i].height - 7)) for i, n in ((10, 46), (11, 48), (10, 49), (12, 48))], 5)
    y = "Witch's Hut"
    anim("mc_syrup", "0", f(y, range(1, 9)), 6)
    k = "Keaton"
    d3 = {"down": [32, 34, 33, 35], "side": [0, 2, 1, 3], "up": [16, 18, 17, 19]}
    # l'elan se prend face a sa cible : les poses 38, 10 et 22 de la planche tournent la tete de cote
    cutd = {d: d3[d][:2] + hit for d, hit in (("down", [45, 46, 47]), ("side", [13, 14, 15]), ("up", [29, 30, 31]))}
    for n, dye in (("mc_keaton", lambda q: q), ("mc_keaton_silver", silver())):
        # face a nous, le couteau pointe plus bas que les pieds : ils restent au sol
        g = lambda ids: [(dye(im), fx, -7 if i in (45, 46, 47) else dy) for i, (im, fx, dy) in zip(ids, f(k, ids))]
        for d in d3:
            anim(n, f"idle_{d}", g(d3[d][::2]), 4)
            anim(n, f"walk_{d}", g(d3[d]), 9)
            anim(n, f"attack_{d}", g(cutd[d]), 14, "Once")
            anim(n, f"charge_{d}", g(cutd[d][:2]), 10)
        anim(n, "hurt_down", g([33, 35]), 8)
        anim(n, "spin", g([45, 13, 29, 21]), 16)
    q = "Big Blue Chuchu"
    anim("mc_big_chuchu", "idle", f(q, [27, 28, 1, 33, 34, 33, 1, 28]), 6)
    anim("mc_big_chuchu", "split", f(q, [19, 20, 21, 22]), 8)
    anim("mc_shot_chuchu", "0", f(q, [58]), 1)
    # decor de la Plaine d'Hyrule
    o = "Miscellaneous Objects"
    big = Image.fromarray(sheet(o))
    anim("mc_tree", "0", [(tree := crop(alone(big.crop((156, 160, 227, 231))), (0, 0, 71, 71)), tree.width // 2, 0)], 1)
    fld = Image.fromarray(sheet("South Hyrule Field"))
    ranch = Image.fromarray(sheet("Lon Lon Ranch"))
    lawn = colors(ranch, (500, 606, 530, 650))
    anim("mc_hay", "0", prop(ranch, (223, 550, 258, 586), lawn), 1)
    anim("mc_rock", "0", prop(ranch, (271, 240, 288, 257), lawn), 1)
    anim("mc_log", "0", prop(ranch, (31, 527, 49, 545), lawn), 1)
    field = set().union(*(colors(fld, (x, y, x + 16, y + 16)) for x, y in GRASS[:3])) | {(0xe0, 0xc8, 0x28), (0xd8, 0xe8, 0x40)}
    anim("mc_bush", "0", prop(fld, (417, 288, 434, 306), field), 1)
    anim("mc_stub", "0", prop(fld, (577, 84, 594, 99), field), 1)
    # ecran titre de The Minish Cap, ouvert par le bouton « DLC », et la souche magique qui y mene
    import mc_title
    for n, im in zip(("dark", "bright", "sword", "logo", "play", "portal"), (*mc_title.scene(), mc_title.play(), mc_title.portal())):
        anim(f"mc_title_{n}", "0", [(im, im.width // 2, 0)], 1)
    # grand coffre, et la scene de fin : elements, vitrail en eclats, dessins du generique
    ims = mc_title.chest()
    anim("mc_chest_big", "closed", [(ims[0], 16, 0)], 1)
    anim("mc_chest_big", "open", [(ims[-1], 16, 0)], 1)
    anim("mc_chest_big", "lid", [(im, 16, 0) for im in ims], 1)
    for a, im in zip(("closed", "open"), mc_title.small_chest()):
        anim("mc_chest_small", a, [(im, 9, 0)], 1)
    for k, im in enumerate(mc_title.elements()):
        anim("mc_element", str(k), [(im, im.width // 2, 0)], 1)
    shards = mc_title.glass()
    for k, (im, *_) in enumerate(shards):
        anim("mc_glass", str(k), [(im, im.width // 2, 0)], 1)
    print("GLASS :", [at for _, *at in shards])
    # bouton « DLC » de l'ecran titre
    from dlc_logo import art
    for a, ims in art(Image.open(SRC / "Minish Cap - Credits Art.png")).items():
        anim("mc_dlc", a, [(im, im.width // 2, 0) for im in ims], 1)
    # taches de fleurs et de terre, a plat : toute l'herbe s'en va
    for n, img, box in (("mc_flowers_blue", fld, (825, 47, 857, 63)), ("mc_flowers_pink", fld, (619, 47, 641, 67)),
                        ("mc_flowers_white", fld, (538, 137, 569, 159)), ("mc_dirt", ranch, (293, 181, 317, 199))):
        a = np.array(img.crop(box))
        a[(a[..., None, :3] == np.array(sorted(lawn if img is ranch else field))).all(-1).any(-1)] = 0
        im = Image.fromarray(a)
        im = im.crop(im.getbbox())
        anim(n, "0", [(im, im.width // 2, 0)], 1)
    # ---- Bois Minish. Puffstool : de face, il avance vers la gauche en tendant le pied droit derriere lui
    p = "Puffstool"
    for n, u in (("mc_puffstool", 0), ("mc_puffstool_white", 202)):
        anim(n, "walk", [cap(piece(p, u + x, 12)) for x in (8, 32, 57, 75, 107, 131, 165, 191)], 9)
        # il s'accroupit, s'etale, puis retourne son chapeau et souffle ses spores
        anim(n, "puff", [cap(piece(p, u + 8, 40)), cap(piece(p, u + 50, 36)), cap(piece(p, u + 83, 36)), cap(piece(p, u + 17, 137)), cap(piece(p, u + 49, 130)),
                         cap(piece(p, u + 74, 130))], 8)
    anim("mc_shot_spore", "0", [frame_of(piece(p, x, 58)) for x in (116, 133, 150, 133)], 8)
    s = "Sluggula"
    anim("mc_slug", "walk_up", [frame_of(piece(s, x, 20)) for x in (12, 32, 51, 69, 51, 32)], 7)
    anim("mc_slug", "walk_side", [frame_of(piece(s, x, 45)) for x in (14, 41, 97, 41)], 6)
    anim("mc_slug", "walk_down", [frame_of(piece(s, x, 92)) for x in (10, 28, 47, 67, 47, 28)], 7)
    # Pesto : les ailes battent (deux dessins de chaque paire), derriere le corps de face et de dos, devant de profil
    q = Image.fromarray(sheet("Pesto"))
    flat, high, dia, dia2 = (q.crop(b) for b in ((68, 1, 100, 9), (71, 10, 97, 18), (21, 3, 45, 18), (46, 2, 66, 16)))
    for n, y in (("mc_pesto", 0), ("mc_pesto_blue", 25)):
        front, side, back = piece("Pesto", 17, 35 + y), piece("Pesto", 66, 33 + y), piece("Pesto", 109, 35 + y)
        for d, b in (("down", front), ("up", back)):
            anim(n, f"fly_{d}", [stack((w, 0, 0), (b, 0, 6)) for w in (flat, high)], 16)
        anim(n, "fly_side", [stack((side, 0, 5), (w, dx, dy)) for w, dx, dy in ((dia, 1, 0), (dia2, 0, -1))], 16)
    # Peste Mojo : marche, et se cache sous ses feuilles pour cracher ses noix
    k = "Deku Scrub"
    tall, squat = piece(k, 18, 100), piece(k, 35, 103)
    side, back = scrub(piece(k, 43, 72), tall), scrub(piece(k, 99, 72), tall)
    low = lambda t, d: (t[0], t[1], d)
    anim("mc_deku", "walk_down", [frame_of(tall), frame_of(squat)], 5)
    anim("mc_deku", "walk_side", [side, low(side, 1)], 6)
    anim("mc_deku", "walk_up", [back, low(back, 1)], 6)
    spit = [frame_of(piece(k, 18, 36)), frame_of(piece(k, 37, 37)), low(frame_of(piece(k, 54, 40)), -4)]
    for d in ("down", "side", "up"):
        anim("mc_deku", f"shoot_{d}", spit, 6)
    anim("mc_shot_nut", "0", [frame_of(piece(k, x, 12)) for x in (15, 26, 37)], 10)
    for n, d in enumerate(("down", "side", "up")):
        anim("mc_big_octorok", f"walk_{d}", [octo(i, 18, n) for i in range(4)], 6)
        anim("mc_big_octorok", f"shoot_{d}", [octo(0, i, n) for i in (12, 9, 18, 24)], 9)
    anim("mc_shot_rock", "0", [frame_of(piece("Big Octorok", x, 48)) for x in (270, 304, 338, 375)], 9)
    vil = sheet("Minish Village")
    flat1 = lambda im: [(im, im.width // 2, 0)]
    massif = clover(vil)
    pink, white = pompon(vil, 411, 353, True), pompon(vil, 283, 337, False)
    anim("mc_clover", "0", flat1(massif), 1)
    anim("mc_pompon_pink", "0", flat1(pink), 1)
    anim("mc_pompon_white", "0", flat1(white), 1)
    way = sheet("Minish Forest Path")
    for n, (x0, y0, x1, y1) in (("mc_leaf", (5, 900, 106, 978)), ("mc_acorn", (120, 905, 205, 978))):
        a = way[y0:y1, x0:x1]
        anim(n, "0", flat1(keep(a, ~np.isin(rgb24(a), [0x008765, 0x785038, 0x987848]))), 1)
    # ---- Mine de Melari
    t = Image.fromarray(sheet("Tektike"))
    for n, y in (("mc_tektike", 0), ("mc_tektike_blue", 27)):
        # sept images par rangee, separees par une colonne vide
        row = t.crop((0, y, 156, y + 27))
        ink = np.flatnonzero(np.diff(np.pad((np.array(row)[..., 3] > 0).any(0).astype(int), 1)))
        pics = [frame_of(row.crop((a, 0, b, 27))) for a, b in zip(ink[::2], ink[1::2])]
        assert len(pics) == 7, len(pics)
        anim(n, "idle", [pics[i] for i in (0, 1, 2, 3, 4, 3, 2, 1)], 8)
        anim(n, "jump", [pics[5], pics[6]], 5)
    r = "Rollobite"
    long, ball, front = piece(r, 68, 44), piece(r, 114, 9), piece(r, 112, 34)
    anim("mc_rollobite", "walk_side", [frame_of(long), frame_of(ball)], 4)
    anim("mc_rollobite", "walk_down", [frame_of(front), low(frame_of(front), 1)], 4)
    anim("mc_rollobite", "walk_up", [frame_of(piece(r, 129, 34)), low(frame_of(piece(r, 129, 34)), 1)], 4)
    anim("mc_keese", "fly", [frame_of(piece("Keese", x, 17)) for x in (33, 83, 116, 83)], 12)
    for n, y in (("mc_wisp", 128), ("mc_wisp_blue", 150)):
        anim(n, "fly", [frame_of(piece("Wisp", x, y)) for x in (30, 52, 74, 96)], 9)
    anim("mc_spark", "0", [frame_of(alone(piece("Spark", x, 107))) for x in (116, 133)], 8)
    b = "Bob-omb"
    anim("mc_bobomb", "walk", [frame_of(piece(b, x, 12)) for x in (41, 54, 68, 54)], 8)
    anim("mc_bobomb", "lit", [frame_of(piece(b, x, 60)) for x in (36, 54, 71, 54)], 12)
    for d in ("down", "side", "up"):
        anim("mc_gleerok", f"walk_{d}", [gleerok(i, d, False) for i in range(4)], 5)
        anim("mc_gleerok", f"shoot_{d}", [gleerok(i, d, True) for i in range(2)], 6)
    anim("mc_shot_fire", "0", [frame_of(piece("Gleerok", x, 114)) for x in (361, 380, 403, 380)], 10)
    mine = sheet("Melari's Mine")
    anim("mc_boulder", "0", flat1(mined(mine, (404, 248, 428, 269))), 1)
    anim("mc_stones", "0", flat1(mined(mine, (298, 349, 331, 383))), 1)
    anim("mc_well", "0", flat1(mined(mine, (324, 353, 354, 380))), 1)
    anim("mc_slab", "0", flat1(mined(mine, (393, 290, 458, 356))), 1)
    anim("mc_cart", "0", flat1(mined(mine, (131, 210, 187, 259), ((143, 220), (145, 232), (137, 247)), pale=True)), 1)
    # ---- Marais de Castor
    for n, y in (("mc_leever", 14), ("mc_leever_blue", 39)):
        anim(n, "walk", [frame_of(piece("Leever", x, y)) for x in (104, 121, 138, 155)], 12)
    anim("mc_like_like", "walk", [frame_of(piece("Like Like", x, 14)) for x in (70, 87, 105, 122, 139, 156, 173)], 7)
    r = "Rupee Like"
    anim("mc_rupee_like", "walk", [lure(piece(r, x, 53), piece(r, (119, 127, 135, 127, 119)[n], 36)) for n, x in enumerate((11, 29, 47, 65, 83))], 7)
    for d in ("down", "side", "up"):
        anim("mc_moldorm", f"walk_{d}", [moldorm(d, k) for k in range(4)], 9)
    # Stalfos : des cases de 32 ; six pas, et bras leves pour bondir
    s = Image.fromarray(sheet("Stalfos"))

    def cell(c, y):
        im = s.crop((1 + 33 * c, y, 33 + 33 * c, y + 32))
        l, t, r, b = im.getbbox()
        return im.crop((l, t, r, b)), 16 - l, 0
    for n, v in (("mc_stalfos", 0), ("mc_stalfos_red", 298)):
        for d, y in (("up", 1), ("side", 100), ("down", 199)):
            anim(n, f"walk_{d}", [cell(c, y + v) for c in (4, 5, 6, 7, 8, 9)], 9)
            anim(n, f"leap_{d}", [cell(3, y + v)], 1)
    f = "Floormaster"
    for d, y, w in (("down", 53, (17, 50, 82)), ("side", 87, (17, 50, 82)), ("up", 152, (17, 50, 82))):
        anim("mc_floormaster", f"walk_{d}", [frame_of(piece(f, x, y)) for x in (w[0], w[1], w[2], w[1])], 6)
        anim("mc_floormaster", f"grab_{d}", [frame_of(piece(f, x, y)) for x in (183, 212)], 6)
    # Moldworm : la tete dans huit sens (0 = haut, sens horaire), gueule fermee ou ouverte ; ses anneaux suivent (bossvis.rs)
    t = Image.fromarray(sheet("Moldworm"))
    shut = [(10, 78, 26, 94), (2, 61, 26, 77), (2, 44, 26, 60), (2, 27, 26, 43), (2, 2, 18, 18)]
    wide = [(27, 78, 43, 94), (27, 61, 43, 77), (27, 44, 43, 60), (27, 27, 43, 43), (19, 2, 35, 26)]
    for a, boxes in (("shut", shut), ("wide", wide)):
        turn = [skull(crop(t, b)) for b in boxes]
        for i in range(8):
            im, x, y = turn[min(i, 8 - i)]
            anim("mc_moldworm_parts", f"{a}{i}", [(im.transpose(Image.FLIP_LEFT_RIGHT), im.width - x, y) if 0 < i < 4 else (im, x, y)], 1)
    for a, b in (("ring", (61, 19, 77, 35)), ("mid", (61, 2, 77, 18)), ("tail", (78, 2, 86, 10))):
        anim("mc_moldworm_parts", a, [frame_of(crop(t, b))], 1)
    worm = alone(t.crop((100, 27, 143, 92)))
    anim("mc_moldworm", "walk", [frame_of(worm)], 1)
    anim("mc_shot_clod", "0", [frame_of(crop(t, b)) for b in ((2, 95, 18, 111), (19, 95, 35, 111))], 8)
    z = "Mazaal"
    face = piece(z, 80, 60)
    anim("mc_mazaal", "walk", [(face, face.width // 2, dy) for dy in (4, 5, 6, 5)], 4)
    for n, y, open_, fist in (("mc_mazaal_red", 200, (450, 514), 195), ("mc_mazaal_blue", 265, (430, 498), 195)):
        a, b = (frame_of(piece(z, x, y)) for x in open_)
        anim(n, "walk", [low(a, 4), low(b, 6)], 3)
        for d in ("down", "side", "up"):  # le poing, pendant la charge
            anim(n, f"strike_{d}", [low(frame_of(piece(z, fist, y)), 4)], 1)
    anim("mc_shot_laser", "0", [frame_of(piece(z, x, 472)) for x in (40, 56, 72, 56)], 12)
    anim("mc_shot_laser_blue", "0", [frame_of(piece(z, x, 472)) for x in (296, 312, 328, 312)], 12)
    wild = sheet("Castor Wilds")
    W = Image.fromarray(wild)
    mud = {(0xa0, 0xb0, 0x18), (0x88, 0xa8, 0x30)}
    for n, box in (("mc_thorns", (350, 56, 385, 79)), ("mc_vine_rock", (511, 801, 528, 817)), ("mc_vine_log", (543, 784, 576, 800)), ("mc_fern", (336, 432, 352, 449))):
        anim(n, "0", prop(W, box, mud), 1)
    for n, box in (("mc_idol", (12, 964, 52, 1024)), ("mc_ruin", (130, 968, 186, 1026))):
        anim(n, "0", prop(W, box, {(0x2c, 0x2d, 0x79)}), 1)
    # ---- Vallee des Rois
    n = "Royal Valley NPCs"
    anim("mc_gustaf", "walk", [low(frame_of(piece(n, x, 14)), 6) for x in (102, 134, 167, 200)], 6)
    anim("mc_ghini_pink", "walk", [frame_of(piece(n, x, 160)) for x in (88, 120, 153, 186)], 7)
    soul = [frame_of(piece("Wisp", x, 150)) for x in (30, 52, 74, 96)]
    anim("mc_shot_soul", "0", soul, 9)
    v = Image.fromarray(sheet("Vaati Sorcerer"))
    hood = lambda y, xs: [low(frame_of(alone(v.crop((x, y, x + 32, y + 32)))), 3) for x in xs]
    wind = [1 + 33 * i for i in range(6)]
    anim("mc_vaati", "walk_down", hood(92, wind), 8)
    anim("mc_vaati", "walk_up", hood(125, wind), 8)
    anim("mc_vaati", "walk_side", hood(92, (204, 237)), 5)
    cast = hood(44, (460, 493, 526, 559, 592, 625)) + hood(44, (662, 695))
    for d in ("down", "side", "up"):
        anim("mc_vaati", f"cast_{d}", cast, 12)
    k = "Vaati Transfigured"
    anim("mc_shot_magic", "0", [frame_of(piece(k, x, 260)) for x in (925, 944, 966, 944)], 12)
    val = sheet("Royal Valley")
    V = Image.fromarray(val)
    purple = {(0x80, 0x48, 0xa0), (0x68, 0x58, 0x78), (0x90, 0x78, 0x90), (0x60, 0x40, 0x80)}
    anim("mc_dead_tree", "0", [frame_of(without(prop(V, (35, 299, 98, 369), purple)[0][0], (0x80, 0x48, 0xa0), (0x68, 0x58, 0x78), (0x90, 0x78, 0x90)))], 1)
    anim("mc_mausoleum", "0", prop(V, (119, 177, 156, 220), purple), 1)
    for n, x in (("mc_tomb", 505), ("mc_tomb_big", 543)):
        anim(n, "0", [frame_of(piece("Royal Valley", x, 680))], 1)
    anim("mc_candles", "0", [frame_of(without(crop(V, b), (0x98, 0x60, 0xc0), (0x80, 0x48, 0xa0), (0x60, 0x40, 0x78))) for b in ((492, 736, 525, 762), (527, 736, 560, 762))], 6)
    anim("mc_amber", "0", [frame_of(without(crop(V, (615, 678, 631, 694)), (0x80, 0x48, 0xa0), (0x48, 0x30, 0x68)))], 1)
    # ---- Ruines du Vent
    p = "Cloud Piranha"
    for d, y, xs in (("up", 21, (107, 133, 160)), ("side", 122, (107, 132, 155)), ("down", 84, (107, 133, 160))):
        anim("mc_piranha", f"fly_{d}", [frame_of(piece(p, x, y)) for x in (*xs, xs[1])], 9)
    g = "Gyorg Pair"
    eye = piece(g, 843, 9)

    def mother(x, look):
        """Les dalles posees sur son dos s'en vont ; `look` : ses huit yeux s'ouvrent."""
        im = piece(g, x, 95)
        a, (l, t) = np.array(im), im.info["at"]
        c = rgb24(a)
        c[a[..., 3] == 0] = 0
        a[np.isin(c, [0x886018, 0xb06030, 0x706010]) & (np.arange(a.shape[0]) + t > 100)[:, None] & (np.arange(a.shape[0]) + t < 137)[:, None]] = (0xf8, 0xd8, 0xa8, 255)
        # sous les dalles du bas, le bord du ventre rejoint celui d'au-dessous ; et leurs quatre rivets
        skin, red = (0xf8, 0xd8, 0xa8, 255), (0xe0, 0x70, 0x60, 255)
        for y in range(119 - t, 135 - t):
            u = (y - 119 + t) / 16
            for side in (-1, 1):
                for d in range(0, 34):
                    a[y, x + side * d - l] = skin if d <= 32 - 8 * u else red
        for px, py in ((118, 111), (134, 111)):
            a[py - 4 - t:py + 4 - t, px + x - 126 - 4 - l:px + x - 126 + 4 - l] = skin
        im = Image.fromarray(a)
        if look:
            for ex in range(4):
                for ey in range(2):
                    im.alpha_composite(eye, (x - 24 + 16 * ex - eye.width // 2 - l, 46 + 16 * ey - eye.height // 2 - t))
        return im, x - l, 12
    anim("mc_gyorg", "walk", [mother(x, False) for x in (126, 367, 608, 367)], 5)
    anim("mc_gyorg", "rest", [mother(x, True) for x in (126, 367, 608, 367)], 5)
    anim("mc_gyorg_male", "walk_down", [low(frame_of(piece(g, x, 205)), 8) for x in (33, 97, 163, 228, 293)], 7)
    anim("mc_gyorg_male", "walk_up", [low(frame_of(piece(g, x, 262)), 8) for x in (290, 356, 426, 356)], 6)
    anim("mc_gyorg_male", "walk_side", [low(frame_of(piece(g, 102, 262)), 8)], 1)  # il regarde a gauche ; de profil (163) il paraitrait clignoter
    anim("mc_larva", "walk", [frame_of(piece(g, x, y)) for x, y in ((630, 195), (663, 195), (630, 225), (663, 225))], 8)
    anim("mc_shot_bubble", "0", [frame_of(piece(g, 557, 205))], 1)
    anim("mc_shot_bubble_red", "0", [frame_of(piece(g, x, 205)) for x in (591, 608)], 10)
    wnd = sheet("Wind Shrine")
    R = Image.fromarray(wnd)
    lawn = {(0xa8, 0xc0, 0x28), (0xe0, 0xc0, 0x78), (0xe0, 0xa8, 0x78), (0x78, 0x90, 0x18), (0xb8, 0x88, 0x70), (0x98, 0xa8, 0x20), (0x88, 0x98, 0x18)}
    for n, box in (("mc_column", (48, 63, 81, 113)), ("mc_column_low", (240, 67, 272, 119)), ("mc_ruin_rock", (218, 62, 241, 84))):
        anim(n, "0", prop(R, box, lawn), 1)
    H = Image.fromarray(sheet("Home of the Wind Tribe"))
    anim("mc_jar", "0", [frame_of(outlined(prop(H, (550, 176, 580, 208), {(0, 0, 0)})[0][0], (0x68, 0x48, 0x28)))], 1)
    anim("mc_wind_idol", "0", prop(H, (608, 168, 640, 204), {(0, 0, 0)}), 1)
    # ---- Chateau des Tenebres
    knight(anim)
    chief(anim)
    hall = sheet("Hyrule Castle")
    C = Image.fromarray(hall)
    blue = {(0x68, 0x88, 0xb0), (0x60, 0x70, 0x98), (0x48, 0x68, 0x88)}
    anim("mc_pillar", "0", prop(C, (208, 1262, 225, 1296), blue), 1)
    altar = hall[153:209, 193:225].copy()
    altar[[54, 55, 55, 54, 55, 55], [0, 0, 1, 31, 31, 30]] = 0  # coins du bas : l'ombre du dallage
    anim("mc_altar", "0", prop(Image.fromarray(altar), (0, 0, 32, 56), {(0xd8, 0xc0, 0xc0), (0xc0, 0xa8, 0xa8), (0xa8, 0x90, 0x88)}), 1)
    r = "Vaati Reborn"
    float_ = lambda ps: [low(frame_of(piece(r, x, y)), 4) for x, y in ps]
    anim("mc_vaati_reborn", "walk", float_([(x, 245) for x in (60, 112, 164, 213, 269, 322, 371, 418, 469, 520, 577, 627)]), 8)
    anim("mc_vaati_reborn", "cast", float_([(265, 325), (314, 325), (363, 325), (409, 325)]), 8)
    anim("mc_vaati_reborn", "rest", float_([(158, 485), (210, 485), (267, 485), (210, 485)]), 6)
    anim("mc_vaati_eye", "walk", [low(frame_of(crop(Image.fromarray(sheet(r)), (4, 291, 17, 304))), 8)], 1)
    anim("mc_shot_flame", "0", [frame_of(piece(r, x, 303)) for x in (443, 460, 476, 493)], 10)
    T = Image.fromarray(sheet(k))
    ball_ = [T.crop((x, 155, x + 48, 208)) for x in (10, 60, 112, 162)]
    anim("mc_vaati_orb", "walk", [(i.crop(i.getbbox()), i.getbbox()[2] // 2 - i.getbbox()[0] // 2, 8) for i in ball_], 6)
    anim("mc_vaati_orb", "shock", [frame_of(piece(k, x, 232)) for x in (975, 999, 1020, 1043)], 12)
    anim("mc_vaati_pearl", "walk", [low(frame_of(piece(k, x, 237)), 10) for x in (458, 476, 494, 476)], 6)
    anim("mc_vaati_pearl", "glow", [low(frame_of(piece(k, x, 237)), 10) for x in (620, 638, 656, 674)], 10)
    anim("mc_shot_volt", "0", [frame_of(piece(k, x, 232)) for x in (917, 934, 975, 934)], 12)
    anim("mc_shot_dark", "0", [frame_of(piece(k, x, 261)) for x in (240, 252, 265, 278)], 10)
    wrath(anim, low)
    # ---- Gestes des boss : renverse, coeur decouvert, sonne, electrique
    anim("mc_spiked", "rest", [frame_of(piece("Spiked Beetle", 52, 126))], 1)
    anim("mc_puffstool", "rest", [cap(piece("Puffstool", x, 36)) for x in (50, 83)], 4)
    q = "Big Blue Chuchu"
    anim("mc_big_chuchu", "rest", [frame_of(piece(q, x, 93)) for x in (80, 128, 174, 221, 267, 221, 174, 128)], 8)
    Q = Image.fromarray(sheet(q))
    anim("mc_big_chuchu", "shock", [frame_of(crop(Q, b)) for b in ((73, 377, 103, 407), (105, 377, 153, 407), (154, 377, 186, 407), (187, 376, 203, 424))], 14)
    anim("mc_gleerok", "rest", [frame_of(piece("Gleerok", 318, 145))], 1)
    # le nom du jeu, au-dessus de ses stages
    im = Image.fromarray(sheet("Title Screen")).crop((285, 447, 452, 535))
    im = im.crop(im.getbbox())
    anim("mc_title", "0", [(im, im.width // 2, 0)], 1)
    return S, fld, motif(vil), dirt(mine), marsh(wild), valley(val), shrine(wnd), castle(hall)


def silver():
    """Les couleurs de rechange du Keaton, lues sur la planche : sa pose de face (32) y est peinte deux fois. Les tons absents de
    cette pose suivent leurs voisins ; la garde de son couteau reste en or."""
    one, two = (np.array(cut("Keaton")[i]) for i in (32, 48))
    seen = {}
    for p, q in zip(one.reshape(-1, 4).tolist(), two.reshape(-1, 4).tolist()):
        seen.setdefault(tuple(p[:3]), []).append(tuple(q[:3]))
    dye = {(232, 120, 0): (212, 84, 236), (168, 96, 32): (92, 97, 118), (96, 8, 0): (28, 28, 80), (208, 120, 40): (134, 132, 166),
           **{p: max(set(q), key=q.count) for p, q in seen.items()}}

    def paint(im):
        a = np.array(im)
        gold = np.pad(np.isin(rgb24(a), [0xf8d020, 0xe09028]) & (a[..., 3] > 0), 1)
        near = (gold[:-2, 1:-1] | gold[2:, 1:-1] | gold[1:-1, :-2] | gold[1:-1, 2:]) & (rgb24(a) == 0xf8c848)
        for y, x in np.argwhere((a[..., 3] > 0) & ~near):
            a[y, x, :3] = dye.get(tuple(a[y, x, :3].tolist()), a[y, x, :3])
        return Image.fromarray(a)
    return paint


def knight(anim):
    """Tartare : il leve son epee, puis frappe ; le rouge de la planche, et le bleu de ses couleurs de rechange."""
    m = "Darknut"

    def tint(im):
        a = np.array(im)
        c = a[..., :3].astype(int)
        on = (c[..., 0] > c[..., 1] + 50) & (c[..., 0] > c[..., 2] + 20) & (a[..., 3] > 0)
        a[on] = np.dstack([c[..., 1], (c[..., 0] * .45).astype(int), c[..., 0], a[..., 3]])[on].astype(np.uint8)
        return Image.fromarray(a)

    def pic(x, y, dy=0):
        im = piece(m, x, y)
        # la lame a la couleur du fond : ce qui est enferme dans le dessin se remplit
        a = np.array(im)
        empty = np.pad(a[..., 3] == 0, 1, constant_values=True)
        a[(empty & ~outside(empty))[1:-1, 1:-1]] = (0xf8, 0xf8, 0xf8, 255)
        im = Image.fromarray(a)
        return im
    sets = {"walk_down": [(x, 128) for x in (30, 72, 113, 154, 195, 236)], "walk_side": [(x, 85) for x in (26, 58, 92, 125, 158, 190)],
            "walk_up": [(x, 38) for x in (30, 72, 113, 154, 195, 236)],
            "raise_down": [(452, 606)], "raise_side": [(433, 575)], "raise_up": [(437, 528)],
            "strike_down": [(491, 605), (531, 605)], "strike_side": [(497, 577), (560, 577)], "strike_up": [(486, 528), (527, 526)]}
    for name, how in (("mc_darknut", lambda i: i), ("mc_darknut_blue", tint)):
        for a, at in sets.items():
            fr = []
            for x, y in at:
                im = how(pic(x, y))
                # les pieds : le milieu du bas du corps, ni l'epee ni le bouclier
                fr.append((im, *feet(im, a)))
            anim(name, a, fr, 8 if a.startswith("walk") else 10, "Once" if a.startswith("strike") else "Loop")


def chief(anim):
    """Commandant Darknut (mini-boss) : marche au bouclier, grand coup d'epee, lame qui se charge, puis fonce en tourbillon.
    De cote, la planche regarde a gauche : retournee, comme les autres mini-boss."""
    m = "Darknut"
    a = np.array(Image.open(SRC / f"Minish Cap - {m}.png").convert("RGBA"))
    k = rgb24(a)
    # la lame a la couleur du fond de la page ; dans les cadres verts, cette couleur est du dessin
    page = k == 0xb8b8d8
    a[(k == 0x40b088) | (page & outside(page))] = 0

    # ou chercher le casque quand la lame ou le tourbillon, aussi blancs que lui, sortent du corps : part de l'image (gauche, haut, droite, bas)
    where = {**{i: (.45, 0, 1, 1) for i in (155, 156, 252, 253, 254, 255, 275, 276, 277)}, **{i: (0, 0, 1, .5) for i in (355, 356, 361, 357, 362, 358, 363)},
             **{i: (0, .45, 1, 1) for i in (264, 268, 262, 265, 269, 263, 266)}}

    def pose(i, ground):
        im = cut(m)[i]
        u, v = im.info["at"]
        b = a[v:v + im.height, u:u + im.width].copy()
        b[(np.array(im)[..., 3] == 0) & (rgb24(b) != 0xb8b8d8)] = 0
        # au milieu du casque : ni la lame, ni le tourbillon, ni la cape ne le decalent
        helm = (rgb24(b) == 0xf8f8f8) & (b[..., 3] > 0)
        l, t, r, d = (np.array(where.get(i, (0, 0, 1, 1))) * np.array([im.width, im.height] * 2)).astype(int)
        helm[:t], helm[d:], helm[:, :l], helm[:, r:] = False, False, False, False
        white = np.pad(helm, 8).astype(int).cumsum(0).cumsum(1)
        sq = white[9:, 13:] - white[:-9, 13:] - white[9:, :-13] + white[:-9, :-13]
        y0, x0 = np.argwhere(sq == sq.max()).mean(0)
        return Image.fromarray(b), int(round(x0 - 8 + 7)), int(ground - v - im.height)

    def glow(q, tone, core):
        """Sa lame se charge, comme sur la planche ; mais la planche le tourne dos a sa cible : sa pose de marche la regarde."""
        im, fx, dy = q
        a = np.pad(np.array(im), ((1, 0), (1, 1), (0, 0)))
        k = rgb24(a)
        steel = np.isin(k, [0xc0b0b0, 0x706060, 0xe8d8d8]) & (a[..., 3] > 0)
        ys, xs = np.nonzero(steel)
        box = np.zeros_like(steel)
        box[ys.min():ys.max() + 1, xs.min():xs.max() + 1] = True
        steel |= box & np.isin(k, [0xf8f8f8, 0xb8b8d8]) & (a[..., 3] > 0)
        p = np.pad(steel, 1)
        near = (p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]) & ~steel & ((a[..., 3] == 0) | (k == 0x080808))
        a[near] = (*tone, 255)
        if core:
            a[steel & (k != 0xf8f8f8)] = (248, 240, 176, 255)
        return Image.fromarray(a), fx + 1, dy

    def many(rows, side=False):
        fr = [pose(i, g) for ids, g in rows for i in ids]
        return [(im.transpose(Image.FLIP_LEFT_RIGHT), im.width - fx, dy) for im, fx, dy in fr] if side else fr
    n = "mc_darknut_chief"
    for d, side, walk, wait, blow, drill in (
            ("down", 0, WALK["down"], ([162, 163], 477), ([166, 173, 167, 170, 168, 171], 477), ([355, 356, 361, 357, 362, 358, 363], 915)),
            ("side", 1, WALK["side"], ([157, 158], 442), ([161, 160, 155, 156, 153, 151], 442), ([252, 253, 254, 255, 275, 276, 277], None)),
            ("up", 0, WALK["up"], ([142, 143], 374), ([147, 146, 139, 138, 140, 148], 379), ([264, 268, 262, 265, 269, 263, 266], 795))):
        w = [min(range(len(cut(m))), key=lambda i: (cut(m)[i].info["at"][0] > x or cut(m)[i].info["at"][1] > y or cut(m)[i].info["at"][0] + cut(m)[i].width <= x
                                                    or cut(m)[i].info["at"][1] + cut(m)[i].height <= y, cut(m)[i].width * cut(m)[i].height)) for x, y in walk]
        foot = lambda i: cut(m)[i].info["at"][1] + cut(m)[i].height
        anim(n, f"walk_{d}", many([([i], foot(i)) for i in w], side), 7)
        anim(n, f"idle_{d}", many([([w[0]], foot(w[0]))], side), 1)
        anim(n, f"wait_{d}", many([wait], side), 6)
        anim(n, f"attack_{d}", many([blow], side), 24, "Once")
        still = many([([w[0]], foot(w[0]))], side)[0]
        anim(n, f"charge_{d}", [glow(still, c, on) for c, on in (((248, 184, 40), 0), ((248, 224, 56), 0), ((248, 248, 96), 1), ((248, 224, 56), 1))], 14)
        anim(n, f"drill_{d}", many([drill] if drill[1] else [([i], foot(i)) for i in drill[0]], side), 18)
    anim(n, "hurt_down", many([([303], 838)]), 1)


WALK = {"down": [(x, 128) for x in (30, 72, 113, 154, 195, 236)], "side": [(x, 85) for x in (26, 58, 92, 125, 158, 190)], "up": [(x, 38) for x in (30, 72, 113, 154, 195, 236)]}


def feet(im, a):
    """Ou sont les pieds : sous le casque blanc et la cape grise, pas sous la lame."""
    c = np.array(im)
    k = rgb24(c)
    body_ = np.isin(k, [0x63716b, 0x314139, 0x606860, 0x404840]) & (c[..., 3] > 0)
    if body_.sum() < 20:
        body_ = c[..., 3] > 0
    ys, xs = np.nonzero(body_)
    return int(round(np.median(xs))), (ys.max() + 3 - im.height if a == "strike_down" else 0)


def wrath(anim, low):
    """La colere de Vaati : le corps, l'oeil dans sa gueule, ses quatre perles ; et ses deux bras."""
    m = "Vaati's Wrath"
    a = Image.fromarray(sheet(m))
    pearl = piece(m, 172, 265)
    iris = crop(a, (910, 2, 926, 16))

    def face(im, plate, pearls=True):
        o = Image.new("RGBA", (im.width + 20, im.height + 30))
        cx = 10 + im.width // 2
        back = plate if plate else Image.new("RGBA", (34, 18), (0xe0, 0x38, 0x18, 255))
        o.alpha_composite(back, (cx - back.width // 2, 10 + im.height - 29))
        if not plate:
            o.alpha_composite(iris, (cx - iris.width // 2, 10 + im.height - 26))
        if pearls:
            for x, y in ((-20, 2), (-7, 7), (7, 7), (20, 2)):
                o.alpha_composite(pearl, (cx + x - pearl.width // 2, im.height - 2 + y))
        o.alpha_composite(im, (10, 10))
        l, t, r, b = o.getbbox()
        return o.crop((l, t, r, b)), cx - l, 6
    whole = [a.crop((65 * i + 1, 1, 65 * i + 64, 63)) for i in range(14)]
    whole = [crop(i, i.getbbox()) for i in whole]
    raw = np.array(Image.open(SRC / f"Minish Cap - {m}.png").convert("RGBA"))
    plates = [Image.fromarray(raw[y:y + 16, 131:163]) for y in (66, 83, 100, 117)]
    for p in plates:
        q = np.array(p)
        q[np.isin(rgb24(q), [0x1895f0, 0x0d6aab])] = (0xe0, 0x38, 0x18, 255)
        p.paste(Image.fromarray(q))
    anim("mc_vaati_wrath", "walk", [face(whole[i], None) for i in range(0, 6)], 6)
    anim("mc_vaati_wrath", "cast", [face(whole[6 + i], plates[i]) for i in range(4)], 8)
    broken = crop(a, (66, 78, 114, 130))
    anim("mc_vaati_wrath", "rest", [face(broken, plates[i], False) for i in (0, 1, 2, 3, 2, 1)], 6)
    claw = [frame_of(crop(a, (166, 207, 197, 238)))]
    anim("mc_vaati_claw", "walk", claw, 1)
    anim("mc_vaati_claw", "rest", [frame_of(crop(a, (1, 207, 32, 238)))], 1)
    for n, xs, y0, y1 in (("small", range(0, 5), 239, 254), ("big", range(0, 5), 256, 287)):
        w = 17 if n == "small" else 33
        anim("mc_vaati_arm", n, [frame_of(crop(a, (w * i, y0, w * i + w - 1, y1))) for i in xs], 8)
    anim("mc_shot_storm", "0", [frame_of(crop(a, (17 * i + 303, 290, 17 * i + 319, 306))) for i in range(4)], 12)
    anim("mc_vaati_wrath", "shock", [frame_of(crop(a, (17 * i + 200, 273, 17 * i + 216, 289))) for i in range(3)], 12)


def pack(S, tiles, spots, width=1024):
    items = []
    for s, an in S.items():
        for a, (fr, *_ ) in an.items():
            # cadre commun a l'animation, pieds au milieu et en bas : rien ne saute d'une image a l'autre
            l = max(max(fx, im.width - fx) for im, fx, _ in fr)
            low = min(dy for *_, dy in fr)
            hh = max(im.height + dy for im, _, dy in fr) - low
            strip = Image.new("RGBA", (2 * l * len(fr), hh))
            for i, (im, fx, dy) in enumerate(fr):
                strip.alpha_composite(im, (2 * l * i + l - fx, hh - im.height - dy + low))
            items.append(((s, a, len(fr)), strip))
    out, pos, x, y, row = Image.new("RGBA", (width, 4096)), {}, 0, 0, 0
    for t, at in zip(tiles, spots):
        out.paste(t, at)
    y = spots[-1][1] + 16
    # une animation tient sur une seule rangee : la forge aligne ses images sur un bas commun
    for (s, a, n), im in sorted(items, key=lambda t: -t[1].height):
        if x + im.width > width:
            x, y, row = 0, y + row, 0
        out.paste(im, (x, y))
        pos.update({(s, a, i): (x + im.width // n * i, y, im.width // n, im.height) for i in range(n)})
        x, row = x + im.width, max(row, im.height)
    return out.crop((0, 0, width, y + row)), pos


def main():
    # le decoupage de chaque planche d'images, en parallele (les cartes se prennent au cadre)
    maps = {"South Hyrule Field", "Lon Lon Ranch", "Minish Village", "Minish Forest Path", "Melari's Mine", "Castor Wilds", "Wind Shrine", "Home of the Wind Tribe",
            "Hyrule Castle", "Title Screen", "Vaati Sorcerer", "Stalfos", "Royal Crypt"}
    todo = [m for m in BG if m not in maps]
    with ProcessPoolExecutor() as p:
        _cache.update(zip(todo, p.map(cut, todo)))
    S, fld, *grounds = build()
    tiles = [fld.crop((x, y, x + 16, y + 16)) for x, y in GRASS] + sum(grounds, [])
    spots = [(16 * (i % 64), 16 * (i // 64)) for i in range(len(tiles))]
    out, pos = pack(S, tiles, spots)
    out.save(SRC / "Derived - Minish Cap.png")
    L = ["// The Minish Cap : stages du « DLC ». Genere par research/tools/gen_minish.py. Voir CREDITS.md.", "(", "    sheets: [", "        (",
         '            source: "Derived - Minish Cap.png",', "            sprites: {"]
    for s, an in S.items():
        L.append(f'                "{s}": {{')
        for a, (fr, fps, mode) in an.items():
            r = ", ".join(str(pos[s, a, i]) for i in range(len(fr)))
            low = min(dy for *_, dy in fr)
            md = "" if mode == "Loop" else f", mode: {mode}"
            L.append(f'                    "{a}": (frames: [{r}], fps: {fps}{md}, pivot: (0, {low - 1}), align: Bottom),')
        L.append("                },")
    n = len(GRASS)
    L += ["            },", "        ),", "    ],", "    tilesets: ["]
    # 7 tuiles : semees au hasard ; un carre de plus de 16 : un motif, rangee par rangee (stages::ground_index)
    for name, q in (("mc_field", spots[:n]), *((g, spots[n + 144 * i:n + 144 * (i + 1)]) for i, g in enumerate(("mc_woods", "mc_mine", "mc_marsh", "mc_valley", "mc_ruins", "mc_castle")))):
        L.append(f'        (name: "{name}", source: "Derived - Minish Cap.png", size: 16, tiles: [' + ", ".join(map(str, q)) + "]),")
    L += ["    ],", ")", ""]
    (ROOT / "data/sprites/v160_minish.ron").write_text("\n".join(L), encoding="utf-8", newline="\n")
    if len(sys.argv) > 1:
        c = Image.new("RGB", (1500, 9000), (225, 60, 170))
        d, x, y, row = ImageDraw.Draw(c), 0, 0, 0
        for s, an in S.items():
            for a, (fr, *_) in an.items():
                ims = [out.crop((p[0], p[1], p[0] + p[2], p[1] + p[3])) for p in (pos[s, a, i] for i in range(len(fr)))]
                z = 2
                w = max(sum(i.width * z + 4 for i in ims), 100)
                if x + w > 1490:
                    x, y, row = 0, y + row + 16, 0
                d.text((x, y), f"{s[3:]} {a}", fill="white")
                for i in ims:
                    i = i.resize((i.width * z, i.height * z), 0)
                    c.paste(i, (x, y + 12), i)
                    d.line((x + i.width // 2, y + 12 + i.height, x + i.width // 2, y + 15 + i.height), fill="yellow")
                    x += i.width + 4
                    row = max(row, i.height)
                x = x + 10
        g = Image.new("RGB", (16 * 24, 16 * 8))
        rng = np.random.default_rng(1)
        for ty in range(8):
            for tx in range(24):
                r = rng.random()
                g.paste(tiles[0 if r < .7 else rng.integers(1, 7)], (tx * 16, ty * 16))
        c.paste(g.resize((768, 256), 0), (0, y + row + 20))
        c.crop((0, 0, 1500, y + row + 290)).save(sys.argv[1])
    print(len(S), "sprites", out.size)


if __name__ == "__main__":
    main()
