"""Bouton « DLC » de l'ecran titre : l'illustration d'Ezlo (images de fin de The Minish Cap) et « DLC » dessine comme le
« Minish Cap » du logo : vert, lisere blanc puis or, ombre brune. Appele par gen_minish.py."""
from collections import deque

import numpy as np
from PIL import Image, ImageDraw

INK, SOFT, WHITE, GOLD, SHADE = (40, 144, 80), (144, 208, 152), (248, 248, 248), (248, 200, 80), (136, 96, 16)


# bas du bec dans le cadre d'Ezlo : son contour, et la charniere autour de laquelle il tourne
JAW = [(23, 81), (29, 71), (40, 59), (47, 55), (53, 51), (56, 54), (54, 60), (49, 70), (42, 78), (32, 82), (25, 83)]
HINGE = (54, 51)


def ezlo(sheet, h, shut=0):
    """Ezlo, le bec referme de `shut` degres, detoure de son parchemin (clair et peu colore ; le chapeau est vert, le bec jaune, l'oeil enferme), reduit a `h` de haut."""
    a = np.array(sheet.convert("RGB").crop((254, 4, 364, 156))).astype(int)
    dark = (a.sum(-1) < 330) | (a[..., 2] < 0.64 * a[..., 0])
    out = np.zeros_like(dark)
    # quatre coins, et le vide enferme sous le bec
    todo = deque([(63, 66), (0, 0), (0, a.shape[1] - 1), (a.shape[0] - 1, 0), (a.shape[0] - 1, a.shape[1] - 1)])
    while todo:
        y, x = todo.popleft()
        if 0 <= y < a.shape[0] and 0 <= x < a.shape[1] and not out[y, x] and not dark[y, x]:
            out[y, x] = True
            todo.extend(((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)))
    im = Image.fromarray(np.dstack([a, np.where(out, 0, 255)]).astype(np.uint8))
    # les taches du parchemin s'en vont : le plus gros morceau reste
    from gen_minish import alone
    im = alone(im)
    frame = im.getbbox()
    if shut:
        mask = Image.new("L", im.size)
        ImageDraw.Draw(mask).polygon(JAW, fill=255)
        none = Image.new("RGBA", im.size)
        jaw = Image.composite(im, none, mask).rotate(-shut, Image.BICUBIC, center=HINGE)
        # le haut du bec et la tete passent devant
        jaw.alpha_composite(Image.composite(none, im, mask))
        im = jaw
    im = im.crop(frame)
    p = np.array(im).astype(float)
    p[..., :3] *= p[..., 3:] / 255
    k = h / im.height
    size = (round(im.width * k), h)
    ch = [np.array(Image.fromarray(p[..., i].astype(np.float32)).resize(size, Image.BOX if k == 0.5 else Image.LANCZOS)) for i in range(4)]
    al = np.clip(ch[3], 1, 255)
    rgb = np.clip(np.dstack(ch[:3]) / al[..., None] * 255, 0, 255)
    solid = ch[3] >= 120
    # contour net : le bord garde le trait noir du dessin, pas le reflet du parchemin
    rgb[solid & grow(~np.pad(solid, 1))[1:-1, 1:-1]] *= 0.35
    return Image.fromarray(np.dstack([rgb, np.where(solid, 255, 0)]).astype(np.uint8))


def grow(m, diag=False):
    p = np.pad(m, 1)
    r = p[1:-1, 1:-1] | p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]
    if diag:
        r = r | p[:-2, :-2] | p[2:, 2:] | p[:-2, 2:] | p[2:, :-2]
    return r


def glyph(c):
    """Une lettre : formes a 16 fois la taille, reduites ; bord doux en vert clair, comme dans le logo."""
    k, w, h = 16, 24, 28
    im = Image.new("L", (w * k, h * k))
    d = ImageDraw.Draw(im)
    x0 = {"d": 4, "l": 18.6, "c": 30.5}[c]
    z = 1.14
    at = lambda x, y: ((3 + (x - x0) * z) * k, (3 + (y - 3.4) * z) * k)
    s = lambda *p: [at(*q) for q in p]
    box = lambda x0, y0, x1, y1: (*at(x0, y0), *at(x1, y1))
    if c == "d":
        # panse, creux, puis jambage evase
        d.pieslice(box(-3.6, 5, 16.4, 20), -90, 90, fill=255)
        d.pieslice(box(-1, 7.6, 13.2, 17.6), -90, 90, fill=0)
        d.rectangle((0, 0, at(6.4, 0)[0], h * k), fill=0)
        d.polygon(s((4, 5), (7.5, 5), (7.5, 8), (4.6, 7.2)), fill=255)
        d.polygon(s((4, 20), (7.5, 20), (7.5, 17.4), (4.6, 17.8)), fill=255)
        d.polygon(s((4.2, 5), (8.4, 5), (8.2, 12), (8.5, 20), (4, 20), (4.6, 12)), fill=255)
    elif c == "l":
        # jambage evase en haut, pied releve
        d.polygon(s((18.6, 4), (23.2, 3.6), (22.8, 12), (23, 17), (27, 16.8), (29, 14.6), (28.8, 20), (18.8, 20), (19.2, 12)), fill=255)
    else:
        # grand arc ouvert, pointe en haut a droite
        d.ellipse(box(30.5, 3.4, 47, 21.6), fill=255)
        d.ellipse(box(34.4, 6.4, 49.5, 18.4), fill=0)
        d.polygon(s((43, 11), (50, 7), (50, 18), (43, 15)), fill=0)
        d.polygon(s((41.5, 3.6), (45.4, 5), (44.6, 9.6), (41.6, 6.8)), fill=255)
    a = np.array(im.resize((w, h), Image.BOX)) / 255
    full, half = a >= 0.62, a >= 0.28
    ring = grow(half, True)
    gold = grow(ring)
    out = np.zeros((h, w, 4), np.uint8)
    for dy, dx in ((1, 0), (1, 1), (2, 1)):
        out[dy:, dx:][gold[:h - dy, :w - dx]] = (*SHADE, 255)
    for m, col in ((gold, GOLD), (ring, WHITE), (half, SOFT), (full, INK)):
        out[m] = (*col, 255)
    if c == "d":
        # le creux de la lettre est un vrai trou, borde de blanc
        eye = np.zeros_like(half)
        eye[8:20, 5:15] = ~half[8:20, 5:15]
        eye &= ~grow(half)
        eye[:, 14:] = False
        out[eye] = 0
    return Image.fromarray(out)


def art(sheet, h=64):
    """{animation: images}, toutes sur le meme cadre : le chapeau (bec ferme, a demi, ouvert) et les trois lettres."""
    size = (58, h + 10)
    out = {"hat": []}
    for shut in (20, 10, 0):
        e = ezlo(sheet, h, shut)
        im = Image.new("RGBA", size)
        # le bas du chapeau s'arrete derriere les lettres : rien ne depasse dans l'ouverture du C
        im.alpha_composite(e, ((size[0] - e.width) // 2 + 1, 0))
        im.paste((0, 0, 0, 0), (34, h - 7, *size))
        out["hat"].append(im)
    x = 0
    for c in "dlc":
        g = glyph(c)
        x0, _, x1, _ = g.getbbox()
        im = Image.new("RGBA", size)
        im.alpha_composite(g.crop((x0, 0, x1, g.height)), (x, size[1] - g.height + 1))
        out[c] = [im]
        x += x1 - x0 - 2
    print("lettres :", x + 2, "de large")
    return out


if __name__ == "__main__":
    import sys
    o = art(Image.open("assets/source/Minish Cap - Credits Art.png"))
    c = Image.new("RGB", (58 * 8 * 3 + 40, 74 * 8), (104, 120, 176))
    for i, hat in enumerate(o["hat"]):
        for g in "dlc":
            hat.alpha_composite(o[g][0])
        z = hat.resize((58 * 8, 74 * 8), 0)
        c.paste(z, (i * (58 * 8 + 20), 0), z)
    c.save(sys.argv[1])
