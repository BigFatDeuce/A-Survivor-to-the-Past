"""Animations dont les images ne sont pas posees a la meme hauteur (le monstre saute en marchant).

    python research/tools/anim_jumps.py [ecart]     images des monstres dont les pieds bougent de plus de `ecart` pixels (3)

Lit assets/gen/atlas.ron : a lancer apres `cargo run -q -p forge`. Sort en erreur si une image est posee a plus de 12 pixels des autres."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
most = int(sys.argv[1]) if len(sys.argv) > 1 else 3
used = set(re.findall(r'sprite: "(\w+)"', (ROOT / "data/enemies.ron").read_text(encoding="utf8")))
name, bad = None, 0
for line in (ROOT / "assets/gen/atlas.ron").read_text(encoding="utf8").splitlines():
    if m := re.match(r'\s+"([^"]+)": \{$', line):
        name = m[1]
    elif (m := re.match(r'\s+"([^"]+)": \(frames: \[(.*)\], fps', line)) and name in used:
        feet = [int(h) - int(py) for h, py in re.findall(r"h: (\d+), px: -?\d+, py: (-?\d+)", m[2])]
        if max(feet) - min(feet) > most:
            bad += max(feet) - min(feet) > 12
            print(f"{name:24} {m[1]:14} {feet}")
sys.exit(bad > 0)
