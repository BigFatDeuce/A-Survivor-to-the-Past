"""1.5.2 : cinq armees d'Advance Wars 2 (planches d'AzRaezel / Dan) et les Koopa Bros. (Koopa Troopa de Parakoopa, retouches d'A.J. Nitro),
planche des unites d'Amyd (bazookas),
planches fournies par l'auteur du jeu. Decoupe les petites marches dans les quatre directions ; les tenues suivent les couleurs
donnees sur les planches (« Alternative colors », « Pallets »). Ecrit assets/source/Derived - heroes_v152.png et
data/sprites/v152_heroes.ron.
    python research/tools/gen_heroes_v152.py        Puis : cargo run -p forge
"""
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets/source"
OUT = "Derived - heroes_v152.png"
# les six teintes de chaque armee, de la plus sombre a la plus claire
RAMP = {
    "orange": [(128, 0, 16), (192, 0, 0), (240, 0, 8), (248, 88, 0), (248, 152, 104), (248, 184, 120)],
    "blue": [(0, 24, 168), (0, 104, 232), (0, 152, 248), (72, 200, 248), (104, 224, 248), (184, 240, 248)],
    "yellow": [(80, 64, 0), (184, 128, 0), (208, 128, 0), (248, 192, 0), (248, 248, 64), (248, 248, 152)],
    "green": [(0, 56, 0), (0, 144, 0), (0, 192, 16), (48, 248, 48), (96, 248, 72), (216, 248, 200)],
    "black": [(24, 8, 40), (72, 40, 120), (96, 56, 160), (152, 152, 136), (192, 192, 168), (216, 224, 216)],
}
# armee -> (planche, haut de la marche, repos tourne a gauche, tenues dans l'ordre de la planche)
ARMIES = {
    "orange": ("Orange Star", 49, False, ["blue", "green", "yellow", "black"]),
    "blue": ("Blue Moon", 48, True, ["green", "orange", "yellow", "black"]),
    "yellow": ("Yellow Comet", 48, True, ["blue", "green", "orange", "black"]),
    "green": ("Green Earth", 48, False, ["blue", "orange", "yellow", "black"]),
    "black": ("Black Hole", 48, False, ["orange", "blue", "green", "yellow"]),
}
GRID = (200, 200, 200)
# bazookas (Monde des Tenebres), planche « Map Units » : profil gauche, puis bas et haut 25 px plus bas chacun, trois images
UNITS, PINK = "Game Boy Advance - Advance Wars 2_ Black Hole Rising - Map Units.png", (255, 127, 255)
MECHS = {"orange": (133, 104), "blue": (522, 181), "green": (133, 826), "yellow": (522, 903), "black": (133, 1548)}
SHELL = [(160, 0, 0), (200, 0, 0), (255, 8, 8)]
KOOPAS = {"": SHELL, "_green": [(0, 120, 32), (0, 176, 0), (128, 216, 48)], "_yellow": [(173, 115, 0), (224, 152, 0), (247, 195, 0)],
          "_black": [(69, 69, 69), (98, 98, 98), (132, 132, 132)]}
# marches (x, y, largeur, hauteur) : bas, haut, profil droit
KOOPA = {
    "down": [(379, 268, 16, 26), (400, 267, 18, 27), (423, 266, 21, 28), (449, 267, 18, 27), (472, 268, 16, 26)],
    "up": [(379, 302, 16, 26), (400, 301, 18, 27), (423, 300, 21, 28), (449, 301, 18, 27), (472, 302, 16, 26)],
    "side": [(378, 337, 18, 26), (401, 336, 18, 27), (424, 335, 18, 28), (447, 336, 18, 27), (470, 337, 18, 26)],
}
TOAD = {
    "down": [(636, 289, 16, 21), (657, 288, 16, 22), (678, 287, 16, 23), (699, 288, 16, 22), (720, 289, 16, 21)],
    "up": [(636, 317, 16, 21), (657, 316, 16, 22), (678, 315, 16, 23), (699, 316, 16, 22), (720, 317, 16, 21)],
    "side": [(637, 346, 16, 21), (658, 345, 16, 22), (679, 344, 16, 23), (700, 345, 16, 22), (721, 346, 16, 21)],
}


def cut(im, box, clear, swap=None):
    x, y, w, h = box
    c = im.crop((x, y, x + w, y + h)).convert("RGBA")
    px = c.load()
    for j in range(h):
        for i in range(w):
            p = px[i, j][:3]
            px[i, j] = (0, 0, 0, 0) if p == clear else (*(swap or {}).get(p, p), 255)
    return c


def together(cells):
    """Meme cadre pour toute une marche : le corps ne tremble pas d'une image a l'autre."""
    b = [c.getbbox() for c in cells]
    box = (min(x[0] for x in b), min(x[1] for x in b), max(x[2] for x in b), max(x[3] for x in b))
    return [c.crop(box) for c in cells]


def army(im, top, left, swap):
    row = lambda x0: together([cut(im, (x0 + 25 * k, top, 24, 24), GRID, swap) for k in range(4)])  # noqa: E731
    rest = together([cut(im, (1 + 17 * k, 16, 16, 16), GRID, swap) for k in range(4)])
    if not left:
        rest = [c.transpose(Image.FLIP_LEFT_RIGHT) for c in rest]
    side, up, down = row(1), row(105), row(209)
    return {"idle_down": (down[1:2], ""), "idle_side": (rest, "fps: 5, "), "idle_up": (up[1:2], ""),
            "walk_down": (down, "fps: 9, "), "walk_side": (side, "fps: 9, "), "walk_up": (up, "fps: 9, ")}


def mech(im, at):
    out = {}
    for k, d in enumerate(("side", "down", "up")):
        fr = together([cut(im, (at[0] + 25 * i, at[1] + 25 * k, 24, 24), PINK) for i in range(3)])
        out[f"idle_{d}"] = (fr[1:2], "")
        out[f"walk_{d}"] = (fr, "fps: 9, mode: PingPong, ")
    return out


def koopa(im, boxes, swap):
    out = {}
    for d, bs in boxes.items():
        fr = [cut(im, b, (255, 255, 255), swap) for b in bs]
        out[f"idle_{d}"] = (fr[2:3], "")
        out[f"walk_{d}"] = (fr, "fps: 12, mode: PingPong, ")
    return out


def main():
    heroes, units = {}, Image.open(SRC / UNITS).convert("RGB")
    for a, (name, top, left, others) in ARMIES.items():
        im = Image.open(SRC / f"Game Boy Advance - Advance Wars 2_ Black Hole Rising - {name} Infantry.png").convert("RGB")
        for c in [a, *others]:
            heroes[f"aw_{a}" + ("" if c == a else f"_{c}")] = army(im, top, left, dict(zip(RAMP[a], RAMP[c])))
        heroes[f"aw_{a}_dark"] = mech(units, MECHS[a])
    im = Image.open(SRC / "Custom - Koopa Bros. (Mario & Luigi 3-Style).png").convert("RGB")
    for k, shades in KOOPAS.items():
        heroes[f"koopa_bros{k}"] = koopa(im, KOOPA, dict(zip(SHELL, shades)))
    heroes["koopa_bros_dark"] = koopa(im, TOAD, None)

    sheet, y, blocks = Image.new("RGBA", (560, 29 * len(heroes))), 0, []
    for name, anims in heroes.items():
        x, lines = 0, []
        for anim, (cells, more) in anims.items():
            at = []
            for c in cells:
                # calee en bas : forge pose les pieds sur le bas commun, d'ou le rebond de la marche
                top = y + 28 - c.height
                assert top >= y, name
                sheet.paste(c, (x, top))
                at.append(f"({x}, {top}, {c.width}, {c.height})")
                x += c.width + 1
            assert x <= sheet.width
            lines.append(f'                    "{anim}": (frames: [{", ".join(at)}], {more}pivot: (0, -1), align: Bottom),\n')
        blocks.append(f'                "{name}": {{\n{"".join(lines)}                }},\n')
        y += 29
    sheet.save(SRC / OUT)
    (ROOT / "data/sprites/v152_heroes.ron").write_text(
        "// Armees d'Advance Wars et Koopa Bros. (1.5.2). Genere par research/tools/gen_heroes_v152.py, ne pas modifier.\n(\n    sheets: [\n        (\n"
        f'            source: "{OUT}",\n            sprites: {{\n{"".join(blocks)}            }},\n        ),\n    ],\n)\n', encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
