"""Musique de l'etoile, tiree de celle de 10 s des versions 1.1.5 a 1.5.0 (gardee par git) :
- star.ogg (1.5.1, 5 s) : son debut, puis son propre fondu, mesure sur ses deux dernieres secondes ;
- star_long.ogg (1.5.0, 20 s, Pyramide de WTF ?) : sa phrase (3,46 s) rejouee trois fois de plus, puis le fondu d'origine.

    python research/tools/gen_star.py <racine du depot>

Version longue : le saut se fait la ou les deux passages se ressemblent le plus (correlation sur 0,25 s), avec un fondu
enchaine de 80 ms : au saut, le son continue exactement. Ecrit dans assets/audio/sfx/ (ffmpeg)."""
import os
import subprocess
import sys

import numpy as np

root = sys.argv[1] if len(sys.argv) > 1 else "."
SR, ROUGH, TIMES, SHORT = 44100, 3.458, 3, 5.0
ogg = subprocess.run(["git", "-C", root, "show", "06ca1b8:assets/audio/sfx/star.ogg"], capture_output=True, check=True).stdout
raw = subprocess.run(["ffmpeg", "-v", "error", "-i", "-", "-f", "f32le", "-ac", "2", "-ar", str(SR), "-"], input=ogg, capture_output=True, check=True).stdout
x = np.frombuffer(raw, "f4").reshape(-1, 2).astype("f8")
mono = x.mean(axis=1)
half, fade = int(0.125 * SR), int(0.08 * SR)


def write(name, out):
    dst = os.path.join(root, "assets/audio/sfx", name)
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", "2", "-ar", str(SR), "-i", "-", "-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", "5", dst], input=out.astype("f4").tobytes(), check=True)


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

# version courte : niveau de chaque instant de la fin contre le meme passage une phrase plus tot = le fondu d'origine
n, tail = int(0.1 * SR), int(2.4 * SR)
at = np.arange(len(x) - tail, len(x) - n + 1, n)
gain = np.array([np.sqrt((x[k:k + n] ** 2).mean() / ((x[k - lag:k - lag + n] ** 2).mean() + 1e-12)) for k in at])
gain = np.minimum.accumulate(np.minimum(gain, 1.0))
curve = np.interp(np.arange(tail), np.append(at - at[0] + n / 2, tail), np.append(gain, 0.0))
short = x[:int(SHORT * SR)].copy()
short[-tail:] *= curve[:, None]
print("fondu d'origine, par dixieme de seconde :", gain.round(2))
write("star.ogg", short)

ramp = np.linspace(0.0, 1.0, fade)[:, None]
out = x[:e].copy()
for _ in range(TIMES):
    # fin du passage : glisse vers ce qui precede le point de reprise
    out[-fade:] = out[-fade:] * (1 - ramp) + x[e - lag - fade:e - lag] * ramp
    out = np.vstack([out, x[e - lag:e]])
out = np.vstack([out, x[e:]])
print(f"{len(out) / SR:.3f} s, plus grand ecart entre deux echantillons aux jointures :", max(np.abs(np.diff(out[e + k * lag - 50:e + k * lag + 50], axis=0)).max() for k in range(TIMES)).round(3), "/ partout :", np.abs(np.diff(out, axis=0)).max().round(3))
write("star_long.ogg", out)
