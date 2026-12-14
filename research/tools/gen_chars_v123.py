"""Personnages de la 1.2.3 : ecrit data/sprites/v123_chars.ron, les planches derivees et un apercu.
Usage : python gen_chars_v123.py <racine du projet> <dossier scratchpad>

Link adulte (Ocarina of Time, Oldskoolmario) : 2 images par direction, profil regarde a gauche.
Sheik facon Minish Cap (JoshR_691) : remplace l'ancienne Sheik ; 3 images par direction (pas, debout, pas),
profil regarde a droite. Pixels inchanges, a la taille d'origine (20 et 23 pixels de haut, comme les autres)."""
import os
import sys
from PIL import Image

ROOT, SCR = sys.argv[1], sys.argv[2]
SRC = os.path.join(ROOT, 'assets', 'source')


def load(name, bg):
    im = Image.open(os.path.join(SRC, name)).convert('RGBA')
    px = im.load()
    for y in range(im.height):
        for x in range(im.width):
            if px[x, y][:3] == bg:
                px[x, y] = (0, 0, 0, 0)
    return im


def cells(im, boxes):
    """Boites (x0, y0, x1, y1 inclus) -> images de meme taille, alignees en bas et centrees."""
    H = max(d - b + 1 for _, b, _, d in boxes)
    W = max(c - a + 1 for a, _, c, _ in boxes)
    W += W % 2
    out = []
    for (a, b, c, d) in boxes:
        piece = im.crop((a, b, c + 1, d + 1))
        cell = Image.new('RGBA', (W, H), (0, 0, 0, 0))
        cell.alpha_composite(piece, ((W - piece.width) // 2, H - piece.height))
        out.append(cell)
    return out


def pack(name, rows):
    uniq = []
    for k in ('down', 'side', 'up'):
        for c in rows[k]:
            if not any(c is u for u in uniq):
                uniq.append(c)
    sheet = Image.new('RGBA', (sum(c.width + 1 for c in uniq), max(c.height for c in uniq)), (0, 0, 0, 0))
    pos, x = {}, 0
    for c in uniq:
        sheet.alpha_composite(c, (x, sheet.height - c.height))
        pos[id(c)] = (x, sheet.height - c.height, c.width, c.height)
        x += c.width + 1
    fname = f'Derived - {name}.png'
    sheet.save(os.path.join(SRC, fname))
    return fname, {k: [pos[id(c)] for c in v] for k, v in rows.items()}


def frames(cs):
    return '[' + ', '.join(f'({x}, {y}, {w}, {h})' for x, y, w, h in cs) + ']'


blocks, previews = [], []


def add(name, rows, idle, fps):
    """`idle` : indice de l'image debout dans chaque direction."""
    previews.append(rows['down'] + rows['side'] + rows['up'])
    fname, cs = pack(name, rows)
    lines = [f'                "{name}": {{']
    for d in ('down', 'side', 'up'):
        lines.append(f'                    "idle_{d}": (frames: {frames(cs[d][idle:idle + 1])}, pivot: (0, -1), align: Bottom),')
        lines.append(f'                    "walk_{d}": (frames: {frames(cs[d])}, fps: {fps}, pivot: (0, -1), align: Bottom),')
    lines.append('                },')
    blocks.append((fname, '\n'.join(lines)))


# --- Link adulte : face, dos, profil (regarde a gauche), deux pas chacun ---
im = load('Custom - Link (Ocarina of Time adult, Oldskoolmario).png', (112, 128, 63))
d1, d2 = cells(im, [(9, 25, 25, 44), (29, 25, 43, 44)])
u1, u2 = cells(im, [(52, 25, 65, 44), (73, 25, 86, 44)])
s1, s2 = cells(im, [(94, 25, 110, 44), (113, 25, 128, 44)])
add('link_oot', {'down': [d1, d2], 'up': [u1, u2], 'side': [s1, s2]}, 0, 6)

# --- Sheik (Minish Cap) : lignes face, dos, profil droit ; pas, debout, pas -> marche pas/debout/pas/debout ---
im = load('Custom - Sheik (Minish Cap-Style, JoshR_691).png', (194, 223, 255))
fa, fs, fb = cells(im, [(1, 1, 14, 23), (16, 2, 31, 23), (33, 1, 46, 23)])
ba, bs, bb = cells(im, [(1, 26, 14, 48), (16, 27, 31, 48), (33, 26, 46, 48)])
sa, ss, sb = cells(im, [(1, 50, 14, 73), (16, 50, 29, 73), (31, 50, 44, 73)])
add('sheik_mc', {'down': [fs, fa, fs, fb], 'up': [bs, ba, bs, bb], 'side': [ss, sa, ss, sb]}, 0, 8)

out = ['// Version 1.2.3 : Link adulte, Sheik redessinee. Genere par research/tools/gen_chars_v123.py.',
       '// Credits : Link adulte (Oldskoolmario), Sheik facon Minish Cap (JoshR_691). Voir CREDITS.md.',
       '(', '    sheets: [']
for fname, block in blocks:
    out += ['        (', f'            source: "{fname}",', '            sprites: {', block, '            },', '        ),']
out += ['    ],', ')', '']
open(os.path.join(ROOT, 'data', 'sprites', 'v123_chars.ron'), 'w', encoding='utf-8', newline='\n').write('\n'.join(out))

# apercu x6 sur fond vert
w = max(sum(s.width + 2 for s in p) for p in previews)
h = sum(max(s.height for s in p) + 2 for p in previews)
pv = Image.new('RGBA', (w, h), (72, 152, 72, 255))
y = 0
for p in previews:
    x, ph = 0, max(s.height for s in p)
    for s in p:
        pv.alpha_composite(s, (x, y + ph - s.height))
        x += s.width + 2
    y += ph + 2
pv.resize((w * 6, h * 6), Image.NEAREST).save(os.path.join(SCR, 'chars_v123.png'))
