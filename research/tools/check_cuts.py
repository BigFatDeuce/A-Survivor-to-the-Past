"""Decoupes de sprites coupees : une image dont le dessin continue juste derriere le bord de son cadre.
Usage : python research/tools/check_cuts.py [--all]   (par defaut : les sprites des ennemis de data/enemies.ron)

Pour chaque image de data/sprites/*.ron : fond rendu transparent comme le fait forge (couleurs `transparent`,
"auto" = couleur dominante), puis on compte, sur chaque bord du cadre, les pixels dessines dont le voisin
juste dehors l'est aussi. Deux ou plus sur un bord = probablement coupe (a verifier a l'oeil : deux dessins
colles sur la planche donnent le meme signal). Code de sortie 1 s'il y en a."""
import re
import sys
from collections import Counter
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "assets" / "source"
ALTTP = "SNES - The Legend of Zelda_ A Link to the Past - "  # prefixe ajoute par forge si besoin
_cache = {}
# bords verifies a l'oeil : seule l'ombre dessinee sur la planche reste dehors (le jeu dessine la sienne)
KNOWN = {("pengator", "bas"), ("stalfos_knight", "bas")}


def sheet(source):
    p = SRC / source
    return p if p.exists() else SRC / (ALTTP + source)


def mask(source, transparent):
    key = (source, tuple(transparent))
    if key not in _cache:
        a = np.array(Image.open(sheet(source)).convert("RGBA"))
        m = a[..., 3] > 0
        for t in transparent:
            if t.lower() == "auto":
                c = Counter(map(tuple, a[..., :3].reshape(-1, 3))).most_common(1)[0][0]
            else:
                c = tuple(int(t.lstrip("#")[i:i + 2], 16) for i in (0, 2, 4))
            m &= ~(a[..., :3] == c).all(-1)
        _cache[key] = m
    return _cache[key]


def frames(path):
    """(planche, transparents, sprite, anim, (x, y, w, h)) pour chaque image du fichier."""
    source, transparent, sprite = None, [], None
    for line in path.read_text(encoding="utf-8").splitlines():
        if m := re.search(r'source: "([^"]+)"', line):
            source, transparent = m.group(1), []
        if m := re.search(r"transparent: \[([^\]]*)\]", line):
            transparent = re.findall(r'"([^"]+)"', m.group(1))
        if m := re.match(r'\s*"(\w+)": \{\s*$', line):
            sprite = m.group(1)
        if m := re.match(r'\s*"(\w+)": \{?\s*\(frames: \[(.*?)\]', line) or re.match(r'\s*"(\w+)": \(frames: \[(.*?)\]', line):
            for box in re.findall(r"\((\d+), (\d+), (\d+), (\d+)\)", m.group(2)):
                yield source, transparent, sprite, m.group(1), tuple(map(int, box))


def cut_sides(m, x, y, w, h):
    H, W = m.shape
    sides = {}
    if y + h < H:
        sides["bas"] = int((m[y + h - 1, x:x + w] & m[y + h, x:x + w]).sum())
    if y > 0:
        sides["haut"] = int((m[y, x:x + w] & m[y - 1, x:x + w]).sum())
    if x > 0:
        sides["gauche"] = int((m[y:y + h, x] & m[y:y + h, x - 1]).sum())
    if x + w < W:
        sides["droite"] = int((m[y:y + h, x + w - 1] & m[y:y + h, x + w]).sum())
    return {k: v for k, v in sides.items() if v >= 2}


def main():
    wanted = None
    if "--all" not in sys.argv:
        wanted = set(re.findall(r'sprite: "(\w+)"', (ROOT / "data" / "enemies.ron").read_text(encoding="utf-8")))
    bad = 0
    for path in sorted((ROOT / "data" / "sprites").glob("*.ron")):
        for source, transparent, sprite, anim, (x, y, w, h) in frames(path):
            if wanted is not None and sprite not in wanted or not sheet(source).exists():
                continue
            sides = {k: v for k, v in cut_sides(mask(source, transparent), x, y, w, h).items() if (sprite, k) not in KNOWN}
            if sides:
                bad += 1
                print(f"{path.name} {sprite}.{anim} ({x}, {y}, {w}, {h}) : " + ", ".join(f"{k} {v}" for k, v in sides.items()))
    print("OK" if not bad else f"{bad} image(s) a verifier")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
