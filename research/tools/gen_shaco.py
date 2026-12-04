"""Shaco (League of Legends) : planches du personnage jouable (4 couleurs), tirees de la planche de course du
bouffon (assets/source/Custom - Shaco (League of Legends, jester run sheet).png : 3 rangees de 4 images,
face, dos, profil regardant a gauche ; dessin agrandi et flou, sans grille de pixels exacte).
Usage : python -I research/tools/gen_shaco.py <racine du projet> [apercu.png]

- repixelisation : filtre median (enleve le flou), palette commune de 22 couleurs (k-moyennes), puis une
  case de 13 x 13 pixels de la planche = 1 pixel du jeu (28 pixels de haut) : couleur majoritaire, le trait
  noir seulement s'il domine la case ; pixels isoles lisses ; bord de la silhouette en trait ALttP ;
- culotte : damier redessine pixel par pixel (les carreaux de la planche ne tombent pas sur la grille) ;
- epaulettes un cran plus grises que la planche, pour les detacher du masque blanc ;
- repos de profil : dessine a la main (SIDE_IDLE), coherent avec le reste ;
- profil retourne (Shaco va a droite) : idle_side_flip / walk_side_flip, chapeau aux couleurs echangees
  (on voit son autre cote, le violet devant) ;
- repos (face et dos) : la planche n'a que la course ; la jambe posee de la 3e image (pied a plat) est gardee et l'autre
  remplacee par son miroir, de part et d'autre du milieu des hanches, avant la repixelisation ;
- couleurs : rouge (d'origine), vert, bleu, jaune (les rouges changent de teinte, le violet reste)."""
import colorsys
import os
import sys
from collections import deque

import numpy as np
from PIL import Image, ImageFilter

ROOT = sys.argv[1]
SRC = os.path.join(ROOT, "assets", "source")
SHEET = "Custom - Shaco (League of Legends, jester run sheet).png"
INK = (40, 40, 40)
CELL = 13  # pixels de la planche par pixel du jeu (28 px de haut avec le chapeau, Link en fait 24)
HUES = {"shaco": None, "shaco_green": 120, "shaco_blue": 222, "shaco_yellow": 46}


def runs(idx):
    """Plages consecutives d'indices."""
    out, s = [], idx[0]
    for p, q in zip(idx, idx[1:]):
        if q > p + 1:
            out.append((s, p + 1))
            s = q
    return out + [(s, idx[-1] + 1)]


def frames(op):
    """Cadres (x0, y0, x1, y1) des images, rangee par rangee (face, dos, profil)."""
    rows = []
    for y0, y1 in runs(np.nonzero(op.any(1))[0]):
        row = []
        for x0, x1 in runs(np.nonzero(op[y0:y1].any(0))[0]):
            ys = np.nonzero(op[y0:y1, x0:x1].any(1))[0]
            row.append((x0, y0 + ys[0], x1, y0 + ys[-1] + 1))
        rows.append(row)
    return rows


def stand(a, box, frac=0.24, gap=4):
    """Pose de repos a la resolution de la planche : sous les hanches, la jambe qui touche le sol est gardee
    et copiee en miroir de l'autre cote du milieu des hanches."""
    x0, y0, x1, y1 = box
    crop = np.zeros((y1 - y0, x1 - x0 + 120, 4), a.dtype)
    crop[:, 60:60 + x1 - x0] = a[y0:y1, x0:x1]
    m = crop[..., 3] > 128
    yb = int(crop.shape[0] * (1 - frac))
    band = m[yb:]
    leg = np.zeros_like(band)
    q = deque((band.shape[0] - 1, x) for x in np.nonzero(band[-1])[0])
    for y, x in q:
        leg[y, x] = True
    while q:
        y, x = q.popleft()
        for yy, xx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
            if 0 <= yy < band.shape[0] and 0 <= xx < band.shape[1] and band[yy, xx] and not leg[yy, xx]:
                leg[yy, xx] = True
                q.append((yy, xx))
    xs = np.nonzero(leg.any(0))[0]
    lx0, lx1 = xs[0], xs[-1] + 1
    top = np.nonzero(m[yb - 1])[0]
    cx = (top[0] + top[-1] + 1) // 2
    piece = crop[yb:, lx0:lx1].copy()
    piece[~leg[:, lx0:lx1]] = 0
    crop[yb:] = 0
    w = lx1 - lx0
    for x, img in ((cx - gap - w, piece), (cx + gap, piece[:, ::-1])):
        sub = crop[yb:, x:x + w]
        k = img[..., 3] > 128
        sub[k] = img[k]
    return crop


def padded(a, box):
    """Image du cadre avec 60 px de marge de chaque cote."""
    x0, y0, x1, y1 = box
    crop = np.zeros((y1 - y0, x1 - x0 + 120, 4), a.dtype)
    crop[:, 60:60 + x1 - x0] = a[y0:y1, x0:x1]
    return crop


def mirrored(a, box, frac=0.36):
    """Image en miroir sauf la tete (le chapeau rouge et violet garde ses cotes), recentree sur le corps."""
    o = padded(a, box)
    m = o[:, ::-1].copy()
    hy = int(o.shape[0] * frac)

    def center(img):
        xs = np.nonzero((img[:hy, :, 3] > 128).any(0))[0]
        return (xs[0] + xs[-1] + 1) / 2
    m[:hy] = np.roll(o[:hy], int(round(center(m) - center(o))), axis=1)
    return m


# repos de profil dessine a la main (la planche n'a que la course de profil) : tete de la planche, buste droit,
# bras le long du corps (gant, dague pointee vers le bas), culotte en damier, pieds a plat ; regarde a gauche
SIDE_IDLE = [
    ".........gg.....",
    ".....ggggbbg....",
    "....gKKbbbbbgg..",
    "...gKKebbppppg..",
    "...gheibplegeg..",
    "....gbbiiig.geg.",
    "...gbbbleg..grg.",
    "...gbooig....g..",
    "...gmjmkg.......",
    "...gKjocgg......",
    "..gcooggcng.....",
    "...ggghccng.....",
    "....ghbpbcg.....",
    "....gkpbbpg.....",
    "...gkkagbpg.....",
    "...ghaagplg.....",
    "..gkokoaglg.....",
    ".gokokoggocg....",
    ".gkokokgcong....",
    ".gokokokgvg.....",
    "..gkokokgvg.....",
    "...gggogmgg.....",
    "....gogog.......",
    "....gogog.......",
    "...gpbgpbg......",
    "..gppbgppbg.....",
    "..ggggggggg.....",
]
SIDE_COLORS = {
    "g": INK, "K": (105, 58, 105), "a": (246, 197, 88), "b": (246, 42, 34), "c": (199, 187, 199),
    "e": (68, 16, 17), "h": (56, 25, 49), "i": (107, 17, 17), "j": (29, 156, 229), "k": (73, 35, 67),
    "l": (147, 17, 17), "m": (64, 11, 121), "n": (153, 148, 164), "o": (246, 242, 245), "p": (194, 20, 14),
    "q": (88, 54, 86), "r": (141, 69, 24), "v": (161, 52, 201), "d": (118, 107, 125),
}


# chapeau vu de l'autre cote (profil retourne par le jeu, Shaco va a droite) : le violet passe devant
HAT_SWAP = {SIDE_COLORS[a]: SIDE_COLORS[b] for a, b in
            [("b", "K"), ("p", "K"), ("l", "q"), ("i", "k"), ("e", "h"), ("K", "b"), ("q", "p"), ("k", "l"), ("h", "i")]}


def swap_hat(f):
    """Rouge et violet du chapeau echanges (lignes au-dessus du masque blanc)."""
    o = f.copy()
    white = np.nonzero(((f[..., :3].astype(int).sum(-1) > 700) & (f[..., 3] > 0)).any(1))[0]
    for y in range(white[0] if len(white) else f.shape[0] // 4):
        for x in range(f.shape[1]):
            c = tuple(int(v) for v in f[y, x, :3])
            if f[y, x, 3] and c in HAT_SWAP:
                o[y, x, :3] = HAT_SWAP[c]
    return o


def drawn(rows):
    out = np.zeros((len(rows), max(map(len, rows)), 4), np.uint8)
    for y, r in enumerate(rows):
        for x, ch in enumerate(r):
            if ch != ".":
                out[y, x] = (*SIDE_COLORS[ch], 255)
    ys, xs = np.nonzero(out[..., 3])
    return out[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


def kmeans(px, k, it=25):
    rng = np.random.default_rng(2)
    cen = px[rng.choice(len(px), k, replace=False)].astype(float)
    for _ in range(it):
        lab = ((px[:, None] - cen[None]) ** 2).sum(-1).argmin(1)
        for j in range(k):
            if (lab == j).any():
                cen[j] = px[lab == j].mean(0)
    return np.round(cen).astype(int)


def pixelate(lab, op, box, ink, light, dark, eye, inkmax=0.55):
    """Une image en indices de palette (-1 = vide), ancree aux pieds et au centre du cadre, et le masque du
    damier de la culotte. Les carreaux de la planche (~12 px) ne tombent pas sur la grille de 10 px et
    donneraient des traits : sous la moitie de la hauteur, une case ou clair (light) et violet terne (dark)
    se partagent la case est un carreau, ses voisines claires ou violettes aussi ; le damier est redessine
    pixel par pixel (en phase avec la majorite des cases), avec les teintes de chaque case."""
    x0, y0, x1, y1 = box
    H, W = round((y1 - y0) / CELL), int(np.ceil((x1 - x0) / CELL / 2)) + 1
    X0, Y0 = int(round((x0 + x1) / 2 - W * CELL)), y1 - H * CELL
    out = np.full((H, 2 * W), -1)
    votes = {}
    for j in range(H):
        for i in range(2 * W):
            ys = slice(max(Y0 + j * CELL, y0), Y0 + (j + 1) * CELL)
            xs = slice(max(X0 + i * CELL, x0), min(X0 + (i + 1) * CELL, x1))
            m = op[ys, xs]
            if m.sum() < CELL * CELL / 2:
                continue
            v = np.bincount(lab[ys, xs][m], minlength=ink + 1)
            votes[j, i] = v
            if v[ink] < inkmax * m.sum():
                v = v.copy()
                v[ink] = 0
            out[j, i] = eye if v[eye] >= 0.05 * m.sum() else v.argmax()  # l'oeil fait a peine une case
    cls = np.isin(out, light) | np.isin(out, dark)
    chk = np.zeros(out.shape, bool)
    for (j, i), v in votes.items():
        n = v.sum()
        chk[j, i] = j >= H * 0.45 and v[light].sum() >= 0.2 * n and v[dark].sum() >= 0.2 * n
    for _ in range(2):
        pc = np.pad(chk, 1)
        chk |= cls & (np.arange(H)[:, None] >= H * 0.45) & (pc[2:, 1:-1] | pc[:-2, 1:-1] | pc[1:-1, 2:] | pc[1:-1, :-2])
    if chk.any():
        par = (np.add.outer(np.arange(H), np.arange(2 * W)) % 2).astype(bool)
        lit = np.isin(out, light)
        phase = (chk & (lit == par)).sum() >= (chk & (lit != par)).sum()
        for j, i in zip(*np.nonzero(chk)):
            v = votes[j, i]
            want = light if par[j, i] == phase else dark
            out[j, i] = want[np.argmax(v[want])] if v[want].any() else want[0]
    return out, chk


def despeckle(q, keep):
    """Pixel interieur dont aucun voisin n'a la couleur, alors que 3 voisins partagent la meme : il la prend
    (sauf le damier, keep)."""
    q = q.copy()
    for _ in range(2):
        for y in range(1, q.shape[0] - 1):
            for x in range(1, q.shape[1] - 1):
                nb = [q[y - 1, x], q[y + 1, x], q[y, x - 1], q[y, x + 1]]
                if q[y, x] >= 0 and not keep[y, x] and q[y, x] not in nb and -1 not in nb:
                    vals, cnt = np.unique(nb, return_counts=True)
                    if cnt.max() >= 3:
                        q[y, x] = vals[cnt.argmax()]
    return q


def render(q, pal):
    out = np.zeros((*q.shape, 4), np.uint8)
    m = q >= 0
    out[m, :3] = pal[q[m]]
    out[m, 3] = 255
    pa = np.pad(m, 1)
    out[m & ~(pa[2:, 1:-1] & pa[:-2, 1:-1] & pa[1:-1, 2:] & pa[1:-1, :-2]), :3] = INK
    ys, xs = np.nonzero(out[..., 3])
    return out[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


def blobs(m):
    """Composantes 4-connexes d'un masque, en tableaux de (y, x)."""
    H, W = m.shape
    seen = np.zeros_like(m)
    out = []
    for sy, sx in zip(*np.nonzero(m)):
        if seen[sy, sx]:
            continue
        q, pts = deque([(sy, sx)]), []
        seen[sy, sx] = True
        while q:
            y, x = q.popleft()
            pts.append((y, x))
            for yy, xx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                if 0 <= yy < H and 0 <= xx < W and m[yy, xx] and not seen[yy, xx]:
                    seen[yy, xx] = True
                    q.append((yy, xx))
        out.append(np.array(pts))
    return out


def pads(rgb, op, box, side):
    """Epaulettes (masque a la resolution de la planche) : les taches blanches entre 28 et 43 % de la
    hauteur qui ne touchent pas les yeux bleus (le masque) ; de profil, seulement derriere l'oeil."""
    x0, y0, x1, y1 = box
    c, o = rgb[y0:y1, x0:x1], op[y0:y1, x0:x1]
    white = o & (c.sum(-1) > 540) & (c.max(-1) - c.min(-1) < 60)
    eye = o & (c[..., 2] > 170) & (c[..., 0] < 110) & (c[..., 1] > 90)
    near = eye.copy()
    for _ in range(8):
        p = np.pad(near, 1)
        near |= p[2:, 1:-1] | p[:-2, 1:-1] | p[1:-1, 2:] | p[1:-1, :-2]
    ex = np.nonzero(eye)[1]
    out = np.zeros(white.shape, bool)
    for b in blobs(white):
        if len(b) < 40 or not 0.28 <= b[:, 0].mean() / (y1 - y0) <= 0.43 or near[b[:, 0], b[:, 1]].any():
            continue
        if side and len(ex) and b[:, 1].mean() < ex.max() + 10:
            continue
        out[b[:, 0], b[:, 1]] = True
    full = np.zeros(op.shape, bool)
    full[y0:y1, x0:x1] = out
    return full


def same_size(frames):
    """Toutes les images d'une direction dans des cases de meme taille, centrees, pieds en bas."""
    H = max(f.shape[0] for f in frames)
    W = max(f.shape[1] for f in frames)
    W += W % 2
    res = []
    for f in frames:
        o = np.zeros((H, W, 4), np.uint8)
        x = (W - f.shape[1]) // 2
        o[H - f.shape[0]:, x:x + f.shape[1]] = f
        res.append(o)
    return res


def recolor(f, hue):
    """Les rouges (teinte proche de 0) prennent la teinte voulue, meme clarte."""
    if hue is None:
        return f
    o = f.copy()
    for y, x in zip(*np.nonzero(f[..., 3])):
        r, g, b = (f[y, x, :3] / 255).tolist()
        h, l, s = colorsys.rgb_to_hls(r, g, b)
        if s > 0.45 and (h < 0.04 or h > 0.93) and 0.12 < l < 0.6:  # rouges francs, pas le masque rose
            r, g, b = colorsys.hls_to_rgb(hue / 360, l, s)
            o[y, x, :3] = (round(r * 255), round(g * 255), round(b * 255))
    return o


def main():
    a = np.array(Image.open(os.path.join(SRC, SHEET)).convert("RGBA"))
    down, up, side = frames(a[..., 3] > 128)
    # poses de repos ajoutees sous la planche, traitees comme les autres images
    rest = [stand(a, down[2]), stand(a, up[2])]  # 3e image : pied a plat (la 1re est sur la pointe)
    # course de dos : la jambe gauche est levee sur les 4 images de la planche ; les 2 premieres en miroir
    # donnent les pas de la jambe gauche (la dague change de main sur ces deux images, la tete non)
    rest += [mirrored(a, up[0]), mirrored(a, up[1])]
    big = np.zeros((a.shape[0] + max(r.shape[0] for r in rest) + 20, max(a.shape[1], sum(r.shape[1] for r in rest)), 4),
                   np.uint8)
    big[:a.shape[0], :a.shape[1]] = a
    x, rest_boxes = 0, []
    for r in rest:
        big[a.shape[0] + 10:a.shape[0] + 10 + r.shape[0], x:x + r.shape[1]] = r
        x += r.shape[1]
    img = Image.fromarray(big)
    rgb = np.array(img.convert("RGB").filter(ImageFilter.MedianFilter(5))).astype(int)
    op = np.array(img.split()[3].filter(ImageFilter.MedianFilter(5))) > 128
    # cadres des poses de repos, mesures apres le filtre
    sub = op[a.shape[0]:]
    x0 = 0
    for r in rest:
        ys, xs = np.nonzero(sub[:, x0:x0 + r.shape[1]])
        rest_boxes.append((x0 + xs.min(), a.shape[0] + ys.min(), x0 + xs.max() + 1, a.shape[0] + ys.max() + 1))
        x0 += r.shape[1]
    pal = kmeans(rgb[:a.shape[0]][op[:a.shape[0]]][::13], 22)  # palette de la planche seule
    pal[pal.sum(1) < 90] = INK
    pal = np.unique(pal, axis=0)
    pal = pal[(pal != INK).any(1)]
    eyes = op & (rgb[..., 2] > 170) & (rgb[..., 0] < 110) & (rgb[..., 1] > 90)  # yeux bleus
    pal = np.vstack([pal, np.round(rgb[eyes].mean(0)).astype(int), [INK]])
    eye, ink = len(pal) - 2, len(pal) - 1
    lab = np.zeros(op.shape, int)
    for y in range(0, op.shape[0], 64):
        lab[y:y + 64] = ((rgb[y:y + 64, :, None] - pal[None, None]) ** 2).sum(-1).argmin(-1)
    lab[eyes] = eye
    tot, spread = pal.sum(1), pal.max(1) - pal.min(1)
    light = np.array(sorted(np.nonzero((tot > 420) & (spread < 50))[0], key=lambda i: -tot[i]))  # blanc -> gris
    dark = np.nonzero((tot > 120) & (tot <= 360) & (np.abs(pal[:, 0] - pal[:, 2]) < 30) & (pal[:, 1] < pal[:, 0]))[0]
    # epaulettes un cran plus sombres (blanc -> gris clair...) pour les detacher du visage
    shade = np.arange(len(pal))
    shade[light[:-1]] = light[1:]
    for k, b in enumerate(down + up + side + rest_boxes):
        m = pads(rgb, op, b, k >= len(down) + len(up) and k < len(down) + len(up) + len(side))
        lab[m] = shade[lab[m]]

    def make(boxes):
        return [render(despeckle(*pixelate(lab, op, b, ink, light, dark, eye)), pal) for b in boxes]

    # course de face : la 4e image pose sur la jambe dans l'ombre (sombre, elle semble ne pas toucher le
    # sol une fois reduite) ; la 2e, meme phase de la course, la remplace
    rows = {"down": same_size(make([rest_boxes[0]] + down[:3] + [down[1]])), "up": same_size(make([rest_boxes[1], up[0], up[1]] + rest_boxes[2:])),
            "side": same_size([drawn(SIDE_IDLE)] + make(side))}
    rows["side_flip"] = [swap_hat(f) for f in rows["side"]]  # images du profil quand le jeu le retourne
    blocks, strips = [], []
    for name, hue in HUES.items():
        order = [(d, rows[d]) for d in ("down", "up", "side", "side_flip")]
        W = sum(f.shape[1] + 1 for _, fs in order for f in fs)
        H = max(f.shape[0] for _, fs in order for f in fs)
        sheet = np.zeros((H, W, 4), np.uint8)
        pos, x = {}, 0
        for d, fs in order:
            pos[d] = []
            for f in fs:
                sheet[H - f.shape[0]:, x:x + f.shape[1]] = recolor(f, hue)
                pos[d].append((x, H - f.shape[0], f.shape[1], f.shape[0]))
                x += f.shape[1] + 1
        fname = f"Derived - {name}.png"
        Image.fromarray(sheet).save(os.path.join(SRC, fname))
        strips.append(sheet)

        def fr(cs):
            return "[" + ", ".join(f"({a}, {b}, {c}, {d})" for a, b, c, d in cs) + "]"
        lines = [f'                "{name}": {{']
        for d in ("down", "side", "up", "side_flip"):
            idle, walk = pos[d][:1], pos[d][1:]
            lines.append(f'                    "idle_{d}": (frames: {fr(idle)}, pivot: (0, -1), align: Bottom),')
            lines.append(f'                    "walk_{d}": (frames: {fr(walk)}, fps: 8, pivot: (0, -1), align: Bottom),')
        lines.append("                },")
        blocks.append(f'        (\n            source: "{fname}",\n            sprites: {{\n' + "\n".join(lines)
                      + "\n            },\n        ),")
    ron = ("// Shaco (League of Legends). Genere par research/tools/gen_shaco.py, ne pas modifier.\n(\n    sheets: [\n"
           + "\n".join(blocks) + "\n    ],\n)\n")
    with open(os.path.join(ROOT, "data", "sprites", "shaco.ron"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(ron)
    if len(sys.argv) > 2:
        W = max(s.shape[1] for s in strips)
        board = np.zeros((sum(s.shape[0] + 2 for s in strips), W, 4), np.uint8)
        y = 0
        for s in strips:
            board[y:y + s.shape[0], :s.shape[1]] = s
            y += s.shape[0] + 2
        im = Image.new("RGBA", (W, board.shape[0]), (90, 140, 90, 255))
        im.alpha_composite(Image.fromarray(board))
        im.resize((W * 6, board.shape[0] * 6), Image.NEAREST).save(sys.argv[2])
    print("ok", {d: rows[d][0].shape[:2] for d in rows})


if __name__ == "__main__":
    main()
