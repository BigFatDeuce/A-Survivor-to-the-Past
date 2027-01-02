"""Version 1.1.1 : chaque ennemi lance son propre projectile (plus aucun tir ennemi qui reprend celui d'une
arme du joueur ou d'un autre boss), et le Lynel geant a sa propre robe.

Sources : planches ALttP (Kholdstare, Blind, ennemis du Monde des Tenebres, Lynel) et planche « Enemies
(GBA Palette) » de Four Swords Adventures (rip de Vaati et Someone). Voir CREDITS.md.

    python research/tools/gen_shots_v111.py <racine du depot> [apercu.png]
Puis : cargo run --release -p forge -- sprites"""
import os
import sys

from PIL import Image

ROOT = sys.argv[1]
SRC = os.path.join(ROOT, 'assets', 'source')
A = 'SNES - The Legend of Zelda_ A Link to the Past - '
FSA = 'GameCube - The Legend of Zelda_ Four Swords Adventures - Enemies & Bosses - Enemies (GBA Palette).png'
LYNEL = A + 'Enemies - Hinox, Eyegore, Zazak, Lynel & Goriya.png'

_sheets = {}


def sheet(name):
    if name not in _sheets:
        _sheets[name] = Image.open(name if os.path.isabs(name) else os.path.join(SRC, name)).convert('RGBA')
    return _sheets[name]


def grab(name, x, y, w, h):
    """Image (x, y, w, h) sans son fond : la couleur la plus frequente du bord (le coin peut etre le contour
    de l'objet), retiree seulement quand elle est reliee au bord (l'interieur de l'objet reste)."""
    c = sheet(name).crop((x, y, x + w, y + h))
    px = c.load()
    todo = [(i, j) for i in range(w) for j in (0, h - 1)] + [(i, j) for j in range(h) for i in (0, w - 1)]
    bg = max((px[q] for q in todo), key=lambda v: sum(px[q][:3] == v[:3] for q in todo))
    seen = set()
    while todo:
        i, j = todo.pop()
        if (i, j) in seen or not (0 <= i < w and 0 <= j < h):
            continue
        seen.add((i, j))
        if px[i, j][:3] != bg[:3] and px[i, j][3]:
            continue
        px[i, j] = (0, 0, 0, 0)
        todo += [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]
    return c


def square(c, n=16):
    """Centre l'image dans un carre n x n (les rotations gardent alors le meme centre)."""
    out = Image.new('RGBA', (n, n), (0, 0, 0, 0))
    out.paste(c, ((n - c.width) // 2, (n - c.height) // 2))
    return out


def spin(c):
    """Quatre quarts de tour : un objet lance qui tourne sur lui-meme."""
    return [c.rotate(-90 * k) for k in range(4)]


# Lynel geant : corps dore, armure pourpre, criniere blanche gardee.
GOLD = {(200, 104, 40): (232, 176, 32), (160, 64, 16): (168, 112, 16), (248, 152, 72): (248, 224, 104),
        (40, 152, 40): (152, 24, 40), (112, 216, 184): (224, 72, 80)}


def recolor(c, m):
    c = c.copy()
    px = c.load()
    for j in range(c.height):
        for i in range(c.width):
            q = px[i, j]
            if q[3] and q[:3] in m:
                px[i, j] = m[q[:3]] + (255,)
    return c


def lynel(x, y, w, h):
    c = sheet(LYNEL).crop((x, y, x + w, y + h))
    px = c.load()
    for j in range(h):
        for i in range(w):
            if px[i, j][:3] == (255, 0, 255):
                px[i, j] = (0, 0, 0, 0)
    return recolor(c, GOLD)


# (nom, anim, images, fps, pivot, align)
SHOTS = [
    ('shot_arrow', '0', [grab(FSA, 2768, 17, 15, 5)], 0, (0, 0), 'Center'),  # pointe a droite, comme proj_arrow
    ('shot_kholdstare_ice', '0', spin(grab(A + 'Bosses - Kholdstare.png', 152, 288, 16, 16)), 10, (0, 0), 'Center'),
    ('shot_blind', '0', [grab(A + 'Bosses - Blind.png', 712, 280, 8, 8)], 0, (0, 0), 'Center'),
    ('shot_trinexx_fire', '0', [grab(A + 'Enemies - Minor Dark World Enemies.png', x, 96, 16, 16) for x in (807, 831, 855, 879)], 12, (0, 0), 'Center'),
    ('shot_bone', '0', spin(square(grab(FSA, 2007, 333, 16, 12))), 12, (0, 0), 'Center'),
    ('shot_iron_ball', '0', [grab(FSA, x, 341, 16, 16) for x in (2248, 2266, 2284, 2302)], 10, (0, 0), 'Center'),
]
LYNEL_KING = [
    ('walk_down', [lynel(279, 192, 22, 26), lynel(308, 192, 22, 26)]),
    ('walk_side', [lynel(337, 191, 24, 27), lynel(367, 192, 24, 26)]),
    ('walk_up', [lynel(398, 187, 22, 31), lynel(424, 187, 22, 31)]),
]


def size(frames):
    """Taille visible (largeur, hauteur) : l'union des contenus de toutes les images."""
    boxes = [f.getbbox() for f in frames]
    return (max(b[2] for b in boxes) - min(b[0] for b in boxes), max(b[3] for b in boxes) - min(b[1] for b in boxes))


def main():
    anims = list(SHOTS)
    anims += [('lynel_king', a, f, 6, (0, -1), 'Bottom') for a, f in LYNEL_KING]
    width = sum(img.width + 1 for _, _, f, _, _, _ in anims for img in f)
    out = Image.new('RGBA', (width, max(img.height for _, _, f, _, _, _ in anims for img in f)), (0, 0, 0, 0))
    x = 0
    sprites = {}
    for name, anim, frames, fps, pivot, align in anims:
        rects = []
        for img in frames:
            assert img.getbbox(), f'{name} : image vide'
            out.paste(img, (x, 0))
            rects.append(f'({x}, 0, {img.width}, {img.height})')
            x += img.width + 1
        rate = f', fps: {fps}' if fps else ''
        sprites.setdefault(name, []).append(f'"{anim}": (frames: [{", ".join(rects)}]{rate}, pivot: {pivot}, align: {align})')
    out.save(os.path.join(SRC, 'Derived - shots_v111.png'))
    ron = ['// Version 1.1.1 : projectiles propres a chaque ennemi, Lynel geant. Genere par research/tools/gen_shots_v111.py.',
           '// Planches ALttP et Four Swords Adventures. Voir CREDITS.md.',
           '(', '    sheets: [', '        (', '            source: "Derived - shots_v111.png",', '            sprites: {']
    for name, parts in sprites.items():
        if len(parts) == 1:
            ron.append(f'                "{name}": {{ {parts[0]} }},')
        else:
            ron.append(f'                "{name}": {{')
            ron += [f'                    {p},' for p in parts]
            ron.append('                },')
    ron += ['            },', '        ),', '    ],', ')', '']
    with open(os.path.join(ROOT, 'data', 'sprites', 'v111_shots.ron'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(ron))
    for name, _, frames, *_ in SHOTS:
        print(name, 'taille visible', size(frames))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (56, 96, 56, 255))
        bg.alpha_composite(out)
        bg.resize((out.width * 4, out.height * 4), Image.NEAREST).save(sys.argv[2])


if __name__ == '__main__':
    main()
