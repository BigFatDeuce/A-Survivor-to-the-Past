"""Dessins du site (cadres, boutons, icones, sablier) : tous originaux, traces ici point par point, facon 16 bits.

`save(dossier)` les ecrit. Le titre en lettres dorees (research/site/title.png) a sa propre recette : `title(dossier)`.
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

INK = {"k": "#140c20", "w": "#ffffff", "l": "#d0d8e8", "g": "#9098b0", "d": "#4c5470", "y": "#fff0a0", "o": "#f8c030",
       "b": "#b86818", "n": "#64300c", "r": "#f04850", "R": "#a01c34", "p": "#ffa0a8", "v": "#58d058", "V": "#1c8040",
       "c": "#80e0f8", "C": "#3088e0", "B": "#1c409c", "u": "#b070f0", "U": "#6030a0", "s": "#ffcc98", "e": "#f8e8c0",
       "f": "#d8b880", "a": "#ff9030"}

# icones de 16 x 16 points
ICONS = {
    "castle": """
.......kk.......
.......krrk.....
.......kRrrrk...
.......krrk.....
.......kk.......
..kk.kkkkkk.kk..
..klkkllllkklk..
..klllllgglggk..
..kkllllggggkk..
...kllkkkkggk...
...klkcCCckgk...
...klkcCCckgk...
...kllkkkkggk...
...klllllgggk...
..kllllllggggk..
..kkkkkkkkkkkk..""",
    "sword": """
............kkk.
...........kwck.
..........kwlck.
.........kwlck..
........kwlck...
.......kwlck....
.kk...kwlck.....
.kok.kwlck......
.kyokwlck.......
..kyoklk........
...kyok.........
..kbkyok........
.kbnkkyok.......
kobk..kokk......
kok....kk.......
.k..............""",
    "fusion": """
.......kk.......
......kyyk......
...kkkyooykkk...
...kyyoooooyk...
....kkoooookk...
.....kookook....
....kok..kok....
....kk....kk....
..kkkk....kkkk..
.kprrrk..kcCCCk.
kprrrrRkkcwCCCBk
krrrrrRkkCCCCCBk
krrrrRRkkCCCCBBk
krrrRRRkkCCCBBBk
.kRRRRk..kBBBBk.
..kkkk....kkkk..""",
    "hero": """
.....kkkkkk.....
...kkCCCCCCkk...
..kCCcCCCCCCCk..
..kCCCBBBBCCCk..
.kCCBkkkkkkBCCk.
.kCBkssssssksBk.
.kCBskssssksBCk.
.kCBskssssksBCk.
.kCBssssssssBCk.
..kCBsskkssBCk..
...kCBssssBCk...
..kkCCBBBBCCkk..
.kCCCCoyyoCCCCk.
kCCCCCCooCCCCCCk
kCBCCCCCCCCCCBCk
kkkkkkkkkkkkkkkk""",
    "cup": """
...kkkkkkkkkk...
.kkkyyooooobkkk.
kokkyyooooobkkok
kokkyyoooobbkkok
kookyyoooobbkook
.kkkkyooobbkkkk.
....kyooobbk....
.....kyoobk.....
......kook......
......kook......
......kobk......
.....kyoobk.....
....kkkkkkkk....
...knbbbbbbnk...
...knbbyybbnk...
...kkkkkkkkkk...""",
    "scroll": """
..kkkkkkkkkkkk..
.kyyyyyyyyyyyyk.
kbkkkkkkkkkkkkbk
.kkeeeeeeeeeekk.
..keeeeeeeeefk..
..kenneenneefk..
..keeeeeeeeefk..
..kennnennnefk..
..keeeeeeeeefk..
..kennennnnefk..
..keeeeeeeeefk..
..kennnneeRrfk..
.kkeeeeeeeRRfkk.
kbkkkkkkkkkkkkbk
.kyyyyyyyyyyyyk.
..kkkkkkkkkkkk..""",
    "chest": """
......kkkk......
......kvvk......
......kvvk......
....kkkvvkkk....
....kvvvvVVk....
.....kvvVVk.....
.kkkk.kvVk.kkkk.
kbbbbk.kk.kbbbbk
kbnnnnkkkknnnnbk
kkkkkkkkkkkkkkkk
kooooookkooooook
kbbbbbkyykbbbbbk
kbbbbbkookbbbbbk
kbbbbbbkkbbbbbbk
knnnnnnnnnnnnnnk
kkkkkkkkkkkkkkkk""",
    "note": """
.....kkkkkkkkkk.
.....kwwwwwwwwk.
.....kwccccccwk.
.....kwkkkkkkwk.
.....kwk....kwk.
.....kwk....kwk.
.....kwk....kwk.
.....kwk....kwk.
..kkkkwk.kkkkwk.
.kwwwwwkkwwwwwk.
kwccccwkkwcccwk.
kcccccckkccccck.
.kccCCkk.kcCCkk.
..kkkk....kkkk..
................
................""",
    "chat": """
................
..kkkkkkkkkkkk..
.kwwwwwwwwwwwwk.
kwwwwwwwwwwwwwwk
kwwwwwwwwwwwwwwk
kwwkkwwkkwwkkwwk
kwwkkwwkkwwkkwwk
kwwwwwwwwwwwwwwk
kwwwwwwwwwwwwwlk
.kllllllllllllk.
..kkkklllkkkkk..
.....kllk.......
.....klk........
.....kk.........
................
................""",
    "code": """
................
................
.........kk.....
........kok.....
...kk...kok.kk..
..kck..kok..kck.
.kck...kok...kck
kck....kok....kc
kck...kok.....kc
.kck..kok....kck
..kck.kok...kck.
...kkkok....kk..
.....kok........
.....kk.........
................
................""",
    "book": """
................
..kkkkkkkkkkkk..
.krrrrrrrrrrRRk.
.krroooooooorRk.
.krrrrrrrrrrrRk.
.krrrroyyorrrRk.
.krrrryooyrrrRk.
.krrrryooyrrrRk.
.krrrroyyorrrRk.
.krrrrrrrrrrrRk.
.krroooooooorRk.
.krrrrrrrrrrrRk.
.kkeeeeeeeeeeek.
.kRfffffffffffk.
..kkkkkkkkkkkkk.
................""",
    "skull": """
................
....kkkkkkkk....
..kkwwwwwwwwkk..
.kwwwwwwwwwwwlk.
.kwwwwwwwwwwwlk.
.kwkkkwwwkkkwlk.
.kwkkkwwwkkkwlk.
.kwkkkwkwkkkwlk.
.kwwwwkkkwwwwlk.
..kwwwwwwwwwlk..
...kwkwkwkwlk...
...kwkwkwkwlk...
....kkkkkkkk....
................
................
................""",
    "crown": """
................
.......kk.......
.kk...kyyk...kk.
kyok..koyk..kyok
kookk.kook.kkook
.kookkkoykkkook.
.koyokyooykoyok.
.koyooyoooooyok.
.kooooooooooook.
.kooroooCorooobk
.kooooooooooobk.
.kbbbbbbbbbbbbk.
..kkkkkkkkkkkk..
................
................
................""",
    "windows": """
................
.kkkkkkkkkkkkkk.
kllllllllllllllk
klkkkkkkkkkkkklk
klkcccckkcccCklk
klkcccckkccCCklk
klkkkkkkkkkkkklk
klkccCCkkCCCCklk
klkcCCCkkCCCBklk
klkkkkkkkkkkkklk
kggggggggggggggk
.kkkkkkkkkkkkkk.
.....kllllk.....
...kkkllllkkk...
...kgggggggdk...
...kkkkkkkkkk...""",
    "linux": """
................
kkkkkkkkkkkkkkkk
kggrgagvgggggggk
kkkkkkkkkkkkkkkk
kddddddddddddddk
kdvkddddddddddkk
kddvkdddddddddkk
kdddvkddddddddkk
kddvkdddddddddkk
kdvkdvvvvvddddkk
kddddddddddddddk
kddddddddddddddk
kddddddddddddddk
kkkkkkkkkkkkkkkk
................
................""",
    "mac": """
................
..kkkkkkkkkkkk..
.kllllllllllllk.
.klkkkkkkkkkklk.
.klkUUUUuuuuklk.
.klkUUUuuuuaklk.
.klkUUuuuuaaklk.
.klkUuuuuaaoklk.
.klkuuuuaaooklk.
.klkkkkkkkkkklk.
.kllllllllllllk.
kkkkkkkkkkkkkkkk
klllllkkkklllllk
kgggggggggggggdk
.kkkkkkkkkkkkkk.
................""",
    "handheld": """
................
................
.kkkkkkkkkkkkkk.
kuuuuuuuuuuuuuuk
kuwukkkkkkkkuruk
kwwwkccccvvkruyk
kuwukcccvvvkuvuk
kuuukccvvvVkuuuk
kUUUkcvvvVVkUUUk
kUdUkkkkkkkkUdUk
kdddUUUkkUUUdddk
kUdUUUUUUUUUUdUk
kUUUUUUUUUUUUUUk
.kkkkkkkkkkkkkk.
................
................""",
    "phone": """
...kkkkkkkkkk...
..kddddkkddddk..
..kdkkkkkkkkdk..
..kdkcccccckdk..
..kdkccccvvkdk..
..kdkcccvvvkdk..
..kdkccvvvVkdk..
..kdkcvvvVVkdk..
..kdkvvvVVVkdk..
..kdkvvVVVVkdk..
..kdkvVVVVVkdk..
..kdkkkkkkkkdk..
..kddddddddddk..
..kdddkggkdddk..
..kddddddddddk..
...kkkkkkkkkk...""",
    "globe": """
.....kkkkkk.....
...kkCCCvvCkk...
..kcCCCvvvvCCk..
.kcCCCvvvvvCCCk.
.kcvvCCvvvCCCvk.
kcvvvvCCvCCCCvvk
kCvvvvvCCCCvvvvk
kCCvvvvCCCvvvvVk
kCCCvvvCCCvvvvVk
kCCCvvCCCCCvvVBk
kCCCvvCCCCCCVBBk
.kCCCvCCCCCCBBk.
.kCCCCCCvvCBBBk.
..kBCCCvvVVBBk..
...kkBBBBBBkk...
.....kkkkkk.....""",
    "heart": """
................
..kkkk....kkkk..
.krrrrk..krrrrk.
krpprrrkkrrrrrRk
krpprrrrrrrrrrRk
krprrrrrrrrrrrRk
krrrrrrrrrrrrRRk
krrrrrrrrrrrrRRk
.krrrrrrrrrrRRk.
..krrrrrrrrRRk..
...krrrrrrRRk...
....krrrrRRk....
.....krrRRk.....
......kRRk......
.......kk.......
................""",
    "slime": """
................
................
.......kk.......
......kuuk......
.....kuwuuk.....
....kuwuuuuk....
...kuwuuuuuuk...
..kuuuuuuuuuUk..
.kuukkuuuukkuUk.
.kuukwkuuukwkUk.
kuuukkkuuukkkuUk
kuuuuuuuuuuuuuUk
kUuuuukkkkuuuuUk
kUUuuuuuuuuuuUUk
.kUUUUUUUUUUUUk.
..kkkkkkkkkkkk..""",
    "star": """
.......kk.......
.......kk.......
......kyok......
......kyok......
.....kyyook.....
kkkkkkyyookkkkkk
kyyyyyyoooooooak
.kyyyyoooooooak.
..kyyoooooooak..
...kyooooooak...
...kyoooooaak...
..kyyooooooaak..
..kyoookkoooak..
.kyookk..kkooak.
.kokk......kkak.
.kk..........kk.""",
}


def rgba(c, a=255):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5)) + (a,)


def drawn(text, ink=INK):
    rows = text.split()
    w = max(map(len, rows))
    im = Image.new("RGBA", (w, len(rows)), (0, 0, 0, 0))
    q = im.load()
    for y, r in enumerate(rows):
        for x, c in enumerate(r):
            if c != ".":
                q[x, y] = rgba(ink[c])
    return im


def outlined(im, dark="#140c20"):
    """Contour sombre d'un point autour du dessin."""
    o = Image.new("RGBA", im.size, (0, 0, 0, 0))
    a, q = im.load(), o.load()
    w, h = im.size
    for y in range(h):
        for x in range(w):
            if a[x, y][3]:
                for dx, dy in ((0, 1), (1, 0), (0, -1), (-1, 0)):
                    if 0 <= x + dx < w and 0 <= y + dy < h:
                        q[x + dx, y + dy] = rgba(dark)
    o.alpha_composite(im)
    return o


def shape(f):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    q = im.load()
    for y in range(16):
        for x in range(16):
            c = f(x, y)
            if c:
                q[x, y] = rgba(INK.get(c, c)) if len(c) < 9 else rgba(c[:7], int(c[7:], 16))
    return im


def icons():
    out = {}
    for name, text in ICONS.items():
        im = drawn(text)
        out[name] = im.crop((0, 0, 16, 16))
    # formes simples, tracees par le calcul
    r = lambda x, y, cx=7.5, cy=7.5: math.hypot(x - cx, y - cy)
    out["play"] = outlined(shape(lambda x, y: ("w" if x == 3 or y < x - 0 and abs(y - 7.5) > (13.5 - x) * 0.62 - 1 and y < 8 else "y" if y < 7 else "o") if 3 <= x <= 13 and abs(y - 7.5) <= (13.5 - x) * 0.62 else None))
    out["zone"] = shape(lambda x, y: "o" if 6.2 < r(x, y) <= 7.6 else "#ff903066" if r(x, y) <= 6.2 and not r(x, y) <= 2.2 else "w" if r(x, y) <= 1 else "r" if r(x, y) <= 2.2 else None)
    out["lens"] = outlined(shape(lambda x, y: "c" if r(x, y, 6, 6) <= 2.9 and x + y < 11 else "C" if r(x, y, 6, 6) <= 3.4 else "o" if r(x, y, 6, 6) <= 4.7
                                 else "b" if abs(x - y) <= 1 and 9 <= x <= 13 and 9 <= y <= 13 else None))
    out["clock"] = outlined(shape(lambda x, y: None if r(x, y) > 6.6 else "o" if r(x, y) > 5 else "r" if x in (7, 8) and 4 <= y <= 7 or y in (7, 8) and 8 <= x <= 10 else "w"))
    for name, (hi, mid, lo) in {"gold": ("y", "o", "b"), "silver": ("w", "l", "g"), "bronze": ("s", "a", "n")}.items():
        out[name] = outlined(shape(lambda x, y: (hi if r(x, y, 6, 8.5) < 2 else mid if r(x, y, 7.5, 10) < 3.4 else lo) if r(x, y, 7.5, 10) < 4.4
                                   else ("C" if x < 7.5 else "r") if y < 7 and 0 <= (x if x < 7.5 else 15 - x) - 2 - y * 0.6 <= 3 else None))
    out["lock"] = outlined(shape(lambda x, y: ("k" if x in (7, 8) and 9 <= y <= 11 else "o" if x < 11 else "b") if 3 <= x <= 12 and 7 <= y <= 13
                                 else "l" if 2.6 < r(x, y, 7.5, 6.5) <= 4.6 and y < 7 else None))
    off = out["note"].copy()
    q = off.load()
    for y in range(16):
        for x in range(16):
            if q[x, y][3] and q[x, y][:3] != rgba("#140c20")[:3]:
                q[x, y] = rgba("#6c7490")
    slash = outlined(shape(lambda x, y: "r" if abs(x - y) <= 0.6 and 1 <= x <= 14 or x - y == 1 and 2 <= x <= 14 else None))
    off.alpha_composite(slash)
    out["mute"] = off
    return out


# ---------------------------------------------------------------- cadres (border-image)
GOLD = ("#fff6b8", "#ffd23c", "#d88818", "#7c4210", "#2a1408")


def ring(q, n, r, tl, br):
    """Carre vide de n points de cote a r points du bord : clair en haut a gauche, sombre en bas a droite."""
    for i in range(r, n - r):
        q[i, r] = q[r, i] = rgba(tl)
    for i in range(r, n - r):
        q[i, n - 1 - r] = q[n - 1 - r, i] = rgba(br)


def window(gem=("#b8f8ff", "#38a8f0", "#1c50b0"), metal=GOLD):
    """Fenetre : trois rangs de metal, coins en pierre. Decoupe de 8 points."""
    n = 24
    im = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    q = im.load()
    hi, mid, lo, dark, ink = metal
    ring(q, n, 0, ink, ink)
    ring(q, n, 1, hi, lo)
    ring(q, n, 2, mid, mid)
    ring(q, n, 3, dark, hi)
    ring(q, n, 4, ink, ink)
    # une encoche au milieu de chaque cote : le motif se repete
    for a, b in ((11, 1), (12, 1), (11, n - 2), (12, n - 2)):
        q[a, b] = q[b, a] = rgba(dark)
    for a, b in ((11, 2), (12, 2), (11, n - 3), (12, n - 3)):
        q[a, b] = q[b, a] = rgba(lo)
    # coins : une pierre taillee dans une monture
    for cx, cy in ((3, 3), (n - 4, 3), (3, n - 4), (n - 4, n - 4)):
        for dy in range(-3, 4):
            for dx in range(-3, 4):
                d = abs(dx) + abs(dy)
                x, y = cx + dx, cy + dy
                if max(abs(dx), abs(dy)) == 3 and d > 4:
                    q[x, y] = (0, 0, 0, 0) if d == 6 and (x in (0, n - 1) and y in (0, n - 1)) else rgba(ink)
                elif max(abs(dx), abs(dy)) == 3 or d == 4:
                    q[x, y] = rgba(ink)
                elif d == 3:
                    q[x, y] = rgba(hi if dx + dy < 0 else lo)
                elif d == 2:
                    q[x, y] = rgba(mid)
                else:
                    q[x, y] = rgba(gem[0] if dx + dy < 0 else gem[1] if dx + dy == 0 else gem[2])
    return im


def button(hi, top, mid, low, ink="#140c20", down=False):
    """Bouton en relief, 16 x 16, decoupe 5 5 6 5. `down` : enfonce."""
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    q = im.load()
    y0, y1 = (2, 15) if down else (0, 13)
    for y in range(y0, 16):
        for x in range(16):
            edge = x in (0, 15) or y in (y0, 15)
            corner = (x in (0, 15) and y in (y0, 15)) or (x in (0, 15) and y in (y0 + 1, 14)) or (x in (1, 14) and y in (y0, 15))
            if corner and (x in (0, 15) and y in (y0, 15)):
                continue
            if edge or corner:
                if corner and x in (0, 15):
                    continue
                q[x, y] = rgba(ink)
            elif y >= y1 - (0 if down else 1) and not down:
                q[x, y] = rgba(ink if y == y1 - 1 and False else low)
            elif y == y0 + 1 or x == 1:
                q[x, y] = rgba(hi)
            elif x == 14 or y == y1 - 2:
                q[x, y] = rgba(low)
            else:
                q[x, y] = rgba(top if y < y0 + 7 else mid)
    for x, y in ((1, y0 + 1), (14, y0 + 1), (1, 14), (14, 14)):
        q[x, y] = rgba(ink)
    return im


def slot(back, hi, lo, ink="#0a0818"):
    """Case d'inventaire, creuse : 16 x 16, decoupe 4."""
    im = Image.new("RGBA", (16, 16), rgba(back, 235))
    q = im.load()
    ring(q, 16, 0, ink, ink)
    ring(q, 16, 1, lo, hi)
    for x, y in ((0, 0), (15, 0), (0, 15), (15, 15)):
        q[x, y] = (0, 0, 0, 0)
    for x, y in ((1, 1), (14, 1), (1, 14), (14, 14)):
        q[x, y] = rgba(ink)
    return im


def cursor():
    """Curseur de selection : quatre coins dores, decoupe de 8 points."""
    im = Image.new("RGBA", (24, 24), (0, 0, 0, 0))
    q = im.load()
    corner = ["kkkkkkk.", "kyyyyok.", "kyoookk.", "kyokkk..", "kyok....", "kokk....", "kkk.....", "........"]
    for y, r in enumerate(corner):
        for x, c in enumerate(r):
            if c != ".":
                for px, py in ((x, y), (23 - x, y), (x, 23 - y), (23 - x, 23 - y)):
                    q[px, py] = rgba(INK[c])
    return im


def rule():
    """Filet : une pierre entre deux traits dores."""
    im = Image.new("RGBA", (128, 9), (0, 0, 0, 0))
    q = im.load()
    for x in range(128):
        d = abs(x - 63.5)
        if d < 7 or d > 63:
            continue
        a = 255 if d < 44 else 255 - int((d - 44) * 12)
        q[x, 3], q[x, 4], q[x, 5] = rgba("#fff0a0", max(0, a)), rgba("#e09828", max(0, a)), rgba("#4a2408", max(0, a))
    for y in range(9):
        for x in range(59, 69):
            d = abs(x - 63.5) + abs(y - 4)
            if d <= 5:
                q[x, y] = rgba("#2a1408" if d > 4 else "#ffd23c" if d > 3 else "#b8f8ff" if x + y < 66 else "#38a8f0" if d < 2 else "#1c50b0")
    return im


def bar():
    """Bande de metal rivetee, sous la barre du haut (motif de 32 x 6)."""
    im = Image.new("RGBA", (32, 6), (0, 0, 0, 0))
    q = im.load()
    hi, mid, lo, dark, ink = GOLD
    for x in range(32):
        for y, c in enumerate((ink, hi, mid, lo, dark, ink)):
            q[x, y] = rgba(c)
    for x, y, c in ((0, 1, dark), (0, 2, dark), (0, 3, dark), (0, 4, ink), (1, 1, "#ffffff"), (31, 3, dark)):
        q[x, y] = rgba(c)
    for y in range(1, 5):
        for x in range(13, 19):
            d = abs(x - 15.5) + abs(y - 2.5)
            if d <= 3:
                q[x, y] = rgba(ink if d > 2 else "#b8f8ff" if x + y < 17.5 else "#38a8f0" if x + y < 19 else "#1c50b0")
    return im


def cloth():
    """Fond des fenetres : losanges a peine visibles, 16 x 16."""
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    q = im.load()
    for y in range(16):
        for x in range(16):
            d = abs(x - 7.5) + abs(y - 7.5)
            if 7 <= d < 8:
                q[x, y] = rgba("#8890ff", 26)
            elif d < 1.5:
                q[x, y] = rgba("#c0c8ff", 30)
    return im


def curtain():
    """Rideau rouge des deux stages caches, 160 x 90."""
    im = Image.new("RGBA", (160, 90), (0, 0, 0, 255))
    q = im.load()
    reds = ["#30040c", "#5c0a18", "#8c1424", "#b82434", "#e04850"]
    dots = ((0.2, 0.7), (0.95, 0.45))
    for y in range(90):
        for x in range(160):
            side = -1 if x < 80 else 1
            fold = math.sin((x + side * (y / 90) ** 2 * 7) * 0.62 + side * 0.6)
            v = (fold * 0.5 + 0.5) ** 1.3 * 3.3 + 0.35 - 0.9 * max(0, y - 66) / 24 + (0.5 if y < 12 else 0)
            if abs(x - 79.5) < 1.2:
                v = 0
            i = int(v)
            q[x, y] = rgba(reds[max(0, min(4, i + (v - i > dots[y % 2][x % 2])))])
    for x in range(160):  # lambrequin et franges d'or
        drop = 10 + int(5 * abs(math.sin(x * math.pi / 32)))
        for y in range(drop + 4):
            f = math.sin(x * 0.8 + y * 0.12)
            q[x, y] = rgba("#c82c3c" if f > 0.3 else "#98182c" if f > -0.5 else "#6c0c1c") if y < drop else rgba("#ffd23c" if (x + y) % 2 else "#a86414")
        q[x, 0], q[x, 1], q[x, 2] = rgba("#fff6b8"), rgba("#f0a828"), rgba("#7c4210")
        q[x, 88], q[x, 89] = rgba("#a86414" if x % 3 else "#ffd23c"), rgba("#5c2c0c")
    mark = drawn(".kkkkkk. kyyyyyok kyyookyo kyokkyyo kkk.kyyo ..kkyyok ..kyyok. ..kyok.. ..kkkk.. ..kyok.. ..kook.. ..kkkk..")
    im.alpha_composite(mark.resize((mark.width * 3, mark.height * 3), 0), (80 - mark.width * 3 // 2, 36))
    return im


# ---------------------------------------------------------------- sablier du titre
def hourglass():
    """16 images de 48 x 48 : le sable coule, puis le sablier se retourne."""
    W, H, N = 32, 40, 12
    half = lambda y: 1.2 + 7.6 * min(1.0, abs(y - 19.5) / 9.0) ** 1.35  # demi-largeur du verre

    def glass(fill):
        im = Image.new("RGBA", (W, H), (0, 0, 0, 0))
        q = im.load()
        top = 8 + 11 * fill  # surface du sable en haut
        heap = 31 - 10 * fill  # sommet du tas en bas
        for y in range(6, 34):
            hw = half(y)
            for x in range(W):
                d = x - 15.5
                if abs(d) > hw + 1:
                    continue
                if abs(d) > hw:
                    q[x, y] = rgba("#e8f8ff" if d < 0 else "#88b8e0")
                    continue
                sand = (y < 19 and y >= top + (hw - abs(d)) * 0.12) or (y > 20 and y >= heap + abs(d) * 0.55)
                if sand:
                    q[x, y] = rgba("#fff0a0" if d < -hw * 0.35 else "#f8c030" if d < hw * 0.45 else "#c87818")
                elif abs(d) < 0.6 and 18 <= y < 31 and 0 < fill < 1:
                    q[x, y] = rgba("#ffe070")
                else:
                    q[x, y] = rgba("#b8e8ff", 150) if d < -hw * 0.5 else rgba("#305890", 130)
        for y0 in (1, 34):  # plateaux
            for y in range(y0, y0 + 5):
                for x in range(4, 28):
                    if (x in (4, 27)) and y in (y0, y0 + 4):
                        continue
                    k = y - y0
                    q[x, y] = rgba("#2a1408" if k in (0, 4) or x in (4, 27) else ("#fff6b8" if k == 1 else "#ffd23c" if k == 2 else "#b86818") if x < 22 else "#a05810")
        for x0 in (6, 24):  # colonnettes
            for y in range(6, 34):
                q[x0, y], q[x0 + 1, y] = rgba("#ffd23c"), rgba("#7c4210")
        return outlined(im)

    S = 48  # assez large pour le demi-tour
    frames = []
    for i in range(N):
        big = Image.new("RGBA", (S, S), (0, 0, 0, 0))
        big.paste(glass(i / (N - 1)), ((S - W) // 2, (S - H) // 2))
        frames.append(big)
    for turn in (40, 80, 120, 160):
        frames.append(frames[N - 1].rotate(-turn, Image.NEAREST, center=(S / 2 - 0.5, S / 2 - 0.5)))
    o = Image.new("RGBA", (S * len(frames), S), (0, 0, 0, 0))
    for i, f in enumerate(frames):
        o.paste(f, (i * S, 0))
    return o


def pointer(gem):
    """Fleche de la souris, 2 x 12 points de cote."""
    im = drawn("""
kk..........
kyk.........
kyok........
kyook.......
kyoook......
kyooook.....
kyoooook....
kyooookkk...
kyokook.....
kkkkook.....
k..kccCk....
....kCk.....""", {**INK, "c": gem[0], "C": gem[1]})
    return im.resize((im.width * 2, im.height * 2), 0)


# ---------------------------------------------------------------- titre
def title(dest):
    """Lettres dorees du titre : police a empattements passee en points, degrade trame, relief. A refaire seulement si le titre change."""
    ramp = ["#fffbe0", "#fff0a0", "#ffe060", "#ffc830", "#f0a020", "#d07814", "#a85010", "#d88020", "#ffc040", "#ffe890"]

    def mask(size, s, gap):
        f = ImageFont.truetype("C:/Windows/Fonts/ANTQUAB.TTF", size)
        im = Image.new("L", (900, size * 2), 0)
        d, x = ImageDraw.Draw(im), 4
        for c in s:
            d.text((x, 6), c, fill=255, font=f)
            x += round(f.getlength(c)) + gap if c != " " else round(size * 0.36)
        im = im.point(lambda v: 255 if v > 120 else 0)
        return im.crop(im.getbbox())

    def gilt(m, deep):
        w, h = m.size
        o = Image.new("RGBA", (w + 6, h + 6 + deep), (0, 0, 0, 0))
        p, q = m.load(), o.load()
        on = lambda x, y: 0 <= x < w and 0 <= y < h and p[x, y] > 0
        pts = [(x, y) for y in range(h) for x in range(w) if on(x, y)]
        for x, y in pts:
            for k in range(deep + 1):
                for dx in (-2, -1, 0, 1, 2):
                    for dy in (-2, -1, 0, 1, 2):
                        if abs(dx) + abs(dy) < 4:
                            q[x + 3 + dx, y + 2 + dy + k] = rgba("#1a0a14")
        for x, y in pts:
            for k in range(1, deep + 1):
                if not on(x, y + k):
                    q[x + 3, y + 2 + k] = rgba("#8c4410" if k < deep else "#5c2408")
        for x, y in pts:
            t = y / (h - 1) * (len(ramp) - 1)
            i = int(t)
            i += i < len(ramp) - 1 and t - i > ((0.2, 0.7), (0.95, 0.45))[y % 2][x % 2]
            c = ramp[i]
            if not on(x - 1, y) or not on(x, y - 1):
                c = "#fffff0" if y < h * 0.55 else "#ffd860"
            elif not on(x + 1, y):
                c = ramp[min(i + 2, 6)] if y < h * 0.7 else "#a85010"
            q[x + 3, y + 2] = rgba(c)
        return o

    a, b = gilt(mask(50, "A SURVIVOR", 1), 4), gilt(mask(31, "TO THE PAST", 2), 3)
    side = (a.width - b.width) // 2 - 8
    W = a.width
    o = Image.new("RGBA", (W, a.height + b.height + 1), (0, 0, 0, 0))
    o.alpha_composite(a, (0, 0))
    y = a.height + 1
    o.alpha_composite(b, ((W - b.width) // 2, y))
    # une lame de chaque cote de la seconde ligne
    line = Image.new("RGBA", (side, 9), (0, 0, 0, 0))
    q = line.load()
    for x in range(side):
        for k, c in ((2, "#1a0a14"), (3, "#fff0a0"), (4, "#f0a020"), (5, "#8c4410"), (6, "#1a0a14")):
            if x > (3 if k in (2, 6) else 1):
                q[x, k] = rgba(c)
    for yy in range(9):
        for x in range(side - 10, side):
            d = abs(x - (side - 5)) + abs(yy - 4)
            if d <= 4:
                q[x, yy] = rgba("#1a0a14" if d == 4 else "#ffd23c" if d == 3 else "#b8f8ff" if x + yy < side - 1 else "#38a8f0")
    at = y + b.height // 2 - 6
    o.alpha_composite(line, (4, at))
    o.alpha_composite(line.transpose(Image.FLIP_LEFT_RIGHT), (W - side - 4, at))
    o.save(Path(dest) / "title.png", optimize=True)
    return o.size


def save(dest):
    """Ecrit ui.png (icones, 16 x 16, sur une ligne), les cadres et le sablier ; rend l'ordre des icones."""
    dest = Path(dest)
    dest.mkdir(parents=True, exist_ok=True)
    ic = icons()
    sheet = Image.new("RGBA", (16 * len(ic), 16), (0, 0, 0, 0))
    for i, im in enumerate(ic.values()):
        sheet.paste(im, (16 * i, 0))
    sheet.save(dest / "ui.png", optimize=True)
    window().save(dest / "window.png", optimize=True)
    window(gem=("#ffd8d8", "#f04850", "#901830")).save(dest / "window-red.png", optimize=True)
    window(gem=("#e8ffd8", "#48c850", "#1c7038"), metal=("#e8f0ff", "#b0bcd8", "#707c9c", "#3c4460", "#10121e")).save(dest / "window-iron.png", optimize=True)
    for name, c in {"gold": ("#fffbd0", "#ffdc58", "#f0a828", "#8c4c10"), "green": ("#d8ffc8", "#68d860", "#2ca048", "#0c5428"),
                    "blue": ("#d8f0ff", "#6098f8", "#3c60d8", "#1c2c80"), "night": ("#a8b0f0", "#4850a8", "#30347c", "#161840"),
                    "silver": ("#ffffff", "#d0d8e8", "#a0a8c0", "#4c5470"), "bronze": ("#ffe0b8", "#e89858", "#b86830", "#5c2c10")}.items():
        button(*c).save(dest / f"b-{name}.png", optimize=True)
        button(*c, down=True).save(dest / f"b-{name}-on.png", optimize=True)
    slot("#141a4c", "#6470c8", "#080a24").save(dest / "slot.png", optimize=True)
    slot("#3a2a10", "#ffd860", "#8c5410").save(dest / "slot-on.png", optimize=True)
    cursor().save(dest / "cursor.png", optimize=True)
    rule().save(dest / "rule.png", optimize=True)
    bar().save(dest / "bar.png", optimize=True)
    cloth().save(dest / "cloth.png", optimize=True)
    curtain().save(dest / "curtain.png", optimize=True)
    hourglass().save(dest / "sand.png", optimize=True)
    pointer(("#80e0f8", "#3088e0")).save(dest / "pointer.png", optimize=True)
    pointer(("#ffa0a8", "#f04850")).save(dest / "pointer-on.png", optimize=True)
    return list(ic)
