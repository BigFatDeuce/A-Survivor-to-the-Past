"""Grands chiffres de la diseuse, dans l'esprit d'A Link to the Past : pleins epais tailles comme des gemmes, contour noir franc (jusque
dans les creux du 2, du 5...) et ombre portee. Cinq matieres : emeraude, saphir, rubis (les mises), or (les gains), pierre (les pertes).
Ecrit assets/source/Derived - big_digits.png et data/sprites/v161_digits.ron.
    python research/tools/gen_big_digits.py        Puis : cargo run -p forge
"""
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SHEET = "Derived - big_digits.png"
KEY = (255, 0, 255)
# formes pleines, 14 lignes ; le relief est calcule
SHAPES = {
    "0": """
..######..
.########.
####..####
###....###
###....###
###....###
###....###
###....###
###....###
###....###
###....###
####..####
.########.
..######..""",
    "1": """
...###.
..####.
.#####.
######.
##.###.
...###.
...###.
...###.
...###.
...###.
...###.
...###.
#######
#######""",
    "2": """
..######..
.########.
####..####
###....###
.......###
.......###
......####
.....####.
....####..
...####...
..####....
.####.....
##########
##########""",
    "3": """
..######..
.########.
####..####
###....###
.......###
......###.
...######.
...######.
......###.
.......###
###....###
####..####
.########.
..######..""",
    "4": """
......###.
.....####.
....#####.
...######.
..###.###.
.###..###.
###...###.
###...###.
##########
##########
##########
......###.
......###.
......###.""",
    "5": """
##########
##########
###.......
###.......
###.......
########..
#########.
......####
.......###
.......###
###....###
####..####
.########.
..######..""",
    "6": """
...#####..
..######..
.####.....
####......
###.......
###.####..
#########.
####..####
###....###
###....###
###....###
####..####
.########.
..######..""",
    "7": """
##########
##########
.......###
......####
......###.
.....####.
.....###..
....####..
....###...
...####...
...###....
...###....
...###....
...###....""",
    "8": """
..######..
.########.
####..####
###....###
###....###
.########.
..######..
.########.
####..####
###....###
###....###
####..####
.########.
..######..""",
    "9": """
..######..
.########.
####..####
###....###
###....###
###....###
####..####
.#########
..####.###
.......###
......####
.....####.
..######..
..#####...""",
    "plus": """
........
........
........
........
...##...
...##...
...##...
########
########
...##...
...##...
...##...
........
........""",
    "minus": """
.......
.......
.......
.......
.......
.......
.......
#######
#######
.......
.......
.......
.......
.......""",
    "slash": """
.....###
.....###
....###.
....###.
....###.
...###..
...###..
..###...
..###...
.###....
.###....
.###....
###.....
###.....""",
    "x": """
.........
.........
.........
.........
.........
###...###
####.####
.#######.
..#####..
...###...
..#####..
.#######.
####.####
###...###""",
}
BLACK = (20, 12, 32)
# arete claire (haut), quatre tons du haut vers le bas, arete sombre (bas) : tons poses, accordes au violet de la diseuse et au texte dore
LOOKS = {
    "emerald": ((176, 216, 160), [(120, 184, 120), (96, 164, 104), (76, 144, 92), (60, 124, 80)], (40, 92, 68)),
    "sapphire": ((184, 208, 232), [(136, 168, 212), (112, 146, 200), (92, 124, 184), (76, 104, 164)], (56, 76, 132)),
    "ruby": ((236, 184, 176), [(212, 124, 120), (196, 100, 100), (176, 80, 88), (152, 64, 76)], (116, 44, 64)),
    "gold": ((244, 232, 184), [(228, 204, 128), (216, 184, 100), (200, 160, 80), (180, 136, 64)], (140, 96, 52)),
    "stone": ((200, 196, 212), [(164, 160, 180), (148, 144, 166), (130, 126, 150), (112, 108, 134)], (84, 80, 108)),
}
H = 14
PAD = 1  # contour


def blend(a, b):
    return tuple((x + y) // 2 for x, y in zip(a, b))


def glyph(shape, look):
    hi, tones, low = look
    rows = shape.strip("\n").split("\n")
    assert len(rows) == H and len({len(r) for r in rows}) == 1, rows
    w = len(rows[0])
    on = {(x, y) for y, r in enumerate(rows) for x, c in enumerate(r) if c == "#"}
    im = Image.new("RGB", (w + 3, H + 3), KEY)
    edge = {(x + i, y + j) for x, y in on for i in (-1, 0, 1) for j in (-1, 0, 1)}
    # contour noir, double en bas a droite par l'ombre
    for x, y in edge:
        im.putpixel((x + PAD + 1, y + PAD + 1), BLACK)
    for x, y in edge:
        im.putpixel((x + PAD, y + PAD), BLACK)
    for x, y in on:
        c = tones[y * len(tones) // H]
        if (x, y - 1) not in on:
            c = hi
        elif (x, y + 1) not in on:
            c = low
        elif (x - 1, y) not in on:
            c = blend(c, hi)
        elif (x + 1, y) not in on:
            c = blend(c, low)
        im.putpixel((x + PAD, y + PAD), c)
    return im


def main():
    cells = {(look, k): glyph(s, LOOKS[look]) for look in LOOKS for k, s in SHAPES.items()}
    row_h = H + 3
    out = Image.new("RGB", (sum(cells["gold", k].width for k in SHAPES), row_h * len(LOOKS)), KEY)
    ron = ["// Version 1.6.1 : grands chiffres de la diseuse. Genere par research/tools/gen_big_digits.py.", "(", "    sheets: [", "        (",
           f'            source: "{SHEET}",', '            transparent: ["#ff00ff"],', "            sprites: {"]
    for j, look in enumerate(LOOKS):
        x = 0
        ron.append(f'                "digits_{look}": {{')
        for k in SHAPES:
            im = cells[look, k]
            out.paste(im, (x, j * row_h))
            ron.append(f'                    "{k}": (frames: [({x}, {j * row_h}, {im.width}, {row_h})], pivot: (0, 0), align: Top),')
            x += im.width
        ron.append("                },")
    ron += ["            },", "        ),", "    ],", ")"]
    out.save(ROOT / "assets/source" / SHEET)
    (ROOT / "data/sprites/v161_digits.ron").write_text("\n".join(ron) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
