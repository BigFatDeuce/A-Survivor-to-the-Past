"""Version 1.5.2 : icones des deux nouvelles benedictions (Harmonie : anneaux lies ; Jeu : point d'interrogation), de l'Ecaille
d'argent (a la place de la Perle de lune, deja l'image des offrandes) et du Bouclier du combattant, plus detaille ; tirees comme les
autres (gen_icons_v111.grab) de la planche « Items (The Minish Cap-Style) », ChaosMiles07 et contributeurs.

    python research/tools/gen_icons_v152.py <racine du depot> [apercu.png]
Puis : cargo run -q -p forge"""
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen_icons_v111 import BLUE, grab  # noqa: E402
from gen_items_v062 import ROOT, SHEET, SRC  # noqa: E402

# nom de l'icone -> (colonne, ligne) dans la grille de 17 px
CELLS = [
    ('icon_linked_rings', (7, 6)),      # The Legend of Zelda
    ('icon_mystery', (14, 11)),         # Zelda II
    ('icon_silver_scale', (5, 29)),     # Ocarina of Time
    ('icon_blue_shield', (5, 16)),      # A Link to the Past
]


def hollow(c):
    """Fond bleu de la planche reste a l'interieur des anneaux : efface."""
    px = c.load()
    for y in range(c.height):
        for x in range(c.width):
            if px[x, y][3] and all(abs(v - w) < 12 for v, w in zip(px[x, y][:3], BLUE)):
                px[x, y] = (0, 0, 0, 0)
    return c


def whole(c):
    """Bord blanc du bouclier, que `grab` a pris pour un cadre de case et efface : les trous fermes reprennent ce blanc."""
    px, out = c.load(), set()
    todo = [(x, y) for x in range(c.width) for y in range(c.height) if x in (0, c.width - 1) or y in (0, c.height - 1)]
    while todo:
        x, y = todo.pop()
        if (x, y) in out or not (0 <= x < c.width and 0 <= y < c.height) or px[x, y][3]:
            continue
        out.add((x, y))
        todo += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    for y in range(c.height):
        for x in range(c.width):
            if not px[x, y][3] and (x, y) not in out:
                px[x, y] = (248, 248, 248, 255)
    return c


def main():
    im = Image.open(os.path.join(SRC, SHEET)).convert('RGBA')
    fix = {'icon_linked_rings': hollow, 'icon_blue_shield': whole}
    crops = [fix.get(n, lambda c: c)(grab(im, k, j)) for n, (k, j) in CELLS]
    crops = [c.crop(c.getbbox()) for c in crops]
    out = Image.new('RGBA', (sum(c.width + 1 for c in crops), max(c.height for c in crops)), (0, 0, 0, 0))
    lines, x = [], 0
    for (name, _), c in zip(CELLS, crops):
        out.paste(c, (x, 0))
        lines.append(f'                "{name}": {{ "0": (frames: [({x}, 0, {c.width}, {c.height})], pivot: (0, 0), align: Center) }},')
        x += c.width + 1
    out.save(os.path.join(SRC, 'Derived - icons_v152.png'))
    ron = ['// Version 1.5.2 : benedictions d\'harmonie et du jeu, Ecaille d\'argent, Bouclier du combattant. Genere par research/tools/gen_icons_v152.py.',
           '// Planche « Items (The Minish Cap-Style) », ChaosMiles07 et contributeurs. Voir CREDITS.md.',
           '(', '    sheets: [', '        (', '            source: "Derived - icons_v152.png",', '            sprites: {']
    ron += lines + ['            },', '        ),', '    ],', ')', '']
    with open(os.path.join(ROOT, 'data', 'sprites', 'v152_icons.ron'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(ron))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (60, 60, 60, 255))
        bg.alpha_composite(out)
        bg.resize((out.width * 8, out.height * 8), Image.NEAREST).save(sys.argv[2])
    print('ok', [c.size for c in crops])


if __name__ == '__main__':
    main()
