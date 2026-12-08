"""Icones des armes de la 0.6.2 : ecrit assets/source/Derived - items_v062.png et data/sprites/v062_items.ron.
Usage : python gen_items_v062.py <racine du projet> [apercu.png]

Planche « Items (The Minish Cap-Style) » de ChaosMiles07 (et contributeurs nommes sur la planche).
Chaque case de 16x16 (grille de 17 px) a son propre fond : il est retire par remplissage depuis les bords.
Lanterne bleue et jarre de Vaati : recolorations des icones d'origine (teinte decalee)."""
import colorsys
import os
import sys
from PIL import Image

ROOT = sys.argv[1]
SRC = os.path.join(ROOT, 'assets', 'source')
SHEET = 'Custom _ Edited - The Legend of Zelda Customs - Items - Items (The Minish Cap-Style).png'

# nom de l'icone -> (colonne, ligne) dans la grille, decalage de teinte (degres) ou None
CELLS = [
    ('icon_slingshot', (15, 29), None),
    ('icon_hyper_slingshot', (7, 48), None),
    ('icon_roc_feather', (1, 48), None),
    ('icon_roc_cape', (2, 48), None),
    ('icon_lantern', (3, 85), None),
    ('icon_blue_lantern', (3, 85), 190),
    ('icon_gust_jar', (7, 79), None),
    ('icon_vaati_jar', (7, 79), 75),
    ('icon_ocarina', (16, 29), None),
    ('icon_ocarina_of_time', (16, 30), None),
    ('icon_din_fire', (19, 27), None),
    ('icon_din_wrath', (15, 28), None),
    ('icon_lens_of_truth', (11, 31), None),
    ('icon_kinstone', (26, 81), None),
    # 1.0 : reliques des Elements (Terre : tourbillon dore de la rangee Four Swords Adventures)
    ('icon_element_earth', (3, 76), None),
    ('icon_element_water', (31, 86), None),
    ('icon_element_fire', (32, 86), None),
    ('icon_element_wind', (26, 87), None),
    # 1.0.9 : Super grappin = celui d'Ocarina of Time (violet)
    ('icon_longshot', (18, 30), None),
]
# 1.0.9 : evolutions tirees des icones d'A Link to the Past (fond #800080), seule une teinte change :
# nom -> (boite x, y, l, h), teinte source (degres), teinte voulue
ALTTP = 'SNES - The Legend of Zelda_ A Link to the Past - Miscellaneous - Items (Overworld).png'
ALTTP_CELLS = [
    ('icon_witch_powder', (96, 97, 16, 15), 25, 288),   # sac orange -> violet, ruban rose garde
    ('icon_great_somaria', (149, 120, 8, 16), 0, 47),   # canne rouge -> doree
]
SEED = (8, 47)


GRID = (32, 32, 32)


def grid_line(im, x, y0):
    """La colonne x est-elle une ligne de grille (gris fonce sur au moins 12 des 16 pixels de la case) ?"""
    return sum(im.getpixel((x, y))[:3] == GRID for y in range(y0, y0 + 16)) >= 12  # 1.1.1 : un cadre blanc voisin peut la couper


def grid_row(im, x0, y):
    """La ligne y est-elle une ligne de grille (gris fonce sur au moins 12 des 16 pixels de la case) ?"""
    return sum(im.getpixel((x, y))[:3] == GRID for x in range(x0, x0 + 16)) >= 12


def cell(im, k, j):
    """Case (k, j) sans son fond (pixels de la couleur du coin relies au bord).
    Dans le bas de la planche, la grille est decalee d'un pixel vers la gauche, et parfois vers le
    haut (1.1.1 : sinon l'objet perd sa ligne du haut et garde la grille en bas) : on le detecte."""
    x0 = 17 * k + 1
    if not grid_line(im, x0 - 1, 17 * j + 1) and grid_line(im, x0 - 2, 17 * j + 1):
        x0 -= 1
    y0 = 17 * j + 1
    if not grid_row(im, x0, y0 - 1) and grid_row(im, x0, y0 - 2):
        y0 -= 1
    c = im.crop((x0, y0, x0 + 16, y0 + 16)).convert('RGBA')
    px = c.load()
    border = [(x, y) for x in range(16) for y in (0, 15)] + [(x, y) for y in range(16) for x in (0, 15)]
    bg = max((px[q][:3] for q in border), key=lambda v: sum(px[q][:3] == v for q in border))  # le coin peut etre le contour de l'objet
    todo = [(x, y) for x in range(16) for y in (0, 15)] + [(x, y) for y in range(16) for x in (0, 15)]
    seen = set()
    while todo:
        x, y = todo.pop()
        if (x, y) in seen or not (0 <= x < 16 and 0 <= y < 16):
            continue
        seen.add((x, y))
        if px[x, y][3] == 0 or px[x, y][:3] != bg:
            continue
        px[x, y] = (0, 0, 0, 0)
        todo += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    return c


def hue(c, deg):
    """Decale la teinte des pixels colores (le blanc et le noir restent)."""
    px = c.load()
    for y in range(c.height):
        for x in range(c.width):
            r, g, b, a = px[x, y]
            if not a:
                continue
            h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
            if s < 0.15:
                continue
            r, g, b = colorsys.hsv_to_rgb((h + deg / 360) % 1.0, s, v)
            px[x, y] = (round(r * 255), round(g * 255), round(b * 255), a)
    return c


def key(c, bg):
    px = c.load()
    for y in range(c.height):
        for x in range(c.width):
            if px[x, y][:3] == bg:
                px[x, y] = (0, 0, 0, 0)
    return c


def hue_near(c, src, dst):
    """Ne recolore que les pixels satures proches de la teinte `src` (a 40 degres pres)."""
    px = c.load()
    for y in range(c.height):
        for x in range(c.width):
            r, g, b, a = px[x, y]
            if not a:
                continue
            h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
            d = (h * 360 - src + 180) % 360 - 180
            if s < 0.35 or abs(d) > 40:
                continue
            r, g, b = colorsys.hsv_to_rgb(((h * 360 - src + dst) % 360) / 360, s, v)
            px[x, y] = (round(r * 255), round(g * 255), round(b * 255), a)
    return c


def main():
    im = Image.open(os.path.join(SRC, SHEET)).convert('RGBA')
    out = Image.new('RGBA', (17 * (len(CELLS) + 1 + len(ALTTP_CELLS)), 16), (0, 0, 0, 0))
    lines = []
    for n, (name, (k, j), shift) in enumerate(CELLS):
        c = cell(im, k, j)
        if shift:
            c = hue(c, shift)
        out.paste(c, (17 * n, 0))
        lines.append(f'                "{name}": {{ "0": (frames: [({17 * n}, 0, 16, 16)], pivot: (0, 0), align: Center) }},')
    # graine du lance-pierre : rognee a sa boite
    s = cell(im, *SEED)
    bb = s.getbbox()
    s = s.crop(bb)
    x0 = 17 * len(CELLS)
    out.paste(s, (x0, 0))
    lines.append(f'                "proj_seed": {{ "0": (frames: [({x0}, 0, {s.width}, {s.height})], pivot: (0, 0), align: Center) }},')
    al = Image.open(os.path.join(SRC, ALTTP)).convert('RGBA')
    for n, (name, (x, y, w, h), src, dst) in enumerate(ALTTP_CELLS):
        c = hue_near(key(al.crop((x, y, x + w, y + h)), (128, 0, 128)), src, dst)
        xo = 17 * (len(CELLS) + 1 + n)
        out.paste(c, (xo, 0))
        lines.append(f'                "{name}": {{ "0": (frames: [({xo}, 0, {w}, {h})], pivot: (0, 0), align: Center) }},')
    out.save(os.path.join(SRC, 'Derived - items_v062.png'))
    ron = ['// Version 0.6.2 : icones des nouvelles armes et reliques. Genere par research/tools/gen_items_v062.py.',
           '// Planche « Items (The Minish Cap-Style) », ChaosMiles07 et contributeurs. Voir CREDITS.md.',
           '(', '    sheets: [', '        (', '            source: "Derived - items_v062.png",', '            sprites: {']
    ron += lines
    ron += ['            },', '        ),', '    ],', ')', '']
    with open(os.path.join(ROOT, 'data', 'sprites', 'v062_items.ron'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(ron))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (60, 60, 60, 255))
        bg.alpha_composite(out)
        bg.resize((out.width * 4, out.height * 4), Image.NEAREST).save(sys.argv[2])
    print('ok', bb)


if __name__ == '__main__':
    main()
