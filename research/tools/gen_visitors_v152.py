"""1.5.2 : Gengar (Spectrum et Fantominus en tenues), Celebi et les Subrosiens, planches fournies par l'auteur du jeu : Pokemon par
redblueyellow et MufasaKong, Subrosiens de Sonikku. Decoupe les marches telles quelles ; ceux qui volent (Celebi, Spectrum, Fantominus)
restent au-dessus de leur ombre et montent et descendent au rythme de leurs images. Ecrit assets/source/Derived - visitors_v152.png et
data/sprites/v152_visitors.ron.
    python research/tools/gen_visitors_v152.py        Puis : cargo run -p forge
"""
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets/source"
OUT = "Derived - visitors_v152.png"
TEAL = (0, 128, 128)
DIRS = ("down", "side", "up")  # tous les profils regardent a gauche
# zones de marche : (x0, y0, x1, y1) de chaque rangee, trois images chacune
GENGAR = {"down": (190, 537, 278, 561), "up": (190, 561, 278, 587), "side": (190, 587, 278, 614)}
HAUNTER = {"down": (148, 285, 236, 310), "up": (148, 311, 236, 337), "side": (148, 337, 236, 369)}
GASTLY = {"down": (84, 55, 184, 88), "up": (84, 88, 184, 118), "side": (84, 121, 184, 153)}
# hauteur au-dessus de l'ombre pour chaque pas d'un vol (l'image de la planche, les pixels de plus)
TALL = 30
FLIGHT = [(0, 0), (0, 1), (1, 2), (1, 3), (2, 3), (2, 2), (1, 1), (1, 0)]


def clear(im, bg):
    im = im.convert("RGBA")
    im.putdata([(0, 0, 0, 0) if p[:3] in bg else p for p in im.getdata()])
    return im


def parts(im):
    """Morceaux qui se touchent (diagonales comprises) : listes de points."""
    left, out = {(x, y) for y in range(im.height) for x in range(im.width) if im.getpixel((x, y))[3]}, []
    while left:
        todo, one = [left.pop()], []
        while todo:
            x, y = todo.pop()
            one.append((x, y))
            for q in [(x + i, y + j) for i in (-1, 0, 1) for j in (-1, 0, 1)]:
                if q in left:
                    left.remove(q)
                    todo.append(q)
        out.append(one)
    return out


def three(im, box):
    """Les trois images d'une rangee : chaque petit morceau (main, gaz) va au corps le plus proche ; hauteurs gardees."""
    row = clear(im.crop(box), {TEAL})
    bits = sorted(parts(row), key=len, reverse=True)
    mid = lambda b: (min(x for x, _ in b) + max(x for x, _ in b)) / 2  # noqa: E731
    bodies = sorted(bits[:3], key=mid)
    cells = [Image.new("RGBA", row.size) for _ in range(3)]
    for b in bits:
        k = min(range(3), key=lambda k: min(abs(x - b[0][0]) + abs(y - b[0][1]) for x, y in bodies[k]) if b is not bodies[k] else -1)
        for q in b:
            cells[k].putpixel(q, row.getpixel(q))
    # centre sur le corps, jamais sur une main ou un nuage de gaz
    out = []
    for c, b in zip(cells, bodies):
        m, half = round(mid(b)), 20
        w = Image.new("RGBA", (2 * half, row.height))
        w.paste(c.crop((m - half, 0, m + half, row.height)), (0, 0))
        out.append(w)
    return out


def tidy(cells):
    """Meme largeur et meme haut pour toute l'animation, centre garde."""
    b = [c.getbbox() for c in cells]
    w = cells[0].width
    pad = min(min(x[0] for x in b), w - max(x[2] for x in b))
    top, low = min(x[1] for x in b), max(x[3] for x in b)
    return [c.crop((pad, top, w - pad, low)) for c in cells]


def fly(cells, lift, swing):
    """Vol, comme le Blue Falcon et l'Arwing en plus doux : les images de la planche, `lift` pixels de vide sous le corps, et `swing`
    pixels de montee et de descente."""
    out = []
    for k, up in FLIGHT:
        c = Image.new("RGBA", (cells[0].width, cells[0].height + lift + swing))
        c.paste(cells[k], (0, swing - min(up, swing)))
        out.append(c)
    top = min(c.getbbox()[1] for c in out)
    # au plus TALL pixels : plus haut, les menus le montreraient plus petit que les autres (des miettes de gaz sont coupees en haut)
    top = max(top, out[0].height - TALL)
    return [c.crop((0, top, c.width, c.height)) for c in out]


def main():
    heroes = {}
    mons = Image.open(SRC / "Nintendo DS - Pokemon Mystery Dungeon - Gastly, Haunter, Gengar.png").convert("RGB")
    walk = {d: tidy(three(mons, GENGAR[d])) for d in DIRS}
    heroes["gengar"] = {**{f"idle_{d}": (walk[d][1:2], "") for d in DIRS}, **{f"walk_{d}": (walk[d], "fps: 8, mode: PingPong, ") for d in DIRS}}
    celebi = Image.open(SRC / "Nintendo DS - Pokemon Mystery Dungeon - Celebi.png").convert("RGB")
    rows = {"down": 0, "side": 2, "up": 4}
    flyers = {
        "gengar_haunter": ({d: three(mons, HAUNTER[d]) for d in DIRS}, 0, 2),
        "gengar_gastly": ({d: three(mons, GASTLY[d]) for d in DIRS}, 0, 1),
        "celebi": ({d: [clear(celebi.crop((2 + 33 * k, 27 + 33 * r, 34 + 33 * k, 59 + 33 * r)), {(0, 127, 151), (255, 0, 255)}) for k in range(3)] for d, r in rows.items()}, 3, 2),
    }
    for name, (cells, lift, swing) in flyers.items():
        air = {d: fly(tidy(cells[d]), lift, swing) for d in DIRS}
        heroes[name] = {**{f"idle_{d}": (air[d], "fps: 8, ") for d in DIRS}, **{f"walk_{d}": (air[d], "fps: 14, ") for d in DIRS}}
    sub = Image.open(SRC / "Custom - Subrosians (Minish Cap Style).png").convert("RGB")
    for skin, x, y in (("", 3, 2), ("_blue", 72, 2), ("_red", 141, 2), ("_yellow", 3, 78)):
        w = {d: tidy([clear(sub.crop((x + 17 * k, y + 25 * r, x + 17 * k + 16, y + 25 * r + 24)), {(64, 176, 136), (32, 89, 68)}) for k in range(4)]) for r, d in enumerate(("down", "side", "up"))}
        heroes[f"subrosian{skin}"] = {**{f"idle_{d}": (w[d][:1], "") for d in DIRS}, **{f"walk_{d}": (w[d], "fps: 8, ") for d in DIRS}}

    tall = max(c.height for h in heroes.values() for cells, _ in h.values() for c in cells) + 1
    sheet, blocks, y, wide = Image.new("RGBA", (1400, tall * len(heroes))), [], 0, 0
    for name, anims in heroes.items():
        x, lines, done = 0, [], {}
        for anim, (cells, more) in anims.items():
            at = []
            for c in cells:
                key = (c.size, c.tobytes())
                if key not in done:
                    sheet.paste(c, (x, y))
                    done[key] = f"({x}, {y}, {c.width}, {c.height})"
                    x += c.width + 1
                at.append(done[key])
            lines.append(f'                    "{anim}": (frames: [{", ".join(at)}], {more}pivot: (0, -1), align: Bottom),\n')
        blocks.append(f'                "{name}": {{\n{"".join(lines)}                }},\n')
        wide, y = max(wide, x), y + tall
    assert wide <= sheet.width
    sheet.crop((0, 0, wide, y)).save(SRC / OUT)
    (ROOT / "data/sprites/v152_visitors.ron").write_text(
        "// Gengar, Celebi et Subrosiens (1.5.2). Genere par research/tools/gen_visitors_v152.py, ne pas modifier.\n(\n    sheets: [\n        (\n"
        f'            source: "{OUT}",\n            sprites: {{\n{"".join(blocks)}            }},\n        ),\n    ],\n)\n', encoding="utf-8", newline="\n")
    return heroes


if __name__ == "__main__":
    main()
