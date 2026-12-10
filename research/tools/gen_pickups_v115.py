"""Version 1.1.5 : objets rares du decor.
- Filet a papillons : sur la planche ALttP (Items (Overworld)), le manche s'arrete sur un pixel orange sans
  contour et paraissait coupe : copie avec le bout du manche ferme.
- Gel des ennemis : fleche de glace d'Ocarina of Time (planche « Items (The Minish Cap-Style) », case (7, 32))
  a la place du medaillon d'Ether, qui ne collait pas.

    python research/tools/gen_pickups_v115.py <racine du depot>
Puis : cargo run --release -p forge -- sprites"""
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(__file__))
import gen_items_v062 as items  # noqa: E402

root = sys.argv[1] if len(sys.argv) > 1 else "."
src = Image.open(os.path.join(root, "assets/source/SNES - The Legend of Zelda_ A Link to the Past - Miscellaneous - Items (Overworld).png")).convert("RGBA")
net = src.crop((102, 120, 115, 136))
out = Image.new("RGBA", (13, 17), (0, 0, 0, 0))
for y in range(16):
    for x in range(13):
        c = net.getpixel((x, y))
        if c[:3] != (128, 0, 128):
            out.putpixel((x, y), c)
# bout du manche : contour sous les pixels du bas
for x in range(13):
    if out.getpixel((x, 15))[3]:
        out.putpixel((x, 16), (40, 40, 40, 255))
out.save(os.path.join(root, "assets/source/Derived - pickup_net.png"))

MC = "Custom _ Edited - The Legend of Zelda Customs - Items - Items (The Minish Cap-Style).png"
mc = Image.open(os.path.join(root, "assets/source", MC)).convert("RGBA")
items.cell(mc, 7, 32).save(os.path.join(root, "assets/source/Derived - pickup_ice_arrow.png"))
