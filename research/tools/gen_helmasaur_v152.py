"""Version 1.5.2 : Roi Helmasaure recompose d'apres les exemples de sa planche : masque entier sur les deux images (l'une venait
d'un masque casse), sans la boule de feu sous le menton ni le bout de la queue qui depassait dans la case du corps.

    python research/tools/gen_helmasaur_v152.py <racine du depot> [apercu.png]
Puis : cargo run --release -p forge"""
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen_items_v062 import SRC  # noqa: E402

SHEET = 'SNES - The Legend of Zelda_ A Link to the Past - Bosses - Helmasaur King.png'
W, H, TOP, TAIL = 74, 76, 381, (91, 27)


def blue(q):
    return q[3] and q[2] > q[0] + 25


def main():
    im = Image.open(os.path.join(SRC, SHEET)).convert('RGBA')
    im.putdata([(0, 0, 0, 0) if q[:3] in ((255, 0, 255), (248, 128, 248)) else q for q in im.getdata()])
    one, two, three = (im.crop((x, TOP, x + W, TOP + H)) for x in (296, 399, 518))
    # menton du deuxieme exemple a la place de la boule de feu
    one.paste(two.crop((26, 61, 48, H)), (26, 61))
    # masque entier, ligne par ligne, sur l'image qui avait le masque casse
    for y in range(28, 70):
        xs = [x for x in range(12, 61) if blue(one.getpixel((x, y)))]
        for x in range(min(xs) - 1, max(xs) + 2) if xs else ():
            three.putpixel((x, y), one.getpixel((x, y)))
    out = Image.new('RGBA', (400, 104), (0, 0, 0, 0))
    out.paste(one, (0, 0))
    out.paste(three, (75, 0))
    # image entiere des menus : la queue figee de la planche, puis le corps
    for k, (body, x, y) in enumerate(((one, 296, 356), (three, 518, 355))):
        at = 150 + k * 92
        out.paste(im.crop((x, y, x + TAIL[0], y + TAIL[1])), (at, 0))
        out.alpha_composite(body, (at, TOP - y))
    out.save(os.path.join(SRC, 'Derived - helmasaur_king.png'))
    if len(sys.argv) > 2:
        bg = Image.new('RGBA', out.size, (90, 130, 90, 255))
        bg.alpha_composite(out)
        bg.resize((out.width * 4, out.height * 4), 0).save(sys.argv[2])


if __name__ == '__main__':
    main()
