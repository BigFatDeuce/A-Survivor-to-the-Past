"""Grands chiffres de la diseuse, dans l'esprit du logo d'A Link to the Past : pleins epais a empattements, facettes de gemme, filet
d'or, contour bleu nuit et ombre. Cinq matieres : emeraude, saphir, rubis (les mises), or (les gains), pierre (les pertes).
Ecrit assets/source/Derived - big_digits.png et data/sprites/v161_digits.ron.
    python research/tools/gen_big_digits.py        Puis : cargo run -p forge
"""
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SHEET = "Derived - big_digits.png"
KEY = (255, 0, 255)
# formes pleines, 12 lignes ; le relief est calcule
SHAPES = {
    "0": """
..#####..
.#######.
####.####
###...###
###...###
###...###
###...###
###...###
###...###
####.####
.#######.
..#####..""",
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
#######
#######""",
    "2": """
..#####..
.#######.
####.####
###...###
......###
.....###.
....###..
...###...
..###...#
.###...##
#########
#########""",
    "3": """
#########
#########
##...###.
#...###..
...####..
..######.
.....####
......###
##....###
####.####
.#######.
..#####..""",
    "4": """
.....###.
....####.
...#####.
..######.
.###.###.
###..###.
##...###.
#########
#########
.....###.
....#####
....#####""",
    "5": """
#########
#########
###....##
###.....#
#######..
########.
##..#####
......###
##....###
####.####
.#######.
..#####..""",
    "6": """
...####..
..#####..
.####....
.###.....
###.###..
########.
####.####
###...###
###...###
####.####
.#######.
..#####..""",
    "7": """
#########
#########
##....###
#.....###
.....###.
.....###.
....###..
....###..
...###...
...###...
..#####..
..#####..""",
    "8": """
..#####..
.#######.
####.####
###...###
####.####
.#######.
.#######.
####.####
###...###
####.####
.#######.
..#####..""",
    "9": """
..#####..
.#######.
####.####
###...###
###...###
####.####
.########
..###.###
.....###.
....####.
..#####..
..####...""",
    "plus": """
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
#######
#######
.......
.......
.......
.......
.......""",
    "x": """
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
NIGHT = (24, 16, 56)
# eclat (haut et gauche), quatre tons du haut vers le bas, ombre (bas et droite), filet autour, filet bas
LOOKS = {
    "emerald": ((224, 255, 208), [(112, 232, 112), (64, 200, 88), (24, 152, 72), (48, 176, 88)], (8, 88, 56), (232, 192, 104), (144, 88, 40)),
    "sapphire": ((224, 248, 255), [(136, 208, 255), (80, 152, 248), (40, 88, 216), (64, 120, 240)], (24, 40, 144), (232, 236, 248), (120, 136, 176)),
    "ruby": ((255, 224, 200), [(255, 136, 96), (240, 64, 56), (184, 16, 40), (216, 32, 48)], (104, 0, 32), (255, 216, 72), (184, 112, 16)),
    "gold": ((255, 255, 240), [(255, 240, 136), (255, 208, 56), (224, 144, 16), (248, 184, 40)], (152, 80, 0), (255, 248, 200), (200, 128, 24)),
    "stone": ((224, 224, 236), [(176, 176, 196), (144, 144, 168), (104, 104, 132), (124, 124, 150)], (64, 64, 92), (112, 104, 136), (72, 64, 96)),
}
H = 12
PAD = 2  # filet, contour


def glyph(shape, look):
    hi, tones, low, rim, rim_low = look
    rows = shape.strip("\n").split("\n")
    assert len(rows) == H and len({len(r) for r in rows}) == 1, rows
    w = len(rows[0])
    on = {(x, y) for y, r in enumerate(rows) for x, c in enumerate(r) if c == "#"}
    im = Image.new("RGB", (w + 2 * PAD + 1, H + 2 * PAD + 1), KEY)

    def grow(s, n):
        return {(x + i, y + j) for x, y in s for i in range(-n, n + 1) for j in range(-n, n + 1) if n < 2 or abs(i) + abs(j) < 2 * n}

    edge = grow(on, 1)
    night = grow(on, 2)
    # l'interieur des boucles (0, 4, 6, 8, 9) reste sombre : le chiffre se lit mieux
    out, todo = set(), [(-3, -3)]
    while todo:
        x, y = todo.pop()
        if (x, y) in out or (x, y) in on or not (-3 <= x <= w + 2 and -3 <= y <= H + 2):
            continue
        out.add((x, y))
        todo += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    # ombre portee, un pixel en bas a droite, puis contour, filet et gemme
    for x, y in night:
        im.putpixel((x + PAD + 1, y + PAD + 1), (12, 8, 32))
    for x, y in night:
        im.putpixel((x + PAD, y + PAD), NIGHT)
    for x, y in (edge - on) & out:
        im.putpixel((x + PAD, y + PAD), rim if (x + 1, y + 1) in on or (x, y + 1) in on or (x + 1, y) in on else rim_low)
    for x, y in on:
        if (x, y - 1) not in on or (x - 1, y) not in on and y < H - 2:
            c = hi
        elif (x, y + 1) not in on or (x + 1, y) not in on:
            c = low
        else:
            c = tones[y * len(tones) // H]
        im.putpixel((x + PAD, y + PAD), c)
    return im


def main():
    cells = {(look, k): glyph(s, LOOKS[look]) for look in LOOKS for k, s in SHAPES.items()}
    row_h = H + 2 * PAD + 1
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
