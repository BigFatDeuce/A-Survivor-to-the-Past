"""Images de media/ : captures du README (jeu en anglais), bandeau, icones des armes et objets, filtres, gameplay.gif.

    cargo build --release -p game --features test_unlock --target-dir <dossier>     (tout debloque ; dossier a supprimer apres)
    python research/tools/make_shots.py <exe de ce dossier> [nom ...]                (sans nom : toutes les captures)
    python research/tools/make_shots.py <exe normal> shop                            (la version de test montre des milliards de rubis)
    python research/tools/make_shots.py icons | banner                               (sans le jeu)
    python research/tools/make_shots.py trailer <image de la bande-annonce>          (ajoute le bouton de lecture)
    python research/tools/make_shots.py <exe> instants horde <planche.png> 20 23 26   (la meme partie a ces secondes, pour choisir : une regle
        d'equilibrage changee deplace tout, l'instant de SHOTS est alors a revoir)
    python research/tools/make_shots.py <exe> replay|coop <replay.json> [seconde]
        (partie du robot : --headless --demo --replay-out ; a plusieurs, serveur local : un hote --demo --menu coop_auto --replay-out,
        les autres --demo --menu coop_auto_<CODE>, le code est dans le journal de l'hote)

Le jeu tourne sans fenetre dans un dossier temporaire (jonctions vers data/ et assets/), avec des joueurs et un serveur de
classements inventes : ni le vrai profil, ni les vrais joueurs n'apparaissent. ffmpeg doit etre dans le PATH.
"""
import http.server
import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parent))
import make_manual as mm  # noqa: E402

ROOT = mm.ROOT
MEDIA = ROOT / "media"
KIT = "heart_container,heart_container,heart_container,mirror_shield,mirror_shield,mirror_shield"


def run(stage, char, seed, at, give, spawn=3, *more):
    return ["--demo", "--god", "--play", "--map", stage, "--char", char, "--seed", str(seed), "--time", str(at), "--spawn", str(spawn),
            "--give", f"{give},{KIT}", *more]


HORDE = run("hyrule_field", "link", 21, 430, "silver_bow,magic_boomerang,din_wrath,golden_bees,fire_rod,fire_rod,fire_rod", 4)
HORDE[-1] += ",pegasus_boots"
# nom : (arguments, seconde de la capture, zoom du jeu)
SHOTS = {
    "title": (["--menu", "title"], 16.0, 0),
    "horde": (HORDE, 40.0, 1),
    "mountain": (run("death_mountain", "zelda", 4, 262, "bow,bow,ocarina,ocarina,hookshot,hookshot,slingshot,slingshot,din_fire"), 18.0, 0),
    "boss": (run("pyramid", "link", 4, 560, "master_sword,silver_bow,magic_boomerang,longshot,golden_bees", 2, "--boss-hp", "3"), 22.0, 1),
    "dlc": (run("mc_melari_mine", "link_minish", 6, 560, "master_sword,silver_bow,magic_boomerang,golden_bees", 2, "--boss-hp", "4"), 16.0, 1),
    "quest": (["--menu", "clairiere_ouverte"], 2.0, 0),
    "chars": (["--menu", "chars_page_2"], 2.0, 0),
    "customize": (["--menu", "custom_0_6"], 2.0, 0),
    "levelup": (["--seed", "5", "--give", "boomerang,bow,hookshot", "--menu", "levelup"], 2.0, 0),
    "evolution": (["--menu", "evolution"], 3.0, 0),
    "gallery": (["--menu", "gallery_5"], 2.0, 0),
    "stages": (["--menu", "stages"], 2.0, 0),
    "shop": (["--menu", "shop"], 2.0, 0),
    "daily": (["--menu", "dress:crusader:3"], 2.5, 0),
    "replay": (["--menu", "present:zelda"], 4.0, 0),
    "combo": (run("hyrule_field", "link", 21, 300, "silver_bow,magic_boomerang,din_wrath,golden_bees,fire_rod,fire_rod,fire_rod", 4), 56.0, 2),
    "words": (["--menu", "words_gift"], 3.0, 0),
    "screen": (run("desert", "link", 7, 240, "boomerang,bow,hookshot,bombs"), 16.0, 0),
}
SHOTS["combo"][0][-1] = "silver_bow,magic_boomerang,din_wrath,golden_bees,fire_rod,fire_rod,fire_rod,pegasus_boots,mirror_shield,mirror_shield,heart_container,heart_container"
# morceau garde : la jauge de combo en grand ; la presentation d'un replay sans son pseudo d'essai
CROPS = {"combo": (640, 0, 1280, 360), "replay": (165, 93, 1280, 720)}
# reglages propres a une capture : `screen`, image 4:3 dans le paysage anime des contours
SETTINGS = {"screen": "aspect: Classic, bezel: 1, "}
SHOTS["boss"][0][SHOTS["boss"][0].index("--give") + 1] += ",pegasus_boots"
# vues des stages pour les classements du site : (instant de la horde, hasard, armes) ; un stage sans entree : `view_of`
VIEWS = {
    "hyrule_field": (300, 12, "din_wrath,golden_bees"), "desert": (240, 5, "magic_boomerang,din_fire"), "death_mountain": (240, 7, "ether,bow"),
    "hyrule_castle": (250, 4, "master_sword,bow"), "dark_palace": (300, 4, "master_sword,fairy_ring"), "swamp": (250, 3, "fairy_ring,hookshot"),
    "lost_woods": (250, 8, "blue_lantern,boomerang"), "thieves_town": (240, 5, "golden_bees,fire_rod"), "ice_lake": (240, 4, "din_wrath,ice_rod"),
    "pyramid": (250, 6, "master_sword,ocarina"),
}
FILTERS = ["arcade", "sp", "gb", "trinitron", "snes", "pocket"]


class Board(mm.Board):
    """Classement du jour, invente : dix noms, des couleurs et des cadres d'offrandes."""

    def do_GET(self):
        ok = self.path.startswith("/api/daily?")
        names = [("IMPA", 0x35), ("MALON", 3), ("SARIA", 0x14), ("RAURU", 2), ("NABOORU", 7), ("DARUNIA", 1), ("RUTO", 0), ("TALON", 0x11), ("INGO", 0), ("KOKO", 2)]
        day = dict(day=20000, map="ice_lake", character="link", seals=["seal_might", "seal_haste"], seed=1, difficulty=3, ends=40000, records=[], scores=[
            dict(rank=k + 1, name=n, score=2_950_000 - 187_300 * k, character="link", time=590.0, kills=6400 - 210 * k, won=True, difficulty=3, title=t)
            for k, (n, t) in enumerate(names)])
        body = json.dumps(day).encode() if ok else b"{}"
        self.send_response(200 if ok else 404)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def world(root, zoom=0, more=""):
    """Dossier de jeu temporaire : donnees par jonction, joueurs d'exemple, son coupe."""
    import _winapi

    for d in ("data", "assets"):
        if not (root / d).exists():
            _winapi.CreateJunction(str(ROOT / d), str(root / d))
    (root / "settings.ron").write_text(
        f'(lang: "en", filter: Retro, master: 0.0, music: 0.0, sfx: 0.0, zoom: {zoom}, {more}fullscreen: false, updates: Off, bindings: {{}})\n', encoding="utf-8")
    mm.seed_players(root)


def heroes(root):
    """Le premier joueur a tous les personnages (sauf les secrets), meme avec le jeu normal : captures `chars` et `gallery`."""
    ids = lambda d: [f.stem for f in sorted((ROOT / "data" / d).glob("*.ron"))]  # noqa: E731
    foes = re.findall(r'^    "(\w+)":', (ROOT / "data/enemies.ron").read_text(encoding="utf-8"), re.M)
    p = root / "profile_1.ron"
    text = p.read_text(encoding="utf-8").replace("(version: 2,", "(version: 2, chars_bought: [%s], bestiary: {%s}, figurines: [%s]," % (
        ", ".join(f'"{c}"' for c in ids("characters") + re.findall(r'^    "(\w+)":', (ROOT / "data/zspr_characters.ron").read_text(encoding="utf-8"), re.M)), ", ".join(f'"{e}": 1' for e in foes), ", ".join(f'"{e}"' for e in foes)), 1)
    text = re.sub(r"stages: \{.*?\}, totals: \(", "stages: {%s}, totals: (bosses: 1000, elites: 1000, best_level: 200, " % ", ".join(
        f'"{s}": (wins: 2, runs: 9, best_time: 560.0)' for s in ids("maps")), text, count=1, flags=re.S)
    p.write_text(re.sub(r"kills: \d+, time: [\d.]+\), scores", "kills: 1000000, time: 9000.0), scores", text, count=1), encoding="utf-8")


def drop(root):
    for d in ("data", "assets"):
        if (root / d).exists():
            os.rmdir(root / d)  # la jonction seule, jamais son contenu
    shutil.rmtree(root, ignore_errors=True)


def play(exe, root, env, args, shots=(), seconds=0.0, film=None, start=0.0, size="1280x720", video="none"):
    """Une partie sans fenetre : images aux instants demandes, ou film a partir de `start`."""
    # le jeu prend le premier dossier data/ en remontant depuis son exe : lance d'ailleurs, il ouvrirait le profil qui s'y trouve
    own = root / Path(exe).name
    if not own.exists():
        shutil.copy(exe, own)
    cmd = [str(own), "--novsync", "--lang", "en", "--window", size, "--video", video, "--record", str(film or root / "rien.mp4"),
           "--record-from", str(start if film else 99999), "--seconds", str(seconds or max(t for _, t in shots) + 0.1), *args]
    for f, t in shots:
        cmd += ["--shot", str(f), str(t)]
    try:
        subprocess.run(cmd, cwd=root, env=env, stdin=subprocess.DEVNULL, timeout=600 if film else 120, capture_output=True)
    except subprocess.TimeoutExpired:
        # le jeu se fige parfois en se fermant quand il ne filme rien : les images sont deja prises
        if film or not all(Path(f).exists() for f, _ in shots):
            raise


def tiles(atlas, name):
    t = mm.read("assets/gen/atlas.ron")
    t = t[t.index("    tilesets: {"):]
    b = t[t.index(f'"{name}": ['):]
    b = b[:b.index("],")]
    return [atlas.img.crop((x, y, x + w, y + h)) for x, y, w, h in
            (map(int, m) for m in re.findall(r"x: (\d+), y: (\d+), w: (\d+), h: (\d+)", b))]


def banner():
    """Bandeau : decor de l'ecran titre elargi, les heros face a la horde."""
    a = mm.Atlas()
    w, h, z, top = 320, 150, 4, 118
    im, bg = Image.new("RGBA", (w, h)), a.frame("title_bg", "0")
    im.paste(bg.crop((0, 0, 150, 144)), (0, 0))
    im.paste(bg.crop((86, 0, 256, 144)), (150, 0))
    im.alpha_composite(a.frame("title_logo", "0"), (178, 1))
    ground, rnd = tiles(a, "grass"), random.Random(4)
    grass = Image.new("RGBA", (w, h - top))
    for y in range(0, h - top, 16):
        for x in range(0, w, 16):
            grass.paste(rnd.choice(ground[:1] * 6 + ground), (x, y))
    d = ImageDraw.Draw(grass)
    d.line((0, 0, w, 0), (24, 72, 32, 255))
    im.paste(grass, (0, top))
    ImageDraw.Draw(im).line((0, top - 1, w, top - 1), (16, 48, 24, 255))

    def put(sprite, i, x, y, flip=False):
        f = a.frame(sprite, "walk_side", i)
        if flip:
            f = f.transpose(Image.FLIP_LEFT_RIGHT)
        s = a.frame("shadow", "0")
        s.putalpha(s.getchannel("A").point(lambda v: v * 110 // 255))
        im.alpha_composite(s, (x - 6, y - 4))
        im.alpha_composite(f, (x - f.width // 2, y - f.height))

    bush = a.frame("prop_bush", "0")
    for x, y in ((0, 126), (142, 128), (302, 132), (262, 112)):
        im.alpha_composite(bush, (x, y))
    for k, (hero, i) in enumerate((("link", 8), ("zelda", 3), ("mario", 5), ("sheik", 1), ("sonic", 2))):
        put(hero, i, 118 - 22 * k, 140 + k % 2 * 5)
    for k, (foe, i) in enumerate((("soldier_green", 0), ("soldier_blue", 1), ("moblin", 0), ("stalfos", 1), ("soldier_red", 2), ("octorok", 0), ("hinox", 0))):
        put(foe, i, 172 + 21 * k, 141 + k % 2 * 6, True)
    out = im.resize((w * z, h * z), Image.NEAREST)
    for text, x, y in (("A Survivor", 48, 40), ("to the Past", 104, 160)):
        t = a.text(text, (248, 208, 64), (16, 12, 48))
        out.alpha_composite(t.resize((t.width * 8, t.height * 8), Image.NEAREST), (x, y))
    out.convert("RGB").quantize(128, dither=Image.Dither.NONE).save(MEDIA / "banner.png", optimize=True)
    print("ok : media/banner.png")


def icons():
    """Icones des 40 armes et des 14 objets dans une case de l'inventaire (lisibles sur fond clair ou sombre), agrandies 3 fois."""
    atlas, out = mm.Atlas(), MEDIA / "icons"
    out.mkdir(exist_ok=True)
    for it in mm.weapons() + mm.passives():
        im = atlas.frame(it["icon"], "0")
        slot = Image.new("RGBA", (24, 24))
        d = ImageDraw.Draw(slot)
        d.rounded_rectangle((0, 0, 23, 23), 3, (248, 208, 64, 255) if it in mm.weapons() and it.get("evolved") else (136, 144, 200, 255))
        d.rounded_rectangle((1, 1, 22, 22), 2, (24, 20, 56, 255))
        slot.alpha_composite(im, ((24 - im.width) // 2, (24 - im.height) // 2))
        slot.resize((72, 72), Image.NEAREST).save(out / f"{it['id']}.png", optimize=True)
    print("ok : media/icons")


def trailer(src):
    """Image de la bande-annonce, avec un bouton de lecture (en gros pixels, comme le reste)."""
    im = Image.open(src).convert("RGBA").resize((1280, 720), Image.LANCZOS)
    b = Image.new("RGBA", (64, 44))
    d = ImageDraw.Draw(b)
    d.rounded_rectangle((0, 0, 63, 43), 9, (16, 12, 48, 255))
    d.rounded_rectangle((2, 2, 61, 41), 8, (216, 40, 40, 255))
    d.polygon([(24, 11), (24, 32), (44, 21)], (255, 255, 255, 255))
    b = b.resize((256, 176), Image.NEAREST)
    im.alpha_composite(b, (690, 440))
    im.convert("RGB").save(MEDIA / "trailer.png", optimize=True)
    print("ok : media/trailer.png")


def view_of(stage):
    return VIEWS.get(stage, (250, 4, "master_sword,bow"))


def views(exe, root, env, *wanted):
    """Une vue de chaque stage, sans compteurs : research/site/stages/<stage>.webp (make_site.py)."""
    for stage in wanted or VIEWS:
        at, seed, give = view_of(stage)
        world(root, 3)
        png = root / f"{stage}.png"
        play(exe, root, env, run(stage, "link", seed, at, give, 3, "--cinematic"), [(png, 15.0)], size="960x540")
        # recadree sous les compteurs (vie, armes, niveau)
        view = Image.open(png).convert("RGB").crop((112, 104, 848, 518)).resize((640, 360), Image.LANCZOS)
        view.save(ROOT / f"research/site/stages/{stage}.webp", quality=82, method=6)
        print("  ", stage, flush=True)


def shoot_views(exe, stages):
    """Les vues de ces stages, depuis un autre outil (site_sync.py)."""
    subprocess.run([sys.executable, __file__, str(exe), "views", *stages], check=True)


def runs(frames):
    """Suites d'images qui se suivent."""
    out = []
    for f in frames:
        if out and f == out[-1][-1] + 1:
            out[-1].append(f)
        else:
            out.append([f])
    return out


def moments(exe, root, env, name, dest, *at):
    """La meme partie a plusieurs secondes, sur une planche ; le cadre montre ce que gardent les filtres."""
    args, _, zoom = SHOTS[name]
    world(root, zoom)
    shots = [(root / f"i{t}.png", float(t)) for t in at]
    play(exe, root, env, args, shots)
    sheet = Image.new("RGB", (1280, 360 * ((len(shots) + 1) // 2)))
    for k, (f, _) in enumerate(shots):
        im = Image.open(f).convert("RGB")
        ImageDraw.Draw(im).rectangle((420, 180, 847, 420), outline=(255, 255, 0), width=2)
        sheet.paste(im.resize((640, 360), Image.LANCZOS), (k % 2 * 640, k // 2 * 360))
    sheet.save(dest)


def filters(exe, root, env):
    """La meme image sous six filtres, en mosaique."""
    names = dict(arcade="Arcade", sp="GBA SP", gb="Game Boy", trinitron="Trinitron", snes="SNES", pocket="Game Boy Pocket")
    args, at, zoom = SHOTS["horde"]
    world(root, zoom)
    out, font = Image.new("RGB", (1280, 480)), mm.Atlas()
    for k, f in enumerate(FILTERS):
        p = root / f"f_{f}.png"
        play(exe, root, env, args, [(p, at)], video=f)
        im = Image.open(p).convert("RGBA").crop((420, 180, 420 + 427, 180 + 240))
        t = font.text(names[f])
        t = t.resize((t.width * 2, t.height * 2), Image.NEAREST)
        im.alpha_composite(Image.new("RGBA", (t.width + 12, t.height + 8), (16, 12, 48, 220)), (0, 0))
        im.alpha_composite(t, (6, 4))
        out.paste(im.convert("RGB"), (k % 3 * 427, k // 3 * 240))
    out.save(MEDIA / "filters.png", optimize=True)
    print("   filters ok")


def gif(exe, root, env):
    """Cinq secondes de horde, sans les fenetres de niveau : le jeu s'y arrete, la coupe ne se voit pas."""
    args, _, zoom = SHOTS["horde"]
    world(root, zoom)
    film = root / "jeu.mkv"
    play(exe, root, env, args, film=film, start=34.0, seconds=43.4)
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(film), "-vf", "scale=32:18:flags=area", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
                         capture_output=True, check=True).stdout
    size = 32 * 18 * 3
    spots = [(y * 32 + x) * 3 + 1 for x, y in ((2, 14), (29, 15), (2, 9), (30, 10), (8, 16), (24, 16))]
    dark = [sum(raw[f * size + s] for s in spots) < 105 * len(spots) for f in range(len(raw) // size)]
    keep = [f for f in range(len(dark)) if not any(dark[max(0, f - 8):f + 9])][-310:]
    cut = "+".join(f"between(n,{a},{b})" for a, b in ((g[0], g[-1]) for g in runs(keep)))
    pal = (f"select='{cut}',setpts=N/60/TB,fps=16,scale=640:-1:flags=area,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];"
           "[b][p]paletteuse=dither=none:diff_mode=rectangle")
    subprocess.run(["ffmpeg", "-y", "-v", "error", "-i", str(film), "-vf", pal, "-loop", "0", str(MEDIA / "gameplay.gif")], check=True)
    print("   gameplay.gif", round((MEDIA / "gameplay.gif").stat().st_size / 1e6, 1), "Mo")


def replay(exe, root, env, name, src, at=100.0):
    """Une partie enregistree, relue (jusqu'a huit fois plus vite) : `replay`, avec la barre du lecteur ; `coop`, sans elle ni le bandeau."""
    world(root, 1)
    rec, out = root / "Ravio.json", MEDIA / f"{name}.png"
    shutil.copy(src, rec)
    play(exe, root, env, ["--replay-in", str(rec)], [(out, float(at))])
    if name == "coop":
        Image.open(out).crop((285, 109, 1165, 604)).save(out, optimize=True)
    print("  ", name, "ok")


def main():
    args = sys.argv[1:]
    if args[:1] in (["icons"], ["banner"]):
        return {"icons": icons, "banner": banner}[args[0]]()
    if args[:1] == ["trailer"]:
        return trailer(args[1])
    exe, wanted = Path(args[0]).resolve(), args[1:]
    board = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Board)
    threading.Thread(target=board.serve_forever, daemon=True).start()
    env = dict(os.environ, ASTP_SERVER=f"http://127.0.0.1:{board.server_port}", ASTP_NO_UPDATE="1")
    root = Path(tempfile.mkdtemp(prefix="astp_photos_"))
    try:
        if wanted[:1] == ["views"]:
            return views(exe, root, env, *wanted[1:])
        if wanted[:1] == ["instants"]:
            return moments(exe, root, env, *wanted[1:])
        for name, (a, at, zoom) in SHOTS.items():
            if not wanted or name in wanted:
                world(root, zoom, SETTINGS.get(name, ""))
                if name in ("chars", "gallery"):
                    heroes(root)
                play(exe, root, env, a, [(MEDIA / f"{name}.png", at)])
                if name in CROPS:
                    Image.open(MEDIA / f"{name}.png").crop(CROPS[name]).save(MEDIA / f"{name}.png", optimize=True)
                print("  ", name, "ok" if (MEDIA / f"{name}.png").exists() else "ABSENTE", flush=True)
        for name, f in (("filters", filters), ("gif", gif)):
            if not wanted or name in wanted:
                f(exe, root, env)
        if wanted[:1] in (["replay"], ["coop"]):
            replay(exe, root, env, *wanted)
    finally:
        board.shutdown()
        drop(root)


if __name__ == "__main__":
    main()
