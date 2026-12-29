"""Sprites de The Minish Cap (stages du « DLC »), decoupes, remontes et ranges dans une seule planche.

    python research/tools/gen_minish.py [controle.png]

Lit assets/source/Minish Cap - *.png (planches de The Spriters Resource, voir CREDITS.md), ecrit
assets/source/Derived - Minish Cap.png et data/sprites/v160_minish.ron ; ensuite : cargo run -q -p forge.
Chaque planche a ses vraies couleurs de fond (BG), verifiees une a une : en retirer une autre ferait des trous.
L'ombre au sol des planches est retiree : le jeu dessine la sienne."""
import sys
from collections import OrderedDict
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets/source"
W_, G_, D_ = "ffffff", "40b088", "108058"
BG = {"Octorok": ["ff00ff"], "Chuchu": ["000000"], "Spear Moblin": ["c0c0c0"], "Spiked Beetle": [W_], "Peahat": [W_, G_], "Acrobandits": ["f3f3f3"],
      "Crow": [W_, G_, D_], "Royal Guards": [W_], "Ghini": [W_, "008000"], "Eyegore Statue": [], "Lakitu": [D_, G_], "Keaton": ["0080ff"],
      "Witch's Hut": ["00c0c0"], "Big Blue Chuchu": [W_, G_], "South Hyrule Field": [], "Lon Lon Ranch": [], "Miscellaneous Objects": [W_], "Bob-omb": [W_], "Beetle": [W_, G_]}
FLOOD = {"Chuchu"}  # fond noir : seulement celui relie au bord (les contours noirs restent)
SHADOW = {(0x40, 0x88, 0x70), (0x18, 0x78, 0x18), (0x18, 0x68, 0x18)}  # ombres peintes
TIGHT = {"Spiked Beetle", "Spear Moblin", "Bob-omb"}  # voisins a un pixel : pas de regroupement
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


def crop(im, box):
    im = im.crop(box)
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
    h = "Ghini"
    anim("mc_ghini", "idle", f(h, [6]), 4)
    anim("mc_ghini", "jump", f(h, [5]), 4)
    e = "Eyegore Statue"
    anim("mc_eyegore", "walk_down", f(e, [6, 13]), 5)
    anim("mc_eyegore", "walk_side", f(e, [35, 37]), 5)
    anim("mc_eyegore", "walk_up", f(e, [23, 24]), 5)
    anim("mc_eyegore", "spin", f(e, [0, 4, 5, 6]), 12)
    # Lakitu : assis dans son nuage, qui ondule
    k = cut("Lakitu")
    anim("mc_lakitu", "walk", [stack((k[i], 0, 0), (k[n], 0, k[i].height - 7)) for i, n in ((10, 46), (11, 48), (10, 49), (12, 48))], 5)
    y = "Witch's Hut"
    anim("mc_syrup", "0", f(y, range(1, 9)), 6)
    k = "Keaton"
    d3 = {"down": [32, 34, 33, 35], "side": [0, 2, 1, 3], "up": [16, 18, 17, 19]}
    cutd = {"down": [38, 40, 45, 46, 47], "side": [10, 11, 13, 14, 15], "up": [22, 24, 29, 30, 31]}
    for d in d3:
        anim("mc_keaton", f"idle_{d}", f(k, d3[d][::2]), 4)
        anim("mc_keaton", f"walk_{d}", f(k, d3[d]), 9)
        anim("mc_keaton", f"attack_{d}", f(k, cutd[d]), 14, "Once")
        anim("mc_keaton", f"charge_{d}", f(k, cutd[d][:2]), 10)
    anim("mc_keaton", "hurt_down", f(k, [33, 35]), 8)
    anim("mc_keaton", "spin", f(k, [45, 13, 29, 21]), 16)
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
    return S, fld


def pack(S, tiles, width=1024):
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
    for i, t in enumerate(tiles):
        out.paste(t, (16 * i, 0))
    y = 16
    # une animation tient sur une seule rangee : la forge aligne ses images sur un bas commun
    for (s, a, n), im in sorted(items, key=lambda t: -t[1].height):
        if x + im.width > width:
            x, y, row = 0, y + row, 0
        out.paste(im, (x, y))
        pos.update({(s, a, i): (x + im.width // n * i, y, im.width // n, im.height) for i in range(n)})
        x, row = x + im.width, max(row, im.height)
    return out.crop((0, 0, width, y + row)), pos


def main():
    S, fld = build()
    tiles = [fld.crop((x, y, x + 16, y + 16)) for x, y in GRASS]
    out, pos = pack(S, tiles)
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
    L += ["            },", "        ),", "    ],", "    tilesets: [", '        (name: "mc_field", source: "Derived - Minish Cap.png", size: 16, tiles: ['
          + ", ".join(f"({16 * i}, 0)" for i in range(len(tiles))) + "]),", "    ],", ")", ""]
    (ROOT / "data/sprites/v160_minish.ron").write_text("\n".join(L), encoding="utf-8", newline="\n")
    if len(sys.argv) > 1:
        c = Image.new("RGB", (1500, 3000), (225, 60, 170))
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
