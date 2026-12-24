"""Version 1.1.1 : une icone propre a chaque chose (plus aucune icone partagee entre une arme, un objet,
une relique, un bonus de boutique, une benediction ou un trophee). Toutes tirees de la planche
« Items (The Minish Cap-Style) » de ChaosMiles07 et contributeurs (voir CREDITS.md), au style des autres.

    python research/tools/gen_icons_v111.py <racine du depot> [apercu.png]
Puis : cargo run --release -p forge -- sprites"""
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(__file__))
from gen_items_v062 import GRID, ROOT, SHEET, SRC, grid_line, grid_row  # noqa: E402

# nom de l'icone -> (colonne, ligne) dans la grille de 17 px
CELLS = [
    # boutique de Kakariko
    ('icon_life_medal', (16, 117)),       # Skyward Sword
    ('icon_power_bracelet', (4, 23)),     # Link's Awakening
    ('icon_hover_boots', (9, 31)),        # Ocarina of Time
    ('icon_hourglass', (4, 104)),         # Phantom Hourglass
    ('icon_magnifying_lens', (30, 24)),   # Link's Awakening
    ('icon_magnet', (3, 50)),             # Oracle of Seasons
    ('icon_lon_lon_milk', (26, 32)),      # Ocarina of Time
    ('icon_lucky_star', (9, 44)),         # Oracle of Seasons
    ('icon_tiger_scroll', (11, 83)),      # The Minish Cap
    ('icon_rupee_medal', (14, 117)),      # Skyward Sword
    ('icon_yoshi_doll', (26, 21)),        # Link's Awakening (jeu de la grue)
    ('icon_gerudo_pass', (23, 27)),       # Ocarina of Time
    # Grande Fee
    ('icon_witch_hood', (12, 40)),        # Majora's Mask
    ('icon_bottled_fairy', (27, 31)),     # Ocarina of Time
    ('icon_seeds', (30, 46)),             # Oracle of Seasons
    ('icon_secret_medicine', (10, 24)),   # Link's Awakening
    ('icon_fairy_sword', (4, 35)),        # Majora's Mask
    ('icon_hourglass_medal', (12, 117)),  # Skyward Sword
    ('icon_gold_leaf', (22, 23)),         # Link's Awakening
    ('icon_regal_ring', (12, 102)),       # Phantom Hourglass (offrandes)
    ('icon_surf_harp', (20, 24)),         # Link's Awakening (juke-box)
    # relique
    ('icon_wallet', (1, 32)),             # Ocarina of Time
    # trophees
    ('icon_zora_sapphire', (20, 27)),
    ('icon_dungeon_map', (15, 27)),
    ('icon_odolwa_remains', (10, 40)),
    ('icon_triforce', (19, 28)),
    ('icon_goddess_sword', (5, 114)),
    ('icon_majora_mask', (14, 40)),
    ('icon_gold_medallion', (22, 129)),
    ('icon_skull', (3, 121)),
    ('icon_captain_hat', (20, 39)),
    ('icon_seashell', (2, 121)),
    ('icon_mojo_mask', (17, 35)),
    ('icon_gold_dust', (31, 27)),
    ('icon_monster_horn', (5, 121)),
    ('icon_gold_statuette', (31, 129)),
    ('icon_conch_horn', (18, 24)),
    ('icon_green_cap', (7, 91)),
    ('icon_fairy_mask', (7, 37)),
    ('icon_gold_bar', (13, 102)),
    ('icon_small_chest', (28, 121)),
    ('icon_compass', (16, 27)),
    ('icon_pocket_watch', (2, 69)),
    # 1.1.3 : Sac de bombes, fusions sans medaillon (A Link Between Worlds)
    ('icon_bomb_bag', (2, 32)),           # Ocarina of Time
    ('icon_flame_rod', (13, 127)),
    ('icon_blizzard_rod', (13, 128)),
    ('icon_titan_mallet', (15, 128)),
]
BLUE = (0, 99, 156)


def clean(c):
    """Cadre blanc des cases mises en valeur et ligne de grille prise dans la case, puis fond bleu de la
    planche reste quand l'objet touche le bord : effaces. Le bleu n'est retire que s'il est relie au bord
    (le bleu a l'interieur d'un objet reste)."""
    px = c.load()
    edge_px = lambda q: q[3] and (min(q[:3]) >= 230 or q[:3] == GRID)  # noqa: E731
    for edge in ([(x, 0) for x in range(16)], [(x, 15) for x in range(16)], [(0, y) for y in range(16)], [(15, y) for y in range(16)]):
        if sum(edge_px(px[q]) for q in edge) >= 4:
            for q in edge:
                if edge_px(px[q]):
                    px[q] = (0, 0, 0, 0)
    blue = lambda q: q[3] and all(abs(v - w) < 12 for v, w in zip(q[:3], BLUE))  # noqa: E731
    todo = [(x, y) for x in range(16) for y in (0, 15)] + [(x, y) for y in range(16) for x in (0, 15)]
    seen = set()
    while todo:
        x, y = todo.pop()
        if (x, y) in seen or not (0 <= x < 16 and 0 <= y < 16):
            continue
        seen.add((x, y))
        q = px[x, y]
        if q[3] and not blue(q):
            continue
        px[x, y] = (0, 0, 0, 0)
        todo += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    return c

# 1.1.2 : trous de l'objet ou le fond bleu de la planche se voit (a effacer aussi)
HOLES = {'icon_power_bracelet', 'icon_regal_ring', 'icon_surf_harp'}
# 1.5.1 : la medaille augmente les rubis rouges : ses verts deviennent rouges (la planche n'en a pas de rouge)
REDDEN = {'icon_rupee_medal'}
# marge autour de la case : certains objets en debordent (rouleau, bague des offrandes)
PAD = 4


def grab(im, k, j, holes=False):
    """1.1.2 : objet de la case (k, j), entier meme s'il deborde de sa case. Fond bleu, grille et cadres
    blancs relies au bord effaces (et tout le bleu si `holes`), puis seuls les morceaux surtout dans la case
    sont gardes (pas les bouts des voisins)."""
    x0 = 17 * k + 1
    if not grid_line(im, x0 - 1, 17 * j + 1) and grid_line(im, x0 - 2, 17 * j + 1):
        x0 -= 1
    y0 = 17 * j + 1
    if not grid_row(im, x0, y0 - 1) and grid_row(im, x0, y0 - 2):
        y0 -= 1
    n = 16 + 2 * PAD
    c = im.crop((x0 - PAD, y0 - PAD, x0 - PAD + n, y0 - PAD + n)).convert('RGBA')
    px = c.load()
    blue = lambda q: q[3] and all(abs(v - w) < 12 for v, w in zip(q[:3], BLUE))  # noqa: E731
    white = lambda q: q[3] and min(q[:3]) >= 230  # noqa: E731
    # cadre blanc des cases mises en valeur : longues lignes droites
    frame = set()
    for y in range(n):
        run = [x for x in range(n) if white(px[x, y])]
        xs = set(run)
        for x in run:
            if all((x + d) in xs for d in range(8)):
                frame.update((x + d, y) for d in range(8))
    for x in range(n):
        ys = {y for y in range(n) if white(px[x, y])}
        for y in ys:
            if all((y + d) in ys for d in range(8)):
                frame.update((x, y + d) for d in range(8))
    # fond propre de la case (certaines cases sont colorees) : couleur la plus courante de son bord
    rim = [(x, y) for x in range(PAD, PAD + 16) for y in (PAD, PAD + 15)] + [(x, y) for y in range(PAD, PAD + 16) for x in (PAD, PAD + 15)]
    own = max((px[q][:3] for q in rim), key=lambda v: sum(px[q][:3] == v for q in rim))
    if own == (0, 0, 0):
        own = None  # le contour de l'objet, pas un fond
    bg = lambda x, y: not px[x, y][3] or blue(px[x, y]) or px[x, y][:3] in (GRID, own) or (x, y) in frame  # noqa: E731
    todo = [(x, y) for x in range(n) for y in (0, n - 1)] + [(x, y) for y in range(n) for x in (0, n - 1)]
    seen = set()
    while todo:
        x, y = todo.pop()
        if (x, y) in seen or not (0 <= x < n and 0 <= y < n) or not bg(x, y):
            continue
        seen.add((x, y))
        px[x, y] = (0, 0, 0, 0)
        todo += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    for y in range(n):
        for x in range(n):
            if (x, y) in frame or px[x, y][:3] == GRID or (holes and blue(px[x, y])):
                px[x, y] = (0, 0, 0, 0)
    # morceaux (8-connexes) : gardes s'ils sont surtout dans la case
    done = set()
    for y in range(n):
        for x in range(n):
            if (x, y) in done or not px[x, y][3]:
                continue
            part, todo = [], [(x, y)]
            while todo:
                q = todo.pop()
                if q in done or not (0 <= q[0] < n and 0 <= q[1] < n) or not px[q][3]:
                    continue
                done.add(q)
                part.append(q)
                todo += [(q[0] + a, q[1] + b) for a in (-1, 0, 1) for b in (-1, 0, 1)]
            inside = sum(PAD <= a < PAD + 16 and PAD <= b < PAD + 16 for a, b in part)
            if inside * 2 <= len(part):
                for q in part:
                    px[q] = (0, 0, 0, 0)
    return c


def main():
    im = Image.open(os.path.join(SRC, SHEET)).convert('RGBA')
    # rognees a leur contenu : le jeu centre l'image, donc l'objet est centre dans sa case
    crops = []
    for name, (k, j) in CELLS:
        c = grab(im, k, j, name in HOLES)
        if name in REDDEN:
            c.putdata([(g, r, b, a) if g > r and g > b else (r, g, b, a) for r, g, b, a in c.getdata()])
        crops.append(c.crop(c.getbbox()))
    out = Image.new('RGBA', (sum(c.width + 1 for c in crops), max(c.height for c in crops)), (0, 0, 0, 0))
    lines = []
    x = 0
    for (name, _), c in zip(CELLS, crops):
        out.paste(c, (x, 0))
        lines.append(f'                "{name}": {{ "0": (frames: [({x}, 0, {c.width}, {c.height})], pivot: (0, 0), align: Center) }},')
        x += c.width + 1
    assert len({n for n, _ in CELLS}) == len(CELLS) and len({c for _, c in CELLS}) == len(CELLS), 'icone en double'
    out.save(os.path.join(SRC, 'Derived - icons_v111.png'))
    ron = ['// Version 1.1.1 : une icone propre a chaque chose. Genere par research/tools/gen_icons_v111.py.',
           '// Planche « Items (The Minish Cap-Style) », ChaosMiles07 et contributeurs. Voir CREDITS.md.',
           '(', '    sheets: [', '        (', '            source: "Derived - icons_v111.png",', '            sprites: {']
    ron += lines
    ron += ['            },', '        ),', '    ],', ')', '']
    with open(os.path.join(ROOT, 'data', 'sprites', 'v111_icons.ron'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(ron))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (60, 60, 60, 255))
        bg.alpha_composite(out)
        bg.resize((out.width * 4, out.height * 4), Image.NEAREST).save(sys.argv[2])
    print('ok', len(CELLS))


if __name__ == '__main__':
    main()
