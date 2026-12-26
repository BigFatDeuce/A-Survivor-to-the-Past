"""Ajoute une musique fournie (FLAC, MP3...) : volume ramene a celui des musiques du jeu, boucle sans couture trouvee par
music_loopify.py, fichier OGG 32 kHz. Affiche la ligne a recopier dans data/audio.ron.

    python research/tools/add_music.py <source> <fichier.ogg> [LUFS] [periode en secondes, si elle n'est pas trouvee seule]
(1.5.0 : 36_gerudo_valley.ogg ; 1.5.2 : 41_rainbow_road.ogg -22.5 49.17)"""
import os
import re
import subprocess
import sys

import numpy as np

here = os.path.dirname(os.path.abspath(__file__))
lib = {"__file__": os.path.join(here, "music_loopify.py"), "__name__": "music_loopify"}
code = open(lib["__file__"], encoding="utf-8").read()
exec(code[: code.rindex("main()")], lib)
SR, BLEND = lib["SR"], lib["BLEND"]
src, name = sys.argv[1], sys.argv[2]
want = float(sys.argv[3]) if len(sys.argv) > 3 else -22.5
log = subprocess.run(["ffmpeg", "-hide_banner", "-i", src, "-af", "loudnorm=print_format=summary", "-f", "null", "-"], capture_output=True, text=True, errors="replace").stderr
gain = want - float(re.search(r"Input Integrated:\s*(-?[\d.]+)", log).group(1))
raw = subprocess.run(["ffmpeg", "-v", "error", "-i", src, "-map", "0:a:0", "-af", f"volume={gain}dB", "-ac", "2", "-ar", str(SR), "-f", "f32le", "-"], capture_output=True, check=True).stdout
m2 = np.frombuffer(raw, np.float32).astype(np.float64).reshape(-1, 2)
m = m2.mean(axis=1)
fade = lib["fade_start"](m2)
if len(sys.argv) > 4:
    L, med, run, R = int(float(sys.argv[4]) * SR), 1.0, 1.0, 0
else:
    L, med, run, R = lib["choose_period"](m, fade)
lo, hi = max(R + L + SR // 2, L + BLEND + SR // 10), int((fade - 0.4) * SR)
c, E, l = max((lambda r: (r[0], t, r[1]))(lib["local"](m, t, L)) for t in range(lo, hi, SR // 50))
S = E - l
print(f"gain {gain:.1f} dB, fondu a {fade} s, L {l / SR:.3f} s, correlation {c:.4f}, mediane {med:.3f}, attaques {run:.3f}, repete des {R / SR:.2f} s")
if c < (0.6 if len(sys.argv) > 4 else 0.95) or med < 0.5:
    sys.exit("aucune boucle fiable")
lib["encode"](lib["build"](m2, S, E, BLEND), os.path.join(lib["ROOT"], "assets/audio/music", name))
print(f'(file: "{name}", loop_start: {S / SR:.6f}, loop_end: Some({E / SR:.6f})),')
