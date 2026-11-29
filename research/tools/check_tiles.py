"""Verifie que les tuiles de sol se raccordent sans couture : le contour (1 pixel) de chaque tuile doit
etre identique, pixel a pixel, a celui de la tuile de base. Sinon un detail coupe par le bord ou une
autre teinte fait une coupure nette sur le sol en jeu.
Usage : python research/tools/check_tiles.py [pixels tolores=0] [apercu.png]   (lit data/sprites/*.ron)
Avec un chemin d'apercu : ecrit un morceau de sol de chaque stage, tire comme en jeu (stages::ground_index).
"""
import glob, os, re, sys
import numpy as np
from PIL import Image, ImageDraw

ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
PRE = "SNES - The Legend of Zelda_ A Link to the Past - "
limit = int(sys.argv[1]) if len(sys.argv) > 1 else 0
preview = sys.argv[2] if len(sys.argv) > 2 else None


def sheet(src):
    for name in (src, PRE + src):
        p = os.path.join(ROOT, "assets", "source", name)
        if os.path.isfile(p):
            return np.array(Image.open(p).convert("RGB")).astype(int)
    raise SystemExit(f"planche introuvable : {src}")


def ground_index(tx, ty, n):
    # meme calcul que crates/game/src/stages.rs (entiers 32 bits)
    h = ((tx * 73856093) ^ (ty * 19349663)) & 0xFFFFFFFF
    h = ((h * 2654435761) & 0xFFFFFFFF) >> 16
    r = h % 1000
    idx = 0 if r <= 919 else 1 + (h // 1000 % 3) if r <= 969 else 4 + (h // 1000 % 2) if r <= 996 else 6
    return min(idx, n - 1)


bad = 0
fields = []
for f in sorted(glob.glob(os.path.join(ROOT, "data", "sprites", "*.ron"))):
    text = open(f, encoding="utf-8").read()
    for m in re.finditer(r'name: "(\w+)",\s*source: "([^"]+)",\s*size: 16,\s*(?://[^\n]*\n\s*)?tiles: \[([^\]]*)\]', text):
        name, src, tiles = m.group(1), m.group(2), [tuple(map(int, t)) for t in re.findall(r"\((\d+), (\d+)\)", m.group(3))]
        a = sheet(src)
        crops = [a[y:y + 16, x:x + 16] for x, y in tiles]

        def ring(c):
            return np.concatenate([c[0], c[-1], c[:, 0], c[:, -1]])

        base = ring(crops[0])
        for t, c in zip(tiles[1:], crops[1:]):
            d = int((np.abs(ring(c) - base).sum(1) > 0).sum())
            if d > limit:
                bad += 1
                print(f"{os.path.basename(f)} {name} : tuile {t}, {d} pixels du bord differents")
        fields.append((name, crops))

if preview:
    W, H = 24, 12
    out = Image.new("RGB", (W * 16, len(fields) * (H * 16 + 12)), "white")
    d = ImageDraw.Draw(out)
    for row, (name, crops) in enumerate(fields):
        y0 = row * (H * 16 + 12)
        d.text((2, y0), name, fill="black")
        for ty in range(H):
            for tx in range(W):
                c = crops[ground_index(tx + 37, ty + 11, len(crops))]
                out.paste(Image.fromarray(c.astype("uint8")), (tx * 16, y0 + 12 + ty * 16))
    out.save(preview)
print("tuiles qui font des coupures :", bad)
sys.exit(1 if bad else 0)
