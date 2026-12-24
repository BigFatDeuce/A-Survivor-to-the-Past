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
  Content-Security-Policy: default-src 'none'; img-src 'self'; style-src 'self'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; media-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
"""


def stage_ids():
    """Stages du classement, dans l'ordre du jeu."""
    maps = []
    for f in sorted((ROOT / "data/maps").glob("*.ron")):
        m = re.search(r"\border:\s*(\d+)", f.read_text(encoding="utf-8"))
        if m and int(m.group(1)) > 0:
            maps.append((int(m.group(1)), f.stem))
    return [s for _, s in sorted(maps)]


# difficultes, dans l'ordre de meta.ron (index envoye par le jeu)
DIFFS = re.findall(r"\(id:\s*\"(\w+)\",\s*enemy_hp:", (ROOT / "data/meta.ron").read_text(encoding="utf-8"))


def sync_worker():
    """Classement en ligne : version du jeu (LATEST, MIN_VERSION), stages (STAGES) et multiplicateur de score
    maximal (MAX_MULT : difficulte la plus payante x tous les Sceaux) dans wrangler.jsonc."""
    stages = ",".join(stage_ids())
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
                for s in stage_ids() if s != "boss_rush"}  # 1.5.0 : Boss Rush : un temps, pas de score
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
    """Personnages dans l'ordre des pages du jeu (chars.rs, page_roster) : [id, arme, univers, stats, deblocage, serie], et leur sprite."""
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
        out.append(((GROUPS.index(group) if group in GROUPS else 0, order != 0, not series.get(i), series.get(i, "").lower(), get("name").lower(), i),
                    [i, get("weapon"), GROUPS.index(group) if group in GROUPS else 0, stats, u, series.get(i, "")], skin.group(1) if skin else get("sprite")))
    out.sort(key=lambda e: e[0])
    return [e[1] for e in out], [e[2] for e in out], len(raw) - 1  # le personnage secret n'est jamais annonce


def arsenal():
    """Armes de base (dans l'ordre du jeu), puis fusions [id, arme, objet] ; et ce qui debloque chacune."""
    w = defs("data/weapons.ron")
    base = [i for i, t in w.items() if "evolved: true" not in t]
    fusions = [[f, a, o] for a, o, f in rd.EVOS]
    assert {f[0] for f in fusions} | set(base) == set(w), "fusions du README differentes de celles du jeu"
    locks = {i: m.group(1) for i, t in w.items() if (m := re.search(r'\bunlock: Some\("(\w+)"\)', t))}
    return base, fusions, locks


# ---------------------------------------------------------------- textes d'une langue
def table(cols, rows):
    line = lambda tag, r: "<tr>" + "".join(f"<{tag}>{md(c)}</{tag}>" for c in r) + "</tr>"  # noqa: E731
    return f"<table><thead>{line('th', cols)}</thead><tbody>{''.join(line('td', r) for r in rows)}</tbody></table>"


def strings(code, n):
    """Textes poses tels quels dans la page (attribut data-i)."""
    t, u, d, own, more = rd.T[code], UI[code], lang_dict(code), TEXT[code], ft.MORE[code]
    s = {"tagline": t["tagline"], "what_h": md(t["what_h"]), "what": paras(t["what"]),
         "comm_h": md(t["comm_h"]), "comm": paras(t["comm"].split("\n\n")[0]), "legal_h": md(t["legal_h"]), "legal": paras(t["legal"]),
         "ctrl_h": md(t["ctrl_h"]), "ctrl": table(t["ctrl_cols"], t["ctrl"]), "feat_h": md(more["feat_h"]), "dl_h": md(more["dl_h"]),
         "updates": md(more["updates"]) + "<br>" + md(more["privacy"]), "books_h": u["manual"], "nav_game": u["nav_what"], "log_h": d["ui.changelog"],
         "nav_weapons": d["ui.tab.weapons"], "nav_fusions": d["ui.tab.fusions"], "nav_chars": d["ui.tab.characters"], "nav_scores": d["ui.scores"],
         "n_trophies_t": d["ui.tab.trophies"], "search": d["ui.search"]}
    for k in ("skip", "n_stages_t", "n_bosses_t", "trailer", "weapons_p", "fusions_p", "chars_p", "yours"):
        s[k] = own[k].replace("{n}", str(n))
    for k in ("download", "web", "soon", "discord", "github", "lang"):
        s["ui_" + k] = md(u[k])
    for i, _, by in ft.FEATS:
        s[f"f_{i}_t"], s[f"f_{i}"] = (md(x) for x in by[code])
    for i, _, by in ft.DOWNLOADS:
        s["s_" + i.lower()] = md(by[code])
    return s


def words(code, order, base, fusions, locks):
    """Ce que app.js ecrit lui-meme : noms du jeu, phrases des classements et des fiches."""
    d, own = lang_dict(code), TEXT[code]
    b = {k: d[v] for k, v in dict(
        solo="ui.score_solo", coop="ui.score_coop", won="ui.score_won", loading="ui.loading", failed="ui.online_failed", empty="ui.no_scores_world",
        daily="ui.daily", world="ui.scores_world", medals="ui.medals", medals_none="ui.medals_none", legends="ui.legends", legends_none="ui.legends_none",
        legends_about="ui.legends_about", history="ui.scores_history", seals="ui.daily_seal", weapon="ui.char_weapon", fuse="ui.fusion_with",
        of="ui.fusion_of", ultimate="ui.fusion_ultimate", locked="ui.weapon_locked_hint", none="ui.search_none", every="ui.custom.all",
        Win="ui.unlock_win", Kills="ui.unlock_kills", Bosses="ui.unlock_bosses", Level="ui.unlock_level", Slain="ui.unlock_slain", Shop="ui.unlock_shop",
        Late="ui.unlock_shop_ending", AllOthers="ui.unlock_all_others").items()}
    b.update({k: own[k] for k in ("zones", "ends", "music_on", "music_off", "all", "gear", "none_yet")})
    # 1.5.0 : page d'archives : le nom que la fee lui donne (fairy.news.4)
    b["archive"] = re.search(r"\*([^*]*1\.5\.0[^*]*)\*", d["fairy.news.4"]).group(1)
    foes = {h[4][1] for h in order if h[4] and h[4][0] == "Slain"} | set(locks.values())
    meta = mm.meta()
    return dict(b=b, maps={m: d[f"map.{m}.name"] for m in stage_ids()}, diffs=[d[f"difficulty.{i}.name"] for i in DIFFS],
                w={i: [d[f"weapon.{i}.name"], d[f"weapon.{i}.desc"]] for i in base + [f[0] for f in fusions]},
                i={i: d[f"passive.{i}.name"] for i in defs("data/passives.ron")}, r={r["id"]: d[f"relic.{r['id']}.name"] for r in meta["relics"]},
                s={i: [d[f"seal.{i}.name"], d[f"seal.{i}.desc"]] for i in [x["id"] for x in meta["seals"]] + ["luck"]},
                foes={f: d[f"enemy.{f}"] for f in sorted(foes)}, groups=[d[f"group.{g}"] for g in GROUPS],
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


def item_icons():
    """Icones des armes, objets, reliques et Sceaux, dans l'ordre de leur planche : identifiant -> sprite."""
    icons = {i: re.search(r'\bicon: "(\w+)"', t).group(1) for p in ("weapons", "passives") for i, t in defs(f"data/{p}.ron").items()}
    meta = mm.meta()
    more = {r["id"]: r["icon"] for r in meta["relics"] + meta["seals"]}
    assert not icons.keys() & more.keys(), "meme identifiant pour deux icones"
    return icons | more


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
    return re.sub(r"""(["'(`])((?:img|fonts)/[\w./-]+\.\w+|style\.css|app\.js|scene\.js)(?=["')`])""",
                  lambda m: f"{m.group(1)}{m.group(2)}?v={digest(OUT / m.group(2))}", text)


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


def pictures(sprites):
    """Dessins du site, icones, personnages et police du jeu, captures du README."""
    for d in ("img/f", "img/stage", "fonts"):
        (OUT / d).mkdir(parents=True, exist_ok=True)
    atlas, icons = mm.Atlas(), item_icons()
    site_art.save(OUT / "img")
    sheet = Image.new("RGBA", (16 * len(icons), 16), (0, 0, 0, 0))
    for n, sp in enumerate(icons.values()):
        im = atlas.pick(sp, ("0",))
        sheet.paste(im, (16 * n + (16 - im.width) // 2, (16 - im.height) // 2))
    sheet.save(OUT / "img/items.png", optimize=True)
    hero_sheet(atlas, sprites, "idle_down", 1, 20).save(OUT / "img/heroes.webp", lossless=True, method=6)
    hero_sheet(atlas, sprites, "walk_down", 4, 10).save(OUT / "img/walk.webp", lossless=True, method=6)
    for f in ("title.png", "title_parts.png", "glint.png"):
        shutil.copy(SRC / f, OUT / "img" / f)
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


def heavy(files):
    """Version jouable, livrets, clips des armes, musique (m4a : Safari), anciens classements."""
    shutil.copytree(WEB, OUT / "play", dirs_exist_ok=True)
    for d in ("manual", "clips", "music"):
        (OUT / d).mkdir(exist_ok=True)
    for f in files:
        shutil.copy(f, OUT / ("clips" if f.parent == CLIPS else "manual") / f.name)
    shutil.copy(WEB / f"assets/audio/music/{MUSIC}", OUT / "music/fairy.ogg")
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(OUT / "music/fairy.ogg"), "-c:a", "aac", "-b:a", "128k", str(OUT / "music/fairy.m4a")], check=True)
    shutil.copy(ROOT / "research/archive_1.4.json", OUT / "archive.json")


def page(base, fusions, locks, order, total):
    """Textes des 7 langues, style, code et page."""
    done = {}
    for c, _ in rd.LANGS:
        done[c] = dict(t=strings(c, total), **words(c, order, base, fusions, locks))
        write(f"i18n/{c}.json", json.dumps(done[c], ensure_ascii=False, separators=(",", ":")))
        write(f"i18n/{c}-log.html", changelog(c))
    en = done["en"]
    rules = "".join(f".i-{n}{{--x:{k}}}" for k, n in enumerate(site_art.icons())) + "\n" + "".join(f".it-{n}{{--x:{k}}}" for k, n in enumerate(item_icons())) + "\n"
    write("style.css", stamped((SRC / "style.css").read_text(encoding="utf-8") + rules))
    shutil.copy(SRC / "nojs.css", OUT / "nojs.css")
    write("scene.js", "".join(f.read_text(encoding="utf-8") for f in sorted((SRC / "decor").glob("*.js"))))
    loop = re.search(rf'"{MUSIC}", loop_start: ([\d.]+), loop_end: Some\(([\d.]+)\)', ron("data/audio.ron")).groups()
    data = dict(langs=[c for c, _ in rd.LANGS], base=base, fusions=fusions, locks=locks, maps=stage_ids(), curtain=CURTAIN, order=order, loop=[float(v) for v in loop],
                vt=digest(*sorted((OUT / "i18n").iterdir())), vc=digest(*sorted((OUT / "clips").iterdir())))
    app = (SRC / "app.js").read_text(encoding="utf-8")
    assert app.count("/*DATA*/null") == 1
    write("app.js", stamped(app.replace("/*DATA*/null", json.dumps(data, ensure_ascii=False, separators=(",", ":")))))
    icon = lambda i, c="it": f'<i class="{c} {c if c == "it" else "i"}-{i}"></i>'  # noqa: E731
    name = lambda i: html.escape(en["w"][i][0])  # noqa: E731
    asset = lambda e: f"{rd.REPO}/releases/latest/download/A-Survivor-to-the-Past-{e}"  # noqa: E731
    live = '<video muted loop playsinline preload="none" width="960" height="540" hidden></video>'
    feats = "".join(f'<article class="win feat"><figure><img src="img/f/{shot}.webp" width="800" height="450" alt="" loading="lazy">{live if n == 0 else ""}</figure><div><h3 data-i="f_{i}_t">{en["t"][f"f_{i}_t"]}</h3>'
                    f'<p data-i="f_{i}">{en["t"][f"f_{i}"]}</p></div></article>\n' for n, (i, shot, _) in enumerate(ft.FEATS))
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
    told = lambda what: re.search(rf"(\d+) {what}", " ".join(" ".join(by["en"]) for _, _, by in ft.FEATS)).group(1)  # noqa: E731
    values = dict(en["t"], site=rd.SITE, home="", discord=rd.DISCORD, repo=rd.REPO, trailer=TRAILER, trailer_t=en["t"]["trailer"],
                  desc=html.escape(re.sub(r"<[^>]+>", "", en["t"]["tagline"])), lang_options="".join(f'<option value="{c}">{n}</option>' for c, n in rd.LANGS),
                  n_weapons=len(base), n_fusions=len(fusions), n_chars=total, n_stages=len(stage_ids()),
                  n_bosses=told("bosses"), n_trophies=told("trophies"), feats=feats, systems=systems,
                  books="".join(f'<a class="book" href="manual/{f}" lang="{c}">{icon("book", "ic")}<span>{n}</span></a>' for (f, n), (c, _) in zip(MANUALS, rd.LANGS)),
                  weapon_list="".join(f'<li><a href="#weapons/{w}" data-w="{w}">{icon(w)}<span>{name(w)}</span></a></li>' for w in base),
                  fusion_slots="".join(f'<li><a href="#fusions/{f}" data-w="{f}">{icon(f)}<span>{name(f)}</span></a></li>' for f, _, _ in fusions),
                  fusion_list="".join(f'<li><a href="#fusions/{f}" data-w="{f}">{icon(a)}<b>+</b>{icon(o)}<b>=</b>{icon(f)}<span>{name(f)}</span></a></li>' for f, a, o in fusions))
    write("index.html", stamped(fill((SRC / "index.html").read_text(encoding="utf-8"), values)))
    write("hall.html", moved("./#scores/hall"))
    write("archive.html", moved("./#scores/archive"))
    write("_headers", HEADERS)
    write("robots.txt", "User-agent: *\nAllow: /\n")


def main():
    sync_worker()
    base, fusions, locks = arsenal()
    order, sprites, total = heroes()
    files = [ROOT / "dist/manual" / m for m, _ in MANUALS] + [CLIPS / f"{w}{e}" for w in base + [f[0] for f in fusions] for e in (".mp4", "-zones.mp4", ".webp")] + [CLIPS / "horde.mp4"]
    for f in [WEB / "game_bg.wasm", *files]:
        if not f.is_file():
            sys.exit(f"absent : {f} (research/tools/make_web.py, make_manual.py ou make_clips.py)")
    # ecrit par-dessus, sans rien effacer : ce qui ne sert plus est seulement signale
    since, game = time.time() - 2, {OUT / "play" / f.relative_to(WEB) for f in WEB.rglob("*")}
    pictures(sprites)
    heavy(files)
    page(base, fusions, locks, order, total)
    for f in OUT.rglob("*"):
        if f.is_file() and f not in game and f.stat().st_mtime < since:
            print(f"en trop, a retirer a la main : {f}")
    print(f"ok : {OUT}, {len(order)} personnages")


if __name__ == "__main__":
    main()
