"""1.5.3 : Dragon Quest III (neuf vocations, hommes et femmes, tenues de plage ; elfes, nain, pretre, soeur, pirates), Nayru (possedee et
Veran en tenues), Ralph, Paper Mario, et le Zora des mers de Toni en tenue. Planches fournies par l'auteur du jeu, decoupees telles
quelles. Tous les profils regardent a gauche, sauf Paper Mario (a droite, seul sens de sa planche : il est plat). Ecrit
assets/source/Derived - visitors_v153.png et data/sprites/v153_visitors.ron.
    python research/tools/gen_visitors_v153.py        Puis : cargo run -p forge
"""
from pathlib import Path

from PIL import Image, ImageDraw

from gen_visitors_v152 import fly, tidy

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets/source"
OUT = "Derived - visitors_v153.png"
DIRS = ("down", "side", "up")
JOBS = ("hero", "warrior", "pilgrim", "mage", "fighter", "merchant", "jester", "thief", "sage")
ALIGN = "pivot: (0, -1), align: Bottom"


def opened(name):
    return Image.open(SRC / name).convert("RGBA")


def outside(im, bg):
    """Fond efface depuis le bord seulement : un blanc ou un gris du personnage reste (yeux, reflets)."""
    big = Image.new("RGBA", (im.width + 2, im.height + 2), bg + (255,))
    big.paste(im, (1, 1), im)
    ImageDraw.floodfill(big, (0, 0), (0, 0, 0, 0))
    return big.crop((1, 1, im.width + 1, im.height + 1))


def dip(c):
    """La tete et le buste un pixel plus bas, les pieds au sol : une ligne du bas du corps, la plus proche de sa voisine, disparait."""
    top, low = c.getbbox()[1], c.getbbox()[3]
    line = lambda y: list(c.crop((0, y, c.width, y + 1)).get_flattened_data())  # noqa: E731
    gap = lambda y: sum(abs(u - v) for p, q in zip(line(y), line(y + 1)) for u, v in zip(p, q))  # noqa: E731
    cut = min(range(low - 8, low - 2), key=gap)
    out = c.copy()
    out.paste((0, 0, 0, 0), (0, top, c.width, cut + 1))
    out.paste(c.crop((0, top, c.width, cut)), (0, top + 1))
    return out


def bob(steps):
    """Rebond des personnages d'A Link to the Past : le corps descend quand le pied se pose, puis se releve."""
    return [x for c in steps for x in (dip(c), c)]


def same_place(cells, size=(40, 40)):
    """Images sans grille : chacune posee la ou elle recouvre le mieux la premiere (haut du corps), les pieds en bas."""
    out = []
    for c in cells:
        c = c.crop(c.getbbox())
        y, tries = size[1] - c.height, []
        for x in range((size[0] - c.width) // 2 - 4, (size[0] - c.width) // 2 + 5):
            w = Image.new("RGBA", size)
            w.paste(c, (x, y))
            if not out:
                miss = abs(2 * x + c.width - size[0])
            else:
                box = (0, 0, size[0], size[1] - 9)
                miss = sum(sum(abs(u - v) for u, v in zip(p, q)) for p, q in zip(w.crop(box).get_flattened_data(), out[0].crop(box).get_flattened_data()))
            tries.append((miss, abs(2 * x + c.width - size[0]), x, w))
        out.append(min(tries, key=lambda t: t[:3])[3])
    return out


def columns(band):
    """Personnages d'une rangee, separes par des colonnes vides."""
    full = [band.crop((x, 0, x + 1, band.height)).getbbox() is not None for x in range(band.width)] + [False]
    cuts, start = [], None
    for x, on in enumerate(full):
        if on and start is None:
            start = x
        elif not on and start is not None:
            cuts.append((start, x))
            start = None
    return [band.crop((a, 0, b, band.height)) for a, b in cuts]


def two_steps(walk):
    return {**{f"idle_{d}": ([walk[d][0]], "") for d in DIRS}, **{f"walk_{d}": (bob(walk[d]), "fps: 8, ") for d in DIRS}}


def grid(im, col, row, dx=0):
    """Planches des vocations : cases de 16 x 24 collees les unes aux autres ; dos, droite, face, gauche, deux images chacun.
    `dx` : rangee decalee d'un pixel (verifie : les profils droit et gauche sont alors le miroir exact l'un de l'autre)."""
    at = {"up": 0, "down": 4, "side": 6}
    return two_steps({d: tidy([im.crop((16 * (col + k + i) + dx, 24 * row, 16 * (col + k + i) + dx + 16, 24 * row + 24)) for i in range(2)]) for d, k in at.items()})


def recolor(cells, a, b, more=()):
    """Couleurs de l'image `b`, la meme pose que `a`, reportees sur toutes les images."""
    a, b = a.crop(a.getbbox()), b.crop(b.getbbox())
    assert a.size == b.size, (a.size, b.size)
    votes = {}
    for p, q in zip(a.get_flattened_data(), b.get_flattened_data()):
        if p[3] and q[3]:
            votes.setdefault(p, []).append(q)
    swap = {p: max(set(v), key=v.count) for p, v in votes.items()}
    swap.update({p + (255,): q + (255,) for p, q in more})
    out = []
    for c in cells:
        c = c.copy()
        c.putdata([swap.get(p, p) for p in c.get_flattened_data()])
        out.append(c)
    return out, swap


def main():
    heroes = {}
    both, beach = opened("SNES - Dragon Quest III - Heroes and Heroines.png"), opened("SNES - Dragon Quest III - Heroines (Swimsuits).png")
    for r, job in enumerate(JOBS):
        heroes[f"dq_{job}_m"], heroes[f"dq_{job}_f"], heroes[f"dq_{job}_f_swim"] = grid(both, 0, r), grid(both, 8, r, int(job == "fighter")), grid(beach, 0, r)
    heroes["dq_jester_f_cat"] = grid(beach, 0, 9)

    for file, names in (("Elf Queen, Elf, Dwarf", ("elf_queen", "elf", "dwarf")), ("Priest, Nun", ("priest", "nun")), ("Pirates", ("pirate_f", "pirate_m"))):
        im = opened(f"SNES - Dragon Quest III - {file}.png")
        im = outside(im, im.getpixel((0, 0))[:3])
        rows = [b.transpose(Image.Transpose.ROTATE_270) for b in columns(im.transpose(Image.Transpose.ROTATE_90))]
        assert len(rows) == len(names), (file, len(rows))
        for name, row in zip(names, rows):
            c = columns(row)
            assert len(c) == 8, (name, len(c))
            # face, droite, dos, gauche
            heroes[f"dq_{name}"] = two_steps({d: tidy(same_place(c[k:k + 2])) for d, k in (("down", 0), ("up", 4), ("side", 6))})

    im = outside(opened("Custom - Nayru and Veran.png"), (255, 255, 255))
    for name, x, y in (("nayru", 11, 0), ("nayru_veran", 118, 2)):
        rows = {"down": columns(im.crop((x, 35 + y, x + 78, 66 + y))), "up": columns(im.crop((x, 97 + y, x + 78, 126 + y)))}
        assert all(len(c) == 3 for c in rows.values()), {d: len(c) for d, c in rows.items()}
        w = {d: tidy(same_place([c[1], c[0], c[2]])) for d, c in rows.items()}
        side = tidy(same_place([im.crop((x, 66 + y, x + 24, 96 + y))]))
        heroes[name] = {**{f"idle_{d}": (w[d][:1], "") for d in w}, "idle_side": (side, ""),
                        **{f"walk_{d}": ([c[1], c[0], c[2], c[0]], "fps: 8, ") for d, c in w.items()}, "walk_side": (bob(side), "fps: 6, ")}
    # la flamme de Veran : pas de sens, elle flotte au-dessus de son ombre
    flame = [im.crop((x, 176, x + 24, 212)) for x in (117, 144, 171)]
    air = fly(tidy(flame), 1, 2)
    heroes["nayru_flame"] = {**{f"idle_{d}": (air, "fps: 8, ") for d in DIRS}, **{f"walk_{d}": (air, "fps: 14, ") for d in DIRS}}

    im = opened("Custom - Ralph.png")
    cells = {d: [outside(im.crop((6 + 24 * k, y, 28 + 24 * k, y + 34)), im.getpixel((6, y))[:3]) for k in range(5)] for d, y in (("down", 5), ("up", 42), ("side", 79))}
    # gris de la case enferme entre deux meches
    for c in (c for cs in cells.values() for c in cs):
        c.putdata([(0, 0, 0, 0) if p[:3] == im.getpixel((6, 5))[:3] else p for p in c.get_flattened_data()])
    # de face, jambe tendue : deux lignes de moins sous la robe, sinon 32 px de haut et les menus le reduiraient (la tete ne bouge pas)
    for k in (0, 4):
        c = dip(dip(cells["down"][k]))
        cells["down"][k] = c.crop((0, 2, c.width, c.height + 2))
    # bottes et ourlet de dos et de profil : bruns absents de face, accordes a ses bottes
    boots = (((96, 51, 10), (87, 24, 48)), ((144, 79, 21), (135, 72, 88)), ((182, 100, 26), (169, 114, 104)))
    other = outside(im.crop((174, 70, 198, 102)), im.getpixel((174, 70))[:3])
    for name, w in (("ralph", cells), ("ralph_cyan", {d: recolor(c, cells["down"][2], other, boots)[0] for d, c in cells.items()})):
        w = {d: tidy(c) for d, c in w.items()}
        heroes[name] = {**{f"idle_{d}": (w[d][2:3], "") for d in DIRS}, **{f"walk_{d}": (w[d], "fps: 12, mode: PingPong, ") for d in DIRS}}

    im = outside(opened("Custom - Paper Mario.png"), (166, 177, 65))
    im.putdata([(0, 0, 0, 0) if p[:3] == (166, 177, 65) else p for p in im.get_flattened_data()])
    at = lambda x, y: im.crop((x, y, x + 24, y + 30))  # noqa: E731
    stand, walk = at(69, 3), [at(69 + 32 * k, 35) for k in range(4)]
    spots = {"": None, "_fire": (173, 211), "_blue": (197, 211), "_green": (221, 211), "_white": (173, 243), "_yellow": (197, 243), "_purple": (221, 243)}
    for name, spot in spots.items():
        cells = [stand] + walk
        if spot:
            cells = recolor(cells, stand, at(*spot))[0]
        cells = tidy(cells)
        heroes[f"paper_mario{name}"] = {**{f"idle_{d}": (cells[:1], "") for d in DIRS}, **{f"walk_{d}": (cells[1:], "fps: 9, ") for d in DIRS}}

    c = columns(opened("Custom - Sea Zora (A Link to the Past-Style).png").crop((0, 0, 139, 24)))
    assert len(c) == 6, len(c)
    heroes["sea_zora_toni"] = two_steps({d: tidy(same_place(c[k:k + 2])) for d, k in (("down", 0), ("side", 2), ("up", 4))})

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
            lines.append(f'                    "{anim}": (frames: [{", ".join(at)}], {more}{ALIGN}),\n')
        blocks.append(f'                "{name}": {{\n{"".join(lines)}                }},\n')
        wide, y = max(wide, x), y + tall
    sheet.crop((0, 0, wide, y)).save(SRC / OUT)
    (ROOT / "data/sprites/v153_visitors.ron").write_text(
        "// Dragon Quest III, Nayru, Ralph, Paper Mario (1.5.3). Genere par research/tools/gen_visitors_v153.py, ne pas modifier.\n(\n    sheets: [\n        (\n"
        f'            source: "{OUT}",\n            sprites: {{\n{"".join(blocks)}            }},\n        ),\n    ],\n)\n', encoding="utf-8", newline="\n")
    return heroes


if __name__ == "__main__":
    main()
