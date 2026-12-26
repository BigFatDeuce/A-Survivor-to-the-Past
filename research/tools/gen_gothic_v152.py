"""1.5.2 : Link et Zelda gothiques, par changement de couleurs de la planche de Link (A Link to the Past) et de celle de Zelda
(Randomizer, Myriachan) : aucun pixel deplace. Ecrit assets/source/Derived - gothic_v152.png et data/sprites/v152_gothic.ron
(memes cadres, marche comprise), six couleurs de cheveux chacun. Lecture seule des planches d'origine.
    python research/tools/gen_gothic_v152.py        Puis : cargo run -p forge
"""
import re

from PIL import Image

from gen_wardrobe_v064 import ROOT, SPRITES, SRC, find_sprite

OUT = "Derived - gothic_v152.png"
OUTLINE = (24, 22, 30)
CLOTH, CLOTH_LIT, CLOTH_HI = (46, 43, 57), (82, 77, 99), (128, 122, 148)
SILVER, WHITE = (206, 210, 224), (248, 248, 248)
SKIN, SKIN_MID, SKIN_DARK = (252, 206, 168), (226, 164, 124), (168, 108, 84)
BLOND, BLOND_LIT, GOLD = (232, 180, 56), (252, 222, 112), (252, 222, 112)
GEM, GEM_LIT = (120, 48, 176), (196, 112, 248)
INK = (104, 82, 92)
# cheveux : suffixe du sprite -> (teinte, reflet)
HAIRS = {
    "": (BLOND, BLOND_LIT),
    "_red": ((136, 20, 36), (196, 48, 60)),
    "_black": ((36, 36, 64), (88, 90, 132)),
    "_purple": ((112, 44, 156), (172, 96, 216)),
    "_silver": ((172, 176, 196), (232, 236, 248)),
    "_blue": ((36, 60, 148), (80, 120, 212)),
}

# capuche et tunique noires, liseres d'argent, manches blanches, avant-bras tatoues
LINK = {
    (40, 40, 40): OUTLINE,
    (56, 144, 104): CLOTH, (64, 216, 112): CLOTH_LIT,
    (80, 144, 16): CLOTH, (120, 184, 32): CLOTH_LIT,
    (232, 96, 176): "hair", (184, 104, 32): SKIN_DARK, (240, 160, 104): SKIN,
    (224, 144, 80): INK, (136, 88, 40): SILVER, (240, 216, 64): SILVER,
    (248, 120, 0): CLOTH_HI, (192, 24, 32): CLOTH,
}
# robe noire, chaine d'argent, joyau violet ; la planche a une meme couleur pour deux choses (peau et reflets des cheveux, ombre de la peau et
# cheveux, yeux et tissu blanc) : `zelda_px` les separe selon leur place dans l'image
ZELDA = {
    (41, 41, 41): OUTLINE,
    (189, 106, 32): "hair", (246, 164, 106): SKIN, (230, 148, 82): SKIN_MID,
    (197, 131, 246): CLOTH, (238, 98, 180): SILVER,
    (246, 222, 65): GOLD, (57, 148, 106): GEM, (65, 222, 115): GEM_LIT,
}


def zelda_px(old, c, side, x, y):
    """`side` : down, side ou up ; `y` compte depuis le haut de la tete."""
    if old == (255, 255, 255):
        eye = y < 11 and (side != "down" or y < 7 or 4 <= x <= 11)
        return WHITE if eye else CLOTH_LIT
    if c == SKIN and (side == "up" or (side == "down" and y <= 4) or (side == "side" and (y <= 5 or (x < 10 and y < 13)))):
        return "lit"
    if c == "hair" and ((side == "down" and (y >= 13 or (y >= 9 and 5 <= x <= 10))) or (side == "side" and y >= 14)):
        return SKIN_MID
    return c


def frames(body):
    return sorted({tuple(map(int, m)) for m in re.findall(r"\((\d+), (\d+), (\d+), (\d+)\)", body)})


def paint(im, zelda, side, hair):
    w, h = im.size
    px = im.load()
    top = next(y for y in range(h) if any(px[x, y][3] for x in range(w)))
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a == 0:
                continue
            c = (LINK if not zelda else ZELDA).get((r, g, b), (r, g, b))
            if zelda:
                c = zelda_px((r, g, b), c, side, x, y - top)
            c = {"hair": hair[0], "lit": hair[1]}.get(c, c) if isinstance(c, str) else c
            px[x, y] = (*c, 255)


def main():
    sheets, blocks, y = [], [], 0
    for out, base, hair in [(f"{b}_gothic{k}", b, h) for b in ("link", "zelda") for k, h in HAIRS.items()]:
        source, trans, body = find_sprite(base)
        path = next(p for p in SRC.rglob("*.png") if p.as_posix().endswith(source) and "Oracle" not in p.name)
        im = Image.open(path).convert("RGBA")
        for key in re.findall(r"#(\w{6})", trans or ""):
            k = tuple(bytes.fromhex(key))
            im.putdata([(0, 0, 0, 0) if p[:3] == k else p for p in im.getdata()])
        # les cadres, l'un a cote de l'autre
        at, x, row = {}, 0, Image.new("RGBA", (18 * len(frames(body)), 28))
        for f in frames(body):
            cut = im.crop((f[0], f[1], f[0] + f[2], f[1] + f[3]))
            anim = next(l for l in body.splitlines() if str(f) in l)
            paint(cut, base == "zelda", re.search(r"_(down|side|up)", anim).group(1), hair)
            # calee en bas, comme sur la planche : forge pose les pieds sur le bas commun, d'ou le rebond de la marche
            row.paste(cut, (x, 28 - f[3]))
            at[f] = (x, y + 28 - f[3], f[2], f[3])
            x += f[2] + 1
        sheets.append((row, y))
        y += 28
        new = re.sub(r"\((\d+), (\d+), (\d+), (\d+)\)", lambda m: str(at[tuple(map(int, m.groups()))]), body)
        blocks.append(f'                "{out}": {{{new}}},\n')
    sheet = Image.new("RGBA", (max(r.width for r, _ in sheets), y))
    for r, ry in sheets:
        sheet.paste(r, (0, ry))
    sheet.save(SRC / OUT)
    ron = ("// Link et Zelda gothiques (1.5.2). Genere par research/tools/gen_gothic_v152.py, ne pas modifier.\n(\n    sheets: [\n        (\n"
           f'            source: "{OUT}",\n            sprites: {{\n{"".join(blocks)}            }},\n        ),\n    ],\n)\n')
    (SPRITES / "v152_gothic.ron").write_text(ron, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
