"""Grands chiffres de la diseuse : ceux du compteur de rubis d'A Link to the Past (planche HUD), agrandis deux fois et teintes comme
ses rubis et son coffre : clair en haut, couleur en bas, contour noir. Cinq matieres : vert, bleu, rouge (les mises), or (les gains),
pierre (les pertes). Le contour est a part (`*_edge`) : tous les contours d'un nombre passent sous tous ses chiffres.
Ecrit assets/source/Derived - big_digits.png et data/sprites/v161_digits.ron.
    python research/tools/gen_big_digits.py        Puis : cargo run -p forge
"""
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
HUD = "SNES - The Legend of Zelda_ A Link to the Past - Miscellaneous - HUD.png"
SHEET = "Derived - big_digits.png"
KEY = (255, 0, 255)
BLACK = (24, 20, 28)
# signes absents de la planche, meme penche et meme epaisseur ; 1, 2, 4, 7 et 8 nettoyes : agrandis, ceux de la planche se lisaient mal
SIGNS = {
    "1": "...##. .####. ...##. ..##.. ..##.. .####.",
    "2": "..###. .#..## ...##. ..##.. .##..# ######",
    "4": "...### ..#### .##.## ###### ...##. ...##.",
    "8": "..#### .##.## .##### ##.##. ##.##. #####.",
    "7": ".##### .#..## ...##. ...##. ..##.. ..##..",
    "plus": "...... ..##.. ..##.. ###### ..##.. ..##..",
    "minus": "...... ...... ...... ###### ...... ......",
    "slash": ".....## ....##. ...##.. ..##... .##.... ##.....",
    "x": "...... ...... ##.##. .###.. .###.. ##.##.",
}
# haut, milieu, bas : couleurs des rubis et du coffre du jeu, assourdies (vives et en grand, elles ressortaient trop) ; pas de blanc pur
LOOKS = {
    "emerald": ((208, 220, 184), (120, 168, 104), (64, 112, 60)),
    "sapphire": ((204, 212, 224), (116, 136, 184), (68, 84, 132)),
    "ruby": ((224, 204, 192), (176, 92, 84), (128, 44, 44)),
    "gold": ((228, 216, 176), (200, 168, 92), (164, 124, 56)),
    "stone": ((172, 172, 180), (128, 128, 140), (88, 88, 104)),
}
ZOOM = 2
HIGH = 8  # contour compris


def shapes():
    hud = Image.open(ROOT / "assets/source" / HUD).convert("RGB")
    out = {}
    for n in range(10):
        x0, y0 = 259 + n % 5 * 8, 13 + n // 5 * 8
        out[str(n)] = {(x, y) for x in range(7) for y in range(6) if min(hud.getpixel((x0 + x, y0 + y))) > 200}
    for k, rows in SIGNS.items():
        out[k] = {(x, y) for y, r in enumerate(rows.split()) for x, c in enumerate(r) if c == "#"}
    # cale a gauche
    return {k: {(x - min(p[0] for p in on), y) for x, y in on} for k, on in out.items()}


def paint(on, look, edge):
    w = max(x for x, _ in on) + 3
    im = Image.new("RGB", (w, HIGH), KEY)
    if edge:
        for x, y in on:
            for i in range(3):
                for j in range(3):
                    im.putpixel((x + i, y + j), BLACK)
    for x, y in on:
        im.putpixel((x + 1, y + 1), KEY if edge else look[0] if y < 3 else look[1] if y < 5 else look[2])
    return im.resize((w * ZOOM, HIGH * ZOOM), Image.NEAREST)


def main():
    cells = {(look, k + s): paint(on, LOOKS[look], s) for look in LOOKS for k, on in shapes().items() for s in ("", "_edge")}
    names = [k for look, k in cells if look == "gold"]
    row_h = HIGH * ZOOM
    out = Image.new("RGB", (sum(cells["gold", k].width for k in names), row_h * len(LOOKS)), KEY)
    ron = ["// Version 1.6.1 : grands chiffres de la diseuse. Genere par research/tools/gen_big_digits.py.", "(", "    sheets: [", "        (",
           f'            source: "{SHEET}",', '            transparent: ["#ff00ff"],', "            sprites: {"]
    for j, look in enumerate(LOOKS):
        x = 0
        ron.append(f'                "digits_{look}": {{')
        for k in names:
            im = cells[look, k]
            out.paste(im, (x, j * row_h))
            ron.append(f'                    "{k}": (frames: [({x}, {j * row_h}, {im.width}, {row_h})], pivot: (0, 0), align: Top),')
            x += im.width
        ron.append("                },")
    ron += ["            },", "        ),", "    ],", ")"]
    out.save(ROOT / "assets/source" / SHEET)
    (ROOT / "data/sprites/v161_digits.ron").write_text("\n".join(ron) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
