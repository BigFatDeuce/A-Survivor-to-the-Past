"""Version 1.4.0 : Triforce complete (trophee de Ganon), Triforce endommagee (objet ultime de Kakariko) et
affiche barree d'une croix (trophee « Chasseur de primes »).

    python research/tools/gen_icons_v140.py <racine du depot>

Redessinees d'apres l'icone du trophee (un seul triangle, « Derived - icons_v111.png ») : memes couleurs et
meme facon de dessiner les flancs, trois triangles de 9 px. La Triforce endommagee : la moitie haute du
triangle de droite et un eclat du triangle du haut arraches, des fissures, couleurs ternies.
Ecrit « Derived - icons_v140.png » et data/sprites/v140_icons.ron. Puis : cargo run -q -p forge
"""
import os
import sys

from PIL import Image

ROOT = sys.argv[1] if len(sys.argv) > 1 else "."
SRC = os.path.join(ROOT, "assets", "source")
old = Image.open(os.path.join(SRC, "Derived - icons_v111.png")).convert("RGBA").crop((379, 0, 394, 16))
# couleurs du trophee, prises sur l'icone : contour, jaune, flanc eclaire, flanc ombre, reflet
o = old.load()
P = {"A": o[7, 0], "B": o[7, 1], "C": o[7, 2], "D": o[6, 3], "E": o[7, 3]}
assert P["A"] == (184, 128, 24, 255) and P["E"] == (248, 248, 248, 255), P
ROWS = ["A", "ABA", "ACA", "ADEDA", "ACBEA", "ADEBBDA", "ACBDBEA", "AAAAAAAAA"]
W, H = 17, 16
full = Image.new("RGBA", (W, H), (0, 0, 0, 0))
f = full.load()
for cx, y0 in ((8, 0), (4, 8), (12, 8)):
    for r, row in enumerate(ROWS):
        x0 = cx - len(row) // 2
        for i, ch in enumerate(row):
            f[x0 + i, y0 + r] = P[ch]

dmg = full.copy()
q = dmg.load()
gone = {(x, y) for y, x0 in {8: 12, 9: 12, 10: 12, 11: 13, 12: 13, 13: 14, 14: 15, 15: 16}.items() for x in range(x0, W)}
gone |= {(x, y) for y in range(8, 11) for x in range(10, W)} | {(12, 7), (11, 6), (12, 6), (11, 7)}
for x, y in gone:
    if 0 <= x < W and 0 <= y < H:
        q[x, y] = (0, 0, 0, 0)
for y in range(H):
    for x in range(W):
        if q[x, y][3] and any((x + dx, y + dy) in gone for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
            q[x, y] = P["A"]
for x, y in [(8, 2), (7, 3), (8, 4), (9, 5), (4, 10), (3, 11), (4, 12), (5, 13)]:
    if q[x, y][3]:
        q[x, y] = P["A"]
for y in range(H):
    for x in range(W):
        r, g, b, a = q[x, y]
        if a:
            q[x, y] = (int(r * 0.85), int(g * 0.8), int(b * 0.72), 255)
dmg = dmg.crop(dmg.getbbox())

# trophee « Chasseur de primes » : l'affiche Wanted en miniature (memes couleurs), barree d'une croix rouge
FILL, SHADE, LINE = (184, 158, 110, 255), (156, 128, 86, 255), (82, 58, 36, 255)
RED, RED2, BOX, GOLD = (176, 32, 24, 255), (220, 56, 40, 255), (120, 96, 64, 255), (248, 216, 72, 255)
mini = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
m = mini.load()
for y in range(1, 16):
    for x in range(2, 14):
        m[x, y] = LINE if x in (2, 13) or y in (1, 15) else (SHADE if x == 12 or y == 14 else FILL)
for x in range(4, 12):
    m[x, 3] = RED  # titre
m[7, 5] = m[8, 5] = GOLD  # Triforce
for y in range(7, 12):
    for x in range(5, 11):
        m[x, y] = LINE if x in (5, 10) or y in (7, 11) else BOX  # portrait
m[7, 9] = m[8, 9] = LINE
m[7, 8] = m[8, 8] = (60, 44, 30, 255)
for x in range(5, 11):
    m[x, 13] = RED if x % 2 else SHADE  # prime
m[12, 15] = m[13, 15] = m[13, 14] = (0, 0, 0, 0)  # coin corne
m[12, 14] = m[11, 15] = m[13, 13] = LINE
for i in range(9):  # grande croix rouge (choisie par l'auteur, plutot qu'un tampon)
    for x, y in ((4 + i, 4 + i), (12 - i, 4 + i)):
        m[x, y] = RED2
        if y + 1 < 16:
            m[x, y + 1] = RED

sheet = Image.new("RGBA", (W + 1 + dmg.width + 1 + 16, H), (0, 0, 0, 0))
sheet.alpha_composite(full, (0, 0))
sheet.alpha_composite(dmg, (W + 1, 0))
sheet.alpha_composite(mini, (W + 1 + dmg.width + 1, 0))
OUT = "Derived - icons_v140.png"
sheet.save(os.path.join(SRC, OUT))
with open(os.path.join(ROOT, "data/sprites/v140_icons.ron"), "w", encoding="utf-8", newline="\n") as fo:
    fo.write(f"""// Version 1.4.0 : Triforce complete (trophee) et Triforce endommagee (Kakariko). Generees par
// research/tools/gen_icons_v140.py d'apres l'icone du trophee.
(
    sheets: [
        (
            source: "{OUT}",
            sprites: {{
                "icon_triforce_full": {{ "0": (frames: [(0, 0, {W}, {H})], pivot: (0, 0), align: Center) }},
                "icon_triforce_damaged": {{ "0": (frames: [({W + 1}, 0, {dmg.width}, {dmg.height})], pivot: (0, 0), align: Center) }},
                "icon_wanted_caught": {{ "0": (frames: [({W + 1 + dmg.width + 1}, 0, 16, 16)], pivot: (0, 0), align: Center) }},
            }},
        ),
    ],
)
""")
print(full.size, dmg.size)
