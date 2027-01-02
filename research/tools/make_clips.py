"""Petites videos des armes et fusions dans une foule, des boss et des mini-boss, pour le site (onglets Armes, Fusions et Bestiaire).

    cargo build --release -p game --features banc --target-dir <dossier>
    python research/tools/make_clips.py <jeu avec le banc d'essai> [arme ...]      (d'habitude par site_sync.py, qui sait ce qui a vieilli)

Sortie : dist/clips/<arme>.mp4, <arme>-zones.mp4 (memes images, avec les zones que la simulation teste) et <arme>.webp (affiche).
Une arme seule, au dernier niveau, au milieu d'une foule d'un stage qui arrive de tous les cotes, tombe et revient. Le heros ne
bouge pas (ou « robot » : il se faufile), pour que les zones se lisent bien.
« horde » : six fusions a la fois dans une foule plus grosse encore, pour l'accueil (sans les zones).
« boss-<id> » : le boss seul dans son stage, avec toutes ses attaques, contre un heros a l'epee ; un mini-boss, avec ses deux phases.
La liste vient des donnees du jeu. SCENES et BOSSES ne servent qu'a regler une mise en scene : sans entree, elle est choisie toute seule.
"""
import functools
import json
import os
import subprocess
import sys
import tempfile
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import make_site as site  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "dist" / "clips"
WARM, KEPT, DUEL, VISIT = 0.5, 7.0, 12.0, 15.0

# arme : (stage, instant des vagues, ennemis, leur vie, grossissement, hasard[, qui dirige le heros])
SCENES = {
    "sword": ("hyrule_field", 200, 70, 1, 3, 3), "bow": ("death_mountain", 200, 55, 0.25, 2, 5), "boomerang": ("lost_woods", 200, 70, 0.5, 2, 4),
    "fire_rod": ("ice_lake", 200, 80, 0.5, 2, 3, "circle"), "ice_rod": ("desert", 180, 50, 0.3, 2, 3), "hammer": ("thieves_town", 200, 110, 1, 2, 3),
    "bombs": ("desert", 200, 90, 0.8, 2, 5), "byrna": ("swamp", 200, 80, 0.8, 3, 3), "hookshot": ("pyramid", 180, 60, 0.4, 2, 3),
    "magic_powder": ("lost_woods", 200, 80, 0.8, 3, 6), "cane_of_somaria": ("hyrule_field", 210, 80, 0.5, 2, 7),
    "bees": ("lost_woods", 210, 60, 0.4, 2, 3), "slingshot": ("death_mountain", 210, 80, 0.4, 2, 8, "circle"),
    "roc_feather": ("hyrule_field", 200, 90, 1, 3, 9), "lantern": ("ice_lake", 200, 80, 1, 3, 3), "gust_jar": ("desert", 190, 100, 1, 2, 9),
    "ocarina": ("pyramid", 200, 90, 0.5, 2, 5, "circle"), "din_fire": ("swamp", 210, 110, 1, 2, 5),
    "flute": ("hyrule_field", 210, 100, 0.5, 2, 4, "circle"),
    "combat_sword": ("hyrule_field", 340, 130, 1.5, 2, 3), "master_sword": ("pyramid", 360, 130, 1.5, 2, 3),
    "silver_bow": ("dark_palace", 340, 120, 0.8, 2, 3, "circle"), "magic_boomerang": ("death_mountain", 340, 120, 1, 2, 3),
    "bombos": ("ice_lake", 340, 140, 1.5, 2, 5, "circle"), "ether": ("desert", 340, 130, 1.5, 2, 4), "quake": ("death_mountain", 340, 140, 2, 2, 6),
    "super_bomb": ("thieves_town", 340, 130, 1.5, 2, 4), "powder_keg": ("pyramid", 340, 140, 1.5, 2, 7, "circle"),
    "fairy_ring": ("swamp", 340, 130, 1.5, 2, 3), "longshot": ("hyrule_field", 340, 110, 0.8, 2, 6),
    "witch_powder": ("lost_woods", 340, 130, 1.5, 2, 4), "great_somaria": ("dark_palace", 340, 120, 1, 2, 5),
    "golden_bees": ("swamp", 340, 120, 0.8, 2, 6, "circle"), "hyper_slingshot": ("thieves_town", 340, 120, 0.8, 2, 6, "circle"),
    "roc_cape": ("hyrule_field", 340, 130, 1.5, 2, 8), "blue_lantern": ("lost_woods", 340, 130, 1.5, 2, 5),
    "vaati_jar": ("desert", 340, 130, 1.5, 2, 6), "ocarina_of_time": ("ice_lake", 340, 120, 1, 2, 7), "din_wrath": ("dark_palace", 340, 130, 1.5, 2, 8),
    "great_flight": ("hyrule_field", 350, 140, 1, 2, 5, "circle"),
    "horde": ("hyrule_field", 400, 260, 4, 2, 3),
}
SIX = ["master_sword", "silver_bow", "bombos", "fairy_ring", "magic_boomerang", "golden_bees"]
# boss : (stage, instant de l'affiche ; None : l'image la plus chargee)
BOSSES = {
    "hinox": ("hyrule_field", 6.1), "armos_knight": ("hyrule_field", 7.6), "stalfos_knight": ("desert", 10.6), "lanmola": ("desert", 3.1),
    "lynel_king": ("death_mountain", 9.1), "moldorm": ("death_mountain", 7.6), "flail_knight": ("hyrule_castle", 3.1), "agahnim": ("hyrule_castle", 6.3),
    "mothula": ("lost_woods", 1.6), "arrghus": ("swamp", 10.6), "helmasaur_king": ("dark_palace", 9.1), "blind": ("thieves_town", 10.6),
    "vitreous": ("ice_lake", 7.6), "kholdstare": ("ice_lake", 4.6), "trinexx": ("pyramid", 7.6), "ganon": ("pyramid", 4.6),
}
# mini-boss : (stage, instant de l'affiche, arme et niveau) ; Kammy vole : une epee passe dessous.
# Sur les dalles claires du chateau, Shadow Zelda ne se voyait presque pas
GUESTS = {"shadow_zelda": ("dark_palace", None), "mc_darknut_chief": ("mc_castor_wilds", 4.45), "mc_keaton_silver": ("mc_dark_castle", 10.25)}
SEEDS = {"mc_keaton_silver": 4}  # hasard d'un duel, quand le premier tirage ne montre pas bien toutes ses attaques
HIT = 75.0  # degats par seconde de l'arme d'un duel contre un mini-boss : sa vie est reglee pour qu'il change de phase au milieu du film


@functools.cache
def lairs():
    """Boss et mini-boss : identifiant -> (premier stage, de passage ?, sa vie la-bas)."""
    base, _, locks = site.arsenal()
    return {b[0]: (b[1][0][0], b[1][0][1] == 2, b[1][0][2]) for dlc in (False, True, "tree") for b in site.bestiary([], locks, base, dlc)[0]}


def guests():
    return [b for b, (_, visit, _) in lairs().items() if visit]


def everything():
    """Tous les films du site, dans l'ordre du jeu."""
    base, fusions, _ = site.arsenal()
    return base + [f[0] for f in fusions] + ["horde"] + [f"boss-{b}" for b in lairs()]


def scene(weapon):
    """Mise en scene d'une arme : celle de SCENES, sinon une foule moyenne sur un stage tire de son nom."""
    if weapon in SCENES:
        return SCENES[weapon]
    stages = [s for s in site.stage_ids() if s not in site.CURTAIN]
    stage = stages[zlib.crc32(weapon.encode()) % len(stages)]
    return (stage, 200, 80, 0.6, 2, 3) if weapon in site.arsenal()[0] else (stage, 340, 130, 1.3, 2, 3)


def duel(boss):
    """Stage, affiche et arme d'un duel."""
    stage, cover, *arm = (GUESTS if boss in guests() else BOSSES).get(boss, (lairs()[boss][0], None))
    return stage, cover, (arm or ["bow", 4] if boss in guests() else ["sword", 2])


def is_duel(name):
    return name.startswith("boss-")


def secs(name):
    return KEPT if not is_duel(name) else VISIT if name[5:] in guests() else DUEL


def film(exe, weapon, zones, dest):
    if is_duel(weapon):
        boss = weapon[5:]
        stage, _, arm = duel(boss)
        life = 2 * HIT * VISIT * 0.56 / lairs()[boss][2] if boss in guests() else 1
        return shoot(exe, weapon, dict(weapons=[arm], scene="boss", who="robot", boss=boss, crowd=0, map=stage, at=300, seed=SEEDS.get(boss, 1), near=0,
                                       stats=[["Growth", -1]], caps=False, enemy_hp=life), False, 2, dest)
    stage, at, crowd, hp, zoom, seed, who = (*scene(weapon), "still")[:7]
    # l'aimant : les rubis tombes viennent au heros au lieu de couvrir le sol, sans lui donner de niveau (son eclair cacherait l'arme)
    shoot(exe, weapon, dict(weapons=[[w, 0] for w in (SIX if weapon == "horde" else [weapon])], scene="around", who=who, crowd=crowd,
                            map=stage, at=at, enemy_hp=hp, seed=seed, stats=[["Magnet", 4], ["Growth", -1]], caps=False), zones, zoom, dest)


def shoot(exe, weapon, setup, zones, zoom, dest):
    banc = {"setup": setup, "view": dict(zones=zones, bodies=False, rings=False, numbers=True, zoom=zoom)}
    # boss : une fenetre plus haute, recoupee ensuite : son nom, ecrit en haut dans la langue du joueur, reste hors du cadre
    size = "960x668" if is_duel(weapon) else "960x540"
    env = {**os.environ, "ASTP_SERVER": "http://127.0.0.1:9"}  # aucune requete au vrai serveur
    p = subprocess.run([exe, "--banc", json.dumps(banc), "--window", size, "--video", "none", "--record", str(dest),
                        "--record-from", str(WARM), "--seconds", str(WARM + secs(weapon))], cwd=ROOT, env=env, capture_output=True, text=True)
    if not dest.exists():
        sys.exit(f"{weapon} : rien de filme\n{p.stderr[-800:]}")


def best(log):
    """Instant de l'affiche : celui ou l'arme touche le plus (journal des sons de l'enregistrement), et le nombre de coups."""
    hits = [float(l.split("\t")[0]) for l in log.read_text().splitlines()[1:] if l.split("\t")[1] in ("small_enemy_hit", "enemy_dies")]
    return max((k * 0.05 for k in range(12, int(KEPT * 20) - 12)), key=lambda s: sum(s - 0.2 <= t <= s for t in hits)), len(hits)


def busiest(src, kept):
    """Affiche choisie toute seule : l'image la plus chargee du film (la plus lourde une fois compressee), hors du debut et de la fin."""
    with tempfile.TemporaryDirectory(prefix="astp_affiche_") as tmp:
        subprocess.run(["ffmpeg", "-v", "error", "-ss", "1", "-t", str(kept - 2), "-i", str(src), "-vf", f"{FRAME},fps=4,scale=480:-1", f"{tmp}/%03d.png"], check=True)
        shots = sorted(Path(tmp).iterdir())
        return 1 + max(range(len(shots)), key=lambda k: shots[k].stat().st_size) / 4


FRAME = "crop=960:540"


def encode(src, dest):
    kept = secs(dest.stem)
    fades = f"{FRAME},fade=t=in:st=0:d=0.15,fade=t=out:st={kept - 0.2}:d=0.2"
    crf = "37" if dest.stem == "horde" else "30"  # la grosse foule de l'accueil pese trois fois plus : un cran de qualite en moins
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-t", str(kept), "-i", str(src), "-an", "-vf", fades + ",format=yuv420p",
                    "-c:v", "libx264", "-preset", "slow", "-tune", "animation", "-crf", crf, "-movflags", "+faststart", str(dest)], check=True)


def finish(w, raw):
    top, hits = (duel(w[5:])[1] or busiest(raw[False], secs(w)), 0) if is_duel(w) else best(raw[False].with_suffix(".sfx.tsv"))
    for f in raw.values():
        encode(f, OUT / f"{f.stem}.mp4")
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-ss", str(top), "-i", str(raw[max(raw)]), "-frames:v", "1", "-vf", FRAME,
                    "-c:v", "libwebp", "-quality", "62", str(OUT / f"{w}.webp")], check=True)
    size = [round(f.stat().st_size / 1024) for f in sorted(OUT.glob(f"{w}.*")) + sorted(OUT.glob(f"{w}-zones.*"))]
    print(f"{w} : {hits} touches, affiche a {top:.2f} s, {size} Kio", flush=True)
    for f in raw.values():
        f.unlink()


def shoot_all(exe, wanted, done=lambda w: None):
    """Filme ; `done` est appele apres chaque film fini : une seance coupee reprend ou elle s'est arretee."""
    OUT.mkdir(parents=True, exist_ok=True)
    # un seul jeu filme a la fois ; les videos se compressent pendant qu'il filme l'arme suivante
    with tempfile.TemporaryDirectory(prefix="astp_clips_") as tmp, ThreadPoolExecutor(1) as pool:
        jobs = []
        for w in wanted:
            raw = {z: Path(tmp) / f"{w}{'-zones' if z else ''}.mkv" for z in ((False,) if w == "horde" or is_duel(w) else (True, False))}
            for z, f in raw.items():
                film(exe, w, z, f)
            jobs.append(pool.submit(lambda w=w, raw=raw: (finish(w, raw), done(w))))
        [j.result() for j in jobs]


if __name__ == "__main__":
    shoot_all(sys.argv[1], sys.argv[2:] or everything())
