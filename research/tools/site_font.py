"""Police du jeu en police web (WOFF), pour le site : chaque point des lettres de assets/gen/atlas.png devient un carre.

16 points par cadratin : nette a 16, 32, 48 px... Deux graisses : px.woff, et px-b.woff (chaque point double a droite).
Les signes absents du jeu (guillemets, tirets, oe...) sont dessines ici. Demande fontTools.
"""
import re
import unicodedata

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

U = 64  # unites par point : 1024 par cadratin
BASE = 11  # ligne de base, en points sous le haut d'une majuscule (contour compris)
UP, DOWN = 13, 3

# rangee du haut (1 : haut d'une majuscule, 10 : derniere au-dessus de la ligne de base), puis les points
MORE = {
    '"': (1, "#.# #.# #.#"), ";": (4, ".# .. .. .. .. .# .# #."), "·": (6, "## ##"), "•": (5, "### ### ###"),
    "«": (5, "..#..# .#..#. #..#.. .#..#. ..#..#"), "»": (5, "#..#.. .#..#. ..#..# .#..#. #..#.."),
    "_": (11, "#####"), "–": (6, "#####"), "—": (6, "########"), "−": (6, "#####"), "~": (6, ".#..# #.##."),
    "’": (1, "## ## .# #."), "‘": (1, ".# #. ## ##"), "“": (1, ".#.# #.#. #### ####"), "”": (1, "#### #### .#.# #.#."),
    "„": (9, "#### #### .#.# #.#."), "‚": (9, "## ## .# #."),
    "#": (3, ".#.#. .#.#. ##### .#.#. ##### .#.#. .#.#."), "*": (2, ".#.#. ..#.. ##### ..#.. .#.#."),
    "@": (3, ".####. #....# #.##.# #.##.# #.###. #..... .####."), "=": (5, "#### .... ####"),
    "<": (3, "...# ..#. .#.. #... .#.. ..#. ...#"), ">": (3, "#... .#.. ..#. ...# ..#. .#.. #..."),
    "[": (1, "### #.. #.. #.. #.. #.. #.. #.. #.. ###"), "]": (1, "### ..# ..# ..# ..# ..# ..# ..# ..# ###"),
    "|": (0, "# # # # # # # # # # # #"), "°": (1, ".#. #.# .#."), "º": (1, ".#. #.# #.# .#. ... ###"),
    "ª": (1, "##. ..# .## #.# .## ... ###"), "×": (4, "#...# .#.#. ..#.. .#.#. #...#"),
    "→": (4, "...#.. ....#. ###### ....#. ...#.."), "←": (4, "..#... .#.... ###### .#.... ..#..."),
    "↑": (3, "..#.. .###. #.#.# ..#.. ..#.. ..#.. ..#.."), "↓": (3, "..#.. ..#.. ..#.. ..#.. #.#.# .###. ..#.."),
    "œ": (3, ".##.##. #..#..# #..#..# #..#### #..#... #..#... #..#..# .##.##."),
    "Œ": (1, ".###### #..#... #..#... #..#... #..###. #..#... #..#... #..#... #..#... .######"),
    "æ": (3, "##.##. ..#..# ..#..# .##### #.#... #.#... #.#..# .#.##."),
    "Æ": (1, ".###### #..#... #..#... #..#... ######. #..#... #..#... #..#... #..#... #..####"),
}
# majuscules accentuees absentes du jeu : lettre, accent (rangee du haut -2), cedille
ACCENT = {"Ñ": ("N", ".#.# #.#."), "Ã": ("A", ".#.# #.#."), "Õ": ("O", ".#.# #.#."), "Ï": ("I", "... #.#"), "Ë": ("E", ".... #..#"),
          "Ì": ("I", "#.. .#."), "Ò": ("O", ".#.. ..#."), "Ç": ("C", "")}
SAME = {" ": None, "\u00a0": None, "\u202f": None, "`": "'", "′": "'"}


def points(rows, top):
    return {(x, top + j) for j, r in enumerate(rows) for x, c in enumerate(r) if c == "#"}


def glyphs(img, text):
    """{signe: (points, avance)} : police « ink » de l'atlas (texte de atlas.ron), et les signes ajoutes."""
    t = text[text.index("    fonts: {"):]
    t = t[t.index('"ink": ('):]
    out = {}
    for m in re.finditer(r"'(\\'|\\\\|[^'])': \(x: (\d+), y: (\d+), w: (\d+), h: (\d+), oy: (-?\d+)\)", t[:t.index("},")]):
        x, y, w, h, oy = (int(v) for v in m.groups()[1:])
        px = img.crop((x, y, x + w, y + h)).load()
        ch = m.group(1).replace("\\'", "'").replace("\\\\", "\\")
        out[ch] = ({(i - 1, oy + j) for i in range(w) for j in range(h) if px[i, j][3] > 127}, w - 1)
    for ch, (top, rows) in MORE.items():
        rows = rows.split()
        out[ch] = (points(rows, top), len(rows[0]) + 1)
    for ch, (letter, mark) in ACCENT.items():
        ink, adv = out[letter]
        more = points(mark.split(), -2) if mark else {(2, 11), (1, 12), (2, 12)}
        out[ch] = (ink | more, adv)
    for ch, like in SAME.items():
        out[ch] = out[like] if like else (set(), 4)
    return out


def loops(ink):
    """Contours d'un ensemble de points : chaque bord entre un point plein et un vide, points pleins a droite."""
    edges = {}
    for x, y in ink:
        for (dx, dy), a, b in (((0, -1), (x, y), (x + 1, y)), ((1, 0), (x + 1, y), (x + 1, y + 1)),
                               ((0, 1), (x + 1, y + 1), (x, y + 1)), ((-1, 0), (x, y + 1), (x, y))):
            if (x + dx, y + dy) not in ink:
                edges.setdefault(a, []).append(b)
    while edges:
        start = next(iter(edges))
        path, at, way = [], start, None
        while True:
            nexts = edges[at]
            # deux points qui se touchent par un coin : tourner a droite les garde separes
            k = 0
            if len(nexts) > 1 and way:
                k = next((i for i, n in enumerate(nexts) if (n[0] - at[0], n[1] - at[1]) == (-way[1], way[0])), 0)
            to = nexts.pop(k)
            if not nexts:
                del edges[at]
            d = (to[0] - at[0], to[1] - at[1])
            if d != way:
                path.append(at)
            at, way = to, d
            if at == start:
                break
        if len(path) > 2 and (path[0][0] == path[1][0] == path[-1][0] or path[0][1] == path[1][1] == path[-1][1]):
            path.pop(0)
        yield path


def thick(ink, ch):
    """Graisse : chaque point double a droite ; un vide d'un point entre deux jambages (m, N, w) s'elargit pour rester ouvert,
    et les accents gardent le leur (trema, tilde)."""
    gaps = [x for x in range(1, max(x for x, _ in ink)) if sum((x, y) not in ink and (x - 1, y) in ink and (x + 1, y) in ink for y in range(-4, 16)) >= 3]
    moved = {(x + sum(g < x for g in gaps), y) for x, y in ink}
    accents = (1 if ch.isupper() else 3) if len(unicodedata.normalize("NFD", ch)) > 1 and ord(ch) < 0x3000 else -99
    return moved | {(x + 1, y) for x, y in moved if y >= accents or (x + 2, y) not in moved}, 1 + len(gaps)


def build(img, text, bold, dest):
    g = glyphs(img, text)
    fb = FontBuilder(16 * U, isTTF=True)
    fb.updateHead(created=0, modified=0)  # meme police, meme fichier : rien a retelecharger
    names = {ch: f"u{ord(ch):04X}" for ch in g}
    fb.setupGlyphOrder([".notdef"] + sorted(names.values()))
    fb.setupCharacterMap({ord(ch): n for ch, n in names.items()})
    shapes, wide = {".notdef": TTGlyphPen(None).glyph()}, {".notdef": (5 * U, 0)}
    for ch, (ink, adv) in g.items():
        if bold and ink:
            ink, more = thick(ink, ch)
            adv += more
        pen = TTGlyphPen(None)
        for path in loops(ink):
            pts = [(x * U, (BASE - y) * U) for x, y in path]
            pen.moveTo(pts[0])
            for p in pts[1:]:
                pen.lineTo(p)
            pen.closePath()
        shapes[names[ch]] = pen.glyph()
        wide[names[ch]] = (adv * U, min((x for x, _ in ink), default=0) * U)
    fb.setupGlyf(shapes)
    fb.setupHorizontalMetrics(wide)
    fb.setupHorizontalHeader(ascent=UP * U, descent=-DOWN * U)
    fb.setupNameTable({"familyName": "Survivor", "styleName": "Bold" if bold else "Regular"})
    fb.setupOS2(sTypoAscender=UP * U, sTypoDescender=-DOWN * U, sTypoLineGap=0, usWinAscent=UP * U, usWinDescent=DOWN * U,
                sxHeight=8 * U, sCapHeight=10 * U, usWeightClass=700 if bold else 400)
    fb.setupPost(isFixedPitch=0)
    fb.font.flavor = "woff"
    fb.save(dest)
    return set(g)
