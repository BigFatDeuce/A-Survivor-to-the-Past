"""1.5.0 : musique de l'etoile de la Pyramide de WTF ? (20 s, le double) : la phrase de `star.ogg` (3,46 s) est rejouee
trois fois de plus, puis le fondu d'origine tombe avec la fin de l'etoile.

    python research/tools/gen_star_long.py <racine du depot>

Le saut se fait la ou les deux passages se ressemblent le plus (correlation sur 0,25 s), avec un fondu enchaine de 80 ms :
au saut, le son continue exactement. Ecrit assets/audio/sfx/star_long.ogg (ffmpeg)."""
import os
import subprocess
import sys

import numpy as np

root = sys.argv[1] if len(sys.argv) > 1 else "."
SR, ROUGH, TIMES = 44100, 3.458, 3
src = os.path.join(root, "assets/audio/sfx/star.ogg")
raw = subprocess.run(["ffmpeg", "-v", "error", "-i", src, "-f", "f32le", "-ac", "2", "-ar", str(SR), "-"], capture_output=True, check=True).stdout
x = np.frombuffer(raw, "f4").reshape(-1, 2).astype("f8")
mono = x.mean(axis=1)
half, fade = int(0.125 * SR), int(0.08 * SR)


def like(a, b):
    return float((a * b).sum() / (np.sqrt((a * a).sum() * (b * b).sum()) + 1e-9))


best = (-1.0, 0, 0)
for e in range(int(3.9 * SR), int(7.3 * SR), 441):
    a = mono[e - half:e + half]
    for lag in range(int((ROUGH - 0.004) * SR), int((ROUGH + 0.004) * SR), 4):
        c = like(a, mono[e - lag - half:e - lag + half])
        if c > best[0]:
            best = (c, e, lag)
c, e, lag = max((like(mono[best[1] - half:best[1] + half], mono[best[1] - g - half:best[1] - g + half]), best[1], g) for g in range(best[2] - 6, best[2] + 7))
print(f"saut a {e / SR:.3f} s, phrase de {lag / SR:.4f} s, ressemblance {c:.3f}")
ramp = np.linspace(0.0, 1.0, fade)[:, None]
out = x[:e].copy()
for _ in range(TIMES):
    # fin du passage : glisse vers ce qui precede le point de reprise
    out[-fade:] = out[-fade:] * (1 - ramp) + x[e - lag - fade:e - lag] * ramp
    out = np.vstack([out, x[e - lag:e]])
out = np.vstack([out, x[e:]])
print(f"{len(out) / SR:.3f} s, plus grand ecart entre deux echantillons aux jointures :", max(np.abs(np.diff(out[e + k * lag - 50:e + k * lag + 50], axis=0)).max() for k in range(TIMES)).round(3), "/ partout :", np.abs(np.diff(out, axis=0)).max().round(3))
dst = os.path.join(root, "assets/audio/sfx/star_long.ogg")
subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", "2", "-ar", str(SR), "-i", "-", "-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", "5", dst], input=out.astype("f4").tobytes(), check=True)
