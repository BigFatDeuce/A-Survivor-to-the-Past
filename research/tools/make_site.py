"""Site de presentation (Cloudflare Pages) : site/ genere a partir des textes du README.

Page statique, 7 langues (anglais dans le HTML, les autres via i18n.js), aucun traceur, aucune
ressource externe. Usage : python research/tools/make_site.py
"""
import html
import json
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import make_readme as rd  # noqa: E402

ROOT = rd.ROOT
OUT = ROOT / "site"

UI = {
    "en": dict(date="Date", download="Download", web="Play in your browser", soon=f"Free, for Windows, Linux, macOS, handhelds (PortMaster, experimental), Android and the browser",
               discord="Join the Discord", github="Source code", lang="Language", nav_what="The game", manual="Instruction booklet (PDF)",
               nav_scores="Leaderboard", scores_h="World leaderboard"),
    "fr": dict(date="Date", download="Télécharger", web="Jouer dans le navigateur", soon=f"Gratuit, pour Windows, Linux, macOS, consoles portables (PortMaster, expérimental), Android et le navigateur",
               discord="Rejoindre le Discord", github="Code source", lang="Langue", nav_what="Le jeu", manual="Livret d'instructions (PDF)",
               nav_scores="Classement", scores_h="Classement mondial"),
    "de": dict(date="Datum", download="Herunterladen", web="Im Browser spielen", soon=f"Kostenlos, für Windows, Linux, macOS, Handhelds (PortMaster, experimentell), Android und den Browser",
               discord="Zum Discord", github="Quellcode", lang="Sprache", nav_what="Das Spiel", manual="Spielanleitung (PDF)",
               nav_scores="Rangliste", scores_h="Weltrangliste"),
    "es": dict(date="Fecha", download="Descargar", web="Jugar en el navegador", soon=f"Gratis, para Windows, Linux, macOS, portátiles (PortMaster, experimental), Android y el navegador",
               discord="Únete al Discord", github="Código fuente", lang="Idioma", nav_what="El juego", manual="Manual de instrucciones (PDF)",
               nav_scores="Clasificación", scores_h="Clasificación mundial"),
    "it": dict(date="Data", download="Scarica", web="Gioca nel browser", soon=f"Gratis, per Windows, Linux, macOS, console portatili (PortMaster, sperimentale), Android e il browser",
               discord="Entra nel Discord", github="Codice sorgente", lang="Lingua", nav_what="Il gioco", manual="Libretto di istruzioni (PDF)",
               nav_scores="Classifica", scores_h="Classifica mondiale"),
    "pt": dict(date="Data", download="Baixar", web="Jogar no navegador", soon=f"Grátis, para Windows, Linux, macOS, portáteis (PortMaster, experimental), Android e o navegador",
               discord="Entrar no Discord", github="Código-fonte", lang="Idioma", nav_what="O jogo", manual="Manual de instruções (PDF)",
               nav_scores="Classificação", scores_h="Classificação mundial"),
    "ja": dict(date="ひづけ", download="ダウンロード", web="ブラウザでプレイ", soon=f"無料：Windows・Linux・macOS・携帯機（PortMaster、試験版）・Android・ブラウザ",
               discord="Discord に参加", github="ソースコード", lang="言語", nav_what="ゲーム", manual="取扱説明書（PDF）",
               nav_scores="ランキング", scores_h="せかいランキング"),
}

# 1.3.3 : bande-annonce (YouTube, sans cookies)
TRAILER = "BZv89aNEAwU"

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


# Classement : textes repris du jeu (data/lang), sans les marques de couleur du texte riche.
BOARD_KEYS = dict(stage="ui.stage", mode="ui.score_mode", solo="ui.score_solo",
                  coop="ui.score_coop", score="ui.score", player="ui.scores_players", char="ui.unlock_kind_char",
                  time="ui.time_win", won="ui.score_won", kills="ui.enemies_defeated", diff="ui.difficulty", loading="ui.loading",
                  failed="ui.online_failed", empty="ui.no_scores_world", legend="ui.scores_legend", daily="ui.daily",
                  medals="ui.medals", medals_detail="ui.medals_detail", medals_none="ui.medals_none",
                  legends="ui.legends", legends_detail="ui.legends_detail", legends_none="ui.legends_none",
                  legends_about="ui.legends_about", history="ui.scores_history")


def lang_dict(code):
    d = dict(rd.PAT.findall((ROOT / f"data/lang/{code}.ron").read_text(encoding="utf-8")))
    return {k: re.sub(r"[\x00-\x1f]", "", v) for k, v in d.items()}


def board_strings(code, en):
    """Textes, stages, difficultes et personnages du classement ; personnages : seulement les noms qui
    different de l'anglais (le site complete avec ceux de l'anglais)."""
    d = lang_dict(code)
    s = {k: d[v] for k, v in BOARD_KEYS.items()}
    s["maps"] = {m: d.get(f"map.{m}.name", m) for m in stage_ids()}
    s["diffs"] = [d.get(f"difficulty.{i}.name", i) for i in DIFFS]
    chars = {k[5:-5]: v for k, v in d.items() if k.startswith("char.") and k.endswith(".name")}
    s["chars"] = chars if en is None else {k: v for k, v in chars.items() if en.get(k) != v}
    # 1.5.0 : page d'archives : le nom que la fee lui donne (fairy.news.4)
    s["archive"] = re.search(r"\*([^*]*1\.5\.0[^*]*)\*", d["fairy.news.4"]).group(1)
    return s


def strings(code):
    t, u = rd.T[code], UI[code]
    s = {
        "tagline": t["tagline"],
        "what_h": md(t["what_h"]), "what": paras(t["what"]),
        "comm_h": md(t["comm_h"]), "comm": paras(t["comm"].split("\n\n")[0]),
        "legal_h": md(t["legal_h"]), "legal": paras(t["legal"]),
    }
    for k, v in u.items():
        s["ui_" + k] = md(v)
    s["log_h"], s["log"] = changelog(code)
    return s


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
            items.append(f'<li class="{kind}"><span class="tag">{html.escape(d["ui.changelog." + kind])}</span> '
                         f'{html.escape(line[2:])}</li>')
        out.append(f'<h3>{v}{f" « {name} »" if name else ""}</h3><ul class="log">{"".join(items)}</ul>'.replace(
            "« ", '"' if code != "fr" else "« ").replace(" »", '"' if code != "fr" else " »"))
    return html.escape(d["ui.changelog"]), "".join(out)


HALL_TOP = '  <h2 id="md-h"></h2>\n  <p id="md-msg" class="soon"></p>\n  <div class="scroll"><table id="md" class="board" data-all><thead><tr><th>#</th><th id="md-h-player"></th><th></th></tr></thead><tbody></tbody></table></div>\n  <h2 id="lg-h"></h2>\n  <p id="lg-msg" class="soon"></p>\n  <div class="scroll"><table id="lg" class="board" data-all><thead><tr><th>#</th><th id="lg-h-player"></th><th></th></tr></thead><tbody></tbody></table></div>\n'


PAGE = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>A Survivor to the Past</title>
<meta name="description" content="{desc}">
<meta name="theme-color" content="#14143a">
<meta name="referrer" content="no-referrer">
<meta property="og:type" content="website">
<meta property="og:title" content="A Survivor to the Past">
<meta property="og:description" content="{desc}">
<meta property="og:url" content="{site}">
<meta property="og:image" content="{site}img/horde.png">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="favicon.ico" sizes="16x16 32x32 48x48">
<link rel="icon" type="image/png" href="img/icon_192.png" sizes="192x192">
<link rel="apple-touch-icon" href="img/icon_full_180.png">
<link rel="stylesheet" href="style.css">
</head>
<body>
<header class="top">
  <a class="brand" href="#"><img src="img/icon_64.png" width="32" height="32" alt=""><span>A Survivor to the Past</span></a>
  <nav>
    <a href="#game" data-i="ui_nav_what">{ui_nav_what}</a>
    <a href="#log" data-i="log_h">{log_h}</a>
    <a href="#scores" data-i="ui_nav_scores">{ui_nav_scores}</a>
    <a href="#comm" data-i="comm_h">{comm_h}</a>
  </nav>
  <label class="lang"><span class="sr" data-i="ui_lang">{ui_lang}</span>
    <select id="lang">{lang_options}</select>
  </label>
</header>

<main>
<section class="hero">
  <img class="shot pix" src="img/title.png" width="1280" height="720" alt="A Survivor to the Past">
  <p class="tagline" data-i="tagline">{tagline}</p>
  <div class="cta">
    <a class="btn gold" href="{releases}/latest" rel="noopener" data-i="ui_download">{ui_download}</a>
    <a class="btn web" href="play/" data-i="ui_web">{ui_web}</a>
    <a class="btn discord" href="{discord}" rel="noopener" data-i="ui_discord">{ui_discord}</a>
    <a class="btn" href="{repo}" rel="noopener" data-i="ui_github">{ui_github}</a>
  </div>
  <p class="soon" data-i="ui_soon">{ui_soon}</p>
  <p class="soon"><span data-i="ui_manual">{ui_manual}</span> : {manual_links}</p>
</section>

<section id="game" class="panel">
  <h2 data-i="what_h">{what_h}</h2>
  <div data-i="what">{what}</div>
  <div class="video"><iframe src="https://www.youtube-nocookie.com/embed/{trailer}" title="A Survivor to the Past - Trailer"
    allow="encrypted-media; picture-in-picture; fullscreen" referrerpolicy="strict-origin-when-cross-origin" allowfullscreen loading="lazy"></iframe></div>
</section>

<section id="log" class="panel">
  <h2 data-i="log_h">{log_h}</h2>
  <div class="scroll log-box" data-i="log">{log}</div>
</section>

<section id="scores" class="panel">
  <h2 id="dl-h"></h2>
  <p id="dl-msg" class="soon"></p>
  <div class="scroll"><table id="dl" class="board"><thead><tr><th>#</th><th id="dl-h-player"></th><th id="dl-h-char"></th>
    <th id="dl-h-score" class="num"></th><th id="dl-h-time" class="num"></th><th id="dl-h-kills" class="num"></th></tr></thead><tbody></tbody></table></div>
  <h2 id="hs-h"></h2>
  <p id="hs-msg" class="soon"></p>
  <div class="scroll hist-box"><table id="hs" class="board"><thead><tr><th id="hs-h-date"></th><th id="hs-h-stage"></th><th id="hs-h-char"></th>
    <th class="p1">1</th><th class="p2">2</th><th class="p3">3</th></tr></thead><tbody></tbody></table></div>
  <h2 id="md-h"></h2>
  <p id="md-msg" class="soon"></p>
  <div class="scroll"><table id="md" class="board"><thead><tr><th>#</th><th id="md-h-player"></th><th></th></tr></thead><tbody></tbody></table></div>
  <p class="cta"><a class="btn" href="hall.html#md-h">Top 500</a></p>
  <h2 id="lg-h"></h2>
  <p id="lg-msg" class="soon"></p>
  <div class="scroll"><table id="lg" class="board"><thead><tr><th>#</th><th id="lg-h-player"></th><th></th></tr></thead><tbody></tbody></table></div>
  <p class="cta"><a class="btn" href="hall.html#lg-h">Top 500</a></p>
  <h2 id="world" data-i="ui_scores_h">{ui_scores_h}</h2>
  <div class="lb-bar">
    <label><span id="lb-l-stage"></span><select id="lb-map"></select></label>
    <label><span id="lb-l-mode"></span><select id="lb-mode"></select></label>
  </div>
  <p id="lb-msg" class="soon"></p>
  <div class="scroll"><table id="lb" class="board"><thead><tr><th>#</th><th id="lb-h-player"></th><th id="lb-h-char"></th>
    <th id="lb-h-score" class="num"></th><th id="lb-h-time" class="num"></th><th id="lb-h-kills" class="num"></th>
    <th id="lb-h-diff"></th></tr></thead><tbody></tbody></table></div>
  <p id="lb-legend" class="soon"></p>
  <p class="cta"><a class="btn" href="hall.html#world">Top 500</a></p>
  <p class="cta"><a id="archive-link" href="archive.html"></a></p>
</section>

<section id="comm" class="panel">
  <h2 data-i="comm_h">{comm_h}</h2>
  <div data-i="comm">{comm}</div>
  <p class="cta"><a class="btn discord" href="{discord}" rel="noopener" data-i="ui_discord">{ui_discord}</a></p>
</section>
</main>

<footer class="legal">
  <h2 data-i="legal_h">{legal_h}</h2>
  <div data-i="legal">{legal}</div>
  <p class="small">A Survivor to the Past · <a href="{repo}" rel="noopener">GitHub</a> · <a href="{discord}" rel="noopener">Discord</a></p>
</footer>
<script src="i18n.js"></script>
<script src="app.js"></script>
</body>
</html>
"""

CSS = """:root {
  --bg: #0e0e2a; --bg2: #16164a; --panel: #1c1c58; --ink: #eef0ff; --dim: #aab0e0;
  --gold: #f8d040; --gold2: #b08010; --frame: #d8c070; --line: #2c2c7a; --discord: #5865f2;
  color-scheme: dark;
}
* { box-sizing: border-box; }
html { scroll-behavior: smooth; }
body {
  margin: 0; background: var(--bg); color: var(--ink);
  font: 16px/1.6 system-ui, -apple-system, "Segoe UI", Roboto, "Noto Sans", "Hiragino Sans", "Yu Gothic", sans-serif;
  background-image: radial-gradient(ellipse at top, #22226a 0%, var(--bg) 60%);
  background-attachment: fixed;
}
a { color: var(--gold); }
a:hover { color: #fff3b0; }
.sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); }
.top {
  position: sticky; top: 0; z-index: 10; display: flex; align-items: center; gap: 16px;
  padding: 8px 16px; background: rgba(14, 14, 42, .92); border-bottom: 2px solid var(--line);
  backdrop-filter: blur(6px);
}
.brand { display: flex; align-items: center; gap: 10px; color: var(--ink); text-decoration: none; font-weight: 700; white-space: nowrap; }
.brand img, .pix { image-rendering: pixelated; }
.top nav { display: flex; gap: 14px; flex: 1; justify-content: center; flex-wrap: wrap; }
.top nav a { color: var(--dim); text-decoration: none; font-size: 15px; }
.top nav a:hover { color: var(--gold); }
.lang select {
  background: var(--panel); color: var(--ink); border: 2px solid var(--frame); border-radius: 4px;
  padding: 4px 8px; font: inherit; font-size: 14px;
}
main { max-width: 1040px; margin: 0 auto; padding: 24px 16px 8px; }
section { scroll-margin-top: 72px; }
.hero { text-align: center; }
.shot { display: block; width: 100%; height: auto; border: 3px solid var(--frame); border-radius: 6px;
  box-shadow: 0 0 0 3px #000, 0 12px 40px rgba(0, 0, 0, .5); background: #000; }
.tagline { font-size: 20px; margin: 22px auto 8px; max-width: 760px; }
.tagline b { color: var(--gold); }
.cta { display: flex; gap: 12px; justify-content: center; flex-wrap: wrap; margin: 18px 0 6px; }
.btn {
  display: inline-block; padding: 10px 20px; border-radius: 6px; text-decoration: none; font-weight: 700;
  color: var(--ink); background: var(--panel); border: 2px solid var(--frame); box-shadow: 0 3px 0 #000;
}
.btn:hover { transform: translateY(-1px); color: #fff; }
.btn.gold { background: linear-gradient(#f8d850, #d8a020); color: #2a1a00; border-color: #fff0a0; }
.btn.discord { background: var(--discord); border-color: #aab4ff; }
.btn.web { background: linear-gradient(#58c070, #2a8040); border-color: #b0f0b8; }
#dl-h { margin-top: 0; }
h3 { color: var(--gold); margin: 18px 0 6px; font-size: 18px; }
.log-box { max-height: 560px; overflow-y: auto; }
/* 1.3.3 : bande-annonce (YouTube sans cookies) et historique des podiums du defi du jour */
.video { position: relative; aspect-ratio: 16 / 9; margin: 22px 0 6px; border: 3px solid var(--frame); border-radius: 6px; overflow: hidden; background: #000; }
.video iframe { position: absolute; inset: 0; width: 100%; height: 100%; border: 0; }
.hist-box { max-height: 520px; overflow-y: auto; }
.board th.p1 { color: var(--gold); } .board th.p2 { color: #c8d6e6; } .board th.p3 { color: #de9660; }
.board td.pod small { display: block; color: var(--dim); }
#hs td:first-child, .board td.pod { white-space: nowrap; }
ul.log { list-style: none; padding-left: 0; margin: 0; }
ul.log li { margin: 4px 0; }
ul.log .tag { display: inline-block; min-width: 92px; font-weight: bold; }
ul.log .new .tag { color: #78f082; } ul.log .changed .tag { color: #f0d060; }
ul.log .removed .tag { color: #f08070; } ul.log .fixed .tag { color: #80c0f0; }
.soon { color: var(--dim); font-size: 14px; margin: 6px 0 0; }
.panel {
  margin: 36px 0; padding: 24px 28px; background: linear-gradient(var(--bg2), var(--panel));
  border: 3px solid var(--frame); border-radius: 8px; box-shadow: 0 0 0 3px #000, inset 0 0 0 2px #000;
}
h2 { color: var(--gold); margin: 26px 0 10px; font-size: 24px; text-shadow: 2px 2px 0 #000; }
.panel > h2:first-child { margin-top: 0; }
figure { margin: 22px 0 6px; }
figcaption { text-align: center; color: var(--dim); font-size: 14px; margin-top: 8px; }
.feats li, .panel ul li { margin: 6px 0; }
.feats strong, .panel strong { color: #fff3b0; }
.grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 18px; }
.grid figure { margin: 0; }
.scroll { overflow-x: auto; }
table { width: 100%; border-collapse: collapse; margin: 6px 0 4px; font-size: 15px; }
th, td { text-align: left; padding: 7px 10px; border-bottom: 1px solid var(--line); }
th { color: var(--gold); font-weight: 700; }
code { background: #000; padding: 1px 6px; border-radius: 4px; font-size: 14px; }
.lb-bar { display: flex; flex-wrap: wrap; gap: 10px 18px; margin: 6px 0 10px; }
.lb-bar label { display: flex; align-items: center; gap: 8px; color: var(--dim); font-size: 15px; }
.lb-bar select { background: var(--panel); color: var(--ink); border: 2px solid var(--frame); border-radius: 4px;
  padding: 4px 8px; font: inherit; font-size: 14px; max-width: 100%; }
.board td.num, .board th.num { text-align: right; white-space: nowrap; }
.board td { font-size: 14px; }
.board tr.won td:nth-child(4) { color: #80e890; }
.board td.run-won { color: #58a562; }
.board tr.lost td:nth-child(4) { color: #ff8a80; }
.board .t1 { color: #80e890; } .board .t2 { color: var(--gold); } .board .t3 { color: #ff9ad8; }
/* prestige : petite Triforce a droite du pseudo */
.board .tri { display: inline-block; margin-left: 9px; vertical-align: -2px; line-height: 0; filter: drop-shadow(0 0 1px #000); }
.board .tri.full { animation: trishine 4s ease-in-out infinite; }
@keyframes trishine { 0%, 80%, 100% { filter: drop-shadow(0 0 1px #000); } 90% { filter: brightness(1.5) drop-shadow(0 0 5px #ffe680); } }
/* cadres dores (offrandes 4 a 8) */
.board .frame { display: inline-block; padding: 0 5px; border: 2px solid #f5c23a; box-shadow: 0 0 0 1px #7a4c06, inset 0 0 0 1px #7a4c06; }
.board .f2, .board .f3, .board .f4, .board .f5 { border-width: 0 6px 0 6px; border-style: double; border-top: 2px solid #f5c23a; border-bottom: 2px solid #f5c23a; }
.board .f3, .board .f4, .board .f5 { box-shadow: 0 0 0 1px #7a4c06, inset 0 0 0 1px #7a4c06, 0 0 6px #f5c23a; }
.board .f4, .board .f5 { animation: lbshine 2s ease-in-out infinite; }
@keyframes lbshine { 50% { box-shadow: 0 0 0 1px #7a4c06, inset 0 0 0 1px #7a4c06, 0 0 12px #fff2b0; } }
#lb .f5::before { content: "\\25B2  "; color: #f5c23a; }
.legal { max-width: 1040px; margin: 10px auto 0; padding: 18px 16px 40px; color: var(--dim); font-size: 14px; border-top: 2px solid var(--line); }
.legal h2 { font-size: 18px; }
.legal strong { color: var(--ink); }
.small { font-size: 13px; margin-top: 18px; }
@media (max-width: 700px) {
  .top { flex-wrap: wrap; gap: 8px; }
  .top { justify-content: space-between; }
  .top nav { order: 3; flex: 1 1 100%; justify-content: flex-start; gap: 12px; }
  .grid { grid-template-columns: 1fr; }
  .panel { padding: 18px 16px; }
  .tagline { font-size: 18px; }
}
"""

APP = """(function () {
  var L = window.I18N || {};
  var sel = document.getElementById('lang');
  function pick() {
    try { var s = localStorage.getItem('lang'); if (s && L[s]) return s; } catch (e) {}
    var want = (navigator.languages || [navigator.language || 'en']);
    for (var i = 0; i < want.length; i++) {
      var c = String(want[i]).slice(0, 2).toLowerCase();
      if (L[c]) return c;
    }
    return 'en';
  }
  function apply(code) {
    var d = L[code]; if (!d) return;
    document.documentElement.lang = code;
    var els = document.querySelectorAll('[data-i]');
    for (var i = 0; i < els.length; i++) {
      var k = els[i].getAttribute('data-i');
      if (d[k] !== undefined) els[i].innerHTML = d[k];
    }
    var caps = document.querySelectorAll('img[data-alt]');
    for (var j = 0; j < caps.length; j++) {
      var a = d[caps[j].getAttribute('data-alt')];
      if (a !== undefined) caps[j].alt = a.replace(/<[^>]*>/g, '');
    }
    sel.value = code;
  }
  sel.addEventListener('change', function () {
    try { localStorage.setItem('lang', sel.value); } catch (e) {}
    apply(sel.value);
    board.lang();
    hall.lang();
    history.lang();
    archiveTitle();
  });

  // Classement mondial (/api/scores du worker), charge quand la section devient visible
  // pseudo avec la couleur de son titre ; titres 4 a 8 : cadre dore autour du pseudo (offrandes du jeu 1.1.5)
  function nameCell(tr, e) {
    var who = tr.insertCell(), title = e.title & 15, p = Math.min(e.title >> 4, 3), f = document.createElement('span');
    f.textContent = e.name;
    f.className = title > 3 ? 'frame f' + Math.min(title - 3, 5) : title ? 't' + title : '';
    who.appendChild(f);
    // 1.5.0 : prestige (16 par triangle) : Triforce, en bas a gauche, en bas a droite, puis en haut
    if (p > 0) {
      var tri = function (x, y, on) { return '<path d="M' + x + ' ' + y + 'l4 7h-8z" fill="' + (on ? '#ffd23c' : '#5c5868') + '"/>'; };
      f = document.createElement('span');
      f.className = 'tri' + (p > 2 ? ' full' : '');
      f.innerHTML = '<svg width="17" height="15" viewBox="0 0 17 15" role="img" aria-label="Prestige ' + p + '">' + tri(8.5, 0, p > 2) + tri(4, 8, true) + tri(13, 8, p > 1) + '</svg>';
      who.appendChild(f);
    }
  }

  // 1.5.0 : archive.html (data-archive) : classements d'avant la 1.5.0, figes dans archive.json (make_archive.py)
  var old = document.getElementById('archive'), oldData = null;
  function archiveTitle() {
    var h = old || document.getElementById('archive-link');
    if (h) h.textContent = (L[sel.value] || L.en).board.archive;
  }

  // 1.2.3 : palmares du defi du jour (/api/daily/medals) ; 1.3.0 : Legendes d'Hyrule (/api/legends, medailles
  // des classements des stages) ; top 10 ici, top 500 sur hall.html (data-all)
  function hallTable(id, url, field, title, about, none, detail) {
    var tb = document.getElementById(id);
    if (!tb) return { lang: function () {} };
    var all = tb.hasAttribute('data-all'), data = null, st = 'idle';
    if (old) url = 'archive.json';
    function render() {
      var t = (L[sel.value] || L.en).board, b = tb.tBodies[0];
      document.getElementById(id + '-h').textContent = title(t) + (all && !old ? ' — Top 500' : '');
      document.getElementById(id + '-h-player').textContent = t.player;
      document.getElementById(id + '-msg').textContent = st === 'loading' ? t.loading : st === 'failed' ? t.failed
        : data && !data[field].length ? t[none] : about ? t[about] : '';
      b.textContent = '';
      if (data) data[field].slice(0, all ? 500 : 10).forEach(function (e) {
        var tr = b.insertRow();
        tr.insertCell().textContent = e.rank;
        nameCell(tr, e);
        tr.insertCell().textContent = t[detail].replace('{g}', e.gold).replace('{s}', e.silver)
          .replace('{b}', e.bronze).replace('{n}', e.played);
      });
    }
    function load() {
      st = 'loading'; render();
      fetch(url).then(function (r) { if (!r.ok) throw r; return r.json(); })
        .then(function (d) { data = d; st = 'done'; render(); })
        .catch(function () { st = 'failed'; render(); });
    }
    render();
    if (all || !('IntersectionObserver' in window)) load();
    else new IntersectionObserver(function (es, o) { if (es[0].isIntersecting) { o.disconnect(); load(); } }).observe(tb);
    return { lang: render };
  }
  var halls = [
    hallTable('md', '/api/daily/medals', 'medals', function (t) { return t.medals + ' (' + t.daily + ')'; }, '', 'medals_none', 'medals_detail'),
    hallTable('lg', '/api/legends', 'legends', function (t) { return t.legends; }, 'legends_about', 'legends_none', 'legends_detail')
  ];
  var hall = { lang: function () { halls.forEach(function (h) { h.lang(); }); } };

  // 1.3.3 : podiums de tous les defis du jour termines (/api/daily/history?days=all), du plus recent au plus ancien
  var history = (function () {
    var tb = document.getElementById('hs');
    if (!tb) return { lang: function () {} };
    var data = null, st = 'idle';
    function render() {
      var code = sel.value, d = L[code] || L.en, t = d.board, b = tb.tBodies[0];
      var name = function (c) { return t.chars[c] || L.en.board.chars[c] || c; };
      document.getElementById('hs-h').textContent = t.history + ' (' + t.daily + ')';
      document.getElementById('hs-h-date').textContent = d.ui_date;
      document.getElementById('hs-h-stage').textContent = t.stage;
      document.getElementById('hs-h-char').textContent = t.char;
      document.getElementById('hs-msg').textContent = st === 'loading' ? t.loading : st === 'failed' ? t.failed : '';
      b.textContent = '';
      if (data) data.days.forEach(function (day) {
        var tr = b.insertRow();
        tr.insertCell().textContent = new Date(day.day * 86400000).toLocaleDateString(code, { timeZone: 'UTC', year: 'numeric', month: 'short', day: 'numeric' });
        tr.insertCell().textContent = t.maps[day.map] || day.map;
        tr.insertCell().textContent = name(day.character);
        for (var k = 0; k < 3; k++) {
          var e = day.scores[k];
          if (!e) { tr.insertCell(); continue; }
          nameCell(tr, e);
          var td = tr.cells[tr.cells.length - 1], sc = document.createElement('small');
          td.className = (td.className ? td.className + ' ' : '') + 'pod';
          sc.textContent = e.score.toLocaleString(code);
          td.appendChild(sc);
        }
      });
    }
    function load() {
      st = 'loading'; render();
      fetch('/api/daily/history?days=all').then(function (r) { if (!r.ok) throw r; return r.json(); })
        .then(function (d) { data = d; st = 'done'; render(); })
        .catch(function () { st = 'failed'; render(); });
    }
    render();
    if (!('IntersectionObserver' in window)) load();
    else new IntersectionObserver(function (es, o) { if (es[0].isIntersecting) { o.disconnect(); load(); } }).observe(tb);
    return { lang: render };
  })();

  var board = (function () {
    var lb = document.getElementById('lb');
    if (!lb) return { lang: function () {} };
    function $(id) { return document.getElementById(id); }
    var map = $('lb-map'), mode = $('lb-mode'), msg = $('lb-msg'), body = lb.tBodies[0];
    // top 10 ici, top 500 sur hall.html (data-all, sans le defi du jour)
    var data = null, status = 'idle', all = lb.hasAttribute('data-all');
    // 1.2.3 : top 10 du defi du jour en cours (/api/daily), difficulte toujours Heros
    var dl = $('dl'), dbody = dl && dl.tBodies[0], daily = null, dstatus = 'idle';
    function T() { return (L[sel.value] || L.en).board; }
    function chars(id) {
      return String(id).split(',').map(function (c) { return T().chars[c] || L.en.board.chars[c] || c; }).join(' + ');
    }
    // 1.5.0 : Boss Rush : pas de score, un temps (une heure moins les points, en centiemes)
    function rushTime(s) { var c = 360000 - s; return Math.floor(c / 6000) + ':' + ('0' + Math.floor(c / 100) % 60).slice(-2) + '.' + ('0' + c % 100).slice(-2); }
    function time(t) { t = Math.floor(t); return Math.floor(t / 60) + ':' + ('0' + t % 60).slice(-2); }
    function cell(tr, text, cls) { var td = tr.insertCell(); td.textContent = text; if (cls) td.className = cls; return td; }
    function options(s, items, keep) {
      var v = s.value; s.textContent = '';
      items.forEach(function (it) { var o = document.createElement('option'); o.value = it[0]; o.textContent = it[1]; s.appendChild(o); });
      if (keep && v) s.value = v;
      if (s.selectedIndex < 0) s.selectedIndex = 0;
    }
    function render() {
      var t = T();
      $('lb-l-stage').textContent = t.stage; $('lb-l-mode').textContent = t.mode;
      ['player', 'char', 'score', 'time', 'kills', 'diff'].forEach(function (k) { $('lb-h-' + k).textContent = t[k]; });
      if (map.value === 'boss_rush') $('lb-h-score').textContent = t.time;
      $('lb-legend').textContent = t.legend;
      options(map, Object.keys(t.maps).filter(function (k) { return !old || !oldData || oldData.boards[k + '|1']; }).map(function (k) { return [k, t.maps[k]]; }), true);
      var modes = [['1', t.solo]];
      for (var n = 2; n <= 4; n++) modes.push([String(n), t.coop.replace('{n}', n)]);
      options(mode, modes, true);
      body.textContent = '';
      msg.textContent = status === 'loading' ? t.loading : status === 'failed' ? t.failed : '';
      if (all) $('world').textContent = (L[sel.value] || L.en).ui_scores_h + (old ? '' : ' — Top 500');
      var sep = sel.value === 'fr' ? ' : ' : ': ';
      if (dbody) {
      $('dl-h').textContent = t.daily;
      ['player', 'char', 'score', 'time', 'kills'].forEach(function (k) { $('dl-h-' + k).textContent = t[k]; });
      dbody.textContent = '';
      $('dl-msg').textContent = dstatus === 'loading' ? t.loading : dstatus === 'failed' ? t.failed
        : daily ? t.stage + sep + (t.maps[daily.map] || daily.map) + ' · ' + t.char + sep + chars(daily.character)
          + (daily.scores.length ? '' : ' — ' + t.empty) : '';
      if (daily) daily.scores.slice(0, 10).forEach(function (e) { row(dbody, e, false); });
      }
      if (!data) return;
      if (!data.scores.length) msg.textContent = t.empty;
      data.scores.slice(0, all ? 500 : 10).forEach(function (e) { row(body, e, true); });
    }
    function row(tb, e, diff) {
      var t = T();
      {
        var tr = tb.insertRow();
        tr.className = e.won ? 'won' : 'lost';
        cell(tr, e.rank);
        nameCell(tr, e);
        cell(tr, chars(e.character));
        cell(tr, diff && map.value === 'boss_rush' ? rushTime(e.score) : e.score.toLocaleString(sel.value), 'num');
        cell(tr, e.won ? t.won : time(e.time), e.won ? 'num run-won' : 'num');
        cell(tr, e.kills.toLocaleString(sel.value), 'num');
        if (diff) cell(tr, t.diffs[e.difficulty] || '');
      }
    }
    function load() {
      status = 'loading'; data = null; render();
      if (old) {
        (oldData ? Promise.resolve(oldData) : fetch('archive.json').then(function (r) { if (!r.ok) throw r; return r.json(); }))
          .then(function (d) { oldData = d; data = { scores: d.boards[map.value + '|' + mode.value] || [] }; status = 'done'; render(); })
          .catch(function () { status = 'failed'; render(); });
        return;
      }
      var q = 'map=' + encodeURIComponent(map.value) + '&players=' + mode.value;
      fetch('/api/scores?' + q + (all ? '&top=500' : '')).then(function (r) { if (!r.ok) throw r; return r.json(); })
        .then(function (d) { data = d; status = 'done'; render(); })
        .catch(function () { status = 'failed'; render(); });
    }
    map.addEventListener('change', load);
    mode.addEventListener('change', load);
    render();
    var started = false;
    function start() {
      if (started) return;
      started = true; load();
      if (!dbody) return;
      dstatus = 'loading';
      fetch('/api/daily').then(function (r) { if (!r.ok) throw r; return r.json(); })
        .then(function (d) { daily = d; dstatus = 'done'; render(); })
        .catch(function () { dstatus = 'failed'; render(); });
    }
    if (!all && 'IntersectionObserver' in window) {
      new IntersectionObserver(function (es, o) { if (es[0].isIntersecting) { o.disconnect(); start(); } }).observe(dl || lb);
    } else start();
    return { lang: render };
  })();
  apply(pick());
  board.lang();
  hall.lang();
  history.lang();
  archiveTitle();
})();
"""

HEADERS = """/*
  Content-Security-Policy: default-src 'none'; img-src 'self'; style-src 'self'; script-src 'self'; connect-src 'self'; frame-src https://www.youtube-nocookie.com; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
  X-Content-Type-Options: nosniff
  X-Frame-Options: DENY
  Referrer-Policy: no-referrer
  Permissions-Policy: camera=(), microphone=(), geolocation=()
  Cross-Origin-Opener-Policy: same-origin
  Strict-Transport-Security: max-age=31536000

/img/*
  Cache-Control: public, max-age=604800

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


def main():
    sync_worker()
    if OUT.exists():
        shutil.rmtree(OUT)
    (OUT / "img").mkdir(parents=True)
    # bandeau (title) et apercu des liens partages (horde, og:image)
    for f in ("title", "horde"):
        shutil.copy(ROOT / f"media/{f}.png", OUT / f"img/{f}.png")
    for s in (64, 192):
        shutil.copy(ROOT / f"assets/icons/icon_{s}.png", OUT / f"img/icon_{s}.png")
    shutil.copy(ROOT / "assets/icons/icon_full_180.png", OUT / "img/icon_full_180.png")
    shutil.copy(ROOT / "assets/icons/favicon.ico", OUT / "favicon.ico")
    all_s = {c: strings(c) for c, _ in rd.LANGS}
    en_chars = board_strings("en", None)["chars"]
    for c, s in all_s.items():
        s["board"] = board_strings(c, None if c == "en" else en_chars)
    en = all_s["en"]
    opts = "".join(f'<option value="{c}">{n}</option>' for c, n in rd.LANGS)
    desc = re.sub(r"<[^>]+>", "", rd.T["en"]["tagline"])
    page = PAGE.format(desc=html.escape(desc), site=rd.SITE, releases=f"{rd.REPO}/releases", discord=rd.DISCORD,
                       repo=rd.REPO, version=rd.VERSION, lang_options=opts, trailer=TRAILER,
                       manual_links=" · ".join(f'<a href="manual/{f}">{n}</a>' for f, n in MANUALS), **en)
    (OUT / "index.html").write_text(page, encoding="utf-8", newline="\n")
    world = page[page.index('  <h2 id="world"'):page.index('  <p class="cta"><a class="btn" href="hall.html#world"')]
    hall = re.sub(r'href="#', 'href="/#', page[:page.index("<main>")]) + '<main>\n<section class="panel">\n' \
        + HALL_TOP + world.replace('<table id="lb" class="board"', '<table id="lb" class="board" data-all') \
        + '  <p class="soon"><a id="archive-link" href="archive.html"></a></p>\n</section>\n</main>\n' + page[page.index("</main>") + 7:]
    (OUT / "hall.html").write_text(hall, encoding="utf-8", newline="\n")
    # 1.5.0 : memes tableaux, remplis par le fichier des archives ; sans le palmares du defi du jour, qui continue
    start, end = hall.index('  <h2 id="md-h"'), hall.index('  <h2 id="lg-h"')
    archive = hall[:start] + '  <h1 id="archive"></h1>\n' + hall[end:]
    archive = archive.replace('  <p class="soon"><a id="archive-link" href="archive.html"></a></p>\n', "")
    (OUT / "archive.html").write_text(archive, encoding="utf-8", newline="\n")
    shutil.copy(ROOT / "research/archive_1.4.json", OUT / "archive.json")
    (OUT / "style.css").write_text(CSS, encoding="utf-8", newline="\n")
    (OUT / "app.js").write_text(APP, encoding="utf-8", newline="\n")
    (OUT / "i18n.js").write_text("window.I18N = " + json.dumps(all_s, ensure_ascii=False, indent=0) + ";\n",
                                 encoding="utf-8", newline="\n")
    (OUT / "_headers").write_text(HEADERS, encoding="utf-8", newline="\n")
    web = ROOT / "dist" / "web"
    if not (web / "game_bg.wasm").exists():
        sys.exit("version web absente : lancer d'abord python research/tools/make_web.py")
    shutil.copytree(web, OUT / "play")
    (OUT / "manual").mkdir()
    for m, _ in MANUALS:
        src = ROOT / "dist" / "manual" / m
        if not src.is_file():
            sys.exit(f"livret absent : {src} (lancer research/tools/make_manual.py)")
        shutil.copy(src, OUT / "manual" / m)
    (OUT / "robots.txt").write_text("User-agent: *\nAllow: /\n", encoding="utf-8", newline="\n")
    print("ok :", OUT)


if __name__ == "__main__":
    main()
