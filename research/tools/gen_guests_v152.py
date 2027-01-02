"""Version 1.5.2 : les autres mini-boss de mi-partie : Shadow Link et Shadow Zelda (Cadence of Hyrule, planche de Random Talking
Bush) et le Guardian Stalker (planche de Peardian). Chaque image du duo est posee dans une case fixe, centree sur le corps
(la tunique et les jambes : le bonnet, les cheveux et les bras tendus ne la decalent pas). Le Gardien garde sa pose de la
planche : pattes, corps, tete a seize directions et motifs qui s'allument.

    python research/tools/gen_guests_v152.py <racine du depot> [apercu.png] [pridelink.zspr]
Le .zspr (alttpr.com, Pride Link) sert a refaire les coups d'epee de Gay Link (research/zspr_sword.json).
Puis : cargo run --release -p forge"""
import json
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen_items_v062 import ROOT, SRC  # noqa: E402

DUO = 'Nintendo Switch - Cadence of Hyrule - Shadow Link & Zelda.png'
STALKER = 'Custom - Guardian Stalker (A Link to the Past-Style).png'
BACK = {(27, 89, 153), (147, 187, 236)}
HALF, UP, DOWN = 24, 44, 6


def row(y, x0, step, w, h, n):
    return [(x0 + k * step, y, w, h) for k in range(n)]


# (nom, cases, images par seconde, boucle)
LINK = [
    ('idle_down', row(20, 1, 26, 25, 32, 4), 6, True), ('idle_side', row(53, 1, 24, 23, 31, 4), 6, True), ('idle_up', row(85, 1, 25, 24, 32, 4), 6, True),
    ('walk_down', row(20, 217, 24, 23, 35, 6), 10, True), ('walk_side', row(56, 217, 25, 24, 33, 6), 10, True), ('walk_up', row(90, 217, 27, 26, 36, 6), 10, True),
    ('hurt_down', row(20, 387, 27, 26, 35, 3), 8, True),
    ('attack_down', row(184, 121, 29, 28, 35, 7), 16, False), ('attack_side', row(250, 121, 34, 33, 34, 7), 16, False), ('attack_up', row(305, 121, 28, 27, 39, 7), 16, False),
    ('charge_down', row(370, 1, 27, 26, 33, 3), 10, True), ('charge_side', row(404, 1, 28, 27, 35, 3), 10, True), ('charge_up', row(440, 1, 28, 27, 37, 3), 10, True),
    ('spin', row(489, 1, 32, 31, 35, 4), 16, True)]
ZELDA = [
    ('idle_down', row(755, 1, 26, 25, 32, 4), 6, True), ('idle_side', row(788, 1, 26, 25, 31, 4), 6, True), ('idle_up', row(820, 1, 28, 27, 32, 4), 6, True),
    ('walk_down', row(755, 233, 27, 26, 34, 6), 10, True), ('walk_side', row(790, 233, 25, 24, 33, 6), 10, True), ('walk_up', row(824, 233, 32, 31, 34, 6), 10, True),
    ('hurt_down', row(869, 1, 26, 25, 34, 3), 8, True),
    ('attack_down', row(869, 225, 28, 27, 34, 7), 16, False), ('attack_side', row(904, 225, 31, 30, 32, 7), 16, False), ('attack_up', row(937, 225, 26, 25, 38, 7), 16, False),
    ('charge_down', row(987, 67, 31, 30, 31, 6), 12, True), ('charge_side', row(1021, 67, 28, 27, 30, 6), 12, True), ('charge_up', row(1056, 67, 30, 29, 32, 6), 12, True),
    ('cast_down', row(987, 261, 28, 27, 33, 5), 14, False), ('cast_side', row(1021, 261, 33, 32, 34, 5), 14, False), ('cast_up', row(1056, 261, 29, 28, 39, 5), 14, False)]
# effets : pivot au milieu de la case
FX = [
    ('slash_down', row(184, 332, 50, 49, 65, 2), 16, False), ('slash_side', row(250, 367, 48, 47, 54, 2), 16, False), ('slash_up', row(305, 325, 53, 52, 53, 2), 16, False),
    ('whirl', row(525, 1, 97, 96, 96, 4), 16, True), ('glint', row(370, 90, 22, 21, 26, 10), 12, False),
    ('sword', [(134, 370, 21, 26)], 1, True),
    ('rapier_down', row(865, 429, 17, 16, 25, 3), 14, False), ('rapier_side', row(904, 450, 29, 28, 15, 3), 14, False), ('rapier_up', row(943, 415, 16, 15, 27, 3), 14, False),
    ('fire', row(1110, 1, 28, 27, 41, 18), 16, True), ('burst', row(1152, 1, 97, 96, 96, 10), 16, False),
    ('crystal', row(1260, 1, 35, 34, 58, 17), 12, False)]
PER = 20


def cut(im, box):
    x, y, w, h = box
    c = im.crop((x, y, x + w, y + h)).convert('RGBA')
    c.putdata([(0, 0, 0, 0) if q[:3] in BACK else q for q in c.getdata()])
    return c


def body(im, box):
    """La case fixe : milieu des jambes au pivot, semelles sur la ligne des pieds."""
    c = cut(im, box)
    b = c.getbbox()
    a = c.getchannel('A')
    xs = [x for y in range(b[3] - 9, b[3]) for x in range(b[0], b[2]) if a.getpixel((x, y))]
    cx = round((min(xs) + max(xs)) / 2)
    o = Image.new('RGBA', (HALF * 2, UP + DOWN), (0, 0, 0, 0))
    o.paste(c, (HALF - cx, UP - b[3]))
    return o


def main():
    im = Image.open(os.path.join(SRC, DUO)).convert('RGB')
    cw, ch = HALF * 2, UP + DOWN
    cells, names = [], {}
    for who, anims in (('shadow_link_boss', LINK), ('shadow_zelda', ZELDA)):
        names[who] = []
        for name, boxes, fps, loop in anims:
            ids = []
            for b in boxes:
                ids.append(len(cells))
                cells.append(body(im, b))
            names[who].append((name, ids, fps, loop))
    fx, x, y, line = {}, 0, -(-len(cells) // PER) * ch, 0
    parts = []
    for name, boxes, fps, loop in FX:
        fr = []
        for b in boxes:
            c = cut(im, b)
            if x + c.width > cw * PER:
                x, y, line = 0, y + line, 0
            fr.append((x, y, c.width, c.height))
            parts.append((c, x, y))
            x, line = x + c.width, max(line, c.height)
        fx[name] = (fr, fps, loop)
    out = Image.new('RGBA', (cw * PER, y + line), (0, 0, 0, 0))
    for k, c in enumerate(cells):
        out.paste(c, (k % PER * cw, k // PER * ch))
    for c, u, v in parts:
        out.paste(c, (u, v))
    out.save(os.path.join(SRC, 'Derived - shadow_duo.png'))
    ron = ['// Version 1.5.2 : Shadow Link, Shadow Zelda et le Guardian Stalker. Genere par research/tools/gen_guests_v152.py.',
           '// Planches de Random Talking Bush et de Peardian. Voir CREDITS.md.',
           '(', '    sheets: [', '        (', '            source: "Derived - shadow_duo.png",', '            sprites: {']
    tail = lambda fps, loop: f'fps: {fps}{"" if loop else ", mode: Once"}'
    for who, lines in names.items():
        ron.append(f'                "{who}": {{')
        for name, ids, fps, loop in lines:
            fr = ', '.join(str((k % PER * cw, k // PER * ch, cw, ch)) for k in ids)
            ron.append(f'                    "{name}": (frames: [{fr}], {tail(fps, loop)}, pivot: (0, {UP - ch // 2}), align: Center),')
        ron.append('                },')
    ron.append('                "shadow_fx": {')
    for name, (fr, fps, loop) in fx.items():
        ron.append(f'                    "{name}": (frames: [{", ".join(map(str, fr))}], {tail(fps, loop)}, pivot: (0, 0), align: Center),')
    ron += ['                },', '            },', '        ),']
    ron += stalker() + pride()
    ron += ['    ],', ')', '']
    with open(os.path.join(ROOT, 'data', 'sprites', 'v152_guests.ron'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(ron))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (90, 130, 90, 255))
        bg.alpha_composite(out)
        for k in range(len(cells)):
            bg.putpixel((k % PER * cw + HALF, k // PER * ch + UP), (255, 0, 0, 255))
        bg.save(sys.argv[2])
    print('ok', len(cells), out.size)


def stalker():
    """Pose de la planche sans sa tete (la tete tourne), corps complet dessous, seize tetes et motifs lumineux sur fond noir."""
    im = Image.open(os.path.join(SRC, STALKER)).convert('RGB')
    TEAL, PURPLE = (0, 128, 128), (128, 0, 128)

    def key(c, col):
        c = c.convert('RGBA')
        c.putdata([(0, 0, 0, 0) if q[:3] == col else q for q in c.getdata()])
        return c
    pose = key(im.crop((112, 86, 270, 199)), TEAL)
    # une case de la planche mord sur le coin
    pose.paste((0, 0, 0, 0), (0, 0, 10, 20))
    trunk = key(im.crop((2, 2, 66, 66)), PURPLE)
    heads = [key(im.crop((68 + 34 * k, 2, 100 + 34 * k, 42)), PURPLE) for k in range(16)]
    front = heads[4]
    # la ou la tete de face et le corps collent exactement a la pose
    def find(part, x1, y1):
        px, best = part.load(), None
        for oy in range(y1):
            for ox in range(x1):
                bad = 0
                for y in range(part.height):
                    for x in range(0, part.width, 2):
                        if px[x, y][3]:
                            q = pose.getpixel((ox + x, oy + y)) if ox + x < pose.width and oy + y < pose.height else (0, 0, 0, 0)
                            bad += q != px[x, y]
                    if best and bad >= best[0]:
                        break
                if best is None or bad < best[0]:
                    best = (bad, ox, oy)
        return best
    hb, hx, hy = find(front, pose.width - 32, 40)
    tb, tx, ty = find(trunk, pose.width - 64, 60)
    print('tete', hb, hx, hy, 'corps', tb, tx, ty, 'pose', pose.getbbox())
    # pattes et corps : la pose, sans ce qui est a la tete
    full = pose.copy()
    legs = pose.copy()
    for y in range(40):
        for x in range(32):
            if front.getpixel((x, y))[3] and legs.getpixel((hx + x, hy + y)) == front.getpixel((x, y)):
                t = (hx + x - tx, hy + y - ty)
                q = trunk.getpixel(t) if 0 <= t[0] < 64 and 0 <= t[1] < 64 else (0, 0, 0, 0)
                legs.putpixel((hx + x, hy + y), q)
    glow = Image.new('RGBA', pose.size, (0, 0, 0, 0))
    g = im.crop((2, 68, 66, 132)).convert('RGBA')
    glow.paste(key(g, (0, 0, 0)), (tx, ty))
    lit = [key(im.crop((68 + 34 * k, 44, 100 + 34 * k, 84)), (0, 0, 0)) for k in range(16)]
    w, h = pose.size
    out = Image.new('RGBA', (max(w * 3, 512), h + 80), (0, 0, 0, 0))
    out.paste(legs, (0, 0))
    out.paste(glow, (w, 0))
    out.paste(full, (w * 2, 0))
    for k in range(16):
        out.paste(heads[k], (32 * k, h))
        out.paste(lit[k], (32 * k, h + 40))
    out.save(os.path.join(SRC, 'Derived - guardian_stalker.png'))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (90, 130, 90, 255))
        bg.alpha_composite(out)
        bg.resize((out.width * 2, out.height * 2), 0).save(sys.argv[2].replace('.png', '_g.png'))
    # pivot : au sol sous le corps, au milieu des pattes
    gx, gy = tx + 32, ty + 52
    piv = f'pivot: ({gx - w // 2}, {gy - h // 2}), align: Center'
    hp = f'pivot: ({gx - hx - 16}, {gy - hy - 20}), align: Center'
    hs = ', '.join(str((32 * k, h, 32, 40)) for k in range(16))
    ls = ', '.join(str((32 * k, h + 40, 32, 40)) for k in range(16))
    return ['        (', '            source: "Derived - guardian_stalker.png",', '            sprites: {', '                "guardian_stalker": {',
            f'                    "full": (frames: [({w * 2}, 0, {w}, {h})], {piv}),', f'                    "body": (frames: [(0, 0, {w}, {h})], {piv}),', f'                    "body_glow": (frames: [({w}, 0, {w}, {h})], {piv}),',
            f'                    "head": (frames: [{hs}], fps: 1, {hp}),', f'                    "head_glow": (frames: [{ls}], fps: 1, {hp}),',
            '                },', '            },', '        ),']


def pride():
    """Coups d'epee de Gay Link : les poses de Link du jeu d'origine, avec les tuiles de Pride Link."""
    png = os.path.join(SRC, 'Derived - pride_sword.png')
    with open(os.path.join(ROOT, 'research', 'zspr_sword.json'), encoding='utf-8') as f:
        poses = json.load(f)
    if len(sys.argv) > 3:
        import zspr
        import zspr_render
        z = zspr.read(sys.argv[3])
        rows, pal = zspr.indices(z['gfx']), zspr.palettes(z['pal'])[0]
        out = Image.new('RGBA', (32 * 6, 32 * 3), (0, 0, 0, 0))
        for j, a in enumerate(('swing_down', 'swing_side', 'swing_up')):
            for k, p in enumerate(poses[a]):
                c = zspr_render.frame(rows, pal, p)
                al = c.getchannel('A')
                b = c.getbbox()
                xs = [x for y in range(b[3] - 5, b[3]) for x in range(b[0], b[2]) if al.getpixel((x, y))]
                out.paste(c, (32 * k + 16 - round((min(xs) + max(xs) + 1) / 2), 32 * j + 31 - b[3]))
        out.save(png)
    r = ['        (', '            source: "Derived - pride_sword.png",', '            sprites: {', '                "pride_sword": {']
    for j, a in enumerate(('swing_down', 'swing_side', 'swing_up')):
        fr = ', '.join(str((32 * k, 32 * j, 32, 32)) for k in range(6))
        r.append(f'                    "{a}": (frames: [{fr}], fps: 16, mode: Once, pivot: (0, 14), align: Center),')
    return r + ['                },', '            },', '        ),']


if __name__ == '__main__':
    main()
