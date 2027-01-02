"""Interieur de l'arbre Mojo (premier stage de la Master Quest) et Morshu, a partir des planches de assets/source.

    python research/tools/gen_deku.py [controle.png]

Ecrit assets/source/Derived - Inside the Deku Tree.png et data/sprites/v170_deku.ron ; ensuite : cargo run -q -p forge.
Les ombres peintes sur une planche (turquoise) partent : le jeu pose la sienne."""
import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets/source"
TILES = "GameCube - The Legend of Zelda_ Four Swords Adventures - Tilesets - Overworld.png"
GOHMA = "GameCube - The Legend of Zelda_ Four Swords Adventures - Enemies & Bosses - Gohma.png"
ROOTS = "GameCube - The Legend of Zelda_ Four Swords Adventures - Backgrounds - Houses.png"
WEB = "Game Boy Advance - The Legend of Zelda_ The Minish Cap - Unused Content - Minish Cave.png"
MORSHU = "Custom - Morshu (A Link to the Past-Style, by yesilovenachos).png"
SCRUB = "Custom - Deku Scrub (A Link to the Past-Style, by Oldskoolmario).png"
MAD = "Minish Cap - Deku Scrub.png"
FLYER = "Custom - Deku Link (A Link to the Past-Style, by amh1010).png"
BABA = "Custom - Deku Baba (Oracle of Ages-Style, by Yue).png"
LIKE = "Minish Cap - Like Like.png"
GUARD = "PC - Cadence of Hyrule - Deku Scrub.png"
W = 12  # cote du motif du sol, en tuiles


def sheet(name, *holes):
    """Planche dont ces couleurs deviennent transparentes."""
    a = np.array(Image.open(SRC / name).convert("RGBA"))
    for h in holes:
        a[(a[..., :3] == h).all(-1)] = 0
    return Image.fromarray(a)


def cut(im, x, y, w, h):
    c = im.crop((x, y, x + w, y + h))
    return c.crop(c.getbbox())


def level(im, xs, y, w, h):
    """Images d'une meme rangee de la planche, hauteurs gardees : une patte levee ne fait pas descendre le corps."""
    f = [im.crop((x, y, x + w, y + h)) for x in xs]
    top, low = min(c.getbbox()[1] for c in f), max(c.getbbox()[3] for c in f)
    return [c.crop((c.getbbox()[0], top, c.getbbox()[2], low)) for c in f]


def feet(frames):
    """Memes dimensions pour toute l'animation, pieds au meme endroit."""
    w, h = max(f.width for f in frames), max(f.height for f in frames)
    out = []
    for f in frames:
        g = Image.new("RGBA", (w, h))
        g.paste(f, ((w - f.width) // 2, h - f.height))
        out.append(g)
    return out


def floor():
    """Planches du pont de bois, en rangees decalees : bouts moussus ca et la, un peu plus sombres que l'original."""
    t = Image.open(SRC / TILES).convert("RGB")
    n = W * 16
    im = Image.new("RGB", (n, n))
    rng = random.Random(7)
    for row in range(n // 8):
        half = (row % 2) * 8
        strip = Image.new("RGB", (n, 8))
        seams = {rng.randrange(W) for _ in range(2)}
        for k in range(W):
            # bout de planche a droite, puis bout de la suivante a gauche
            x = 84 if k in seams else 24 if (k - 1) % W in seams else (44, 64)[k % 2]
            strip.paste(t.crop((x, 424 + half, x + 16, 432 + half)), (k * 16, 0))
        off = rng.randrange(W * 2) * 8
        for dx in (off, off - n):
            im.paste(strip, (dx, row * 8))
    return Image.fromarray((np.array(im) * np.array([0.80, 0.76, 0.74])).astype(np.uint8))


def web():
    """Toile entiere : un quart de chacune des quatre toiles de coin de la planche, autour de leur milieu."""
    s = sheet(WEB, (255, 0, 255))
    r = 46
    im = Image.new("RGBA", (r * 2, r * 2))
    for (x, y), (dx, dy) in {(222 - r, 521 - r): (0, 0), (32, 521 - r): (r, 0), (222 - r, 321): (0, r), (32, 321): (r, r)}.items():
        im.paste(s.crop((x, y, x + r, y + r)), (dx, dy))
    a = np.array(im)
    yy, xx = np.mgrid[:r * 2, :r * 2] - r + 0.5
    a[np.hypot(xx, yy) > r] = 0
    a[..., 3] = (a[..., 3] * 0.42).astype(np.uint8)
    return Image.fromarray(a)


def nest():
    """Repaire du Like Like : la salle inutilisee de The Minish Cap, teintee comme le bois (ses toiles restent), sans son coffre."""
    a = np.array(Image.open(SRC / WEB).convert("RGBA").crop((0, 0, 240, 240)))
    a[80:96, 112:128] = a[80:96, 96:112]
    c = a[..., :3].astype(float)
    light = c @ [0.3, 0.5, 0.2]
    web = (c[..., 1] >= c[..., 0]) & (c.min(-1) > 115)
    c[~web] = np.stack([light * 1.0 + 5, light * 0.72 + 2, light * 0.46], -1)[~web]
    a[..., :3] = c.clip(0, 255).astype(np.uint8)
    return Image.fromarray(a)


def pit(x, y=64, side=32):
    """Puits borde de racines (ou trou noir), sans l'herbe qui l'entoure, un peu plus sombre (comme le sol)."""
    a = np.array(Image.open(SRC / TILES).convert("RGBA").crop((x, y, x + side, y + side)))
    c = a[..., :3].astype(int)
    a[(c[..., 1] > c[..., 0] + 20) & (c[..., 1] > c[..., 2] + 20)] = 0
    a[..., :3] = (c * 0.85).astype(np.uint8)
    return Image.fromarray(a)


def double(im):
    """Deux fois plus grand sans gros carres : la regle Scale2x, memes couleurs."""
    a = np.pad(np.array(im), ((1, 1), (1, 1), (0, 0)), mode="edge")
    h, w = a.shape[0] - 2, a.shape[1] - 2
    out = np.zeros((h * 2, w * 2, 4), np.uint8)
    same = lambda p, q: (p == q).all()
    for y in range(h):
        for x in range(w):
            e, up, left, right, down = a[y + 1, x + 1], a[y, x + 1], a[y + 1, x], a[y + 1, x + 2], a[y + 2, x + 1]
            flat = same(up, down) or same(left, right)
            for j, i, p, q in ((0, 0, up, left), (0, 1, up, right), (1, 0, down, left), (1, 1, down, right)):
                out[y * 2 + j, x * 2 + i] = p if not flat and same(p, q) else e
    return Image.fromarray(out)


def main():
    out = []

    def add(name, anim, frames, fps=8, pivot=None):
        out.append((name, anim, feet(frames), fps, pivot))

    g = sheet(MORSHU, tuple(int(v) for v in np.array(Image.open(SRC / MORSHU).convert("RGB"))[47, 0]))
    rest, low, up = cut(g, 8, 1, 20, 24), cut(g, 44, 1, 16, 24), cut(g, 23, 25, 24, 23)
    add("npc_morshu", "0", [rest, up, rest, low], 5)

    g = sheet(GOHMA, (0, 91, 127))
    add("gohma", "walk_down", level(g, (14, 87, 158, 229), 64, 52, 26))
    add("gohma", "walk_up", level(g, (14, 85, 158, 231), 158, 52, 30))
    add("gohma", "walk_side", level(g, (25, 98, 169, 241), 206, 36, 29))
    # l'oeil se ferme puis s'ouvre en grand avant chaque attaque
    eye = [cut(g, x, 16, 52, 24) for x in (50, 122, 194)]
    for d in ("down", "side", "up"):
        add("gohma", f"eye_{d}", eye, 6)

    # le Like Like du repaire : endormi, ses anneaux sont a plat ; deux fois plus grand que ceux des stages
    g = sheet(LIKE, (255, 255, 255), (64, 176, 136))
    rings = [double(cut(g, x, 0, 17, 25)) for x in (62, 79, 97, 114, 131, 148, 165)]
    for d in ("down", "side", "up"):
        add("like_like", f"walk_{d}", rings, 9)
    add("like_like", "spin", rings, 18)
    add("like_like", "sleep", [double(cut(g, 11, 0, 17, 25))], 1)

    g = sheet(SCRUB, tuple(int(v) for v in np.array(Image.open(SRC / SCRUB).convert("RGB"))[25, 4]))
    add("deku_scrub", "walk", [cut(g, 5, 60, 18, 28), cut(g, 29, 59, 18, 29)], 5)
    add("deku_scrub", "shoot", [cut(g, 80, 29, 18, 20), cut(g, 105, 25, 18, 24), cut(g, 77, 56, 18, 32)], 6)

    g = sheet(MAD, (255, 255, 255), *{tuple(int(v) for v in c) for c in np.array(Image.open(SRC / MAD).convert("RGB")).astype(int).reshape(-1, 3) if c[2] > c[0] + 20 and c[1] > c[0] + 20 and c[2] > 80})
    add("mad_scrub", "walk", [cut(g, 8, 85, 16, 24), cut(g, 25, 85, 16, 24)], 6)
    add("mad_scrub", "hide", [cut(g, 8, 23, 17, 20), cut(g, 26, 25, 17, 19)], 6)
    add("shot_deku_nut", "0", [cut(g, x, 6, 10, 8) for x in (8, 19, 30)], 12)

    g = sheet(FLYER, tuple(int(v) for v in np.array(Image.open(SRC / FLYER).convert("RGB"))[3, 3]))
    add("deku_flyer", "fly_down", [cut(g, 143, 7, 30, 25), cut(g, 143, 34, 30, 26)], 12)
    add("deku_flyer", "fly_up", [cut(g, 175, 7, 30, 25), cut(g, 175, 34, 30, 26)], 12)
    add("deku_flyer", "fly_side", [cut(g, 207, 7, 17, 25), cut(g, 207, 33, 17, 27)], 12)
    flower = cut(g, 116, 43, 14, 14)
    add("prop_deku_flower", "0", [flower], 1, (flower.width // 2, 2))

    g = sheet(BABA)
    stem = [cut(g, 147, 133, 17, 33), cut(g, 133, 111, 33, 17)]
    add("deku_baba", "walk", [stem[0]], 1)
    add("deku_baba", "bite", [stem[1]], 1)

    a = np.array(Image.open(SRC / GUARD).convert("RGB"))
    g = sheet(GUARD, tuple(int(v) for v in a[25, 7]))
    for d, y, w in (("up", 23, 28), ("down", 62, 28), ("side", 101, 29)):
        add("deku_guard", f"walk_{d}", [cut(g, 5 + k * w, y, w, 34) for k in range(4)], 6)
    for d, y in (("up", 447), ("down", 488)):
        add("deku_guard", f"shoot_{d}", [cut(g, 5 + k * 26, y, 26, 34) for k in range(4)], 8)
    add("deku_guard", "shoot_side", [cut(g, x, 527, 28, 35) for x in (5, 45, 82, 119)], 8)

    w = web()
    add("prop_web", "0", [w], 1, (w.width // 2, 20))
    g = sheet(ROOTS, (255, 255, 255))
    add("prop_root", "0", [cut(g, 262, 244, 118, 54)], 1)

    add("nest_hole", "closed", [pit(6)], 1)
    add("nest_hole", "open", [pit(46)], 1)
    # trou noir dans l'herbe : fin d'une Master Quest
    add("glade_hole", "0", [double(pit(164, 24, 16))], 1)
    add("nest_room", "0", [nest()], 1)

    width, at, x, y, row, cells = 448, [], W * 16, 0, 0, []
    at.append((floor().convert("RGBA"), 0, 0))
    # a cote du sol d'abord, puis dessous
    for name, anim, frames, fps, pivot in out:
        r = []
        # toute l'animation sur la meme ligne : la forge pose ses images d'apres le bas commun (sinon le monstre saute)
        if x + sum(f.width for f in frames) > width:
            x, y, row = W * 16 if y + row < W * 16 else 0, y + row, 0
        if x and y < W * 16 < y + frames[0].height:
            x, y = 0, W * 16
        for f in frames:
            r.append((x, y, f.width, f.height))
            at.append((f, x, y))
            x, row = x + f.width, max(row, f.height)
        cells.append((name, anim, r, fps, pivot))
    page = Image.new("RGBA", (width, max(W * 16, y + row)))
    for f, x, y in at:
        page.paste(f, (x, y))
    page.save(SRC / "Derived - Inside the Deku Tree.png", optimize=True)
    spec = {}
    for name, anim, r, fps, pivot in cells:
        c = ", ".join(f"({a}, {b}, {c}, {d})" for a, b, c, d in r)
        p = "pivot: (0, -1), align: Bottom" if pivot is None else f"pivot: ({pivot[0]}, {pivot[1]}), center_x: false"
        spec.setdefault(name, []).append(f'                    "{anim}": (frames: [{c}], fps: {fps}, {p}),')
    body = "\n".join(f'                "{n}": {{\n' + "\n".join(v) + "\n                }," for n, v in spec.items())
    tiles = ", ".join(f"({k % W * 16}, {k // W * 16})" for k in range(W * W))
    (ROOT / "data/sprites/v170_deku.ron").write_text(
        '// Interieur de l\'arbre Mojo et Morshu. Genere par research/tools/gen_deku.py. Voir CREDITS.md.\n(\n    sheets: [\n        (\n'
        f'            source: "Derived - Inside the Deku Tree.png",\n            sprites: {{\n{body}\n            }},\n        ),\n    ],\n    tilesets: [\n'
        f'        (name: "deku_wood", source: "Derived - Inside the Deku Tree.png", size: 16, tiles: [{tiles}]),\n    ],\n)\n', encoding="utf-8", newline="\n")
    if len(sys.argv) > 1:
        g = Image.new("RGBA", page.size, (255, 120, 200, 255))
        g.alpha_composite(page)
        g.resize((width * 3, page.height * 3), 0).save(sys.argv[1])


if __name__ == "__main__":
    main()
