"""1.5.2 : Gengar (Spectrum et Fantominus en tenues), Celebi et les Subrosiens, planches fournies par l'auteur du jeu : Pokemon par
redblueyellow et MufasaKong, Subrosiens de Sonikku. Decoupe les marches telles quelles ; ceux qui volent (Celebi, Spectrum, Fantominus)
restent au-dessus de leur ombre et montent et descendent au rythme de leurs images. Ecrit assets/source/Derived - visitors_v152.png et
data/sprites/v152_visitors.ron.
    python research/tools/gen_visitors_v152.py        Puis : cargo run -p forge
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageEnhance, ImageFilter, ImageOps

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


# Frog : au repos, puis six images de marche (x, y, largeur, hauteur)
FROG = {
    "down": [(5, 1, 16, 24), (25, 2, 16, 23), (44, 2, 18, 23), (64, 1, 16, 24), (83, 2, 16, 23), (102, 2, 18, 23), (124, 1, 16, 24)],
    "up": [(6, 30, 15, 24), (25, 30, 15, 24), (44, 31, 16, 23), (64, 30, 16, 24), (85, 30, 15, 24), (105, 31, 16, 23), (124, 30, 16, 24)],
    "side": [(7, 59, 13, 24), (23, 59, 15, 24), (41, 60, 21, 23), (65, 59, 16, 24), (84, 59, 14, 24), (102, 60, 19, 23), (127, 59, 14, 24)],
}
# Chrono Trigger : (premier y, dernier y, x de fin) de chaque rangee, combien d'images avant la marche ; tournes vers la droite sur la
# planche sauf Robo et Magus. Robo et Magus ont leur repos a part (rangee du haut).
CHRONO = {
    "crono": ("Crono", {"down": (12, 52), "up": (55, 94), "side": (96, 134)}, 56, 262),
    "marle": ("Marle", {"down": (12, 52), "up": (57, 94), "side": (97, 134)}, 56, 250),
    "lucca": ("Lucca", {"down": (4, 40), "up": (47, 83), "side": (87, 123)}, 56, 215),
    "ayla": ("Ayla", {"down": (4, 40), "up": (47, 83), "side": (87, 123)}, 56, 238),
    "robo": ("Robo", {"down": (38, 72), "side": (75, 110), "up": (109, 144)}, 0, 168),
    "magus": ("Magus", {"down": (50, 85), "side": (89, 125), "up": (129, 164)}, 0, 166),
}


def smaller(cells, k):
    """Un peu reduits, avec leurs propres couleurs : a leur taille d'origine (32 a 35 px) ils depassaient les autres (24 px)."""
    pal = sorted({c[1][:3] for cell in cells for c in cell.getcolors(9999) if c[1][3]})
    out = []
    for cell in cells:
        s = cell.convert("RGBa").resize((round(cell.width * k), round(cell.height * k)), Image.LANCZOS).convert("RGBA")
        s.putdata([min(pal, key=lambda m: sum((u - v) ** 2 for u, v in zip(m, p))) + (255,) if p[3] > 120 else (0, 0, 0, 0) for p in s.getdata()])
        out.append(s)
    return out


def walkers(file, rows, x0, x1):
    """{sens: [repos, six images de marche]} : regard a gauche de profil, calees sur le milieu du buste."""
    sheet, out = Image.open(SRC / f"SNES - Chrono Trigger - {file}.png").convert("RGB"), {}

    def row(y0, y1, xa, xb):
        band = clear(sheet.crop((xa, y0, xb, y1)), {(255, 0, 255)})
        full = [band.crop((x, 0, x + 1, band.height)).getbbox() is not None for x in range(band.width)] + [False]
        cuts, start = [], None
        for x, on in enumerate(full):
            if on and start is None:
                start = x
            elif not on and start is not None:
                # un ruban qui depasse va avec l'image qui le suit
                if cuts and cuts[-1][1] - cuts[-1][0] < 8:
                    start = cuts.pop()[0]
                cuts.append((start, x))
                start = None
        return [band.crop((a, 0, b, band.height)) for a, b in cuts]

    for d, (y0, y1) in rows.items():
        cells = row(y0, y1, x0, x1)
        if x0 == 0:
            rest = row(2, 39, 0, 85 if file == "Robo" else 80)
            cells = [rest[{"down": 0, "side": 1, "up": 2}[d]]] + cells[:6]
        else:
            cells = [cells[0]] + cells[-6:]
        assert len(cells) == 7, (file, d, len(cells))
        done = []
        for c in cells:
            c = c.crop(c.getbbox())
            top = c.crop((0, 0, c.width, c.height * 3 // 5)).getchannel("A").point(lambda v: v > 0 and 1)
            mass = [sum(top.crop((x, 0, x + 1, top.height)).getdata()) for x in range(c.width)]
            mid = round(sum(x * m for x, m in enumerate(mass)) / sum(mass))
            cell = Image.new("RGBA", (64, 48))
            cell.paste(c, (32 - mid, 48 - c.height))
            done.append(ImageOps.mirror(cell) if d == "side" and x0 else cell)
        out[d] = done
    return out


# tetes de Pepe : place sur la planche du joueur (x, largeur, hauteur), largeur dans le jeu
PEPE = {"down": (0, 83, 68, 19), "up": (84, 78, 64, 18), "side": (168, 67, 50, 18)}

# ligne ou commence le col
COLLAR = {"down": 56, "up": 56, "side": 46}


def frog_walk(boxes):
    """[(image, haut de la tete)] : toutes calees sur le milieu de la tete, les pieds en bas."""
    src, out = Image.open(SRC / "SNES - Chrono Trigger - Frog.png").convert("RGB"), []
    for x, y, w, h in boxes:
        c = clear(src.crop((x, y, x + w, y + h)), {(0, 0, 72)})
        l, _, r, _ = c.crop((0, 2, w, 8)).getbbox()
        cell = Image.new("RGBA", (40, 32))
        cell.paste(c, (20 - (l + r) // 2, 32 - h))
        out.append((cell, 32 - h))
    return out


# vert median de sa tete de profil, une fois reduite
PEPE_GREEN = (89, 151, 60)

# contour, peau (pli, ombre, pleine), levres, yeux (gris, blanc)
PEPE_INK = [(8, 12, 8), (44, 82, 32), (68, 120, 46), PEPE_GREEN, (166, 42, 22), (132, 132, 144), (248, 248, 248)]


def is_green(p):
    return p[3] and p[1] > 45 and p[1] > p[0] * 1.1 and p[1] > p[2] * 1.1


def skin_green(head):
    px = [p for p in head.getdata() if is_green(p)]
    return tuple(sorted(p[k] for p in px)[len(px) // 2] for k in range(3))


def pepe(cell, top, d):
    """Garde-robe : le corps de Frog avec la tete de Pepe (planche du joueur), reduite telle quelle."""
    x, w, h, wide = PEPE[d]
    head = Image.open(SRC / "Custom - Pepe heads (for Frog).png").convert("RGBA").crop((x, 0, x + w, h))
    px = head.load()
    # le col de son costume : au bas de l'image seulement (1.5.3 : plus haut, la meme couleur est sa peau, elle etait percee)
    for j in range(COLLAR[d], h):
        for i in range(w):
            r, g, b, a = px[i, j]
            if (g > 150 and b < 90) or (g > r * 1.9 and b < 60 < g):
                px[i, j] = (0, 0, 0, 0)
    head = head.crop(head.getchannel("A").point(lambda v: 255 * (v > 128)).getbbox())
    head = head.convert("RGBa").resize((wide, round(head.height * wide / head.width)), Image.BOX).convert("RGBA")
    alpha = head.getchannel("A").point(lambda v: 255 * (v > 100))
    head = ImageEnhance.Contrast(head.convert("RGB").filter(ImageFilter.UnsharpMask(1, 90, 0))).enhance(1.15)
    head.putalpha(alpha)
    # le vert du profil partout (choix de l'auteur du jeu) : le vert median de la face et du dos y est ramene
    if d != "side":
        mid = skin_green(head)[1]
        # sa teinte exacte, et les plis du visage par la clarte seulement, adoucie comme de profil
        head.putdata([tuple(min(255, round(v * (0.4 + 0.6 * p[1] / mid))) for v in PEPE_GREEN) + (p[3],) if is_green(p) else p for p in head.getdata()])
    # 1.5.3 : couleurs franches, les memes des trois cotes : la reduction melangeait peau, bouche, yeux et contour
    # (le gris est celui des yeux : jamais pour un melange colore), puis un contour sans breche autour de la peau
    ink = lambda p: min(PEPE_INK[:-2] if max(p[:3]) - min(p[:3]) > 45 else PEPE_INK, key=lambda c: sum((u - v) ** 2 for u, v in zip(c, p)))
    head.putdata([ink(p) + (255,) if p[3] else p for p in head.getdata()])
    px, (hw, hh) = head.load(), head.size
    edge = [(i, j) for j in range(hh - 3) for i in range(hw) if px[i, j][:3] in PEPE_INK[1:4]
            and any(not (0 <= u < hw and 0 <= v) or not px[u, v][3] for u, v in ((i - 1, j), (i + 1, j), (i, j - 1)))]
    for at in edge:
        px[at] = PEPE_INK[0] + (255,)
    if d == "side":
        head = ImageOps.mirror(head)
    out = Image.new("RGBA", cell.size)
    neck = top + 11
    out.paste(cell.crop((0, neck, cell.width, cell.height)), (0, neck))
    out.alpha_composite(head, (20 - wide // 2 - (1 if d == "side" else 0), neck + 2 - head.height))
    # menton : ce que le col laissait vide entre la tete et le corps
    seen = Image.new("L", (out.width + 2, out.height + 2))
    seen.paste(out.getchannel("A"), (1, 1))
    ImageDraw.floodfill(seen, (0, 0), 128)
    for j in range(neck + 2):
        for i in range(out.width):
            if not seen.getpixel((i + 1, j + 1)):
                out.putpixel((i, j), PEPE_GREEN + (255,))
    return out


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
    frog = {d: frog_walk(r) for d, r in FROG.items()}
    for name, cells in (("frog", {d: [c for c, _ in frog[d]] for d in DIRS}), ("frog_pepe", {d: [pepe(c, neck, d) for c, neck in frog[d]] for d in DIRS})):
        w = {d: tidy(cells[d]) for d in DIRS}
        heroes[name] = {**{f"idle_{d}": (w[d][:1], "") for d in DIRS}, **{f"walk_{d}": (w[d][1:], "fps: 10, ") for d in DIRS}}

    for name, spec in CHRONO.items():
        cut = walkers(*spec)
        # reduits d'un huitieme, un peu plus pour les grandes coiffures (`TALL`) ; l'ombre peinte sous leurs pieds reste, le jeu
        # n'ajoute pas la sienne (`own_shadow`)
        k = min(0.875, TALL / max(c.getbbox()[3] - c.getbbox()[1] for cells in cut.values() for c in cells))
        w = {d: tidy(smaller(cells, k)) for d, cells in cut.items()}
        heroes[name] = {**{f"idle_{d}": (w[d][:1], "") for d in DIRS}, **{f"walk_{d}": (w[d][1:], "fps: 10, ") for d in DIRS}}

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
        "// Gengar, Celebi, Subrosiens et Frog (1.5.2). Genere par research/tools/gen_visitors_v152.py, ne pas modifier.\n(\n    sheets: [\n        (\n"
        f'            source: "{OUT}",\n            sprites: {{\n{"".join(blocks)}            }},\n        ),\n    ],\n)\n', encoding="utf-8", newline="\n")
    return heroes


if __name__ == "__main__":
    main()
