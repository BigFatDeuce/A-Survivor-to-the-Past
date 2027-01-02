"""Titre du site, dans l'esprit de l'ecran titre du jeu : lettres de pierre rouge au filet creme, epee plantee a la place du
I de SURVIVOR, plaques d'or derriere. Tout est dessine ici, point par point (aucune image reprise).

`save(dossier)` ecrit title.png (le titre entier), title_parts.png (ses quatre couches l'une sous l'autre : or, lettres
rouges, seconde ligne, epee ; elles s'assemblent a l'ouverture de la page), glint.png (les eclats) et gleam.png (la lame eclairee).

Usage : python research/tools/site_title.py   (vers research/site/ ; a refaire seulement si le titre change)
"""
import random
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
SS = 12  # formes calculees 12 fois plus grandes, puis ramenees au point


def rgba(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5)) + (255,)


def quad(a, c, b, n=10):
    return [tuple((1 - t) ** 2 * a[i] + 2 * (1 - t) * t * c[i] + t * t * b[i] for i in (0, 1)) for t in (k / n for k in range(1, n + 1))]


def cubic(a, c, d, b, n=16):
    return [tuple((1 - t) ** 3 * a[i] + 3 * (1 - t) ** 2 * t * c[i] + 3 * (1 - t) * t * t * d[i] + t ** 3 * b[i] for i in (0, 1)) for t in (k / n for k in range(1, n + 1))]


# ---------------------------------------------------------------- lettres : des listes de contours (points, plein ou creux)
class Pen:
    """H hauteur, T gros trait, t trait fin, o debord de l'empattement, p epaisseur de sa pointe, b hauteur de son conge."""

    def __init__(s, H, T, t, o, p, b):
        s.H, s.T, s.t, s.o, s.p, s.b = H, T, t, o, p, b

    def stem(s, x, w, top=(1, 1), bot=(1, 1)):
        o, p, b, y1, a, c = s.o, s.p, s.b, s.H, x, x + w
        P = [(a - o * top[0], 0), (c + o * top[1], 0)]
        if top[1]:
            P += [(c + o, p)] + quad((c + o, p), (c + .6, p + .6), (c, b))
        if bot[1]:
            P += [(c, y1 - b)] + quad((c, y1 - b), (c + .6, y1 - p - .6), (c + o, y1 - p))
        P += [(c + o * bot[1], y1), (a - o * bot[0], y1)]
        if bot[0]:
            P += [(a - o, y1 - p)] + quad((a - o, y1 - p), (a - .6, y1 - p - .6), (a, y1 - b))
        if top[0]:
            P += [(a, b)] + quad((a, b), (a - .6, p + .6), (a - o, p))
        return P


def S(k, W):
    H, T, t, h = k.H, k.T, k.t, k.H * .33
    P = [(W - 1.5, 0), (W - 1.5, h), (W - 3.2, h)]
    P += cubic(P[-1], (W - 5, h * .52), (W * .68, t), (W * .5, t))
    P += cubic(P[-1], (W * .36, t), (T, t + H * .04), (T, H * .22))
    P += cubic(P[-1], (T, H * .36), (W * .62, H * .38), (W * .82, H * .47))
    P += cubic(P[-1], (W * .95, H * .53), (W, H * .62), (W, H * .72))
    P += cubic(P[-1], (W, H * .92), (W * .74, H), (W * .5, H))
    P += cubic(P[-1], (W * .34, H), (W * .2, H - .6), (W * .14, H - 1.4))
    P += [(1.5, H), (1.5, H - h), (3.2, H - h)]
    P += cubic(P[-1], (5, H - h * .52), (W * .32, H - t), (W * .5, H - t))
    P += cubic(P[-1], (W * .64, H - t), (W - T, H - t - H * .04), (W - T, H * .77))
    P += cubic(P[-1], (W - T, H * .63), (W * .38, H * .62), (W * .18, H * .52))
    P += cubic(P[-1], (W * .05, H * .46), (0, H * .37), (0, H * .28))
    P += cubic(P[-1], (0, H * .08), (W * .26, 0), (W * .5, 0))
    P += cubic(P[-1], (W * .66, 0), (W * .8, .6), (W * .86, 1.4))
    return [(P, 1)]


def U(k, W):
    H, T, t, o = k.H, k.T, k.t + 1.5, k.o
    a, b, c, d = o, o + T, W - o - t, W - o
    P = [(0, 0), (b + o, 0), (b + o, k.p)] + quad((b + o, k.p), (b + .6, k.p + .6), (b, k.b))
    P += [(b, H * .66)] + cubic((b, H * .66), (b, H * .86), (b + 3, H - k.t), (W * .54, H - k.t))
    P += cubic(P[-1], (c - 2, H - k.t), (c, H * .84), (c, H * .66))
    P += [(c, k.b)] + quad((c, k.b), (c - .6, k.p + .6), (c - o, k.p)) + [(c - o, 0), (W, 0), (W, k.p)] + quad((W, k.p), (d + .6, k.p + .6), (d, k.b))
    P += [(d, H * .64)] + cubic((d, H * .64), (d, H * .9), (W * .74, H), (W * .5, H))
    P += cubic(P[-1], (W * .2, H), (a, H * .9), (a, H * .64)) + [(a, k.b)] + quad((a, k.b), (a - .6, k.p + .6), (0, k.p))
    return [(P, 1)]


def bowl(k, x, W, y1):
    t, m, w = k.t, y1 / 2, W - k.T + .5
    out = [(x, 0), (W * .6, 0)] + cubic((W * .6, 0), (W * .9, 0), (W, m * .45), (W, m)) + cubic((W, m), (W, y1 - m * .45), (W * .9, y1), (W * .6, y1)) + [(x, y1)]
    hole = [(x, t), (W * .54, t)] + cubic((W * .54, t), (w - 1, t), (w, m * .62), (w, m)) + cubic((w, m), (w, y1 - m * .62), (w - 1, y1 - t), (W * .54, y1 - t)) + [(x, y1 - t)]
    return [(out, 1), (hole, 0)]


def R(k, W):
    H, T, o, y, x = k.H, k.T, k.o, k.H * .56, W * .42
    leg = [(x, y - k.t + .5), (x + T * .9, y - 1.5)] + cubic((x + T * .9, y - 1.5), (W * .8, H * .72), (W * .86, H * .9), (W + 2.5, H - k.p - .5)) + [(W + 2.5, H), (W - T * .72, H)]
    leg += cubic((W - T * .72, H), (W * .62, H * .92), (W * .56, H * .7), (x, y - k.t + .5))
    return bowl(k, o + T - .5, W - 2.5, y) + [(leg, 1), (k.stem(o, T, (1, 0)), 1)]


def P_(k, W):
    return bowl(k, k.o + k.T - .5, W, k.H * .58) + [(k.stem(k.o, k.T, (1, 0)), 1)]


def V(k, W):
    H, T, t, o, m = k.H, k.T, k.t + .5, k.o, W * .52
    a, b, c, d = o, o + T + 1, W - o - t, W - o
    thick = [(a, k.b * .7), (a, 0), (b, 0), (b, k.b * .7), (m + 2.6, H - T * .9), (m + 1.2, H + 1), (m - 2.2, H + 1)]
    thin = [(c, 0), (d, 0), (d, k.b * .7), (m + 1.2, H + 1), (m - 2, H + 1), (m + 1, H - T * .9), (c, k.b * .7)]
    s1 = [(0, 0), (b + o, 0), (b + o, k.p)] + quad((b + o, k.p), (b + .8, k.p + .6), (b + 1, k.b)) + [(a + 1.2, k.b)] + quad((a + 1.2, k.b), (a, k.p + .6), (0, k.p))
    s2 = [(c - o, 0), (W, 0), (W, k.p)] + quad((W, k.p), (d, k.p + .6), (d - 1.2, k.b)) + [(c - 1, k.b)] + quad((c - 1, k.b), (c - .8, k.p + .6), (c - o, k.p))
    return [(thick, 1), (thin, 1), (s1, 1), (s2, 1)]


def O(k, W):
    def oval(x0, y0, x1, y1, f):
        cx, cy, a, b = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2, (y1 - y0) / 2
        q = [(cx, y0), (cx + a * f, y0), (x1, cy - b * f), (x1, cy), (x1, cy + b * f), (cx + a * f, y1), (cx, y1), (cx - a * f, y1), (x0, cy + b * f), (x0, cy), (x0, cy - b * f), (cx - a * f, y0), (cx, y0)]
        return [q[0]] + [p for i in (0, 3, 6, 9) for p in cubic(*q[i:i + 4])]
    return [(oval(0, 0, W, k.H, .62), 1), (oval(k.T, k.t, W - k.T, k.H - k.t, .57), 0)]


def A(k, W):
    H, T, t, o, m, y = k.H, k.T, k.t, k.o, W * .47, k.H * .62
    f = H - k.b * .7
    thin = [(m - 1.5, -1), (m + 2.5, -1), (o + t + 1.5, f), (o + t + 1.5, H), (o + .5, H), (o + .5, f)]
    thick = [(m - 2, -1), (m + 3, -1), (W - o - .5, f), (W - o - .5, H), (W - o - T - 1, H), (W - o - T - 1, f)]
    bar = [(W * .24, y), (W * .72, y), (W * .72, y + t * .9), (W * .24, y + t * .9)]
    e, g = o * 2 + t + 1.5, W - 2 * o - T - .5
    s1 = [(0, H), (0, H - k.p)] + quad((0, H - k.p), (o + 1, H - k.p - .6), (o + 2, H - k.b)) + [(o + t + .6, H - k.b)] + quad((o + t + .6, H - k.b), (o + t + 1.4, H - k.p - .6), (e, H - k.p)) + [(e, H)]
    s2 = [(g, H), (g, H - k.p)] + quad((g, H - k.p), (g + o - .5, H - k.p - .6), (g + o - 1.1, H - k.b)) + [(W - o - 1.6, H - k.b)] + quad((W - o - 1.6, H - k.b), (W - o, H - k.p - .6), (W, H - k.p)) + [(W, H)]
    return [(thin, 1), (thick, 1), (bar, 1), (s1, 1), (s2, 1)]


def T_(k, W):
    T, t, h, e = k.T, k.t, k.H * .3, 6 * k.T / 11 + 2
    bar = [(0, 0), (W, 0), (W, h), (W - 1.4, h)] + quad((W - 1.4, h), (W - 2.4, t + .4), (W - e, t)) + [(e, t)] + quad((e, t), (2.4, t + .4), (1.4, h)) + [(0, h)]
    return [(bar, 1), (k.stem((W - T) / 2, T, (0, 0)), 1)]


def H_(k, W):
    T, o, y = k.T, k.o, k.H * .45
    return [(k.stem(o, T), 1), (k.stem(W - o - T, T), 1), ([(o, y), (W - o, y), (W - o, y + k.t), (o, y + k.t)], 1)]


def E_(k, W):
    H, t, o, h, y, n = k.H, k.t, k.o, k.H * .3, k.H * .45, k.H * .08
    top = [(o, 0), (W - 1, 0), (W - 1, h), (W - 2.2, h)] + quad((W - 2.2, h), (W - 3, t + .4), (W * .62, t)) + [(o, t)]
    bot = [(o, H), (W, H), (W + .4, H - h), (W - 1, H - h)] + quad((W - 1, H - h), (W - 2.4, H - t - .4), (W * .62, H - t)) + [(o, H - t)]
    mid = [(o, y), (W * .66, y), (W * .66, y - n), (W * .76, y - n), (W * .76, y + t + n), (W * .66, y + t + n), (W * .66, y + t), (o, y + t)]
    return [(k.stem(o, k.T, (1, 0), (1, 0)), 1), (top, 1), (bot, 1), (mid, 1)]


GLYPH = {"S": S, "U": U, "R": R, "V": V, "O": O, "A": A, "T": T_, "H": H_, "E": E_, "P": P_}


def cut(w, h, shapes, pad=0):
    im = Image.new("L", (w * SS, h * SS), 0)
    d = ImageDraw.Draw(im)
    for pts, full in shapes:
        d.polygon([((x + pad) * SS, (y + pad) * SS) for x, y in pts], fill=255 * full)
    return im.resize((w, h), Image.BOX).point(lambda v: 255 if v >= 128 else 0)


def at(m):
    p, (w, h) = m.load(), m.size
    return lambda x, y: 0 <= x < w and 0 <= y < h and p[x, y] > 0


def grow(m, corners=True):
    o = m.copy()
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)) + (((1, 1), (-1, -1), (1, -1), (-1, 1)) if corners else ()):
        o = ImageChops.lighter(o, ImageChops.offset(m, dx, dy))
    return o


# ---------------------------------------------------------------- matieres
REDS = [rgba(c) for c in ("#a31a1a", "#7a1008", "#db3a22", "#c02a1c", "#5e0804")]


def stone(m, seed):
    """Pierre rouge : deux contours bordeaux, filet creme en haut a gauche, saumon en bas a droite, grain au milieu."""
    (w, h), rnd = m.size, random.Random(seed)
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    q, on, near, far = out.load(), at(m), at(grow(m)), at(grow(grow(m), False))
    for y in range(h):
        x, tone = 0, []
        while len(tone) < w:
            r = rnd.random()
            tone += [0 if r < .50 else 1 if r < .70 else 2 if r < .86 else 3 if r < .97 else 4] * rnd.choice((1, 1, 2, 2, 3))
        for x in range(w):
            if on(x, y):
                lit, dim = not on(x, y - 1) or not on(x - 1, y), not on(x, y + 1) or not on(x + 1, y)
                q[x, y] = rgba("#fcecc4") if lit else rgba("#f68866") if dim else REDS[tone[x]]
            elif near(x, y):
                q[x, y] = rgba("#480404")
            elif far(x, y):
                q[x, y] = rgba("#a81818")
    return out


def ivory(m, _):
    """Seconde ligne : creme cerne de nuit, comme le titre du menu du jeu."""
    w, h = m.size
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    q, on, near = out.load(), at(m), at(grow(m))
    top, _, foot = m.getbbox()[1::1]
    for y in range(h):
        for x in range(w):
            if on(x, y):
                k = (y - top) / (foot - 1 - top)
                q[x, y] = rgba("#d89c68" if not on(x + 1, y) and not on(x, y + 1) else "#fffdf0" if k < .36 else "#fcecc4" if k < .74 else "#f0c890")
            elif near(x, y) or near(x, y - 1) or near(x, y - 2):
                q[x, y] = rgba("#10103a")
    return out


def word(items, k, paint, gap):
    """items : (lettre, largeur), ou un nombre pour un espace. Rend l'image (6 points de marge) et la largeur."""
    x, put = 0, []
    for it in items:
        if isinstance(it, tuple):
            put.append((*it, x))
            x += it[1] + gap
        else:
            x += it
    out = Image.new("RGBA", (int(x - gap) + 14, int(k.H) + 14), (0, 0, 0, 0))
    for n, (c, w, px) in enumerate(put):
        out.alpha_composite(paint(cut(w + 13, int(k.H) + 13, GLYPH[c](k, w), 6), n), (int(px), 0))
    return out, x - gap


STEEL = ["#dce4ff", "#a4acf0", "#8f94e4", "#6460c8", "#4c46b4", "#38309c"]


def metal(out, m, ramp):
    """Clair en haut a gauche, sombre en bas a droite, des bandes franches entre les deux."""
    q, on, (_, y0, _, y1) = out.load(), at(m), m.getbbox()
    for y in range(y0, y1):
        for x in range(m.width):
            if on(x, y):
                k = (y - y0) / (y1 - y0)
                lit, dim = not on(x, y - 1) or not on(x - 1, y) and k < .6, not on(x, y + 1) or not on(x + 1, y)
                q[x, y] = rgba(ramp[0] if lit else ramp[-1] if dim else ramp[1 + int(k * (len(ramp) - 2))])


def sword(hilt, length):
    """Garde en croissant, poignee rouge, pierre d'or. hilt : hauteur au-dessus des lettres. Rend l'image et son axe."""
    W, H, bw = 65, hilt + length + 4, 5.5
    c, ci, g, top, tip = W / 2, W // 2, hilt - 9, hilt - 3, hilt + length + 2
    both = lambda pts: [(pts, 1), ([(W - x, y) for x, y in pts], 1)]
    wing = [(c - 1, g - 3), (c + 7, g - 3)] + cubic((c + 7, g - 3), (c + 14, g - 3), (c + 20, g - 6), (c + 23, g - 14)) + [(c + 25, g - 15)]
    wing += cubic((c + 25, g - 15), (c + 29, g - 6), (c + 24, g + 5), (c + 11, g + 6)) + [(c + 8, g + 9), (c - 1, g + 10)]
    blade = cut(W, H, both([(c, top), (c + bw, top), (c + bw, tip - 17), (c + bw * .62, tip - 7), (c, tip)]))
    guard, grip = cut(W, H, both(wing)), cut(W, H, both([(c, 8), (c + 3.5, 8), (c + 3.5, g), (c, g)]))
    knob = cut(W, H, both([(c, .5), (c + 2.5, .5), (c + 5.5, 3.5), (c + 5.5, 6.5), (c + 2.5, 9.5), (c, 9.5)]))
    ring = cut(W, H, both([(c, g - 6), (c + 5.5, g - 6), (c + 5.5, g - 2), (c, g - 2)]))
    whole = blade
    for m in (guard, grip, knob, ring):
        whole = ImageChops.lighter(whole, m)
    out = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    q, edge, on, red = out.load(), at(grow(whole)), at(blade), at(grip)
    for y in range(H):
        for x in range(W):
            d = x - ci
            if on(x, y):
                shade = y < g + 14 - abs(d) // 2  # ombre de la garde
                if abs(d) <= 1 and y < tip - 26 + abs(d) * -3:
                    col = ("#4c46b4", "#38309c", "#5a55c0")[d + 1] if shade else ("#8f94e4", "#38309c", "#6460c8")[d + 1]
                elif d < 0:
                    col = "#a4acf0" if shade else "#ffffff" if not on(x - 1, y) else "#e4ecff" if d < -3 else "#c8d0fc"
                else:
                    col = "#6460c8" if shade else "#fce8a0" if not on(x + 1, y) else "#8f94e4" if d > 3 else "#a8b0f0"
                q[x, y] = rgba(col)
            elif red(x, y):
                s = (y * 2 + x) % 8
                q[x, y] = rgba("#7c0a14" if not red(x + 1, y) else "#5c0610" if s < 2 else "#e84030" if s < 4 and d < 1 else "#b41420")
            elif edge(x, y):
                q[x, y] = rgba("#120c40")
    metal(out, ring, ["#c8d0fc", "#8f94e4", "#6460c8", "#38309c"])
    metal(out, guard, STEEL)
    metal(out, knob, ["#dce4ff", "#a4acf0", "#6460c8", "#4c46b4", "#38309c"])
    for cy, r in ((g + 2, 5), (5, 2)):
        for y in range(cy - r, cy + r + 1):
            for x in range(ci - r, ci + r + 1):
                d, e = abs(x - ci) + abs(y - cy), x + y - ci - cy
                if d <= r:
                    q[x, y] = rgba("#4a2c00" if d == r else "#fff8b0" if e < -1 else "#f8c818" if e < 2 else "#c07808")
    return out, ci


def plates(n):
    """Trois plaques d'or, de n lignes chacune (quatre points de large pour sept de haut). Rend l'image et son axe."""
    half = lambda i: (i * 4 + 3) // 7
    hw = half(n - 1)
    out = Image.new("RGBA", (4 * hw + 8, 2 * n + 4), (0, 0, 0, 0))
    q, c = out.load(), out.width // 2
    for ox, oy in ((0, 0), (-hw, n), (hw, n)):
        for i in range(n):
            s = half(i)
            for x in range(-s, s + 1):
                left, right, foot = x + s, s - x, n - 1 - i
                col = "#5a3c00" if min(left, right, foot) < 2 else "#fffcc0" if left < 4 else "#c88800" if foot < 4 else "#e0a800" if right < 4 else "#fcd410" if i < n * .72 else "#f4c000"
                q[c + ox + x, 2 + oy + i] = rgba(col)
    return out, c


def layers():
    big, small = Pen(50, 12.5, 6.2, 4.2, 2, 7.5), Pen(20, 4, 2, 2, 1, 2.6)
    left, wl = word([("A", 46), 9, ("S", 34), ("U", 42), ("R", 42), ("V", 43)], big, stone, 2)
    right, wr = word([("V", 43), ("O", 42), ("R", 42)], big, stone, 2)
    to, wt = word([("T", 17), ("O", 18), 7, ("T", 17), ("H", 18), ("E", 14)], small, ivory, 2)
    past, wp = word([("P", 15), ("A", 18), ("S", 13), ("T", 17)], small, ivory, 2)
    gold, gc = plates(58)
    blade, bc = sword(34, 84)
    hole, top = 8.5, 32  # demi-largeur laissee a l'epee, haut des lettres rouges
    x = int(hole + wl) + 4  # axe de l'epee
    W, H = x + int(hole + wr) + 6, max(blade.height, gold.height + 1)
    out = {k: Image.new("RGBA", (W, H), (0, 0, 0, 0)) for k in ("gold", "word", "line", "sword")}
    out["gold"].alpha_composite(gold, (x - gc, 1))
    out["word"].alpha_composite(left, (round(x - hole - wl) - 6, top - 6))
    out["word"].alpha_composite(right, (round(x + hole) - 6, top - 6))
    out["line"].alpha_composite(to, (x - 17 - int(wt), top + 50 + 5 - 6))
    out["line"].alpha_composite(past, (x + 12 - 6, top + 50 + 5 - 6))
    out["sword"].alpha_composite(blade, (x - bc, 0))
    return out, x


def glint():
    """Etoile a quatre branches, en cinq tailles, sur une ligne."""
    out = Image.new("RGBA", (75, 15), (0, 0, 0, 0))
    for i, (r, body) in enumerate(((1, 0), (2, 1), (4, 1), (6, 2), (7, 3))):
        for dy in range(-7, 8):
            for dx in range(-7, 8):
                a, b = abs(dx), abs(dy)
                if a + b <= body or a * b == 0 and a + b <= r:
                    out.putpixel((i * 15 + 7 + dx, 7 + dy), rgba("#ffffff" if a + b < r * .7 else "#fff0a8"))
    return out


def gleam():
    """Lame en pleine lumiere, de la garde a la pointe, en blanc puis en or pale : l'eclat qui la descend en montre un morceau a la fois (app.js)."""
    im, c = sword(34, 84)
    out = Image.new("RGBA", (22, 84), (0, 0, 0, 0))
    for y in range(out.height):
        for x in range(11):
            if im.getpixel((c - 5 + x, 36 + y)) not in ((0, 0, 0, 0), rgba("#120c40")):
                out.putpixel((x, y), rgba("#ffffff"))
                out.putpixel((x + 11, y), rgba("#fff0a8"))
    return out


def save(dest):
    glint().save(Path(dest) / "glint.png", optimize=True)
    gleam().save(Path(dest) / "gleam.png", optimize=True)
    parts, x = layers()
    W, H = parts["gold"].size
    whole, sheet = Image.new("RGBA", (W, H), (0, 0, 0, 0)), Image.new("RGBA", (W, H * 4), (0, 0, 0, 0))
    for i, p in enumerate(parts.values()):
        whole.alpha_composite(p)
        sheet.paste(p, (0, i * H))
    for im, name in ((whole, "title.png"), (sheet, "title_parts.png")):
        # moins de 256 couleurs : palette exacte, fichier leger
        cols = {c: i for i, (_, c) in enumerate(im.getcolors(256))}
        px, p = im.load(), Image.new("P", im.size)
        p.putpalette([v for c in cols for v in c[:3]])
        p.putdata([cols[px[x, y]] for y in range(im.height) for x in range(im.width)])
        p.save(Path(dest) / name, optimize=True, transparency=bytes(c[3] for c in cols))
        assert ImageChops.difference(Image.open(Path(dest) / name).convert("RGBA"), im).getbbox(alpha_only=False) is None, "couleurs changees"
    print(f"titre : {W} x {H}, axe de l'epee {x} ({x / W:.4f})")


if __name__ == "__main__":
    save(ROOT / "research/site")
