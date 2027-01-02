"""Site du jeu (Cloudflare Workers) : site/ genere a partir de research/site/ (page, style, code, decors), des textes du
README et du jeu, de l'atlas (icones, personnages, police) et de dist/ (version web, livrets, clips des armes).

Une seule page a onglets, 7 langues (anglais dans le HTML, i18n/<langue>.json pour le reste : une seule est lue), aucun
traceur, aucune ressource externe sauf la bande-annonce YouTube si on la lance. Usage : python research/tools/make_site.py
"""
import hashlib
import html
import json
import re
import shutil
import subprocess
import sys
import time
from collections import Counter
from pathlib import Path

from PIL import Image, ImageChops, ImageFilter

sys.path.insert(0, str(Path(__file__).resolve().parent))
import features as ft  # noqa: E402
import make_manual as mm  # noqa: E402
import make_readme as rd  # noqa: E402
import site_art  # noqa: E402
import site_font  # noqa: E402
from site_text import TEXT  # noqa: E402

ROOT = rd.ROOT
SRC = ROOT / "research/site"
CLIPS = ROOT / "dist/clips"  # make_clips.py
WEB = ROOT / "dist/web"  # make_web.py
OUT = ROOT / "site"

UI = {
    "en": dict(download="Download", web="Play in your browser", soon=f"Free, for Windows, Linux, macOS, handhelds (PortMaster, experimental), Android and the browser",
               discord="Join the Discord", github="Source code", lang="Language", nav_what="The game", manual="Instruction booklet (PDF)"),
    "fr": dict(download="Télécharger", web="Jouer dans le navigateur", soon=f"Gratuit, pour Windows, Linux, macOS, consoles portables (PortMaster, expérimental), Android et le navigateur",
               discord="Rejoindre le Discord", github="Code source", lang="Langue", nav_what="Le jeu", manual="Livret d'instructions (PDF)"),
    "de": dict(download="Herunterladen", web="Im Browser spielen", soon=f"Kostenlos, für Windows, Linux, macOS, Handhelds (PortMaster, experimentell), Android und den Browser",
               discord="Zum Discord", github="Quellcode", lang="Sprache", nav_what="Das Spiel", manual="Spielanleitung (PDF)"),
    "es": dict(download="Descargar", web="Jugar en el navegador", soon=f"Gratis, para Windows, Linux, macOS, portátiles (PortMaster, experimental), Android y el navegador",
               discord="Únete al Discord", github="Código fuente", lang="Idioma", nav_what="El juego", manual="Manual de instrucciones (PDF)"),
    "it": dict(download="Scarica", web="Gioca nel browser", soon=f"Gratis, per Windows, Linux, macOS, console portatili (PortMaster, sperimentale), Android e il browser",
               discord="Entra nel Discord", github="Codice sorgente", lang="Lingua", nav_what="Il gioco", manual="Libretto di istruzioni (PDF)"),
    "pt": dict(download="Baixar", web="Jogar no navegador", soon=f"Grátis, para Windows, Linux, macOS, portáteis (PortMaster, experimental), Android e o navegador",
               discord="Entrar no Discord", github="Código-fonte", lang="Idioma", nav_what="O jogo", manual="Manual de instruções (PDF)"),
    "ja": dict(download="ダウンロード", web="ブラウザでプレイ", soon=f"無料：Windows・Linux・macOS・携帯機（PortMaster、試験版）・Android・ブラウザ",
               discord="Discord に参加", github="ソースコード", lang="言語", nav_what="ゲーム", manual="取扱説明書（PDF）"),
}

# 1.3.3 : bande-annonce (YouTube, sans cookies)
TRAILER = rd.TRAILER.split("v=")[1]

# livrets dans les 7 langues du jeu (make_manual.py) : (fichier, nom de la langue)
MANUALS = (("A-Survivor-to-the-Past-Manual-en.pdf", "English"), ("A-Survivor-to-the-Past-Manuel-fr.pdf", "Français"),
           ("A-Survivor-to-the-Past-Handbuch-de.pdf", "Deutsch"), ("A-Survivor-to-the-Past-Manual-es.pdf", "Español"),
           ("A-Survivor-to-the-Past-Manuale-it.pdf", "Italiano"), ("A-Survivor-to-the-Past-Manual-pt.pdf", "Português"),
           ("A-Survivor-to-the-Past-Manual-ja.pdf", "日本語"))


def md(s):
    """Markdown minimal du README -> HTML (gras, italique, liens, code)."""
    s = html.escape(s, quote=False)
    s = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", lambda m: f'<a href="{m.group(2)}" rel="noopener">{m.group(1)}</a>', s)
    s = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", s)
    s = re.sub(r"\*(.+?)\*", r"<em>\1</em>", s)
    s = re.sub(r"`(.+?)`", r"<code>\1</code>", s)
    # les liens vers LICENSE et CREDITS.md pointent vers le depot (absents du site)
    s = s.replace('href="LICENSE"', f'href="{rd.REPO}/blob/main/LICENSE"')
    s = s.replace('href="CREDITS.md"', f'href="{rd.REPO}/blob/main/CREDITS.md"')
    return s


def paras(s):
    """Paragraphes separes par une ligne vide ; un bloc de lignes « - » devient une liste."""
    out = []
    for p in s.split("\n\n"):
        lines = p.split("\n")
        if all(l.startswith("- ") for l in lines):
            out.append("<ul>" + "".join(f"<li>{md(l[2:])}</li>" for l in lines) + "</ul>")
        else:
            out.append(f"<p>{md(p)}</p>")
    return "".join(out)


def lang_dict(code):
    d = dict(rd.PAT.findall((ROOT / f"data/lang/{code}.ron").read_text(encoding="utf-8")))
    return {k: re.sub(r"[\x00-\x1f]", "", v) for k, v in d.items()}


# 1.2.3 : onglet Nouveautes, les textes de l'ecran du jeu (changelog.rs : versions et noms de code)
LOG_KINDS = [("+ ", "new"), ("~ ", "changed"), ("- ", "removed"), ("! ", "fixed")]


def changelog(code):
    d = lang_dict(code)
    src = (ROOT / "crates/game/src/changelog.rs").read_text(encoding="utf-8")
    versions = re.findall(r'^\s*\("(\d+\.\d+\.\d+)", "([^"]*)"\),', src[src.index("VERSIONS"):], re.M)
    out = []
    for v, name in versions:
        items = []
        for line in d[f"changelog.{v}"].replace('\\"', '"').split("\\n"):
            kind = next(k for p, k in LOG_KINDS if line.startswith(p))
            items.append(f'<li class="{kind}"><b>{html.escape(d["ui.changelog." + kind])}</b><span>{html.escape(line[2:])}</span></li>')
        out.append(f'<details{"" if out else " open"}><summary><b>{v}</b> <span>{name}</span></summary><ul>{"".join(items)}</ul></details>')
    return "".join(out)


HEADERS = """/*
  Content-Security-Policy: default-src 'none'; img-src 'self'; media-src blob:; font-src 'self'; style-src 'self'; script-src 'self'; worker-src 'self'; connect-src 'self'; frame-src https://www.youtube-nocookie.com; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
  X-Content-Type-Options: nosniff
  X-Frame-Options: DENY
  Referrer-Policy: no-referrer
  Permissions-Policy: camera=(), microphone=(), geolocation=()
  Cross-Origin-Opener-Policy: same-origin
  Strict-Transport-Security: max-age=31536000

/img/*
  Cache-Control: public, max-age=604800

# 1.5.1 : appeles avec l'empreinte de leur contenu (?v=) : gardes un an
/fonts/*
  Cache-Control: public, max-age=31536000, immutable
/clips/*
  Cache-Control: public, max-age=31536000, immutable
/i18n/*
  Cache-Control: public, max-age=31536000, immutable
/music/*
  Cache-Control: public, max-age=31536000, immutable
/style.css
  Cache-Control: public, max-age=31536000, immutable
/scene.js
  Cache-Control: public, max-age=31536000, immutable
/app.js
  Cache-Control: public, max-age=31536000, immutable

# Livret d'instructions : la visionneuse PDF du navigateur ne supporte pas default-src 'none'
/manual/*
  ! Content-Security-Policy
  Cache-Control: public, max-age=3600

# Version jouable : WebAssembly (wasm-unsafe-eval), paquet du jeu et musiques (meme origine)
/play/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; img-src 'self'; font-src 'self'; style-src 'self'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; media-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
"""


def stage_ids():
    """Stages du classement, dans l'ordre du jeu."""
    maps = []
    for f in sorted((ROOT / "data/maps").glob("*.ron")):
        m = re.search(r"\border:\s*(\d+)", f.read_text(encoding="utf-8"))
        if m and int(m.group(1)) > 0:
            maps.append((int(m.group(1)), f.stem))
    return [s for _, s in sorted(maps)]


def dlc_ids():
    """Stages du DLC, dans l'ordre (`dlc:`) : classes en ligne, et au defi du jour comme les autres (worker/daily.js)."""
    found = ((re.search(r"\bdlc:\s*(\d+)", f.read_text(encoding="utf-8")), f.stem) for f in (ROOT / "data/maps").glob("mc_*.ron"))
    return [s for _, s in sorted((int(m[1]), s) for m, s in found if m)]


TREE = ["inside_deku"]  # 1.7.0 : premier stage de la Master Quest : ni dans les douze, ni dans le DLC


# difficultes, dans l'ordre de meta.ron (index envoye par le jeu)
DIFFS = re.findall(r"\(id:\s*\"(\w+)\",\s*enemy_hp:", (ROOT / "data/meta.ron").read_text(encoding="utf-8"))


def sync_worker():
    """Classement en ligne : version du jeu (LATEST, MIN_VERSION), stages (STAGES) et multiplicateur de score
    maximal (MAX_MULT : difficulte la plus payante x tous les Sceaux) dans wrangler.jsonc."""
    stages = ",".join(stage_ids() + dlc_ids() + TREE)
    cfg = ROOT / "wrangler.jsonc"
    t = cfg.read_text(encoding="utf-8")
    t = re.sub(r'"LATEST":\s*"[^"]*"', f'"LATEST": "{rd.VERSION}"', t)
    # 1.4.1 : seules les parties de la derniere version sont acceptees (les seules que verify.yml rejoue)
    t = re.sub(r'"MIN_VERSION":\s*"[^"]*"', f'"MIN_VERSION": "{rd.VERSION}"', t)
    t = re.sub(r'"STAGES":\s*"[^"]*"', f'"STAGES": "{stages}"', t)
    meta = (ROOT / "data/meta.ron").read_text(encoding="utf-8")
    # 1.0 : multiplicateurs de score (champ `score`), distincts de ceux des rubis
    diff = max(float(v) for v in re.findall(r"\(id:\s*\"\w+\",\s*enemy_hp:[^)]*\bscore:\s*([\d.]+)", meta))
    seals = sum(float(v) for v in re.findall(r"\(id:\s*\"seal_\w+\"[^)]*\bscore:\s*([\d.]+)", meta))
    t = re.sub(r'"MAX_MULT":\s*"[^"]*"', f'"MAX_MULT": "{round(diff * (1 + seals), 4)}"', t)
    # multiplicateurs par difficulte (ordre de meta.ron = index envoye par le jeu) et bonus des Sceaux
    diffs = ",".join(re.findall(r"\(id:\s*\"\w+\",\s*enemy_hp:[^)]*\bscore:\s*([\d.]+)", meta))
    bonuses = ",".join(re.findall(r"\(id:\s*\"(?:seal_\w+|luck)\"[^)]*\bscore:\s*([\d.]+)", meta))
    # 0.9 : vie des ennemis par difficulte et par Sceau (1 si absente), pour le poids de vie (kill_weight)
    diff_hp = ",".join(re.findall(r"\(id:\s*\"\w+\",\s*enemy_hp:\s*([\d.]+)[^)]*\brupees:", meta))
    hp = lambda s: (lambda m: m.group(1) if m else "1")(re.search(r"\benemy_hp:\s*([\d.]+)", s))
    seal_hp = ",".join(hp(s) for s in re.findall(r"\(id:\s*\"(?:seal_\w+|luck)\"[^)]*\bbonus:[^)]*\)", meta))
    # 1.1.1 : noms des Sceaux dans le meme ordre (Sceau du defi du jour, worker/daily.js)
    seal_ids = ",".join(re.findall(r"\(id:\s*\"(seal_\w+|luck)\"[^)]*\bbonus:", meta))
    # 1.2 : apparition du boss final (la meme sur chaque stage) : le score s'arrete la (worker/index.js)
    final_at = {re.search(r"final_boss:\s*Some\(\(at:\s*([\d.]+)", (ROOT / f"data/maps/{s}.ron").read_text(encoding="utf-8")).group(1)
                for s in stage_ids() + dlc_ids() + TREE if s != "boss_rush"}  # 1.5.0 : Boss Rush : un temps, pas de score
    if len(final_at) != 1:
        sys.exit(f"boss final a des moments differents selon le stage ({sorted(final_at)}) : FINAL_AT par stage a prevoir")
    final_at = f"{float(final_at.pop()):g}"
    for k, v in (("DIFF_MULTS", diffs), ("SEAL_BONUSES", bonuses), ("DIFF_HP", diff_hp), ("SEAL_HP", seal_hp), ("SEAL_IDS", seal_ids),
                 ("FINAL_AT", final_at)):
        if f'"{k}"' in t:
            t = re.sub(rf'"{k}":\s*"[^"]*"', f'"{k}": "{v}"', t)
        else:
            t = re.sub(r'("MAX_MULT":\s*"[^"]*")', lambda m: f'{m.group(1)},\n    "{k}": "{v}"', t)
    cfg.write_text(t, encoding="utf-8", newline="\n")
    # 1.1.1 : personnages du defi du jour (worker/daily.js), sans le personnage secret
    ids = [f.stem for f in sorted((ROOT / "data/characters").glob("*.ron")) if "AllTrophies" not in f.read_text(encoding="utf-8")]
    ids += re.findall(r'^    "(\w+)":\s*\(', (ROOT / "data/zspr_characters.ron").read_text(encoding="utf-8"), re.M)
    roster = "// Genere par research/tools/make_site.py (personnages du defi du jour), ne pas modifier.\n"
    roster += "export const ROSTER = [\n" + "".join(f'  "{i}",\n' for i in sorted(set(ids))) + "];\n"
    (ROOT / "worker/roster.js").write_text(roster, encoding="utf-8", newline="\n")


# ---------------------------------------------------------------- donnees du jeu
GROUPS = ("zelda", "nintendo", "rpg", "games", "screen", "community")
# hors de la grille des personnages ; une silhouette dans les classements
ASIDE = {"adolf", "emperor", "joseph", "triforce_trophy"}
CURTAIN = ("pyramid_wtf", "boss_rush")  # stages caches derriere un rideau
MUSIC = "40_great_fairys_fountain.ogg"  # musique de fond du site (coupee par un bouton)
STATS = ("Might", "Cooldown", "Duration", "DashCooldown", "Area", "Magnet", "Speed", "MoveSpeed", "Amount", "MaxHp", "Regen", "Armor", "Luck", "Growth")


def ron(path):
    return re.sub(r"(?m)^\s*//.*$|\s//.*$", "", (ROOT / path).read_text(encoding="utf-8"))


def defs(path):
    """Entrees d'une table RON : identifiant -> texte."""
    return dict(re.findall(r'^    "(\w+)": \((.*?)^    \),', ron(path), re.M | re.S))


def unlock_of(t):
    m = re.search(r'\bunlock: Some\((\w+)(?:\("?(\w+)"?\))?\)', t)
    return None if not m else [m.group(1), int(m.group(2)) if (m.group(2) or "").isdigit() else m.group(2)]


def heroes():
    """Personnages dans l'ordre des pages du jeu (chars.rs, group_page) : [id, arme, univers, stats, deblocage, serie, titre], et leur sprite. titre : la
    partie de la page, cle « series.* » de data/lang."""
    raw = {f.stem: ron(f.relative_to(ROOT)) for f in sorted((ROOT / "data/characters").glob("*.ron"))}
    raw.update(defs("data/zspr_characters.ron"))
    series = dict(re.findall(r'^    "(\w+)": "([^"]*)"', ron("data/series.ron"), re.M))
    out = []
    for i, t in raw.items():
        if i in ASIDE:
            continue
        get = lambda k, d="": (re.search(rf'\b{k}: "([^"]*)"', t) or [0, d])[1]  # noqa: E731
        stats = [[a, float(b)] for a, b in re.findall(r"\((\w+), (-?[\d.]+)\)", (re.search(r"\bstats: \[(.*?)\]", t, re.S) or [0, ""])[1])]
        u = unlock_of(t)
        if u and u[0] == "Shop" and "after_ending: true" in t:
            u[0] = "Late"
        order = int((re.search(r"\border: (\d+)", t) or [0, "0"])[1])
        skin = re.search(r'\bskins: \[\("(\w+)"', t)
        group = get("group")
        page, line = GROUPS.index(group) if group in GROUPS else 0, series.get(i, "")
        out.append(((order != 0, not line, line.lower(), get("name").lower(), i), [i, get("weapon"), page, stats, u, line], skin.group(1) if skin else get("sprite")))
    size = Counter((e[1][2], e[1][5]) for e in out)
    links = {i for i, t in raw.items() if re.search(r'\bname: "[^"]*Link', t)}

    def part(h):
        """Zelda : les Link, puis Hyrule ; ailleurs, la serie la plus fournie d'abord, et ensemble a la fin celles d'un seul personnage."""
        n = size[h[2], h[5]]
        if h[2] == 0:
            return (0, "series.link") if h[0] in links else (1, "series.hyrule")
        return (1, "series.misc") if not h[5] or n < 2 else (-n, f"series.{h[5]}")

    out.sort(key=lambda e: (e[1][2], part(e[1]), e[0]))
    for e in out:
        e[1].append(part(e[1])[1])
    return [e[1] for e in out], [e[2] for e in out], len(raw) - 1  # le personnage secret n'est jamais annonce


def arsenal():
    """Armes de base (dans l'ordre du jeu), puis fusions [id, arme, objet] ; et ce qui debloque chacune."""
    w = defs("data/weapons.ron")
    base = [i for i, t in w.items() if "evolved: true" not in t]
    fusions = [[f, a, o] for a, o, f in rd.EVOS]
    assert {f[0] for f in fusions} | set(base) == set(w), "fusions du README differentes de celles du jeu"
    locks = {i: m.group(1) for i, t in w.items() if (m := re.search(r'\bunlock: Some\("(\w+)"\)', t))}
    return base, fusions, locks


# ---------------------------------------------------------------- bestiaire, objets, reliques, Sceaux, trophees
ENCOUNTERS = ("bobomb", "boo")  # rules.ron : bomb_enemy, thief
SHOTS = (("lob: true", "bomb"), ("returns:", "back"), ("bolt: true", "bolt"), ("fall:", "rain"), ("ring: true", "ring"), ("split:", "burst"))


def moves(t):
    """Attaques d'un boss, dans l'ordre ou il les fait, une fois chacune : [sorte, projectile ou monstre appele]. Une attaque nouvelle porte
    le nom qu'elle a dans enemies.ron, en minuscules : son texte se met dans site_text.py (`m`)."""
    out = []
    for name, rest in re.findall(r"^            (\w+)\((.*?)(?=^            \w+\(|\Z)", re.search(r"behavior: Boss\(actions: \[(.*)\]", t, re.S).group(1), re.S | re.M):
        what = re.search(r'(?:sprite|enemy): "(\w+)"', rest)
        m = [next((k for s, k in SHOTS if s in rest), "fan") if name == "Throw" else name.lower(), what.group(1) if what else "shot_iron_ball" if name == "Flail" else None]
        if m[0] == "burst" and "rock" in m[1]:
            m[0] = "shatter"
        if name not in ("Walk", "Rest") and m not in out:
            out.append(m)
    # il se divise a mi-vie, ou arrive avec sa garde (a pleine vie : mains, petit, yeux, perles) ; il change de forme a mi-vie
    guard = re.search(r'split: Some\(\(at: ([\d.]+), enemy: "(\w+)"', t)
    if guard:
        out.append(["halves", None] if float(guard[1]) < 1 else ["guard", guard[2]])
    return out + [["phases", "ic-heart"]] * ("turns: Some(" in t)


# attaques d'un mini-boss selon sa facon de se battre (rules.ron, `who` ; crates/sim/src/duel.rs, guardian.rs, kammy.rs) : [texte, image]
DUELS = {
    "Link": [["slash", "sword"], ["lunge", "pegasus_boots"], ["spin", "combat_sword"], ["phases", "ic-heart"]],
    "Fox": [["slash", "sword"], ["lunge", "pegasus_boots"], ["gale", "gust_jar"], ["spin", "combat_sword"], ["phases", "ic-heart"]],
    "Darknut": [["slash", "sword"], ["drill", "master_sword"], ["combo", "combat_sword"], ["phases", "ic-heart"]],
    "Zelda": [["blaze", "din_fire"], ["thrust", "sword"], ["phases", "ic-heart"]],
    "Kammy": [["spell", "shot_kammy"], ["fall", "ic-leap"]], "Guardian": [["laser", "lens_of_truth"], ["phases", "ic-heart"]],
}
DUELS["GayLink"] = DUELS["Link"]


def guests(stages):
    """Mini-boss de passage de ces stages (rules.ron, `guests`), dans l'ordre : [ennemi, [stage, 2, vie]..., attaques, points au score, degats (coeurs)]."""
    rules, foes, out = ron("data/rules.ron"), defs("data/enemies.ron"), {}
    who = dict(re.findall(r'"(\w+)": \((who: [^)]*)\)', rules[rules.index("guests: ("):] if "guests: (" in rules else ""))
    worth = {i: int(n.replace("_", "")) for i, n in re.findall(r'\("(\w+)", ([\d_]+), &\[', ron("crates/game/src/profile.rs"))}
    for s in stages:
        t = ron(f"data/maps/{s}.ron")
        g, boss = re.search(r'\bguest: "(\w+)"', t), re.search(r'\bboss: Some\(\(at: [\d.]+, enemy: "(\w+)"(?:, hp: Some\(([\d.]+)\))?', t)
        if not g:
            continue
        rule = who[g[1]]
        num = lambda k: float(re.search(rf"\b{k}: ([\d.]+)", rule)[1])  # noqa: E731
        hp = float(boss[2] or re.search(r"\bhp: ([\d.]+)", foes[boss[1]])[1]) * num("hp")
        out.setdefault(g[1], [g[1], [], DUELS.get(re.search(r"who: (\w+)", rule)[1], []), worth.get(g[1], 0), num("damage") / 10])[1].append([s, 2, hp])
    return list(out.values())


def bestiary(order, locks, base, dlc=False):
    """Bestiaire des stages du jeu, de ceux du DLC (des monstres a part, `mc_`) ou de l'arbre Mojo (dlc="tree"), dans l'ordre du jeu (records.rs, bestiary_order) : boss [id, [stage, 0 mi-parcours, 1 final ou 2 de passage, vie]..., attaques, gains,
    coeurs, points], dans l'ordre des stages, les mini-boss de passage a la fin ; monstres [id, vie, coeurs, facon d'avancer, gains], du plus faible au plus fort, les rencontres a la fin."""
    tree, dlc = dlc == "tree", dlc is True
    stages = TREE if tree else dlc_ids() if dlc else [s for s in stage_ids() if s not in CURTAIN]
    foes = {i: t for i, t in defs("data/enemies.ron").items() if i.startswith("mc_") == dlc and (dlc or ("bestiary: false" in t) == tree)}
    if dlc or tree:  # sans ce qui n'arrive qu'avec un boss (mains, yeux, perles), ni la derniere forme du dernier : une surprise
        maps = " ".join(ron(f"data/maps/{s}.ron") for s in stages)
        foes = {i: t for i, t in foes.items() if f'"{i}"' in maps}
    val = lambda t, k: float(re.search(rf"\b{k}: ([\d.]+)", t).group(1))  # noqa: E731
    won, lairs = {i: [] for i in foes}, {}
    for w, b in locks.items():
        if b in won:
            won[b].append(["weapons" if w in base else "fusions", w])
    relic = {r["stage"]: r["id"] for r in mm.meta()["relics"] if r["stage"]}
    for s in stages:
        t = ron(f"data/maps/{s}.ron")
        for last, key in enumerate(("boss", "final_boss")):
            m = re.search(rf'\b{key}: Some\(\(at: [\d.]+, enemy: "(\w+)"(?:, hp: Some\(([\d.]+)\))?', t)
            lairs.setdefault(m.group(1), []).append([s, last, float(m.group(2) or val(foes[m.group(1)], "hp"))])
            if last and s in relic:
                won[m.group(1)].append(["items", relic[s]])
    for h in order:
        if h[4] and h[4][0] == "Slain" and h[4][1] in won:
            won[h[4][1]].append(["chars", h[0]])
    assert set(lairs) == {i for i, t in foes.items() if "boss: true" in t}, "un boss sans stage, ou un stage sans boss"
    seen = guests(stages if dlc or tree else stage_ids())
    small = sorted((i for i in foes if i not in lairs and i not in [g[0] for g in seen]), key=lambda i: (i in ENCOUNTERS, int(val(foes[i], "hp") * max(val(foes[i], "damage"), 5))))
    return ([[i, lairs[i], moves(foes[i]), won[i], val(foes[i], "damage") / 10, 0] for i in lairs]
            + [[i, places, how, won[i], harm, points] for i, places, how, points, harm in seen],
            [[i, val(foes[i], "hp"), val(foes[i], "damage") / 10, re.search(r"behavior: (\w+)", foes[i]).group(1), won[i]] for i in small])


def trophies(chars, bosses, beasts):
    """Trophees de crates/game/src/trophies.rs : [id, [bronze, argent, or]] (0 : pas de ce rang), et leurs icones."""
    src, meta = ron("crates/game/src/trophies.rs"), ron("data/meta.ron")
    last = int(re.search(r"pub const LAST: usize = (\d+)", ron("crates/game/src/stages.rs")).group(1))
    dress = len(re.findall(r"\(character:", re.search(r"wardrobe: \[(.*?)\n    \]", meta, re.S).group(1)))
    known = {"stages": last + 1, "n(bosses.len())": sum(not b[5] for b in bosses), "top_diff": len(DIFFS) - 1, "top_diff.div_ceil(2)": len(DIFFS) // 2, "open.len() as u64": chars - 1,  # sans Magikarp
             "fusions": len(rd.EVOS), "bestiary": len(bosses) + len(beasts), "n(meta.relics.len())": len(mm.meta()["relics"]), "n(minish.len())": len(dlc_ids()),
             "n(meta.wardrobe.iter().filter(|w| !w.auto).count())": dress,
             "crate::profile::LONG_TIME": int(re.search(r"pub const LONG_TIME: u64 = ([\d_]+)", ron("crates/game/src/profile.rs")).group(1).replace("_", ""))}
    goal = lambda g: int(g.replace("_", "")) if g.replace("_", "").isdigit() else known[g]  # noqa: E731
    rows = re.findall(r'Family::new\("(\w+)", "(\w+)", \[(.+?)\], ', src)
    return [[i, [goal(g) for g in goals.split(", ")]] for i, _, goals in rows], {f"t-{i}": icon for i, icon, _ in rows}


def goods():
    """Objets [id, bonus de chaque niveau] ; reliques [id, rang, effets, relances, passes, prix, stage] ; Sceaux [id, score, rubis]."""
    pairs = lambda s: [[a, float(b)] for a, b in re.findall(r"\((\w+), (-?[\d.]+)\)", s)]  # noqa: E731
    items = [[i, [pairs(l) for l in re.findall(r"\[((?:\(\w+, -?[\d.]+\)(?:, )?)+)\]", re.search(r"levels: \[(.*)\]", t).group(1))]] for i, t in defs("data/passives.ron").items()]
    # rang d'une relique : bareme de crates/game/src/meta.rs (relic_power, relic_tier)
    src = ron("crates/game/src/meta.rs")
    src = src[src.index("pub fn relic_power"):]
    worth = {k: float(v) * (-1 if s else 1) for k, s, v in re.findall(r"(\w+) => (-?)v \* ([\d.]+)", src)}
    perk, cuts = float(re.search(r"stats \+ ([\d.]+) \* \(r\.rerolls", src).group(1)), [(float(v), op) for op, v in re.findall(r"p if p (>=?) ([\d.]+) => \d", src)[:2]]
    assert set(worth) == set(STATS) and len(cuts) == 2, "bareme des reliques illisible"
    lines, meta = dict(re.findall(r'\(id: "(\w+)",([^\n]*)', ron("data/meta.ron"))), mm.meta()
    more = lambda i, k: int((re.search(rf"\b{k}: (\d+)", lines[i]) or [0, 0])[1])  # noqa: E731
    relics = []
    for r in meta["relics"]:
        extra = [more(r["id"], "rerolls"), more(r["id"], "skips")]
        p = sum(worth[s] * v for s, v in r["stats"]) + perk * sum(extra)
        relics.append([r["id"], sum(p < c or (p == c and op == ">") for c, op in cuts), r["stats"], *extra, int(r["cost"] or 0), r["stage"]])
    pct = lambda i, k: round(100 * float((re.search(rf"\b{k}: ([\d.]+)", lines[i]) or [0, 0])[1]))  # noqa: E731
    return items, relics, [[s["id"], pct(s["id"], "score"), pct(s["id"], "bonus")] for s in meta["seals"]] + [["luck", 0, 0]]


# ---------------------------------------------------------------- textes d'une langue
def table(cols, rows):
    line = lambda tag, r: "<tr>" + "".join(f"<{tag}>{md(c)}</{tag}>" for c in r) + "</tr>"  # noqa: E731
    return f"<table><thead>{line('th', cols)}</thead><tbody>{''.join(line('td', r) for r in rows)}</tbody></table>"


def whole(s):
    """Un nom de jeu ne se coupe jamais en bout de ligne, un « : » n'en commence jamais une. Fichiers et commandes a copier gardent leurs vraies espaces."""
    s = re.sub(r"A (Link|Survivor) to the Past(?!\.(exe|app))", lambda m: m[0].replace(" ", "\u00a0"), s)
    return re.sub(r" (?=[:;!?»])", "\u00a0", s)


def strings(code, **count):
    """Textes poses tels quels dans la page (attribut data-i). count : n personnages, b boss, m monstres."""
    t, u, d, own, more = rd.T[code], UI[code], lang_dict(code), TEXT[code], ft.MORE[code]
    s = {"tagline": t["tagline"], "what_h": md(t["what_h"]), "what": paras(t["what"]),
         "comm_h": md(t["comm_h"]), "comm": paras(t["comm"].split("\n\n")[0]), "legal_h": md(t["legal_h"]), "legal": paras(t["legal"]),
         "ctrl_h": md(t["ctrl_h"]), "ctrl": table(t["ctrl_cols"], t["ctrl"]), "feat_h": md(more["feat_h"]), "dl_h": md(more["dl_h"]),
         "updates": md(more["updates"]) + "<br>" + md(more["privacy"]), "books_h": u["manual"], "nav_game": u["nav_what"], "log_h": d["ui.changelog"],
         "tree_h": d["map.inside_deku.name"], "nav_weapons": d["ui.tab.weapons"], "nav_fusions": d["ui.tab.fusions"], "nav_chars": d["ui.tab.characters"], "nav_scores": d["ui.scores"],
         "nav_foes": d["ui.tab.bestiary"], "nav_items": d["ui.tab.items"], "items_h": d["ui.build_items"], "n_trophies_t": d["ui.tab.trophies"], "search": d["ui.search"]}
    for k in ("skip", "n_stages_t", "n_bosses_t", "trailer", "weapons_p", "fusions_p", "chars_p", "yours", "foes_p", "items_p", "beasts_h", "guests_h", "dlc_h"):
        s[k] = own[k]
        for c, v in count.items():
            s[k] = s[k].replace("{%s}" % c, str(v))
    for k in ("download", "web", "soon", "discord", "github", "lang"):
        s["ui_" + k] = md(u[k])
    for i, _, by in ft.FEATS:
        s[f"f_{i}_t"], s[f"f_{i}"] = (md(x) for x in by[code])
    for i, _, by in ft.DOWNLOADS:
        s["s_" + i.lower()] = md(by[code])
    return {k: whole(v) for k, v in s.items()}


def words(code, base, fusions, bosses, beasts, cups):
    """Ce que app.js ecrit lui-meme : noms du jeu, phrases des classements et des fiches."""
    d, own = lang_dict(code), TEXT[code]
    b = {k: d[v] for k, v in dict(
        solo="ui.score_solo", coop="ui.score_coop", won="ui.score_won", loading="ui.loading", failed="ui.online_failed", empty="ui.no_scores_world",
        daily="ui.daily", world="ui.scores_world", medals="ui.medals", medals_none="ui.medals_none", legends="ui.legends", legends_none="ui.legends_none",
        legends_about="ui.legends_about", story="ui.scores_story", quest="ui.master_quest", quest_about="ui.scores_about_quest", quest_none="ui.quest_none", tree_about="ui.scores_about_tree", knights="ui.coop_legends", knights_about="ui.coop_legends_about", knights_none="ui.coop_legends_none", history="ui.scores_history", seals="ui.daily_seal", weapon="ui.char_weapon", fuse="ui.fusion_with",
        of="ui.fusion_of", ultimate="ui.fusion_ultimate", locked="ui.weapon_locked_hint", none="ui.search_none", every="ui.custom.all",
        Win="ui.unlock_win", Kills="ui.unlock_kills", Bosses="ui.unlock_bosses", Level="ui.unlock_level", Slain="ui.unlock_slain", Shop="ui.unlock_shop",
        Late="ui.unlock_shop_ending", AllOthers="ui.unlock_all_others", hp="ui.beast_hp", harm="ui.beast_damage", mini="ui.miniboss", last="ui.final_boss",
        lv="ui.level", points="ui.guest.down", refund="ui.guest.refund", relics="ui.tab.relics", given="ui.relic_hint_encounter", score_up="ui.score_bonus", rupee_up="ui.rupee_bonus", tier0="ui.tier.0", tier1="ui.tier.1",
        tier2="ui.tier.2", music="ui.music", reroll="stat.rerolls", pass_="stat.skips").items()}
    b.update({k: whole(b[k]) for k in ("legends_about", "knights_about", "quest_about", "tree_about")})
    b.update({k: own[k] for k in ("zones", "ends", "music_on", "music_off", "all", "gear", "none_yet", "moves", "gains", "guest", "seals_t", "shop_r", "stage_r", "champ_r")})
    # detail d'un score : les lignes du jeu (scores.rs, parts_rows)
    b["sum"] = {k: d["ui." + v] for k, v in dict(before="kills_before", all="kills_all", foes="enemies_defeated", combo="parts_combo", time="time_survived", bosses="parts_bosses", mid="parts_mid",
                                                won="parts_victory", fast="parts_speed", mult="parts_mult", rupees="rupees_collected", fusions="tab.fusions", clean="parts_clean", score="score").items()}
    # page d'archives : les parties d'avant la 1.5.0
    b["archive"] = dict(fr="Chroniques d'avant la 1.5.0", en="Chronicles from before 1.5.0", de="Chroniken vor 1.5.0", es="Crónicas de antes de la 1.5.0", it="Cronache prima della 1.5.0",
                        pt="Crônicas de antes da 1.5.0", ja="1.5.0 いぜんの きろく")[code]
    meta = mm.meta()
    return dict(b=b, maps={m: d[f"map.{m}.name"] for m in stage_ids() + dlc_ids() + TREE}, series={k: v for k, v in d.items() if k.startswith("series.")}, diffs=[d[f"difficulty.{i}.name"] for i in DIFFS],
                w={i: [d[f"weapon.{i}.name"], d[f"weapon.{i}.desc"]] for i in base + [f[0] for f in fusions]},
                i={i: d[f"passive.{i}.name"] for i in defs("data/passives.ron")}, r={r["id"]: d[f"relic.{r['id']}.name"] for r in meta["relics"]},
                s={i: [d[f"seal.{i}.name"], d[f"seal.{i}.desc"]] for i in [x["id"] for x in meta["seals"]] + ["luck"]},
                foes={i: d[f"enemy.{i}"] for i in [f[0] for f in bosses + beasts] + helpers(bosses, beasts)}, m=own["m"], k=own["k"], groups=[d[f"group.{g}"] for g in GROUPS],
                id={i: d[f"passive.{i}.desc"] for i in defs("data/passives.ron")}, cups={i: [d[f"trophy.{i}"], d[f"trophy.{i}.desc"]] for i, _ in cups},
                stats={k: d[mm.STAT_KEYS[k]] for k in STATS}, chars={k[5:-5]: v for k, v in d.items() if k.startswith("char.") and k.endswith(".name")},
                about={k[5:-5]: v for k, v in d.items() if k.startswith("char.") and k.endswith(".desc") and v})


# ---------------------------------------------------------------- planches
CELL = 36  # tous les personnages tiennent dans 36 x 36


def hero_sheet(atlas, sprites, anim, frames, cols):
    """Une case par personnage et par image, pieds alignes."""
    def cell(sp, k):
        fr = atlas.sprites[sp][anim]
        x, y, w, h, px, py = fr[k * len(fr) // frames]
        im = Image.new("RGBA", (CELL, CELL), (0, 0, 0, 0))
        im.paste(atlas.img.crop((x, y, x + w, y + h)), (min(max(CELL // 2 - px, 0), CELL - w), min(max(CELL - 2 - py, 0), CELL - h)))
        return im

    o = Image.new("RGBA", (cols * CELL * frames, -(-len(sprites) // cols) * CELL), (0, 0, 0, 0))
    for n, sp in enumerate(sprites):
        for k in range(frames):
            im = cell(sp, k)
            if sum(im.getchannel("A").histogram()[40:]) < 25:  # l'homme invisible : le contour de Link, en pointilles
                full = cell(sprites[0], k).getchannel("A").point(lambda v: 255 * (v > 40))
                edge = ImageChops.subtract(full, full.filter(ImageFilter.MinFilter(3)))
                for p in range(CELL * CELL):
                    x, y = p % CELL, p // CELL
                    if edge.getpixel((x, y)) and (x + y) % 3:
                        im.putpixel((x, y), (190, 204, 255, 190))
            o.paste(im, ((n % cols * frames + k) * CELL, n // cols * CELL))
    return o


def film_of(atlas, sprite, anim):
    """Quatre images d'une animation, calees sur leur pied : [(image, x, y)...], x et y comptes depuis le pied."""
    fr = atlas.sprites[sprite][anim]
    turn = {1: (0, 0, 0, 0), 2: (0, 1, 0, 1), 3: (0, 1, 2, 1)}.get(len(fr), (0, 1, 2, 3))
    return [(atlas.img.crop((x, y, x + w, y + h)), -px, -py) for x, y, w, h, px, py in (fr[k] for k in turn)]


def foe_anims():
    """Animation de face de chaque ennemi : identifiant -> (sprite, animation)."""
    out = {}
    for i, t in defs("data/enemies.ron").items():
        way, name = re.search(r'\banims: (\w+)\((?:\w+: )?"(\w+)"', t).groups()
        out[i] = re.search(r'\bsprite: "(\w+)"', t).group(1), name + ("_down" if way == "Dir4" else "")
    return out


FOES_W = 512  # largeur de la planche des monstres (style.css : .foe)


def helpers(bosses, beasts):
    """Ce qu'un boss appelle ou amene et qui n'a pas sa case dans le bestiaire (mains de Mazaal, perles de Vaati)."""
    foes, known = defs("data/enemies.ron"), {f[0] for f in bosses + beasts}
    return sorted({m[1] for b in bosses for m in b[2] if m[1] in foes and m[1] not in known})


def foe_sheet(atlas, bosses, beasts):
    """Monstres et projectiles des boss, quatre images chacun, ranges par hauteur ; et la place de chacun : [x, y, largeur, hauteur]."""
    anims = foe_anims()
    wanted = [b[0] for b in beasts] + helpers(bosses, beasts) + sorted({m[1] for b in bosses for m in b[2] if m[1] and "shot_" in m[1]})
    anims["shot_kammy"] = "kammy_magic", "circle"
    strips = {}
    for i in wanted:
        film = film_of(atlas, *anims.get(i, (i, "0")))
        x0, y0 = min(f[1] for f in film), min(f[2] for f in film)
        size = max(f[1] - x0 + f[0].width for f in film), max(f[2] - y0 + f[0].height for f in film)
        full = [Image.new("RGBA", size, (0, 0, 0, 0)) for _ in film]
        for o, (im, x, y) in zip(full, film):
            o.paste(im, (x - x0, y - y0))
        boxes = [o.getchannel("A").getbbox() for o in full]
        box = [f(b[k] for b in boxes) for k, f in enumerate((min, min, max, max))]
        strips[i] = [o.crop(box) for o in full]
    at, x, y, line = {}, 0, 0, 0
    for i in sorted(strips, key=lambda i: (-strips[i][0].height, i)):
        w, h = strips[i][0].size
        if x + 4 * w > FOES_W:
            x, y, line = 0, y + line, 0
        at[i], x, line = [x, y, w, h], x + 4 * w, max(line, h)
    o = Image.new("RGBA", (FOES_W, y + line), (0, 0, 0, 0))
    for i, (x, y, w, h) in at.items():
        for k, im in enumerate(strips[i]):
            o.paste(im, (x + k * w, y))
    return o, at


FACE = 72  # un portrait tient dans sa case de 72 pixels, a sa taille finale (style.css : .face)
# coin du portrait dans la premiere image des boss qui depassent (les autres grands sont au milieu ; les tres grands, a hauteur de tete)
LOOK = {"trinexx": (0, 73), "helmasaur_king": (18, 57), "kholdstare": (22, 15), "ganon": (6, 0), "blind": (6, 0), "arrghus": (-2, 0), "mothula": (14, -2),
        "guardian_stalker": (64, 8), "mc_big_chuchu": (4, 0), "mc_big_octorok": (2, 6), "mc_gleerok": (6, 57), "mc_big_moldworm": (7, -2),
        "mc_vaati_reborn": (4, 0), "mc_vaati_orb": (4, 10), "mc_gyorg": (41, 5)}


def face_sheet(atlas, bosses):
    """Portraits des boss : une ligne de quatre images chacun. Un boss qui tient dans sa case y est centre sur ce qui se voit, et grossi : quatre fois
    les plus petits, trois fois les moyens. Un plus grand est grossi deux fois, et coupe."""
    anims = foe_anims()
    o = Image.new("RGBA", (4 * FACE, len(bosses) * FACE), (0, 0, 0, 0))
    for n, (b, *_) in enumerate(bosses):
        film = film_of(atlas, *anims[b])
        if b == "lanmola":  # sa tete, de face
            film = [(atlas.frame("lanmola", "head", 2), 0, 0)] * 4
        if b in ("mc_gyorg", "mc_big_octorok"):  # immenses : deux fois plus petits
            film = [(im.resize((im.width // 2, im.height // 2), Image.NEAREST), x // 2, y // 2) for im, x, y in film]
        if "keaton" in b:  # seule la lame de son couteau sort de la case, et il ne s'y balance pas
            film = [(im.crop((im.getbbox()[2] - 24, 0, im.getbbox()[2], im.height)), -24, y) for im, _, y in film]
        seen = [(x + c[0], y + c[1], x + c[2], y + c[3]) for im, x, y in film for c in [im.getbbox()]]
        left, top, right, foot = (f(c[k] for c in seen) for k, f in enumerate((min, min, max, max)))
        big, z = max(right - left, foot - top), 2
        if b not in LOOK and big <= 40:
            z = 4 if big <= 18 else 3 if big <= 27 else 2
            at = ((left + right) * z - FACE) // 2, ((top + foot) * z - FACE) // 2
        else:
            im, x0, y0 = film[0]
            dx, dy = LOOK.get(b, ((im.width - FACE // 2) // 2, 0 if im.height > FACE else (im.height - FACE // 2) // 2))
            at = (x0 + dx) * z, (y0 + dy) * z
        for k, (im, x, y) in enumerate(film):
            cell = Image.new("RGBA", (FACE, FACE), (0, 0, 0, 0))
            cell.paste(im.resize((im.width * z, im.height * z), Image.NEAREST), (x * z - at[0], y * z - at[1]))
            if not cell.getbbox():  # Arrghus : deux de ses images le montrent en l'air, hors du cadre
                cell = o.crop(((k - 2) * FACE, n * FACE, (k - 1) * FACE, (n + 1) * FACE))
            o.paste(cell, (k * FACE, n * FACE))
    return o


def item_icons(trophy_icons):
    """Icones des armes, objets, reliques, Sceaux et trophees, dans l'ordre de leur planche : identifiant -> sprite."""
    icons = {i: re.search(r'\bicon: "(\w+)"', t).group(1) for p in ("weapons", "passives") for i, t in defs(f"data/{p}.ron").items()}
    meta = mm.meta()
    more = {r["id"]: r["icon"] for r in meta["relics"] + meta["seals"]}
    assert not icons.keys() & more.keys(), "meme identifiant pour deux icones"
    # « Tentez votre chance » n'a pas d'icone dans le jeu : celle de la Chance, a la boutique
    return icons | more | trophy_icons | {"rupee": "rupee_red", "luck": "icon_lucky_star", "minish": "mc_element", "mojo": "icon_mojo_mask"}


# ---------------------------------------------------------------- page
def fill(page, values):
    missing = set(re.findall(r"\{\{(\w+)\}\}", page)) - values.keys()
    if missing:
        sys.exit(f"textes absents de la page : {sorted(missing)}")
    return re.sub(r"\{\{(\w+)\}\}", lambda m: str(values[m.group(1)]), page)


def digest(*files):
    h = hashlib.md5()
    for f in files:
        h.update(f.read_bytes())
    return h.hexdigest()[:8]


def stamped(text):
    """Ajoute aux fichiers appeles l'empreinte de leur contenu : une nouvelle image remplace aussitot l'ancienne."""
    return re.sub(r"""(["'(`])((?:\.\./)?)((?:img|fonts)/[\w./-]+\.\w+|style\.css|app\.js|scene\.js)(?=["')`])""",
                  lambda m: f"{m.group(1)}{m.group(2)}{m.group(3)}?v={digest(OUT / m.group(3))}", text)


def write(name, text):
    (OUT / name).parent.mkdir(parents=True, exist_ok=True)
    (OUT / name).write_text(text, encoding="utf-8", newline="\n")


def shrunk(src, dest, width):
    im = Image.open(src).convert("RGB")
    im.resize((width, round(im.height * width / im.width)), Image.LANCZOS).save(OUT / dest, quality=80, method=6)


def moved(target):
    """Ancienne adresse (hall.html, archive.html) : renvoie vers l'onglet."""
    return (f'<!doctype html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n<title>A Survivor to the Past</title>\n<meta http-equiv="refresh" content="0; url={target}">\n'
            f'<link rel="canonical" href="{rd.SITE}">\n</head>\n<body><a href="{target}">A Survivor to the Past</a></body>\n</html>\n')


def pictures(sprites, icons, bosses, beasts):
    """Dessins du site, icones, personnages, monstres et police du jeu, captures du README. Rend la place des monstres dans leur planche."""
    for d in ("img/f", "img/stage", "fonts"):
        (OUT / d).mkdir(parents=True, exist_ok=True)
    atlas = mm.Atlas()
    site_art.save(OUT / "img")
    sheet = Image.new("RGBA", (16 * len(icons), 16), (0, 0, 0, 0))
    for n, sp in enumerate(icons.values()):
        im = atlas.pick(sp, ("0",))
        sheet.paste(im, (16 * n + (16 - im.width) // 2, (16 - im.height) // 2))
    sheet.save(OUT / "img/items.png", optimize=True)
    hero_sheet(atlas, sprites, "idle_down", 1, 20).save(OUT / "img/heroes.webp", lossless=True, method=6)
    hero_sheet(atlas, sprites, "walk_down", 4, 10).save(OUT / "img/walk.webp", lossless=True, method=6)
    foes, places = foe_sheet(atlas, bosses, beasts)
    foes.save(OUT / "img/foes.webp", lossless=True, method=6)
    face_sheet(atlas, bosses).save(OUT / "img/faces.webp", lossless=True, method=6)
    for f in ("title.png", "title_parts.png", "glint.png", "gleam.png"):
        shutil.copy(SRC / f, OUT / "img" / f)
    fairy = Image.new("RGBA", (32, 16), (0, 0, 0, 0))  # la fee du jeu, deux battements d'ailes : elle passe devant le titre
    for k in (0, 1):
        fairy.paste(atlas.frame("fairy", "0", k), (16 * k, 0))
    fairy.save(OUT / "img/fairy.png", optimize=True)
    for f in (SRC / "stages").iterdir():
        shutil.copy(f, OUT / "img/stage" / f.name)
    for _, shot, _ in ft.FEATS:
        shrunk(ROOT / f"media/{shot}.png", f"img/f/{shot}.webp", 800)
    shutil.copy(SRC / "trailer.webp", OUT / "img/trailer.webp")
    shutil.copy(SRC / "card.png", OUT / "img/card.png")  # apercu des liens partages (og:image)
    for f in ("icon_192", "icon_full_180"):
        shutil.copy(ROOT / f"assets/icons/{f}.png", OUT / f"img/{f}.png")
    shutil.copy(ROOT / "assets/icons/favicon.ico", OUT / "favicon.ico")
    text = mm.read("assets/gen/atlas.ron")
    site_font.build(atlas.img, text, False, OUT / "fonts/px.woff")
    site_font.build(atlas.img, text, True, OUT / "fonts/px-b.woff")
    return places


def heavy(files):
    """Version jouable, livrets, clips des armes, musique (m4a : Safari), anciens classements."""
    shutil.copytree(WEB, OUT / "play", dirs_exist_ok=True)
    for f in ("index.html", "play.css"):  # page de lancement : images et police du site
        write(f"play/{f}", stamped((WEB / f).read_text(encoding="utf-8")))
    for d in ("manual", "clips", "music"):
        (OUT / d).mkdir(exist_ok=True)
    for f in files:
        shutil.copy(f, OUT / ("clips" if f.parent == CLIPS else "manual") / f.name)
    shutil.copy(WEB / f"assets/audio/music/{MUSIC}", OUT / "music/fairy.ogg")
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(OUT / "music/fairy.ogg"), "-c:a", "aac", "-b:a", "128k", str(OUT / "music/fairy.m4a")], check=True)
    shutil.copy(ROOT / "research/archive_1.4.json", OUT / "archive.json")


def page(base, fusions, locks, order, total, icons, places, main, dlc, tree, cups):
    """Textes des 7 langues, style, code et page."""
    done, (bosses, beasts), (minish, critters), (roots, scrubs) = {}, main, dlc, tree
    for c, _ in rd.LANGS:
        done[c] = dict(t=strings(c, n=total, b=sum(not b[5] for b in bosses), g=sum(b[5] > 0 for b in bosses), m=len(beasts)), **words(c, base, fusions, bosses + minish + roots, beasts + critters + scrubs, cups))
        glue = lambda t: re.sub(r"(?<=\d) %", "\u00a0%", t)  # « 30 % » ne se coupe pas en fin de ligne
        write(f"i18n/{c}.json", glue(json.dumps(done[c], ensure_ascii=False, separators=(",", ":"))))
        write(f"i18n/{c}-log.html", glue(changelog(c)))
    en = done["en"]
    rules = "".join(f".i-{n}{{--x:{k}}}" for k, n in enumerate(site_art.icons())) + "\n" + "".join(f".it-{n}{{--x:{k}}}" for k, n in enumerate(icons)) + "\n"
    rules += "".join(f".face-{b[0]}{{--y:{k}}}" for k, b in enumerate(bosses + minish + roots)) + "\n"
    write("style.css", stamped((SRC / "style.css").read_text(encoding="utf-8") + rules))
    shutil.copy(SRC / "nojs.css", OUT / "nojs.css")
    write("scene.js", "".join(f.read_text(encoding="utf-8") for f in sorted((SRC / "decor").glob("*.js"))))
    loop = re.search(rf'"{MUSIC}", loop_start: ([\d.]+), loop_end: Some\(([\d.]+)\)', ron("data/audio.ron")).groups()
    items, relics, seals = goods()
    # poids d'un ennemi dans le score : difficulte et Sceaux (Meta::kill_weight)
    tough = dict(diffs=[float(v) for v in re.findall(r'\(id:\s*"\w+",\s*enemy_hp: ([\d.]+)', ron("data/meta.ron"))], seals={k: float(v) for k, v in re.findall(r'\(id: "(seal_\w+)",[^\n]*?enemy_hp: ([\d.]+)', ron("data/meta.ron"))})
    assert len(tough["diffs"]) == 4 and tough["seals"], "poids des ennemis illisibles"
    data = dict(tough=tough, langs=[c for c, _ in rd.LANGS], base=base, fusions=fusions, locks=locks, maps=stage_ids(), curtain=CURTAIN, order=order, loop=[float(v) for v in loop],
                bosses=bosses + minish + roots, beasts=beasts, dlc=dict(maps=dlc_ids(), beasts=critters), tree=dict(maps=TREE, beasts=scrubs), places=places, goods=dict(items=items, relics=relics, seals=seals, trophies=cups),
                vt=digest(*sorted((OUT / "i18n").iterdir())), vc=digest(*sorted((OUT / "clips").iterdir())))
    app = (SRC / "app.js").read_text(encoding="utf-8")
    assert app.count("/*DATA*/null") == 1
    write("app.js", stamped(app.replace("/*DATA*/null", json.dumps(data, ensure_ascii=False, separators=(",", ":")))))
    icon = lambda i, c="it": f'<i class="{c} {c if c == "it" else "i"}-{i}"></i>'  # noqa: E731
    name = lambda i: html.escape(en["w"][i][0])  # noqa: E731
    asset = lambda e: f"{rd.REPO}/releases/latest/download/A-Survivor-to-the-Past-{e}"  # noqa: E731
    live = '<video muted loop playsinline preload="none" width="960" height="540" hidden></video>'
    # les stages du DLC, sous sa fiche : chacun mene a son classement
    strip = '<ul class="trip">' + "".join(f'<li><a href="#scores/dlc/{m}" data-m="{m}"><img src="img/stage/{m}.webp" width="640" height="360" alt="" loading="lazy"><span>{html.escape(en["maps"][m])}</span></a></li>'
                                          for m in dlc_ids()) + "</ul>"
    shown = sorted(ft.FEATS, key=lambda f: (f[0] != ft.FEATS[0][0], f[0] != "quest", f[0] != "dlc", f[0] != "combo"))  # les grandes nouveautes juste sous la horde
    feats = "".join(f'<article class="win feat f-{i}"><figure><img src="img/f/{shot}.webp" width="800" height="450" alt="" loading="lazy">{live if n == 0 else ""}</figure><div><h3 data-i="f_{i}_t">{en["t"][f"f_{i}_t"]}</h3>'
                    f'<p data-i="f_{i}">{en["t"][f"f_{i}"]}</p></div>{strip if i == "dlc" else ""}</article>\n' for n, (i, shot, _) in enumerate(shown))
    look = {"web": "globe", "Windows": "windows", "Linux": "linux", "macOS": "mac", "Android": "phone", "PortMaster": "handheld"}
    systems = ""
    for i, files, _ in ft.DOWNLOADS:
        label = f'<span data-i="ui_download">{en["t"]["ui_download"]}</span>'
        links = "".join(f'<a class="btn gold" href="{asset(e)}">{icon("chest", "ic")}{label if len(files) == 1 else f"<span>{n}</span>"}</a>'
                        for e, n in zip(files, ("x64", "ARM64")))
        if not files:
            links = f'<a class="btn green" href="play/">{icon("play", "ic")}<span data-i="ui_web">{en["t"]["ui_web"]}</span></a>'
        title = '<h3 data-i="ui_web">' + en["t"]["ui_web"] + "</h3>" if i == "web" else f"<h3>{i}</h3>"
        systems += (f'<article class="win sys" data-sys="{i.lower()}"><header>{icon(look[i], "ic")}{title}</header>'
                    f'<p data-i="s_{i.lower()}">{en["t"]["s_" + i.lower()]}</p><div class="row">{links}</div></article>\n')
    faces = lambda some: "".join(f'<li><a href="#foes/{b[0]}" data-w="{b[0]}"><i class="face face-{b[0]}"></i><span>{html.escape(en["foes"][b[0]])}</span></a></li>' for b in some)  # noqa: E731
    told = lambda what: re.search(rf"(\d+) {what}", " ".join(" ".join(by["en"]) for _, _, by in ft.FEATS)).group(1)  # noqa: E731
    values = dict(en["t"], site=rd.SITE, home="", discord=rd.DISCORD, repo=rd.REPO, trailer=TRAILER, trailer_t=en["t"]["trailer"],
                  desc=html.escape(re.sub(r"<[^>]+>", "", rd.T["en"]["tagline"])), lang_options="".join(f'<option value="{c}">{n}</option>' for c, n in rd.LANGS),
                  n_weapons=len(base), n_fusions=len(fusions), n_chars=total, n_stages=len(stage_ids()),
                  n_bosses=sum(not b[5] for b in bosses), n_trophies=sum(g > 0 for _, goals in cups for g in goals), feats=feats, systems=systems,
                  boss_list=faces(b for b in bosses if not b[5]), guest_list=faces(b for b in bosses if b[5]),
                  dlc_list=faces(b for b in minish if not b[5]), dlc_guest=faces(b for b in minish if b[5]), tree_list=faces(roots),
                  books="".join(f'<a class="book" href="manual/{f}" lang="{c}">{icon("book", "ic")}<span>{n}</span></a>' for (f, n), (c, _) in zip(MANUALS, rd.LANGS)),
                  weapon_list="".join(f'<li><a href="#weapons/{w}" data-w="{w}">{icon(w)}<span>{name(w)}</span></a></li>' for w in base),
                  fusion_slots="".join(f'<li><a href="#fusions/{f}" data-w="{f}">{icon(f)}<span>{name(f)}</span></a></li>' for f, _, _ in fusions),
                  fusion_list="".join(f'<li><a href="#fusions/{f}" data-w="{f}">{icon(a)}<b>+</b>{icon(o)}<b>=</b>{icon(f)}<span>{name(f)}</span></a></li>' for f, a, o in fusions))
    assert (told("bosses"), told("trophies")) == (str(values["n_bosses"]), str(values["n_trophies"])), "features.py n'annonce pas le bon nombre de boss ou de trophees"
    write("index.html", stamped(fill((SRC / "index.html").read_text(encoding="utf-8"), values)))
    write("hall.html", moved("./#scores/hall"))
    write("archive.html", moved("./#scores/archive"))
    write("_headers", HEADERS)
    write("robots.txt", "User-agent: *\nAllow: /\n")


def main():
    sync_worker()
    base, fusions, locks = arsenal()
    order, sprites, total = heroes()
    main_foes, dlc_foes = bestiary(order, locks, base), bestiary(order, locks, base, True)
    tree_foes = bestiary(order, locks, base, "tree")
    bosses, beasts = main_foes
    cups, cup_icons = trophies(total, bosses, beasts)
    icons = item_icons(cup_icons)
    assert not set(base + [f[0] for f in fusions]) & {f[0] for some in main_foes + dlc_foes + tree_foes for f in some}, "une arme et un monstre du meme nom"
    files = [ROOT / "dist/manual" / m for m, _ in MANUALS] + [CLIPS / f"{w}{e}" for w in base + [f[0] for f in fusions] for e in (".mp4", "-zones.mp4", ".webp")] + [CLIPS / "horde.mp4"]
    files += [CLIPS / f"boss-{b[0]}{e}" for b in bosses + dlc_foes[0] + tree_foes[0] for e in (".mp4", ".webp")]
    for f in [WEB / "game_bg.wasm", *files]:
        if not f.is_file():
            sys.exit(f"absent : {f} (research/tools/make_web.py, make_manual.py ou site_sync.py)")
    # ecrit par-dessus, sans rien effacer : ce qui ne sert plus est seulement signale
    since, game = time.time() - 2, {OUT / "play" / f.relative_to(WEB) for f in WEB.rglob("*")}
    places = pictures(sprites, icons, bosses + dlc_foes[0] + tree_foes[0], beasts + dlc_foes[1] + tree_foes[1])
    heavy(files)
    page(base, fusions, locks, order, total, icons, places, main_foes, dlc_foes, tree_foes, cups)
    for f in OUT.rglob("*"):
        if f.is_file() and f not in game and f.stat().st_mtime < since:
            print(f"en trop, a retirer a la main : {f}")
    print(f"ok : {OUT}, {len(order)} personnages")


if __name__ == "__main__":
    main()
