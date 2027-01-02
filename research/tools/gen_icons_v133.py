"""Version 1.3.3 : icones des deux nouvelles reliques (Boule de cristal, Joyau d'emeraude), tirees comme les
autres (gen_icons_v111.grab) de la planche « Items (The Minish Cap-Style) », ChaosMiles07 et contributeurs.

    python research/tools/gen_icons_v133.py <racine du depot> [apercu.png]
Puis : cargo run -q -p forge"""
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen_icons_v111 import grab  # noqa: E402
from gen_items_v062 import ROOT, SHEET, SRC  # noqa: E402

# nom de l'icone -> (colonne, ligne) dans la grille de 17 px (rangee d'A Link to the Past)
CELLS = [
    ('icon_crystal_ball', (11, 17)),
    ('icon_emerald', (33, 18)),
]


def main():
    im = Image.open(os.path.join(SRC, SHEET)).convert('RGBA')
    crops = [grab(im, k, j) for _, (k, j) in CELLS]
    crops = [c.crop(c.getbbox()) for c in crops]
    out = Image.new('RGBA', (sum(c.width + 1 for c in crops), max(c.height for c in crops)), (0, 0, 0, 0))
    lines, x = [], 0
    for (name, _), c in zip(CELLS, crops):
        out.paste(c, (x, 0))
        lines.append(f'                "{name}": {{ "0": (frames: [({x}, 0, {c.width}, {c.height})], pivot: (0, 0), align: Center) }},')
        x += c.width + 1
    out.save(os.path.join(SRC, 'Derived - icons_v133.png'))
    ron = ['// Version 1.3.3 : icones des reliques Boule de cristal et Joyau d\'emeraude. Genere par research/tools/gen_icons_v133.py.',
           '// Planche « Items (The Minish Cap-Style) », ChaosMiles07 et contributeurs. Voir CREDITS.md.',
           '(', '    sheets: [', '        (', '            source: "Derived - icons_v133.png",', '            sprites: {']
    ron += lines + ['            },', '        ),', '    ],', ')', '']
    with open(os.path.join(ROOT, 'data', 'sprites', 'v133_icons.ron'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(ron))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (60, 60, 60, 255))
        bg.alpha_composite(out)
        bg.resize((out.width * 8, out.height * 8), Image.NEAREST).save(sys.argv[2])
    print('ok', [c.size for c in crops])


if __name__ == '__main__':
    main()
