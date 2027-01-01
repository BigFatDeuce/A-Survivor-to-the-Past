"""Clairiere de la Master Quest : l'arbre Mojo (planche de DJvenom) et les petits animaux d'A Link to the Past.

    python research/tools/gen_masterquest.py [controle.png]

Ecrit assets/source/Derived - Master Quest.png et data/sprites/v170_masterquest.ron ; ensuite : cargo run -q -p forge.
Les deux arbres de la planche (vivant, mort) ne changent qu'a la bouche : la bouche ouverte est un petit morceau a part,
pose au meme point d'ancrage (l'atlas est presque plein)."""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets/source"
TREE = "Custom - Great Deku Tree (A Link to the Past-Style, by DJvenom).png"
ANIMALS = "SNES - The Legend of Zelda_ A Link to the Past - Non-Playable Characters - Light World Animals, King Zora & Mad Batter.png"
TITLE = "SNES - The Legend of Zelda_ A Link to the Past - Miscellaneous - Title Screen.png"
LOGO = "Custom - Master Quest logo (Ocarina of Time).png"
BG = (80, 96, 72)
# arbre ferme (coin et taille), puis ecart de l'arbre ouvert, et la bouche dans l'arbre ferme
TREES = {"deku_tree": ((19, 0), (242, 2)), "deku_tree_dead": ((19, 200), (242, 2))}
SIZE, MOUTH = (216, 197), (60, 34)


def game_logo():
    """Logo complet d'A Link to the Past : les mots de la planche, sur la Triforce et l'Epee de legende de l'ecran titre
    (title_logo.png), le Z de l'un pose sur celui de l'autre."""
    sheet = np.array(Image.open(SRC / TITLE).convert("RGB")).astype(int)
    logo = np.array(Image.open(SRC / "title/title_logo.png").convert("RGBA")).astype(int)
    words = np.abs(sheet - (0, 158, 0)).sum(2) > 12
    reds = [(x, y) for y in range(44, 104, 2) for x in range(16, 62) if logo[y, x, 3] and logo[y, x, 0] > 120 and logo[y, x, 1] < 50]
    _, dx, dy = max((sum(np.abs(sheet[y + dy, x + dx] - logo[y, x, :3]).sum() < 60 for x, y in reds), dx, dy) for dx in range(272, 294) for dy in range(382, 404))
    x0, y0, x1, y1 = 298, 412, 482, 508
    page = Image.new("RGBA", (x1 - min(x0, dx), logo.shape[0]))
    ox = min(x0, dx)
    page.paste(Image.fromarray(logo.astype(np.uint8)), (dx - ox, 0))
    out = np.array(page)
    for y in range(y0, y1):
        for x in range(x0, x1):
            lx, ly = x - dx, y - dy
            # le Z et l'epee qui le traverse restent ceux de l'ecran titre
            old = 0 <= ly < logo.shape[0] and 0 <= lx < 62 and logo[ly, lx, 3] and not (logo[ly, lx, 0] > 150 and logo[ly, lx, 1] > 120 and logo[ly, lx, 2] < 90)
            if words[y, x] and not old and 0 <= ly < out.shape[0]:
                out[ly, x - ox] = (*sheet[y, x], 255)
    im = Image.fromarray(out)
    return im.crop(im.getbbox())


def main():
    sheet = Image.open(SRC / TREE).convert("RGBA")
    sheet.paste(BG + (255,), (0, 0, sheet.width, 1))
    sheet.paste(BG + (255,), (0, 0, 1, sheet.height))
    flood = sheet.copy()
    for p in [(5, 5), (245, 5), (5, 195), (245, 195), (490, 100), (245, 250), (490, 300), (5, 390), (245, 390)]:
        if flood.getpixel(p)[:3] == BG:
            ImageDraw.floodfill(flood, p, (0, 0, 0, 0))
    out, spec = [], {}
    for name, ((x, y), (dx, dy)) in TREES.items():
        shut = flood.crop((x, y, x + SIZE[0], y + SIZE[1]))
        box = shut.getbbox()
        shut = shut.crop(box)
        a = np.array(shut).astype(int)
        b = np.array(flood.crop((x + dx + box[0], y + dy + box[1], x + dx + box[2], y + dy + box[3]))).astype(int)
        low = np.abs(a - b).sum(-1)[100:]
        ys, xs = np.nonzero(low)
        m = (xs.min(), ys.min() + 100, xs.max() + 1, ys.max() + 101)
        print(name, shut.size, "bouche", m)
        mouth = Image.fromarray(b.astype(np.uint8)).crop(m)
        # ancrage : milieu de la bouche, pied de l'arbre
        px, py = (m[0] + m[2]) // 2, shut.height
        out += [(name, "0", [shut], 1, (px, py)), (name, "open", [mouth], 1, (px - m[0], py - m[1]))]
    an = Image.open(SRC / ANIMALS).convert("RGBA")

    def cut(x, y, w, h):
        c = np.array(an.crop((x, y, x + w, y + h)))
        c[(c[..., :3] == (255, 0, 255)).all(-1)] = 0
        im = Image.fromarray(c)
        return im.crop(im.getbbox())

    for name, fps, cells in [
        ("glade_squirrel", 5, [(116, 90, 20, 18), (138, 90, 20, 18)]),
        ("glade_rabbit", 7, [(280, 128, 18, 20), (299, 128, 20, 20), (321, 128, 20, 20)]),
        ("glade_bird_blue", 3, [(231, 22, 19, 22), (251, 22, 19, 22)]),
        ("glade_bird_green", 3, [(231, 88, 19, 22), (251, 88, 19, 22)]),
    ]:
        f = [cut(*c) for c in cells]
        out.append((name, "0", f, fps, None))
    logo = game_logo()
    out.append(("lttp_logo", "0", [logo], 1, (logo.width // 2, logo.height)))
    # logo Master Quest : image lisse, gardee deux fois plus fine que le reste (dessinee a la moitie)
    mq = Image.open(SRC / LOGO).convert("RGBa")
    mq = mq.crop(mq.getbbox())
    mq = mq.resize((300, round(300 * mq.height / mq.width)), Image.LANCZOS).convert("RGBA")
    out.append(("mq_logo", "0", [mq], 1, (mq.width // 2, mq.height)))
    w = 440
    at, x, y, row, cells = [], 0, 0, 0, []
    for name, anim, frames, fps, pivot in out:
        r = []
        for f in frames:
            if x + f.width > w:
                x, y, row = 0, y + row, 0
            r.append((x, y, f.width, f.height))
            at.append((f, x, y))
            x, row = x + f.width, max(row, f.height)
        cells.append((name, anim, r, fps, pivot))
    page = Image.new("RGBA", (w, y + row))
    for f, x, y in at:
        page.paste(f, (x, y))
    page.save(SRC / "Derived - Master Quest.png", optimize=True)
    for name, anim, r, fps, pivot in cells:
        c = ", ".join(f"({a}, {b}, {c}, {d})" for a, b, c, d in r)
        p = "pivot: (0, -1), align: Bottom" if pivot is None else f"pivot: ({pivot[0]}, {pivot[1]}), center_x: false"
        spec.setdefault(name, []).append(f'                    "{anim}": (frames: [{c}], fps: {fps}, {p}),')
    body = "\n".join(f'                "{n}": {{\n' + "\n".join(v) + "\n                }," for n, v in spec.items())
    (ROOT / "data/sprites/v170_masterquest.ron").write_text(
        '// Master Quest : clairiere de l\'arbre Mojo. Genere par research/tools/gen_masterquest.py. Voir CREDITS.md.\n(\n    sheets: [\n        (\n'
        f'            source: "Derived - Master Quest.png",\n            sprites: {{\n{body}\n            }},\n        ),\n    ],\n)\n', encoding="utf-8", newline="\n")
    if len(sys.argv) > 1:
        g = Image.new("RGBA", page.size, (255, 120, 200, 255))
        g.alpha_composite(page)
        g.resize((w * 3, page.height * 3), 0).save(sys.argv[1])


if __name__ == "__main__":
    main()
