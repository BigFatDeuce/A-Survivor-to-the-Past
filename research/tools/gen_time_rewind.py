"""1.5.0 : le temps repart en arriere (prestige) : la musique de l'ecran titre rembobinee, de plus en plus vite, avec le
souffle d'une bande et un battement d'horloge qui accelere, puis tout s'etrangle.

    python research/tools/gen_time_rewind.py <racine du depot>

Ecrit assets/audio/sfx/time_rewind.ogg (5,8 s, ffmpeg)."""
import os
import subprocess
import sys

import numpy as np

root = sys.argv[1] if len(sys.argv) > 1 else "."
SR, LEN = 44100, 5.8
src = os.path.join(root, "assets/audio/music/03_seal_of_seven_maidens.ogg")
raw = subprocess.run(["ffmpeg", "-v", "error", "-i", src, "-t", "60", "-f", "f32le", "-ac", "2", "-ar", str(SR), "-"], capture_output=True, check=True).stdout
x = np.frombuffer(raw, "f4").reshape(-1, 2).astype("f8")
n = int(LEN * SR)
t = np.arange(n) / SR
u = t / LEN
# vitesse de lecture : la bande se lance, file de plus en plus vite, puis se bloque net
speed = 0.9 + 2.6 * u**2
speed *= np.clip(t / 0.35, 0.0, 1.0) ** 0.5
end = np.clip((LEN - t) / 0.35, 0.0, 1.0)
speed *= end**0.7
# pleurage de la bande
speed *= 1.0 + 0.012 * np.sin(2 * np.pi * 5.3 * t) + 0.006 * np.sin(2 * np.pi * 11.7 * t)
pos = np.cumsum(speed)
start = min(len(x) - 2, int(pos[-1]) + int(0.5 * SR))
at = np.clip(start - pos, 0, len(x) - 2)
i = at.astype(int)
f = (at - i)[:, None]
tape = x[i] * (1 - f) + x[i + 1] * f
tape /= np.abs(tape).max() + 1e-9
# souffle qui monte avec la vitesse
rng = np.random.default_rng(1985)
noise = rng.standard_normal((n, 2))
k = np.exp(-np.linspace(0, 5, 24))
hiss = np.stack([np.convolve(noise[:, c], k / k.sum(), "same") for c in range(2)], axis=1)
hiss *= (0.05 + 0.10 * u**2)[:, None]
# horloge : tic de plus en plus serre
ticks = np.zeros(n)
at_s, k = 0.25, 0
while at_s < LEN - 0.3:
    j = int(at_s * SR)
    m = min(int(0.05 * SR), n - j)
    e = np.arange(m) / SR
    ticks[j:j + m] += 0.32 * np.sin(2 * np.pi * (1850 if k % 2 else 1400) * e) * np.exp(-e * 95)
    k += 1
    at_s += 0.42 * (1 - at_s / LEN) ** 1.2 + 0.055
out = tape * 0.62 + hiss + ticks[:, None]
out *= np.clip(t / 0.08, 0.0, 1.0)[:, None] * np.clip((LEN - t) / 0.12, 0.0, 1.0)[:, None]
out *= 0.82 / np.abs(out).max()
dst = os.path.join(root, "assets/audio/sfx/time_rewind.ogg")
subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", "2", "-ar", str(SR), "-i", "-", "-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", "5", dst], input=out.astype("f4").tobytes(), check=True)
print("ecrit", dst, f"{LEN} s, {k} tics")
