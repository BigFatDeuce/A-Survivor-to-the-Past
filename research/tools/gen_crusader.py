"""1.5.4 : le Croise et ses tenues, dont SwaggerSouls (demande de l'auteur du jeu, d'apres ses images). La marche vient de Solaire of
Astora (Knilip, A Link to the Past Randomizer) ; heaume, croix, cape, bouclier, epee, blouson et cigarette sont redessines ici.
Ecrit assets/source/Derived - crusader.png et data/sprites/v154_crusader.ron.
    python research/tools/gen_crusader.py        Puis : cargo run -p forge
"""
import math
import re
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets/source"
OUT = "Derived - crusader.png"
# case : 28 x 30, milieu des pieds en x = 14 ; (OX, OY) : coin de la case de Solaire (18 x 26, buste allonge de TALL pixels)
W, H, OX, OY = 28, 30, 6, 1
TALL = 3
ROWS = 26 + TALL
INK = (28, 26, 34)
# cases de Solaire : repos, puis marche (les memes cycles que data/sprites/zspr.ron)
POSES = {"down": (0, [3, 4, 5, 6, 3, 7, 8, 0]), "side": (1, [9, 10, 11, 12, 13, 14, 15, 1]), "up": (2, [16, 17, 18, 19, 20, 21, 22, 2])}
KEY = {(41, 41, 41): "#", (65, 65, 65): "a", (246, 246, 246): "b", (115, 115, 115): "c", (189, 16, 32): "d", (0, 90, 16): "e",
       (16, 16, 16): "#", (246, 164, 106): "g", (246, 230, 16): "d"}

# # contour, L M D acier clair, moyen, sombre, K fente, R arete de la croix du heaume, r son ombre
HELM = {
    "down": ["..########..",
             ".#LLMRrMMD#.",
             "#LLMMRrMMDD#",
             "#LMMMRrMMDD#",
             "#RRRRRRRRRr#",
             "#KKKKRrKKKK#",
             "#rrrrRrrrrr#",
             "#LMKMRrMKMD#",
             "#LMMKRrKMDD#",
             "#LMKMRrMKMD#",
             ".#LMMRrMDD#.",
             "..########.."],
    "side": ["..########.",
             ".#LLMMMMMR#",
             "#LLMMMMMMR#",
             "#LMMMMMMMR#",
             "#RRRRRRRRR#",
             "#LMMMKKKKR#",
             "#rrrrrrrrR#",
             "#LMMMMKMKR#",
             "#LMMMKMKMR#",
             "#LMMMMKMKR#",
             ".#LMMMMMr#.",
             "..#######.."],
    "up": ["..########..",
           ".#LLMMMMMD#.",
           "#LLMMMMMMDD#",
           "#LMMMMMMMDD#",
           "#RRRRRRRRRr#",
           "#LMMMMMMMDD#",
           "#LMMMMMMMDD#",
           "#LMMMMMMMDD#",
           "#LMMMMMMMDD#",
           "#LMMMMMMDDD#",
           ".#LMMMMDDD#.",
           "..########.."],
}
# bouclier : W champ, X croix, L et D bord d'acier, S contour
SHIELD = ["SSSSSSSSS",
          "SLLLLLLDS",
          "SLWWXWWDS",
          "SLWWXWWDS",
          "SLXXXXXDS",
          "SLWWXWWDS",
          "SLWWXWWDS",
          ".SLWXWDS.",
          ".SLWXWDS.",
          "..SLXDS..",
          "...SSS..."]
SHIELD_EDGE = ["SSS.",
               "SWWS",
               "SWXS",
               "SXXS",
               "SXXS",
               "SWXS",
               "SWXS",
               "SWWS",
               "SWS.",
               ".S.."]

STEEL = dict(L=(226, 230, 240), M=(164, 170, 188), D=(106, 110, 132), R=(240, 242, 248), r=(128, 132, 152), K=(12, 10, 16))
WHITE, WHITE_S, RED = (244, 240, 230), (200, 192, 184), (200, 24, 34)
# tabard, son ombre, croix, cape, son ombre, cotte de mailles ; `horns`, `crown`, `worn` (use), `eyes` (regard)
SKINS = {
    "crusader": dict(STEEL, t=WHITE, s=WHITE_S, x=RED, c=WHITE, d=(196, 188, 180)),
    "crusader_hospitaller": dict(STEEL, t=(56, 54, 70), s=(38, 36, 50), x=(246, 244, 240), c=(56, 54, 70), d=(38, 36, 50)),
    "crusader_teutonic": dict(STEEL, t=WHITE, s=WHITE_S, x=(36, 34, 44), c=WHITE, d=(196, 188, 180), R=(232, 190, 72), r=(168, 120, 40), horns=True),
    "crusader_king": dict(STEEL, L=(255, 236, 150), M=(232, 188, 72), D=(170, 118, 40), R=(255, 248, 214), r=(196, 144, 52), t=WHITE, s=WHITE_S,
                          x=(224, 172, 48), c=(52, 88, 176), d=(34, 58, 128), crown=True),
    "crusader_veteran": dict(STEEL, L=(178, 176, 178), M=(124, 120, 126), D=(80, 74, 82), R=(166, 130, 78), r=(110, 80, 48), t=(206, 190, 160),
                             s=(160, 140, 112), x=(158, 22, 26), c=(190, 172, 142), d=(138, 118, 94), worn=True),
    "crusader_dark": dict(STEEL, L=(110, 106, 128), M=(68, 64, 84), D=(42, 38, 54), R=(92, 86, 110), r=(52, 48, 66), t=(48, 44, 58), s=(32, 28, 40),
                          x=(216, 24, 32), c=(150, 16, 28), d=(98, 8, 22), eyes=(255, 60, 40)),
    "crusader_swagger": dict(STEEL, R=(240, 196, 84), r=(176, 124, 44), swagger=True),
}
SKIN = (246, 184, 136)
NAVY, NAVY_S, SLEEVE, SLEEVE_S, LETTER = (44, 52, 106), (28, 32, 72), (244, 242, 236), (196, 194, 200), (220, 36, 44)
JEANS, SHOES = (62, 68, 88), (232, 232, 236)


class Cell:
    def __init__(self):
        self.im = Image.new("RGBA", (W, H))

    def put(self, x, y, c, a=255):
        if 0 <= x < W and 0 <= y < H:
            self.im.putpixel((x, y), (*c, a))

    def full(self, x, y):
        return 0 <= x < W and 0 <= y < H and self.im.getpixel((x, y))[3] > 0

    def stamp(self, grid, x, y, colors):
        for j, line in enumerate(grid):
            for i, ch in enumerate(line):
                if ch != ".":
                    self.put(x + i, y + j, colors[ch])


def solaire():
    im = Image.open(SRC / "zspr/zspr_solaire.png").convert("RGBA")
    cells = []
    for k in range(23):
        g = [[KEY.get(im.getpixel((18 * k + x, y))[:3], ".") if im.getpixel((18 * k + x, y))[3] else "." for x in range(18)] for y in range(26)]
        r = next(y for y in range(26) if g[y].count("#") >= 8)
        # plus grand que Link : la ligne du buste est repetee, sans l'ombre du cou
        line = "".join(g[r + 11]).replace("e", "b")
        g[r + 12:r + 12] = [list(re.sub("(?<=b)##(?=b)", "bb", line)) for _ in range(TALL)]
        cells.append((g, r))
    return cells


def cape(cell, side, r, step, p):
    """Derriere lui (face, profil) ou sur son dos ; le bas est dechire et ondule a chaque pas."""
    wave = lambda i: round(math.sin(step * math.pi / 4 + i * 0.9))  # noqa: E731
    rag = lambda i: (0, 2, 1, 0, 3, 1, 0, 2, 1, 3, 0, 1, 2, 0)[i % 14]  # noqa: E731
    pix = {}
    if side == "side":
        for j in range(10):
            left = 9 - round(j * 0.66) + (wave(j * 0.6) if j > 4 else 0)
            for x in range(left, 15):
                if j >= 7 and rag(x + step // 2) > 10 - j:
                    continue
                pix[x, r + 10 + j] = p["d"] if x == left + 2 or (j > 4 and (x + j // 3) % 4 == 0) else p["c"]
    else:
        half = (lambda j: 5 + min(j, 8) * 0.34) if side == "up" else (lambda j: 6 + min(j, 9) * 0.36)
        for j in range(10):
            sway = wave(0) if j > 4 else 0
            lo, hi = round(13.5 - half(j)) + sway, round(13.5 + half(j)) + sway
            for x in range(lo, hi + 1):
                if j >= 7 and rag(x - lo) > 10 - j:
                    continue
                fold = (x - sway) in (10, 17) and j > 2 or x == hi
                pix[x, r + 10 + j] = p["d"] if fold else p["c"]
        if side == "up":
            for j in range(1, 8):
                for x in (13, 14):
                    pix[x, r + 10 + j] = p["x"]
            for x in range(10, 18):
                for j in (3, 4):
                    pix[x, r + 10 + j] = p["x"]
    for (x, y), c in pix.items():
        cell.put(x, y, c)
    for x, y in pix:
        for q in ((x - 1, y), (x + 1, y), (x, y + 1)):
            if q not in pix and not cell.full(*q):
                cell.put(*q, INK)


def sword(cell, x, y, way, lean, p, hilt=True):
    """Epee levee, la poignee dans le gant (x, y) : pommeau dessous, garde au-dessus, lame qui penche de `way`, un pixel tous les `lean`."""
    gold, gold_s, wood = (232, 184, 72), (168, 116, 40), (112, 68, 40)
    blade = [(x + way * (1 + k // lean), y - 3 - k) for k in range(10)]
    tip = (blade[-1][0] + (way > 0), blade[-1][1] - 1)
    guard = [(x + k, y - 2) for k in range(-2, 4)] if hilt else []
    metal = [(bx + d, by) for bx, by in blade for d in (0, 1)] + [tip]
    grip = [(x, y - 1), (x + 1, y - 1), (x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)] if hilt else []
    for q in metal + guard + grip:
        for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            cell.put(q[0] + dx, q[1] + dy, INK)
    for bx, by in blade:
        cell.put(bx, by, p["L"])
        cell.put(bx + 1, by, p["M"])
    cell.put(*tip, p["L"])
    for k, q in enumerate(guard):
        cell.put(*q, gold if 0 < k < 5 else gold_s)
    for k, q in enumerate(grip):
        cell.put(*q, wood if k < 2 else (p["L"] if k == 2 else p["M"]) if k < 4 else gold)


def body(cell, g, r, side, p):
    """Corps de Solaire recolore, sans sa tete ni son panache."""
    lo, hi = (5, 14) if side == "side" else (2, 13)
    swag = p.get("swagger")
    for y in range(r + 7, ROWS):
        for x in range(18):
            ch = g[y][x]
            if ch == "." or (y <= r + 8 and lo <= x <= hi):
                continue
            low = y - r >= 16 + TALL
            if ch in "bd":
                shade = x + 1 < 18 and g[y][x + 1] == "#"
                c = ((JEANS if low else NAVY_S if shade else NAVY) if swag else p["s"] if shade or low else p["t"])
            elif ch == "e":
                c = NAVY_S if swag else p["D"] if (x + y) % 2 else p["M"]
            elif ch == "c":
                c = (SLEEVE_S if (x + y) % 5 == 0 else SLEEVE) if swag else p["L"] if y - r < 11 else p["M"]
            elif ch == "g":
                c = SKIN if swag else p["D"] if y % 2 else p["M"]
            elif ch == "a":
                # jambieres : claires, pour que les pas se voient sous la cape
                c = SHOES if swag else p["L"] if x > 0 and g[y][x - 1] == "#" else p["M"]
            else:
                c = INK
            cell.put(x + OX, y + OY, c)


def tabard(cell, g, r, side, p):
    """Croix sur la poitrine, ceinture ; les lettres du blouson pour SwaggerSouls."""
    inside = lambda x, y: 0 <= y < ROWS and 0 <= x < 18 and g[y][x] in "bdh"  # noqa: E731
    if side == "up":
        return
    reds = [(x, y) for y in range(r + 9, ROWS) for x in range(18) if g[y][x] == "d"]
    mid = round(sum(x for x, _ in reds) / len(reds) - 0.5) if reds else 7
    if side == "down":
        if p.get("swagger"):
            for bx in (mid - 3, mid + 2):
                for j, line in enumerate(("XXX", "XoX", "XoX", "XXX")):
                    for i, ch in enumerate(line):
                        if inside(bx + i, r + 12 + j):
                            cell.put(bx + i + OX, r + 12 + j + OY, LETTER if ch == "X" else SLEEVE)
            return
        for y in range(r + 11, r + 19):
            for x in range(mid - 2, mid + 4):
                if inside(x, y) and (x in (mid, mid + 1) or y in (r + 14, r + 15)):
                    cell.put(x + OX, y + OY, p["x"])
    elif p.get("swagger"):
        for j in range(4):
            if inside(12, r + 11 + j):
                cell.put(12 + OX, r + 11 + j + OY, LETTER)
    else:
        for x, y in reds:
            cell.put(x + OX, y + OY, p["x"])


def cigarette(cell, side, r, length, t, n):
    """Elle sort du bas du heaume : la braise pulse, la fumee monte et se tord ; `t` sur `n` images, en boucle."""
    if side == "up":
        x, y, way = None, r + 8, 1
    else:
        x, y, way = (17, r + 9, 1) if side == "down" else (20, r + 9, 1)
    ex = 20 if side == "up" else x + length
    if x is not None:
        for k in range(length):
            cell.put(x + k, y, (250, 246, 236) if k else (226, 160, 88))
            cell.put(x + k, y + 1, INK)
        hot = (math.sin(t / n * math.tau * 3) + 1) / 2
        cell.put(ex, y, (255, round(70 + 130 * hot), round(20 + 60 * hot)))
        cell.put(ex, y + 1, INK)
        cell.put(ex + 1, y, (150, 40, 24) if hot < 0.5 else (220, 80, 30))
    for k in range(5):
        u = (t / n * 2 + k / 5) % 1
        sx, sy = ex + round(1 + math.sin(u * 7 + k) * (0.6 + 1.3 * u)), y - 1 - round(u * 11)
        a = round(225 * (1 - u) ** 0.8)
        for q in ((0, 0), (1, 0), (0, -1), (1, -1)) if 0.25 < u < 0.8 else ((0, 0),):
            if sy + q[1] >= 0 and not (cell.full(sx + q[0], sy + q[1])):
                cell.put(sx + q[0], sy + q[1], (226, 226, 234), a)


def draw(g, r, side, step, name, smoke=(4, 0, 1)):
    p, cell = SKINS[name], Cell()
    swag, top = p.get("swagger"), r + OY
    hands = [(x, y) for y in range(ROWS) for x in range(18) if g[y][x] == "g"]
    if not swag:
        if side != "up":
            cape(cell, side, r + OY, step, p)
        # la main droite : a gauche de face, a droite de dos, la plus proche de nous de profil
        own = [h for h in hands if (h[0] < 7 if side == "down" else h[0] > 9 if side == "up" else True)]
        hx, hy = {"down": (2, r + 15), "side": (9, r + 15), "up": (13, r + 15)}[side]
        if own:
            hx, hy = min(h[0] for h in own), max(h[1] for h in own)
        hx, hy = hx + OX, min(max(hy + OY, top + 14), top + 17)
        if side == "up":
            # de dos, il la tient devant lui : son corps et sa cape cachent la poignee, la lame depasse de l'epaule
            sword(cell, max(hx, 20), hy, 1, 4, p, hilt=False)
            cell.stamp([l[:5] for l in SHIELD], 3, top + 10, dict(S=INK, W=p["D"], X=p["D"], L=p["M"], D=p["M"]))
        if side == "side":
            cell.stamp(SHIELD_EDGE, 19, top + 10, dict(S=INK, W=p["t"], X=p["x"]))
    body(cell, g, r, side, p)
    tabard(cell, g, r, side, p)
    if not swag:
        if side == "up":
            cape(cell, side, r + OY, step, p)
            # les bottes depassent sous la cape
            for y in range(r + 16 + TALL, ROWS):
                for x in range(18):
                    if g[y][x] == "a" or (g[y][x] == "#" and y > r + 17 + TALL):
                        cell.put(x + OX, y + OY, p["M"] if g[y][x] == "a" else INK)
        # epaulieres
        if side == "side":
            cell.stamp([".####.", "#LLMM#", "#LMMD#", ".####."], 10, top + 10, dict(p, **{"#": INK}))
        else:
            for x in (4, 19):
                cell.stamp([".###.", "#LLM#", "#LMD#", ".###."], x, top + 9, dict(p, **{"#": INK}))
        if side == "side":
            # bras tendu devant lui, sinon le heaume cache la lame ; la main avance et recule un peu avec le pas
            hx, hy = 19 + (hx > 17), top + 15
            for x in range(13, hx):
                for y, c in ((hy - 2, INK), (hy - 1, p["L"]), (hy, p["M"]), (hy + 1, INK)):
                    cell.put(x, y, c)
            sword(cell, hx, hy, 1, 3, p)
        elif side == "down":
            sword(cell, min(hx, 7), hy, -1, 4, p)
        if side == "down":
            cell.stamp(SHIELD, 18, top + 11 - (step % 4 == 2), dict(S=INK, W=p["t"], X=p["x"], L=p["L"], D=p["M"]))
            if p.get("worn"):
                # une fleche plantee dans le bouclier
                shaft = [(22 + k, top + 14 - k) for k in range(4)]
                for x, y in shaft + [(26, top + 10)]:
                    for q in ((x - 1, y), (x, y - 1), (x + 1, y), (x, y + 1)):
                        cell.put(*q, INK)
                for x, y in shaft:
                    cell.put(x, y, (206, 150, 84))
                for q in ((26, top + 9), (26, top + 10), (25, top + 10)):
                    cell.put(*q, (240, 240, 240))
    helm = dict(p, **{"#": INK})
    hx = {"down": 8, "side": 10, "up": 8}[side]
    cell.stamp(HELM[side], hx, top - 1, helm)
    if p.get("eyes") and side != "up":
        for x in ((10, 11, 16, 17) if side == "down" else (17, 18)):
            cell.put(x, top + 4, p["eyes"])
    if p.get("horns"):
        for x, w in (((7, -1), (20, 1)) if side != "side" else ((12, -1),)):
            for q in ((0, 2), (0, 1), (w, 0), (w, -1)):
                cell.put(x + q[0], top + q[1], (246, 232, 190))
                for d in (-1, 1):
                    if not cell.full(x + q[0] + d, top + q[1]):
                        cell.put(x + q[0] + d, top + q[1], INK)
            if not cell.full(x + w, top - 2):
                cell.put(x + w, top - 2, INK)
    if p.get("crown"):
        span = range(10, 18) if side != "side" else range(12, 20)
        for x in span:
            cell.put(x, top - 1, (255, 214, 84))
            if (x - span[0]) % 7 in (0, 3, 4):
                cell.put(x, top - 2, (255, 240, 170) if (x - span[0]) % 7 else (255, 214, 84))
    if p.get("worn"):
        # entailles du heaume, taches de la tunique et de la cape
        for x, y in ((11, 2), (12, 3), (17, 8)):
            if side == "down":
                cell.put(x, top + y - 1, p["D"])
        for y in range(top + 11, H):
            for x in range(W):
                if cell.im.getpixel((x, y))[:3] in (p["t"], p["c"]) and (x * 7 + (y - top) * 5) % 11 == 0:
                    cell.put(x, y, (150, 48, 40) if (x + y - top) % 3 else p["s"])
    if swag:
        # la croix doree de son heaume s'evase aux deux bouts
        for x, y in ((12, 0), (15, 0), (12, 9), (15, 9), (11, 8), (16, 8)) if side == "down" else ((18, 0), (18, 9)) if side == "side" else ():
            cell.put(x, top + y, p["R"] if x < 14 or side == "side" else p["r"])
        cigarette(cell, side, top, *smoke)
    return cell.im


def heroes():
    cells, out = solaire(), {}
    for name in SKINS:
        anims = {}
        for side, (still, walk) in POSES.items():
            if SKINS[name].get("swagger"):
                # au repos, elle se consume : quatre longueurs en huit secondes, puis il en rallume une
                n = 64
                anims[f"idle_{side}"] = ([draw(*cells[still], side, 0, name, (5 - k * 4 // n, k % 16, 16)) for k in range(n)], "fps: 8, ")
                anims[f"walk_{side}"] = ([draw(*cells[walk[k % 8]], side, k % 8, name, (4, k, 24)) for k in range(24)], "fps: 16, ")
            else:
                anims[f"idle_{side}"] = ([draw(*cells[still], side, 0, name)], "")
                anims[f"walk_{side}"] = ([draw(*cells[c], side, k, name) for k, c in enumerate(walk)], "fps: 16, ")
        out[name] = anims
    return out


def main():
    sheet, blocks, x, y = Image.new("RGBA", (29 * 64, 31 * 40)), [], 0, 0
    for name, anims in heroes().items():
        lines, done = [], {}
        for anim, (cells, more) in anims.items():
            at = []
            # une animation tient sur une seule ligne : `align: Bottom` garde l'ecart de hauteur entre ses images dans la planche
            if x + len(cells) * (W + 1) > sheet.width:
                x, y, done = 0, y + H + 1, {}
            for c in cells:
                key = c.tobytes()
                if key not in done:
                    sheet.paste(c, (x, y))
                    done[key] = f"({x}, {y}, {W}, {H})"
                    x += W + 1
                at.append(done[key])
            lines.append(f'                    "{anim}": (frames: [{", ".join(at)}], {more}pivot: (0, -1), align: Bottom),\n')
        blocks.append(f'                "{name}": {{\n{"".join(lines)}                }},\n')
        x, y = 0, y + H + 1
    sheet.crop((0, 0, sheet.width, y)).save(SRC / OUT)
    (ROOT / "data/sprites/v154_crusader.ron").write_text(
        "// Le Croise et ses tenues (1.5.4). Genere par research/tools/gen_crusader.py, ne pas modifier.\n(\n    sheets: [\n        (\n"
        f'            source: "{OUT}",\n            sprites: {{\n{"".join(blocks)}            }},\n        ),\n    ],\n)\n', encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
