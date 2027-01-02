"""Version 1.5.0 : Chevaliers d'Hyrule (elites) et Chevalier de la Gemme de Force (champion errant), tires de la planche
« Enemies (GBA Palette) » de Four Swords Adventures (Vaati et Someone). Chaque image est posee dans une case fixe, le corps
(plumet du casque, pointe de la gemme) toujours au meme endroit : l'epee qui depasse ne decale plus le personnage.

    python research/tools/gen_knights_v150.py <racine du depot> [apercu.png]
Puis : cargo run --release -p forge -- sprites"""
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen_items_v062 import ROOT, SRC  # noqa: E402

SHEET = 'GameCube - The Legend of Zelda_ Four Swords Adventures - Enemies & Bosses - Enemies (GBA Palette).png'
BG = (255, 255, 255)
# (nom, colonnes de la planche) puis rangees : (haut, bas, ligne des pieds)
KNIGHTS = [('hyrulean_knight_green', 1287, 1694), ('hyrulean_knight_blue', 1694, 2099), ('hyrulean_knight_red', 2099, 2505)]
ROWS = {'up': (3, 68, 66), 'side': (72, 136, 134), 'down': (206, 275, 262)}
GEM = {'up': (398, 434, 432), 'side': (440, 473, 471), 'down': (476, 512, 507), 'turn': (515, 548, 545)}
# animations : (nom, rangee, images, images par seconde, boucle)
KNIGHT_ANIMS = [(f'walk_{r}', r, [0, 1, 2, 1], 6, True) for r in ROWS] + [('raise_up', 'up', [3, 4], 8, True), ('raise_side', 'side', [3, 4], 8, True), ('raise_down', 'down', [3], 8, True)] + [
    ('strike_up', 'up', [5, 6, 7], 10, False), ('strike_side', 'side', [5, 6, 7], 10, False), ('strike_down', 'down', [4, 5, 6], 10, False)]
GEM_ANIMS = [('walk_up', 'up', [0, 1, 2, 3], 7, True), ('walk_side', 'side', [0, 1, 2, 1], 7, True), ('walk_down', 'down', [0, 1, 2, 3], 7, True)] + [
    (f'raise_{r}', 'turn', [2], 8, True) for r in ROWS] + [(f'strike_{r}', 'turn', [3, 4, 5, 6, 0, 1, 2], 18, False) for r in ROWS]


def segments(im, x0, x1, y0, y1):
    """Images d'une rangee : suites de colonnes occupees."""
    out, start = [], None
    for x in range(x0, x1 + 1):
        busy = x < x1 and any(im.getpixel((x, y))[:3] != BG for y in range(y0, y1))
        if busy and start is None:
            start = x
        if not busy and start is not None:
            out.append((start, x))
            start = None
    return out


def anchor(im, x0, x1, y0, y1, gem):
    """Colonne du corps : plumet rouge du casque, ou pointe verte de la gemme."""
    hit = (lambda c: c[1] > c[0] + 20 and c[1] > c[2] + 20) if gem else (lambda c: c[0] > c[1] + 50 and c[0] > c[2] + 40)
    px = [(x, y) for y in range(y0, y1) for x in range(x0, x1) if hit(im.getpixel((x, y))[:3])]
    top = min(y for _, y in px)
    xs = [x for x, y in px if y < top + (3 if gem else 7)]
    return round((min(xs) + max(xs)) / 2)


def main():
    im = Image.open(os.path.join(SRC, SHEET)).convert('RGBA')
    cells, sprites = [], []
    for name, x0, x1, rows, anims, half, up, down in [(n, a, b, ROWS, KNIGHT_ANIMS, 40, 62, 14) for n, a, b in KNIGHTS] + [('force_gem_knight', 2795, 2974, GEM, GEM_ANIMS, 22, 36, 6)]:
        gem = name == 'force_gem_knight'
        segs = {r: segments(im, x0, x1, y0, y1) for r, (y0, y1, _) in rows.items()}
        lines, seen = [], {}
        for anim, row, idx, fps, loop in anims:
            rects = []
            for k in idx:
                if (row, k) not in seen:
                    a, b = segs[row][k]
                    y0, y1, foot = rows[row]
                    c = Image.new('RGBA', (half * 2, up + down), (0, 0, 0, 0))
                    cx = anchor(im, a, b, y0, y1, gem)
                    for y in range(y0, y1):
                        for x in range(a, b):
                            q = im.getpixel((x, y))
                            u, v = x - cx + half, y - foot + up
                            if q[:3] != BG and 0 <= u < half * 2 and 0 <= v < up + down:
                                c.putpixel((u, v), q)
                    seen[(row, k)] = len(cells)
                    cells.append(c)
                rects.append(seen[(row, k)])
            lines.append((anim, rects, fps, loop, up))
        sprites.append((name, lines))
    # cases rangees par lignes de 1024 px
    pos, x, y, h = [], 0, 0, 0
    for c in cells:
        if x + c.width > 1024:
            x, y, h = 0, y + h, 0
        pos.append((x, y, c.width, c.height))
        x, h = x + c.width, max(h, c.height)
    out = Image.new('RGBA', (1024, y + h), (0, 0, 0, 0))
    for c, p in zip(cells, pos):
        out.paste(c, p[:2])
    out.save(os.path.join(SRC, 'Derived - knights_v150.png'))
    ron = ['// Version 1.5.0 : Chevaliers d\'Hyrule et Chevalier de la Gemme de Force. Genere par research/tools/gen_knights_v150.py.',
           '// Planche de Four Swords Adventures, extraite par Vaati et Someone. Voir CREDITS.md.',
           '(', '    sheets: [', '        (', '            source: "Derived - knights_v150.png",', '            sprites: {']
    for name, lines in sprites:
        ron.append(f'                "{name}": {{')
        for anim, rects, fps, loop, up in lines:
            fr = ', '.join(str(pos[r]) for r in rects)
            mode = '' if loop else ', mode: Once'
            ron.append(f'                    "{anim}": (frames: [{fr}], fps: {fps}{mode}, pivot: (0, {up - cells[rects[0]].height // 2}), align: Center),')
        ron.append('                },')
    ron += ['            },', '        ),', '    ],', ')', '']
    with open(os.path.join(ROOT, 'data', 'sprites', 'v150_knights.ron'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(ron))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (90, 130, 90, 255))
        bg.alpha_composite(out)
        for p, c in zip(pos, cells):
            half, up = (22, 36) if c.width == 44 else (40, 62)
            bg.putpixel((p[0] + half, p[1] + up), (255, 0, 255, 255))
        bg.save(sys.argv[2])
    print('ok', len(cells), out.size)


if __name__ == '__main__':
    main()
