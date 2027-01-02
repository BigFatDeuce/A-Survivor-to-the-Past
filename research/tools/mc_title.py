"""Ecran titre des stages du « DLC » : le decor large de The Minish Cap, son epee, son logo, la souche magique et « PLAY ».
Appele par gen_minish.py.

« Minish Cap - Title Screen (wide).png » (400 x 240) est l'ecran complet ; la planche « Title Screen » en a les pieces, du
meme dessin mais dans d'autres teintes. Le decor cache par l'epee, le logo et le copyright vient de la planche, dans les
teintes de l'ecran large, apprises la ou les deux se voient."""
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np
from PIL import Image

SRC = Path(__file__).resolve().parents[2] / "assets/source"
SKY = 0x70D8F8
# coin de chaque piece dans l'ecran large
BG_AT, SWORD_AT, LOGO_AT = (80, 40), (104, 63), (114, 47)
# « PLAY » dans les lettres de « PRESS START » : P et A de la planche, L et Y de la meme plume
L_ = ["#####...", "#####...", ".##.....", ".##.....", ".##.....", ".##.....", ".##.....", ".##.....", ".#######", ".#######"]
Y_ = ["###..###", "###..###", ".##..##.", ".##..##.", ".######.", "..####..", "...##...", "...##...", "...##...", "...##..."]
BANDS = [(216, 240, 8), (192, 240, 56), (160, 240, 112), (128, 232, 160), (104, 224, 216)]


def key(a):
    a = a.astype(int)
    return a[..., 0] << 16 | a[..., 1] << 8 | a[..., 2]


def rgb(k):
    return (k >> 16, k >> 8 & 255, k & 255)


def grow(m, n=1):
    for _ in range(n):
        p = np.pad(m, 1)
        m = p[1:-1, 1:-1] | p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]
    return m


def learn(src, wide, where):
    """Teinte de l'ecran large la plus frequente pour chaque teinte de la planche."""
    votes = defaultdict(Counter)
    for a, b in zip(src[where].tolist(), wide[where].tolist()):
        votes[a][b] += 1
    return {a: c.most_common(1)[0][0] for a, c in votes.items()}


def pieces():
    sheet = key(np.array(Image.open(SRC / "Minish Cap - Title Screen.png").convert("RGB")))
    full = np.array(Image.open(SRC / "Minish Cap - Title Screen (wide).png").convert("RGB"))
    wide = key(full)
    out = {}
    gone, front = np.zeros(wide.shape, bool), np.zeros(wide.shape, bool)
    x, y = LOGO_AT
    front[y:y + 88, x:x + 167] = sheet[447:535, 285:452] != SKY
    for name, (x, y), part in (("sword", SWORD_AT, sheet[236:334, 273:464]), ("logo", LOGO_AT, sheet[447:535, 285:452])):
        m = part != SKY
        h, w = m.shape
        seen = wide[y:y + h, x:x + w]
        # la lame se voit surtout par sa pointe : une teinte toujours cachee prend celle de sa voisine la plus proche
        tint = learn(part, seen, m if name == "logo" else m & ~front[y:y + h, x:x + w])
        for a in set(part[m].tolist()) - set(tint):
            tint[a] = tint[min(tint, key=lambda b: sum(abs(p - q) for p, q in zip(rgb(a), rgb(b))))]
        im = np.zeros((h, w, 4), np.uint8)
        for a, b in tint.items():
            im[m & (part == a)] = (*rgb(b), 255)
        out[name] = (Image.fromarray(im), (x, y))
        gone[y:y + h, x:x + w] |= m
    return sheet, full, wide, out, gone


def upscale(m):
    """Scale2x : des lettres deux fois plus grandes aux bords adoucis, sans flou."""
    p = np.pad(m, 1)
    e, a, b, c, d = p[1:-1, 1:-1], p[:-2, 1:-1], p[1:-1, 2:], p[1:-1, :-2], p[2:, 1:-1]
    r = np.zeros((m.shape[0] * 2, m.shape[1] * 2), bool)
    r[::2, ::2] = np.where((c == a) & (c != d) & (a != b), a, e)
    r[::2, 1::2] = np.where((a == b) & (a != c) & (b != d), b, e)
    r[1::2, ::2] = np.where((d == c) & (d != b) & (c != a), c, e)
    r[1::2, 1::2] = np.where((b == d) & (b != a) & (d != c), b, e)
    return r


def scene():
    """Decor large sans logo : a l'ombre, puis sous ses rayons (le jeu passe doucement de l'un a l'autre) ; epee ; logo."""
    sheet, full, wide, out, gone = pieces()
    gone[178:204, 146:254] |= grow(np.isin(wide[178:204, 146:254], [0xF6F6F6, 0x202029, 0x414052]), 1)  # le copyright
    gone[57:66, 262:277] = gone[115:124, 270:286] = True  # les deux « TM »
    x, y = BG_AT
    at = np.s_[y:y + 160, x:x + 240]
    bg, ray, seen, free = sheet[24:184, 251:491], sheet[24:184, 6:246], wide[at], ~gone[at]
    base = learn(bg, seen, free & (ray == SKY))
    plain = np.vectorize(lambda c: base.get(c, 0))(bg)
    # teinte sous un rayon, selon celle du decor et celle du rayon ; et l'inverse, pour les cotes que la planche n'a pas
    pair = plain << 24 | ray
    lit = learn(pair, seen, free & (ray != SKY))
    back = defaultdict(Counter)
    for a, b in zip(plain[free & (ray != SKY)].tolist(), seen[free & (ray != SKY)].tolist()):
        back[b][a] += 1
    shade = {b: c.most_common(1)[0][0] for b, c in back.items() if b not in base.values()}

    def under(p):
        if p in lit:
            return lit[p]
        near = [(abs((q & 0xFFFFFF) - (p & 0xFFFFFF)), v) for q, v in lit.items() if q >> 24 == p >> 24]
        return min(near)[1] if near else p >> 24

    bright = wide.copy()
    fill = np.vectorize(lambda p, r, c: c if r == SKY else under(p))(pair, ray, plain)
    bright[at] = np.where(gone[at], fill, seen)
    dark = np.vectorize(lambda c: shade.get(c, c))(bright)
    dark[at] = np.where(gone[at], plain, dark[at])
    img = lambda k: Image.fromarray(np.dstack([k >> 16, k >> 8 & 255, k & 255]).astype(np.uint8)).convert("RGBA")
    return img(dark), img(bright), out["sword"][0], out["logo"][0]


def play():
    """« PLAY » en lettres de « PRESS START », deux fois plus grandes : cinq bandes de vert, lisere blanc, ombre grise."""
    a = np.array(Image.open(SRC / "Minish Cap - Title Screen.png").convert("RGB")).astype(int)
    letter = lambda x, w: np.isin(key(a[191:201, 326 + x:326 + x + w]), [c[0] << 16 | c[1] << 8 | c[2] for c in BANDS])
    a_ = letter(61, 9)
    a_[:4, :2] = False  # la barre du T voisin
    word = [letter(4, 7), np.array([[c == "#" for c in r] for r in L_]), a_, np.array([[c == "#" for c in r] for r in Y_])]
    big = [upscale(np.pad(m, 1)) for m in word]
    h, gap = big[0].shape[0], 1
    m = np.zeros((h + 6, sum(b.shape[1] for b in big) + gap * 3 + 8), bool)
    x = 3
    for b in big:
        m[2:2 + h, x:x + b.shape[1]] |= b
        x += b.shape[1] + gap
    edge = grow(grow(m), 1)
    low = np.zeros_like(edge)
    low[2:, 1:] = edge[:-2, :-1]
    im = np.zeros((*m.shape, 4), np.uint8)
    im[low] = (96, 96, 104, 255)
    im[edge] = (248, 248, 248, 255)
    ys = np.nonzero(m.any(1))[0]
    for y in range(ys[0], ys[-1] + 1):
        im[y][m[y]] = (*BANDS[min(4, (y - ys[0]) // 4)], 255)
    im = Image.fromarray(im)
    return im.crop(im.getbbox())


def portal():
    """L'interieur d'une souche magique, ou l'on rapetisse."""
    return Image.open(SRC / "Minish Cap - Minish Portals.png").convert("RGBA").crop((0, 329, 240, 649))


def clear(im, bg):
    """Fond de cette couleur retire, seulement celui qui touche le bord."""
    a = np.array(im.convert("RGBA"))
    free = key(a) == bg
    o = np.zeros_like(free)
    o[0], o[-1], o[:, 0], o[:, -1] = free[0], free[-1], free[:, 0], free[:, -1]
    while True:
        q = grow(o) & free
        if (q == o).all():
            break
        o = q
    a[o] = 0
    return Image.fromarray(a)


def chest():
    """Grand coffre : ferme, puis son couvercle qui se leve, tous poses sur le meme sol."""
    s = Image.open(SRC / "Minish Cap - Bound Chest.png")
    return [clear(s.crop((x, 1, x + 32, 52)), 0xFFFFFF) for x in (69, 102, 135, 168, 201)]


def small_chest():
    """Petit coffre, ferme puis ouvert : les deux tuiles de la planche, leur trait noir refait tout autour."""
    s = Image.open(SRC / "Minish Cap - Vaati's Arms.png")
    out = []
    for x in (128, 144):
        im = clear(s.crop((x, 309, x + 16, 325)), 0x000000)
        a = np.array(im)
        full = np.zeros((18, 18, 4), a.dtype)
        full[1:17, 1:17] = a
        on = full[..., 3] > 0
        near = on.copy()
        near[1:] |= on[:-1]
        near[:-1] |= on[1:]
        near[:, 1:] |= on[:, :-1]
        near[:, :-1] |= on[:, 1:]
        full[near & ~on] = (0, 0, 0, 255)
        # le trait du bas passe aussi sous le fermoir
        low = np.nonzero(full[..., 3].any(1))[0].max()
        xs = np.nonzero(full[low, :, 3])[0]
        full[low, xs.min():xs.max() + 1] = (0, 0, 0, 255)
        im = Image.fromarray(full)
        out.append(im.crop((0, 0, 18, im.getbbox()[3])))
    return out


def elements():
    """Les quatre elements : terre, feu, eau, vent."""
    s = Image.open(SRC / "Minish Cap - Items.png")
    ims = [clear(s.crop((x, 233, x + 18, 251)), 0xC0C0FF) for x in (373, 337, 355, 319)]
    return [im.crop(im.getbbox()) for im in ims]


def window():
    """Vitrail du heros, entier. La planche coupe l'arche a plat en haut : les 6 rangees qui manquent (le lisere) suivent la courbe du
    reste du bord, avec les couleurs de la colonne voisine."""
    s = Image.open(SRC / "Minish Cap - Stained Glass.png")
    im = clear(s.crop((134, 109, 360, 228)), 0x709AD1)
    im = im.crop(im.getbbox())
    w = Image.new("RGBA", (im.width, im.height + 6))
    w.paste(im, (0, 6))
    edge = [(0, 0, 40), (0, 0, 128), (0, 0, 128), (0, 0, 64), (0, 0, 0), (16, 24, 16)]
    row = np.nonzero(np.array(im)[0, :, 3])[0]
    mid = (row[0] + row[-1]) / 2
    for x in range(im.width):
        top = round((x - mid) ** 2 / 252)
        for y in range(top, 6):
            w.putpixel((x, y), (*edge[y - top], 255))
    return w


def glass(n=34):
    """Vitrail du heros, casse en `n` eclats : (image, milieu, bas) de chacun, depuis le milieu du vitrail (table GLASS de `vaatiend.rs`)."""
    a = np.array(window())
    h, w = a.shape[:2]
    rng = np.random.default_rng(4)
    pts = []
    while len(pts) < n:
        p = (rng.integers(6, h - 4), rng.integers(6, w - 6))
        if a[p][3] and all((p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2 > 19 ** 2 for q in pts):
            pts.append(p)
    yy, xx = np.mgrid[:h, :w]
    near = np.argmin([(yy - y) ** 2 + (xx - x) ** 2 for y, x in pts], 0)
    out = []
    for k in range(n):
        b = a.copy()
        b[near != k] = 0
        e = Image.fromarray(b)
        x0, y0, x1, y1 = e.getbbox()
        out.append((e.crop((x0, y0, x1, y1)), x0 + (x1 - x0) // 2 - w // 2, y1 - h // 2))
    return out


if __name__ == "__main__":
    import sys
    dark, bright, sword, logo = scene()
    w = Image.new("RGBA", (1220, 740), (120, 120, 120, 255))
    w.paste(dark, (0, 0)); w.paste(bright, (410, 0))
    full = bright.copy()
    full.alpha_composite(sword, SWORD_AT); full.alpha_composite(logo, LOGO_AT)
    b = play()
    full.alpha_composite(b, (200 - b.width // 2, 178))
    w.paste(full.resize((800, 480), 0), (0, 250))
    w.alpha_composite(b.resize((b.width * 4, b.height * 4), 0), (840, 300))
    w.save(sys.argv[1]); print(b.size)
