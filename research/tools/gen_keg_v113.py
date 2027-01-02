"""Version 1.1.3 : Baril de poudre (Majora's Mask, baril de Mario & Luigi : Superstar Saga ripe par A.J. Nitro,
planche « Items (The Minish Cap-Style) », voir CREDITS.md). Reduit de moitie (16 px, comme
les icones et les bombes) : le grand baril depasserait de ses cases et serait plus gros que Link.

    python research/tools/gen_keg_v113.py <racine du depot>
Puis : cargo run --release -p forge -- sprites"""
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(__file__))
from gen_items_v062 import ROOT, SHEET, SRC  # noqa: E402

CELL = (15, 37)  # coin haut gauche du baril (2 x 2 cases)
BLUE = (0, 99, 156)


def main():
    im = Image.open(os.path.join(SRC, SHEET)).convert('RGBA')
    k, j = CELL
    big = im.crop((17 * k + 1, 17 * j + 1, 17 * (k + 2), 17 * (j + 2))).copy()
    px = big.load()
    for y in range(big.height):
        for x in range(big.width):
            q = px[x, y]
            if all(abs(v - w) < 12 for v, w in zip(q[:3], BLUE)):  # le fond seul : le blanc est un reflet du baril
                px[x, y] = (0, 0, 0, 0)
    big = big.crop(big.getbbox())
    small = big.resize((big.width // 2, big.height // 2), Image.BOX)
    sp = small.load()
    for y in range(small.height):
        for x in range(small.width):
            q = sp[x, y]
            sp[x, y] = q[:3] + (255,) if q[3] >= 128 else (0, 0, 0, 0)
    out = Image.new('RGBA', (big.width + 1 + small.width, big.height), (0, 0, 0, 0))
    out.paste(big, (0, 0))
    out.paste(small, (big.width + 1, 0))
    out.save(os.path.join(SRC, 'Derived - powder_keg.png'))
    ron = ['// Version 1.1.3 : Baril de poudre. Genere par research/tools/gen_keg_v113.py.',
           '(', '    sheets: [', '        (', '            source: "Derived - powder_keg.png",', '            sprites: {',
           f'                "proj_powder_keg": {{ "0": (frames: [({big.width + 1}, 0, {small.width}, {small.height})], pivot: (0, -1), align: Bottom) }},',
           f'                "icon_powder_keg": {{ "0": (frames: [({big.width + 1}, 0, {small.width}, {small.height})], pivot: (0, 0), align: Center) }},',
           '            },', '        ),', '    ],', ')', '']
    with open(os.path.join(ROOT, 'data', 'sprites', 'v113_keg.ron'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(ron))
    print('ok', big.size, small.size)


if __name__ == '__main__':
    main()
