"""Version 1.5.2 : Kammy Koopa (Mario & Luigi 3-Style, planche de Crashi, Mageker, megamario1234 et Ridge Troopa). Chaque image
est posee dans une case fixe, la robe toujours au meme endroit : baguette, balai et traits de magie ne decalent plus le corps.

    python research/tools/gen_kammy_v152.py <racine du depot> [apercu.png]
Puis : cargo run --release -p forge"""
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen_items_v062 import ROOT, SRC  # noqa: E402

SHEET = 'Custom - Kammy Koopa (Mario & Luigi 3-Style).png'
BG = (47, 54, 153)
ROBE = {(107, 48, 173), (133, 69, 203)}
HALF, UP, DOWN = 40, 58, 6
# rangees de la planche : ligne des pieds (ou du balai), images (gauche, haut, droite, bas)
W_SIDE = (384, [(135, 352, 168, 384), (171, 351, 203, 384), (205, 350, 236, 384), (238, 351, 270, 384)])
W_DOWN = (341, [(204, 306, 232, 341), (232, 307, 260, 341), (260, 308, 288, 341), (232, 307, 260, 341)])
W_UP = (435, [(150, 398, 178, 435), (180, 398, 208, 435), (210, 398, 238, 435), (240, 398, 267, 435)])
R_SIDE = (63, [(113, 26, 144, 63), (144, 24, 174, 63), (176, 24, 204, 63)])
R_DOWN = (301, [(341, 266, 369, 301), (377, 266, 405, 301), (413, 266, 441, 301)])
R_UP = (355, [(336, 316, 366, 355), (374, 315, 404, 355), (414, 314, 444, 355)])
S_SIDE = (64, [(205, 29, 245, 64), (250, 32, 290, 64), (424, 32, 464, 64)])
S_DOWN = (302, [(525, 266, 552, 301), (558, 266, 586, 302), (592, 266, 621, 303)])
S_UP = (355, [(537, 318, 566, 355), (577, 318, 605, 355), (617, 318, 645, 355)])
F_SIDE = (491, [(546, 454, 597, 491), (608, 453, 659, 491), (671, 453, 722, 491)])
F_DOWN = (493, [(312, 454, 339, 493), (341, 453, 368, 493), (369, 453, 396, 493)])
F_UP = (462, [(2, 416, 29, 462), (34, 415, 61, 462)])
FR_SIDE = (434, [(689, 397, 740, 434), (755, 397, 806, 434), (819, 397, 870, 434)])
FR_DOWN = (373, [(728, 330, 758, 373), (767, 329, 797, 373), (804, 329, 834, 373)])
FR_UP = (302, [(684, 253, 714, 302), (724, 253, 754, 302), (765, 252, 795, 302)])
FS_SIDE = (434, [(1076, 392, 1128, 434), (1140, 397, 1192, 434), (1203, 397, 1255, 434)])
FS_DOWN = (373, [(876, 333, 905, 373), (914, 333, 943, 373), (951, 333, 980, 373)])
FS_UP = (302, [(882, 254, 912, 302), (919, 256, 949, 302), (959, 256, 989, 302)])
HIT = (912, [(333, 872, 372, 912)])
DROP = (918, [(390, 874, 430, 918)])
DOWNED = (587, [(274, 547, 317, 586)])
MOUNT = (165, [(183, 130, 217, 165), (219, 129, 256, 165), (257, 128, 296, 165), (300, 127, 339, 165), (349, 127, 390, 165), (404, 127, 445, 165), (467, 127, 508, 165)])
# animations : (nom, rangee, images par seconde, boucle)
ANIMS = [('walk_side', W_SIDE, 6, True), ('walk_down', W_DOWN, 6, True), ('walk_up', W_UP, 6, True),
         ('raise_side', R_SIDE, 10, True), ('raise_down', R_DOWN, 10, True), ('raise_up', R_UP, 10, True),
         ('cast_side', S_SIDE, 12, False), ('cast_down', S_DOWN, 12, False), ('cast_up', S_UP, 12, False),
         ('fly_side', F_SIDE, 8, True), ('fly_down', F_DOWN, 8, True), ('fly_up', F_UP, 8, True),
         ('fly_raise_side', FR_SIDE, 10, True), ('fly_raise_down', FR_DOWN, 10, True), ('fly_raise_up', FR_UP, 10, True),
         ('fly_cast_side', FS_SIDE, 12, False), ('fly_cast_down', FS_DOWN, 12, False), ('fly_cast_up', FS_UP, 12, False),
         ('hit', HIT, 8, True), ('drop', DROP, 8, True), ('downed', DOWNED, 8, True), ('mount', MOUNT, 9, False)]
# formes de sa magie : une couleur par image
SHAPES = {'square': [(690, 219), (718, 219), (746, 219), (774, 219)], 'circle': [(702, 219), (730, 219), (758, 219), (786, 219)],
          'triangle': [(695, 227), (723, 227), (751, 227), (779, 227)]}


def main():
    im = Image.open(os.path.join(SRC, SHEET)).convert('RGB')
    cells, seen, lines = [], {}, []
    for name, (foot, boxes), fps, loop in ANIMS:
        ids = []
        for b in boxes:
            if b not in seen:
                x0, y0, x1, y1 = b
                robe = [x for y in range((y0 + y1) // 2, y1) for x in range(x0, x1) if im.getpixel((x, y)) in ROBE]
                cx = round(sum(robe) / len(robe))
                c = Image.new('RGBA', (HALF * 2, UP + DOWN), (0, 0, 0, 0))
                for y in range(y0, y1):
                    for x in range(x0, x1):
                        q = im.getpixel((x, y))
                        if q != BG:
                            c.putpixel((x - cx + HALF, y - foot + UP), (*q, 255))
                seen[b] = len(cells)
                cells.append(c)
            ids.append(seen[b])
        lines.append((name, ids, fps, loop))
    cw, ch, per = HALF * 2, UP + DOWN, 12
    rows = -(-len(cells) // per)
    out = Image.new('RGBA', (cw * per, rows * ch + 24), (0, 0, 0, 0))
    for k, c in enumerate(cells):
        out.paste(c, (k % per * cw, k // per * ch))
    small = {}
    for j, (name, at) in enumerate(SHAPES.items()):
        small[name] = []
        for k, (x0, y0) in enumerate(at):
            # la forme entiere, sans ses voisines : tout ce qui se touche depuis son coin
            box = [(x, y) for x in range(x0 - 1, x0 + 13) for y in range(y0, y0 + 9) if 0 <= x < im.width and im.getpixel((x, y)) != BG]
            todo, keep = [min(box, key=lambda p: (abs(p[0] - x0 - 4) + abs(p[1] - y0)))], set()
            while todo:
                p = todo.pop()
                if p in keep or p not in box:
                    continue
                keep.add(p)
                todo += [(p[0] + dx, p[1] + dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1) if dx == 0 or dy == 0]
            a, b = min(p[0] for p in keep), min(p[1] for p in keep)
            w, h = max(p[0] for p in keep) - a + 1, max(p[1] for p in keep) - b + 1
            u, v = (j * 4 + k) * 12, rows * ch
            for p in keep:
                out.putpixel((u + p[0] - a, v + p[1] - b), (*im.getpixel(p), 255))
            small[name].append((u, v, w, h))
    broom = im.crop((477, 885, 515, 906)).convert('RGBA')
    broom.putdata([(0, 0, 0, 0) if q[:3] == BG else q for q in broom.getdata()])
    out.paste(broom, (160, rows * ch))
    out.save(os.path.join(SRC, 'Derived - kammy.png'))
    ron = ['// Version 1.5.2 : Kammy Koopa, son balai et les formes de sa magie. Genere par research/tools/gen_kammy_v152.py.',
           '// Planche de Crashi, Mageker, megamario1234 et Ridge Troopa. Voir CREDITS.md.',
           '(', '    sheets: [', '        (', '            source: "Derived - kammy.png",', '            sprites: {', '                "kammy": {']
    for name, ids, fps, loop in lines:
        fr = ', '.join(str((k % per * cw, k // per * ch, cw, ch)) for k in ids)
        ron.append(f'                    "{name}": (frames: [{fr}], fps: {fps}{"" if loop else ", mode: Once"}, pivot: (0, {UP - ch // 2}), align: Center),')
    ron.append(f'                    "broom": (frames: [(160, {rows * ch}, 38, 21)], pivot: (0, 0), align: Center),')
    ron += ['                },', '                "kammy_magic": {']
    for name, fr in small.items():
        ron.append(f'                    "{name}": (frames: [{", ".join(map(str, fr))}], fps: 6, pivot: (0, 0), align: Center),')
    ron += ['                },', '            },', '        ),', '    ],', ')', '']
    with open(os.path.join(ROOT, 'data', 'sprites', 'v152_kammy.ron'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(ron))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (90, 130, 90, 255))
        bg.alpha_composite(out)
        for k in range(len(cells)):
            bg.putpixel((k % per * cw + HALF, k // per * ch + UP), (255, 0, 0, 255))
        bg.resize((out.width * 2, out.height * 2), 0).save(sys.argv[2])
    print('ok', len(cells), out.size, small)


if __name__ == '__main__':
    main()
