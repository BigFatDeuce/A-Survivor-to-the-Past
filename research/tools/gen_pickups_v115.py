"""Version 1.1.5 : objets rares du decor.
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
MC = "Custom _ Edited - The Legend of Zelda Customs - Items - Items (The Minish Cap-Style).png"
mc = Image.open(os.path.join(root, "assets/source", MC)).convert("RGBA")
items.cell(mc, 7, 32).save(os.path.join(root, "assets/source/Derived - pickup_ice_arrow.png"))
