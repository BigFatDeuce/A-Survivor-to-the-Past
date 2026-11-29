"""Vautour entier : la planche ALttP n'en dessine que la moitie gauche (la SNES affiche l'autre en miroir).

Ecrit assets/source/Derived - vulture.png : 4 frames de 32 x 16 cote a cote (moitie + son reflet),
declarees dans data/sprites/j2_content.ron.
"""
from pathlib import Path

from PIL import Image, ImageOps

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets/source/SNES - The Legend of Zelda_ A Link to the Past - Enemies - Minor Light World Enemies.png"
# bord droit (axe du corps) de chaque moitie dans la planche ; hauteur commune 544..560
AXES = [144, 160, 176, 192]
TOP, H = 544, 16
BG = {(255, 0, 255), (248, 128, 248)}


def main():
    sheet = Image.open(SRC).convert("RGBA")
    px = sheet.load()
    for x in range(sheet.width):
        for y in range(sheet.height):
            if px[x, y][:3] in BG:
                px[x, y] = (0, 0, 0, 0)
    out = Image.new("RGBA", (32 * len(AXES), H), (0, 0, 0, 0))
    for k, axis in enumerate(AXES):
        half = sheet.crop((axis - 16, TOP, axis, TOP + H))
        out.alpha_composite(half, (32 * k, 0))
        out.alpha_composite(ImageOps.mirror(half), (32 * k + 16, 0))
    # chaque moitie s'arrete pile sur l'axe : rien ne deborde dans la moitie voisine de la planche
    for k, axis in enumerate(AXES):
        assert any(px[axis - 1, y][3] for y in range(TOP, TOP + H)), axis
        assert not any(px[axis, y][3] for y in range(TOP, TOP + H)) or k == len(AXES) - 1, axis
    out.save(ROOT / "assets/source/Derived - vulture.png")
    print("ok")


if __name__ == "__main__":
    main()
