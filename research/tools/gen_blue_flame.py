"""Version 1.1.3 : flamme bleue de la Lanterne bleue (la flamme orange de Trinexx, couleurs remplacees ;
un simple filtre bleu sur l'orange donnait une flamme terne).

    python research/tools/gen_blue_flame.py <racine du depot>
Puis : cargo run --release -p forge -- sprites"""
import os
import sys

from PIL import Image

ROOT = sys.argv[1]
SRC = os.path.join(ROOT, 'assets', 'source')
SHEET = 'SNES - The Legend of Zelda_ A Link to the Past - Bosses - Trinexx.png'
FRAMES = [(928, 392), (952, 392)]  # fx_flame (data/sprites/j2_content.ron)
CLEAR = {(255, 0, 255), (248, 128, 248)}
BLUE = {(200, 48, 16): (24, 64, 200), (248, 112, 48): (56, 136, 248), (248, 200, 32): (144, 208, 248)}


def repaint(frames, colors, name, ron_name, note, sprite, anim):
    """Images 16 x 16 de la planche de Trinexx, couleurs remplacees : `Derived - <name>.png` et sa description."""
    im = Image.open(os.path.join(SRC, SHEET)).convert('RGBA')
    out = Image.new('RGBA', (17 * len(frames), 16), (0, 0, 0, 0))
    for n, (x, y) in enumerate(frames):
        c = im.crop((x, y, x + 16, y + 16))
        px = c.load()
        for j in range(16):
            for i in range(16):
                p = px[i, j][:3]
                px[i, j] = (0, 0, 0, 0) if p in CLEAR else colors.get(p, p) + (255,)
        out.paste(c, (17 * n, 0))
    out.save(os.path.join(SRC, f'Derived - {name}.png'))
    boxes = ', '.join(f'({17 * n}, 0, 16, 16)' for n in range(len(frames)))
    ron = [f'// {note}',
           '(', '    sheets: [', '        (', f'            source: "Derived - {name}.png",', '            sprites: {',
           f'                "{sprite}": {{ "0": (frames: [{boxes}], {anim}) }},',
           '            },', '        ),', '    ],', ')', '']
    with open(os.path.join(ROOT, 'data', 'sprites', f'{ron_name}.ron'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(ron))
    print('ok')


if __name__ == '__main__':
    repaint(FRAMES, BLUE, 'blue_flame', 'v113_blue_flame', 'Version 1.1.3 : flamme bleue (Lanterne bleue). Genere par research/tools/gen_blue_flame.py.',
            'fx_flame_blue', 'fps: 10, pivot: (0, -1), align: Bottom')
