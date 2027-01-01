"""Musiques de The Minish Cap (stages du « DLC ») : boucles sans couture, meme methode que music_loopify.py.

    python research/tools/music_minish.py <dossier des .flac> [mc_title...]

Ecrit assets/audio/music/mc_*.ogg (seulement les pistes de TRACKS) et affiche les lignes a recopier dans data/audio.ron,
avec le volume qui ramene chaque piste a celui des musiques du jeu (elles sont 10 dB plus fortes)."""
import glob
import os
import re
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
SRC = (HERE / "music_loopify.py").read_text(encoding="utf-8").rsplit("\nmain()", 1)[0]
L = {"__file__": str(HERE / "music_loopify.py")}
exec(compile(SRC, "music_loopify.py", "exec"), L)
SR, BLEND = L["SR"], L["BLEND"]
# numero de la piste : nom dans le jeu
TRACKS = {2: "mc_title", 11: "mc_hyrule_field", 14: "mc_danger", 16: "mc_minish_village", 18: "mc_deepwood", 19: "mc_mini_boss", 20: "mc_boss",
          29: "mc_cave", 32: "mc_cave_of_flames", 37: "mc_castor_wilds", 38: "mc_syrup", 39: "mc_wind_ruins", 44: "mc_royal_valley", 47: "mc_palace_of_winds",
          49: "mc_dark_hyrule_castle", 53: "mc_credits", 50: "mc_vaati_battle", 52: "mc_vaatis_wrath"}


# jingle joue une fois avant la boucle : celui de l'ecran titre, puis la musique du choix de partie (comme dans le jeu)
BEFORE = {2: 1}


def read(path):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-map", "0:a:0", "-ac", "2", "-ar", str(SR), "-f", "f32le", "-"],
                         capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).astype(np.float64).reshape(-1, 2)


def volume(name, path):
    """Mediane des musiques du jeu : -23 LUFS, un peu plus pour les boss."""
    e = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", path, "-af", "ebur128", "-f", "null", "-"], capture_output=True, text=True, errors="replace").stderr
    want = -22 if "boss" in name or "vaati" in name else -23
    return 10 ** ((want - float(re.findall(r"I:\s+(-?[\d.]+) LUFS", e)[-1])) / 20)


def one(job):
    k, name, path, first = job
    m2 = read(path)
    m, fade = m2.mean(axis=1), L["fade_start"](m2)
    out = str(HERE.parents[1] / f"assets/audio/music/{name}.ogg")
    found = L["choose_period"](m, fade)
    if found:
        per, med, _, rep = found
        lo, hi, best = max(rep + per + SR // 2, per + BLEND + SR // 10), int((fade - 0.4) * SR), (-2.0, 0, per)
        for t in range(lo, hi, SR // 50):
            c, l = L["local"](m, t, per)
            if c > best[0]:
                best = (c, t, l)
        c, end, l = best
        if med >= 0.5 and c >= 0.95:
            y, start = L["build"](m2, end - l, end, BLEND), end - l
            if first:
                # sans son silence du debut ni sa queue
                jingle = read(first)[int(0.45 * SR):int(7.6 * SR)]
                y, start, end = np.concatenate([jingle, y]), start + len(jingle), end + len(jingle)
            L["encode"](y, out)
            return f'        "{name}": (file: "{name}.ogg", loop_start: {start / SR:.6f}, loop_end: Some({end / SR:.6f}), volume: {volume(name, out):.2f}),  // {k} : corr {c:.3f} mediane {med:.2f}'
        return f"{name} : boucle douteuse (corr {c:.3f}, mediane {med:.2f}, duree {len(m) / SR:.0f} s)"
    return f"{name} : aucune boucle (duree {len(m) / SR:.0f} s, fondu a {fade} s)"


if __name__ == "__main__":
    files = {int(os.path.basename(f).split(".")[0]): f for f in glob.glob(os.path.join(glob.escape(sys.argv[1]), "*.flac"))}
    with ProcessPoolExecutor(6) as p:
        for line in p.map(one, [(k, n, files[k], files.get(BEFORE.get(k))) for k, n in TRACKS.items() if len(sys.argv) < 3 or n in sys.argv[2:]]):
            print(line, flush=True)
