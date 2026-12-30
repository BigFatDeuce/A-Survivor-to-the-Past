"""Coffres du jeu de la diseuse : un par mise (vert, bleu, rouge et or), recolores depuis celui d'A Link to the Past, sans rien redessiner.
Ecrit assets/source/Derived - fortune_chests.png ; decoupe dans data/sprites/v063_npcs.ron.
    python research/tools/gen_fortune_chests.py        Puis : cargo run -p forge
"""
from pathlib import Path

from PIL import Image

SRC = Path(__file__).resolve().parents[2] / "assets/source"
SHEET = "SNES - The Legend of Zelda_ A Link to the Past - Non-Playable Characters - Other Light World NPCs.png"
CLOSED, OPEN = (448, 552), (472, 552)
YELLOW, RED, ORANGE, WOOD = (240, 216, 64), (192, 24, 32), (248, 120, 0), (184, 104, 32)
# montant metallique, panneau, reflet du panneau, fond du coffre ouvert
LOOKS = [
    {YELLOW: (200, 144, 72), RED: (32, 136, 56), ORANGE: (112, 208, 96), WOOD: (56, 112, 56)},
    {YELLOW: (200, 208, 224), RED: (40, 88, 200), ORANGE: (104, 176, 248), WOOD: (64, 88, 152)},
    {YELLOW: (248, 208, 48), RED: (200, 24, 40), ORANGE: (255, 136, 40), WOOD: (184, 104, 32)},
]


def main():
    sheet = Image.open(SRC / SHEET).convert("RGB")
    out = Image.new("RGB", (16 * 2, 16 * len(LOOKS)), (255, 0, 255))
    for row, look in enumerate(LOOKS):
        for col, (x, y) in enumerate((CLOSED, OPEN)):
            for dy in range(16):
                for dx in range(16):
                    c = sheet.getpixel((x + dx, y + dy))
                    out.putpixel((16 * col + dx, 16 * row + dy), look.get(c, c))
    out.save(SRC / "Derived - fortune_chests.png")


if __name__ == "__main__":
    main()
