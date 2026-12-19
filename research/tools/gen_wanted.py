"""Affiche « Wanted » de la page des personnages recherches (1.4.0).

    python research/tools/gen_wanted.py <racine du depot>

Source : « assets/source/Custom - Wanted poster.png », faite par l'auteur du jeu (864 x 1152, fausse pixel art
en cases de 9 px). On reprend une couleur par case (96 x 128), on retire le fond clair et les taches grises
autour, on redessine le W de REWARD (devenu un U a la reduction), la Triforce (celle du jeu) et le personnage
(formes simples, 4 tons et un contour), puis on assombrit pour qu'elle ne ressorte pas du menu. Ecrit « Derived - wanted.png » et data/sprites/wanted.ron. Puis : cargo run -q -p forge
"""
import os
import sys

from PIL import Image

ROOT = sys.argv[1] if len(sys.argv) > 1 else "."
SRC = os.path.join(ROOT, "assets", "source")
CELL, W, H = 9, 96, 128
DARK = (0.68, 0.66, 0.66)
INK = (55, 47, 37, 255)

src = Image.open(os.path.join(SRC, "Custom - Wanted poster.png")).convert("RGB")
assert src.size == (W * CELL, H * CELL), src.size
sp = src.load()
im = Image.new("RGBA", (W, H))
o = im.load()
for j in range(H):
    for i in range(W):
        cell = [sp[i * CELL + dx, j * CELL + dy] for dx in range(2, 7) for dy in range(2, 7)]
        o[i, j] = (*[sorted(p[k] for p in cell)[12] for k in range(3)], 255)


def flood(starts, ok):
    seen = set()
    while starts:
        p = starts.pop()
        if p in seen or not (0 <= p[0] < W and 0 <= p[1] < H) or not ok(o[p]):
            continue
        seen.add(p)
        x, y = p
        starts += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    return seen


# fond : tout ce qui est gris (peu sature) et touche le bord
border = [(i, 0) for i in range(W)] + [(i, H - 1) for i in range(W)] + [(0, j) for j in range(H)] + [(W - 1, j) for j in range(H)]
for p in flood(border, lambda c: not c[3] or max(c[:3]) - min(c[:3]) <= 22):
    o[p] = (0, 0, 0, 0)
# taches restantes : on ne garde que l'affiche (le plus grand morceau)
seen, best = set(), set()
for j in range(H):
    for i in range(W):
        if o[i, j][3] and (i, j) not in seen:
            comp = flood([(i, j)], lambda c: c[3] > 0)
            seen |= comp
            best = max(best, comp, key=len)
for j in range(H):
    for i in range(W):
        if (i, j) not in best:
            o[i, j] = (0, 0, 0, 0)
# REWARD : A, R, D d'un pixel a droite, W de 5 px
for y in range(99, 104):
    for x in range(61, 49, -1):
        o[x, y] = o[x - 1, y]
    for x in range(44, 50):
        o[x, y] = o[x, 97]
for r, row in enumerate(["#...#", "#...#", "#.#.#", "#.#.#", ".#.#."]):
    for c, ch in enumerate(row):
        if ch == "#":
            o[44 + c, 99 + r] = INK
# Triforce de l'affiche : celle du jeu (trophee, gen_icons_v140.py) en petit, a la place de l'image lissee
TRI = ["A", "ABA", "ACA", "ADEDA", "ACBEA", "AAAAAAA"]
PAL = {"A": (184, 128, 24, 255), "B": (248, 232, 40, 255), "C": (248, 248, 144, 255), "D": (232, 184, 32, 255),
       "E": (248, 248, 248, 255)}
# coordonnees avant recadrage (l'affiche commence a 8, 8)
paper = o[38, 41]
for y in range(34, 50):
    for x in range(38, 59):
        if o[x, y][3]:
            o[x, y] = paper
for cx, y0 in ((48, 36), (45, 42), (51, 42)):
    for r, row in enumerate(TRI):
        x0 = cx - len(row) // 2
        for i, ch in enumerate(row):
            o[x0 + i, y0 + r] = PAL[ch]
im = im.crop(im.getbbox())
o = im.load()
for j in range(im.height):
    for i in range(im.width):
        r, g, b, a = o[i, j]
        if a:
            o[i, j] = (round(r * DARK[0]), round(g * DARK[1]), round(b * DARK[2]), 255)


def portrait(W, H):
    """Silhouette encapuchonnee, dessinee a la main en formes simples (4 tons et un contour)."""
    BG=(142,120,88); K=(28,21,14); D=(42,32,23); M=(72,54,37); L=(98,76,52); F=(58,44,31)
    def ell(x,y,cx,cy,rx,ry): return ((x-cx)/rx)**2+((y-cy)/ry)**2<=1
    g=[[None]*W for _ in range(H)]
    for y in range(H):
        for x in range(W):
            c=None
            if y>=30 and abs(x-27)<=9+(y-30)*1.5: c=M                     # cape
            if ell(x,y,27,19,12,14) and y<=33: c=M                          # capuche
            if ell(x,y,33,7,5,4) and x>=30 and y<=9: c=M                     # pointe de la capuche
            if c==M and (ell(x,y,27,19,12,14) and not ell(x,y,29,19,12,14) or (y>=30 and x-(27-9-(y-30)*1.5)<=3)): c=L       # cote eclaire
            if ell(x,y,26,22,6,8): c=D                                       # ouverture
            if ell(x,y,26,26,4,4) and y>=24: c=F                             # bas du visage
            g[y][x]=c
    for y in range(34,H):                                                    # plis de la cape
        for x in (22-(y-34)//4, 31+(y-34)//4):
            if 0<=x<W and g[y][x] in (M,L): g[y][x]=D
    out=Image.new("RGB",(W,H),BG); o=out.load()
    for y in range(H):
        for x in range(W):
            c=g[y][x]
            if c is None: continue
            nb=[g[y+dy][x+dx] if 0<=x+dx<W and 0<=y+dy<H else c for dx,dy in((1,0),(-1,0),(0,1),(0,-1))]
            if None in nb or (c in (M,L) and any(n in (D,F) for n in nb)): c=K
            o[x,y]=c
    return out


# personnage redessine a la main (l'image d'origine, trop lisse, jurait avec les pixels du jeu)
X0, Y0, X1, Y1 = 13, 43, 67, 87  # interieur du cadre du portrait, apres recadrage
im.paste(portrait(X1 - X0, Y1 - Y0), (X0, Y0))
OUT = "Derived - wanted.png"
im.save(os.path.join(SRC, OUT))

# 1.4.0 : feuille vierge, dessinee simplement (aplat, contour, ombre d'un cote, deux clous, un coin corne) : le jeu
# ecrit dessus avec ses polices et y met la Triforce, le personnage recherche, la prime et le compte a rebours
# (chars::draw_poster). Le papier d'origine, trop detaille, jurait avec les pixels du jeu.
BW, BH = 80, 112
FILL, SHADE, LINE = (184, 158, 110, 255), (156, 128, 86, 255), (82, 58, 36, 255)
blank = Image.new("RGBA", (BW, BH), (0, 0, 0, 0))
b = blank.load()
CUT = (BW - 3) + (BH - 10)
bites = {(2, 40), (2, 41), (77, 70), (77, 71), (77, 72), (30, 109), (31, 109), (55, 2)}
for y in range(2, BH - 2):
    for x in range(2, BW - 2):
        if (x, y) in bites or x + y > CUT:  # encoches et coin corne
            continue
        edge = x in (2, BW - 3) or y in (2, BH - 3)
        b[x, y] = LINE if edge else (SHADE if x >= BW - 5 or y >= BH - 5 else FILL)
for y in range(BH):  # contour autour des encoches et de la diagonale du coin
    for x in range(BW):
        if b[x, y][3] and b[x, y] != LINE and any(not (0 <= x + dx < BW and 0 <= y + dy < BH) or b[x + dx, y + dy][3] == 0 for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
            b[x, y] = LINE
CUT = (BW - 3) + (BH - 10)  # diagonale du coin corne
for y in range(BH - 10, BH - 2):  # rabat : triangle replie sous la diagonale
    for x in range(BW - 10, BW - 2):
        if x + y <= CUT:
            b[x, y] = LINE if x == BW - 10 or y == BH - 10 or x + y >= CUT - 1 else SHADE
for nx in (5, 73):  # deux clous dans les coins du haut (au milieu, il passait pour un accent du titre)
    for x, y, c in ((nx, 5, LINE), (nx + 1, 5, LINE), (nx, 6, LINE), (nx + 1, 6, (120, 96, 70, 255))):
        b[x, y] = c
blank.save(os.path.join(SRC, "Derived - wanted_blank.png"))
with open(os.path.join(ROOT, "data/sprites/wanted.ron"), "w", encoding="utf-8", newline="\n") as f:
    f.write(f"""// Affiche « Wanted » (1.4.0). Generee par research/tools/gen_wanted.py, ne pas modifier.
(
    sheets: [
        (
            source: "{OUT}",
            sprites: {{
                "wanted_poster": {{ "0": (frames: [(0, 0, {im.width}, {im.height})], pivot: (0, 0), align: Center) }},
            }},
        ),
        (
            source: "Derived - wanted_blank.png",
            sprites: {{
                "wanted_paper": {{ "0": (frames: [(0, 0, {BW}, {BH})], pivot: (0, 0), align: Center) }},
            }},
        ),
    ],
)
""")
print(im.size)
