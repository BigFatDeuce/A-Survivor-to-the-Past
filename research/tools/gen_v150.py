"""Version 1.5.0 : petits dessins tires des planches d'origine.
- Rubis de l'interface d'A Link to the Past (vert), et le meme peint du rouge des coeurs de cette interface.
- Entree de la caverne du Mad Batter (carte du Monde de la Lumiere), sans l'herbe autour.
- Icones : Chronometre (relique), Mad Batter (benediction).
- Objets a ramasser (planche Minish Cap) : maillet dore, filet bleu de Skyward Sword, deux fleches de Spirit Tracks,
  bouclier de Four Swords Adventures.

    python research/tools/gen_v150.py <racine du depot> [apercu.png]
Puis : cargo run --release -p forge -- sprites"""
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen_icons_v111 import grab  # noqa: E402
from gen_items_v062 import ROOT, SHEET, SRC  # noqa: E402

LTTP = 'SNES - The Legend of Zelda_ A Link to the Past - '
PINK = {(255, 0, 255), (248, 128, 248)}


def sheet(name):
    return Image.open(os.path.join(SRC, name)).convert('RGBA')


def cut(im, box, drop):
    """Morceau de planche ; `drop(couleur)` : pixels a rendre transparents."""
    c = im.crop(box)
    px = c.load()
    for y in range(c.height):
        for x in range(c.width):
            if drop(px[x, y][:3]):
                px[x, y] = (0, 0, 0, 0)
    return c


def flood(c, bg):
    """Efface le fond relie au bord."""
    px = c.load()
    todo = [(x, y) for x in range(c.width) for y in (0, c.height - 1)] + [(x, y) for y in range(c.height) for x in (0, c.width - 1)]
    seen = set()
    while todo:
        x, y = todo.pop()
        if (x, y) in seen or not (0 <= x < c.width and 0 <= y < c.height) or not bg(px[x, y][:3]):
            continue
        seen.add((x, y))
        px[x, y] = (0, 0, 0, 0)
        todo += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    return c


def fill_holes(c, col):
    """Trous fermes (relies a aucun bord) peints : `grab` prend un long trait blanc pour un cadre de la planche."""
    px = c.load()
    todo = [(x, y) for x in range(c.width) for y in (0, c.height - 1)] + [(x, y) for y in range(c.height) for x in (0, c.width - 1)]
    out = set()
    while todo:
        x, y = todo.pop()
        if (x, y) in out or not (0 <= x < c.width and 0 <= y < c.height) or px[x, y][3]:
            continue
        out.add((x, y))
        todo += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    for y in range(c.height):
        for x in range(c.width):
            if not px[x, y][3] and (x, y) not in out:
                px[x, y] = col
    return c


def main():
    hud = sheet(LTTP + 'Miscellaneous - HUD.png')
    items = sheet(SHEET)
    green = cut(hud, (72, 15, 80, 23), lambda c: c in PINK)
    red = green.copy()
    px = red.load()
    for y in range(red.height):
        for x in range(red.width):
            r, g, b, a = px[x, y]
            if a and g > r + 40:
                px[x, y] = (224, 40, 40, 255)
    batter = cut(sheet(LTTP + 'Non-Playable Characters - Light World Animals, King Zora & Mad Batter.png'), (8, 261, 25, 279), lambda c: c in PINK)
    # entree : l'herbe et son ombre partent, la pierre et le trou restent
    hole = flood(sheet(LTTP + 'Overworld - Light World.png').crop((82, 2761, 112, 2793)), lambda c: c[1] > 60 and c[1] > c[0] * 1.6 and c[2] < 100 or c[0] > c[2] + 15)
    parts = [('hud_rupee_green', green, 'TL'), ('hud_rupee_red', red, 'TL'), ('icon_stopwatch', grab(items, 24, 6), 'C'),
             ('icon_mad_batter', batter, 'C'), ('cave_hole', hole, 'C'),
             ('pickup_hammer', grab(items, 22, 134), 'B'), ('pickup_net', grab(items, 11, 120), 'B'),
             ('pickup_arrows', grab(items, 25, 110), 'B'), ('pickup_shield', fill_holes(grab(items, 1, 73), (248, 248, 248, 255)), 'B')]
    parts = [(n, c.crop(c.getbbox()), a) for n, c, a in parts]
    out = Image.new('RGBA', (sum(c.width + 1 for _, c, _ in parts), max(c.height for _, c, _ in parts)), (0, 0, 0, 0))
    lines, x = [], 0
    for name, c, a in parts:
        out.paste(c, (x, 0))
        pivot, align = {'TL': ('(0, 0)', 'TopLeft'), 'C': ('(0, 0)', 'Center'), 'B': ('(0, -1)', 'Bottom')}[a]
        lines.append(f'                "{name}": {{ "0": (frames: [({x}, 0, {c.width}, {c.height})], pivot: {pivot}, align: {align}) }},')
        x += c.width + 1
    out.save(os.path.join(SRC, 'Derived - v150.png'))
    print('\n'.join(lines))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (90, 130, 90, 255))
        bg.alpha_composite(out)
        bg.resize((out.width * 8, out.height * 8), Image.NEAREST).save(sys.argv[2])


if __name__ == '__main__':
    main()
