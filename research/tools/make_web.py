"""Version web jouable : dist/web/ (copiee dans site/play/ par make_site.py).

Contenu :
  game.js + game_bg.wasm   le jeu (wasm-bindgen, cible web)
  game.pak                 data/ (sans data/sprites), assets/gen/, assets/audio/sfx/ en un seul fichier
  assets/audio/music/      les musiques utilisees (lues en streaming par le navigateur)
  index.html, play.js, play.css   page de lancement (telechargement, puis clic pour jouer)

Usage : python research/tools/make_web.py [--no-build] [--page] [--test | --essai | --lab]
  --page : refait seulement la page de lancement ; le jeu deja compile reste tel quel
  --test : copie de test (dist/web-test, tout debloque, feature test_unlock) pour le reseau local ; jamais publiee
  --essai : le jeu normal, a part (dist/web-essai), pour l'essayer sur le reseau local avant une sortie ; jamais publie
  --lab  : banc d'essai du labo (dist/web-lab, feature banc), montre par `lab.py page` ; jamais publie
Necessite la cible wasm32-unknown-unknown et wasm-bindgen-cli de la meme version que la crate.
"""
import hashlib
import argparse
import json
import os
import re
import shutil
import struct
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "dist" / "web"
VERSION = re.search(r'version\s*=\s*"([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8")).group(1)
WASM = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "wasm32-unknown-unknown/release/a_survivor_to_the_past.wasm"


def pak_files():
    files = []
    for p in sorted((ROOT / "data").rglob("*")):
        rel = p.relative_to(ROOT).as_posix()
        if p.is_file() and not rel.startswith("data/sprites/") and p.suffix == ".ron":
            files.append(rel)
    # Shared by Web and Android. Include the bitmap, character order and font licenses.
    files += ["data/lang/zh.glyphs", "data/lang/zh.png"]
    files += [p.relative_to(ROOT).as_posix() for p in sorted((ROOT / "zh").rglob("*.txt"))]
    meta = (ROOT / "assets/gen/atlas.ron").read_text(encoding="utf-8")
    image = re.search(r'image:\s*"([^"]+)"', meta).group(1)
    files += ["assets/gen/atlas.ron", f"assets/gen/{image}"]
    files += ["assets/gen/scenery.ron", "assets/gen/scenery.png"]
    files += [p.relative_to(ROOT).as_posix() for p in sorted((ROOT / "assets/gen/bezels").glob("*.png"))]
    for p in sorted((ROOT / "assets/audio/sfx").iterdir()):
        if p.suffix in (".ogg", ".wav"):
            files.append(p.relative_to(ROOT).as_posix())
    return files


def write_pak(files, dest):
    with open(dest, "wb") as f:
        f.write(b"ASTP" + struct.pack("<II", 1, len(files)))
        for rel in files:
            data = (ROOT / rel).read_bytes()
            name = rel.encode("utf-8")
            f.write(struct.pack("<H", len(name)) + name + struct.pack("<I", len(data)) + data)
    return dest.stat().st_size


# Ecran de chargement : sprites tires de l'atlas du jeu (A Link to the Past), assembles en une bande.
LOADER = [
    ("link", "walk_side"), ("link", "idle_side"), ("link", "idle_down"),
    ("soldier_green", "walk_side"), ("octorok", "walk_side"), ("moblin", "walk_side"),
    ("bobomb", "walk_side"), ("bobomb", "red"), ("ganon", "walk_side"), ("rupee_green", "0"),
]


def build_loader(dest):
    """Ecrit loader.png (bande d'images) et renvoie {"sprite.anim": {"fps", "frames": [[x, y, w, h, px, py]]}}."""
    from PIL import Image
    text = (ROOT / "assets/gen/atlas.ron").read_text(encoding="utf-8")
    atlas = Image.open(ROOT / "assets/gen" / re.search(r'image:\s*"([^"]+)"', text).group(1)).convert("RGBA")
    out, crops, x = {}, [], 0
    for sprite, anim in LOADER:
        block = re.search(r'\n        "%s": \{(.*?)\n        \},' % re.escape(sprite), text, re.S).group(1)
        m = re.search(r'"%s": \(frames: \[(.*?)\](?:, fps: ([\d.]+))?' % re.escape(anim), block)
        frames = []
        for f in re.findall(r'\(x: (\d+), y: (\d+), w: (\d+), h: (\d+), px: (-?\d+), py: (-?\d+)\)', m.group(1)):
            fx, fy, w, h, px, py = map(int, f)
            crops.append((atlas.crop((fx, fy, fx + w, fy + h)), x))
            frames.append([x, 0, w, h, px, py])
            x += w + 1
        out[f"{sprite}.{anim}"] = {"fps": float(m.group(2) or 8), "frames": frames}
    strip = Image.new("RGBA", (x, max(c.height for c, _ in crops)), (0, 0, 0, 0))
    for c, at in crops:
        strip.paste(c, (at, 0))
    strip.save(dest, optimize=True)
    return out


def music_files():
    text = (ROOT / "data/audio.ron").read_text(encoding="utf-8")
    return sorted(set(re.findall(r'file:\s*"([^"]+)"', text)))


PAGE = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>A Survivor to the Past</title>
<meta name="description" content="Play A Survivor to the Past in your browser.">
<link rel="icon" href="../favicon.ico">
<link rel="preload" href="../fonts/px-b.woff" as="font" type="font/woff" crossorigin>
<link rel="stylesheet" href="play.css?v={v}">
</head>
<body>
<canvas id="game" tabindex="0"></canvas>
<div id="overlay">
  <canvas id="night" aria-hidden="true"></canvas>
  <h1><img src="../img/title.png" width="381" height="122" alt="A Survivor to the Past"></h1>
  <div class="win">
    <canvas id="scene" width="232" height="60" aria-hidden="true"></canvas>
    <p id="status">Loading...</p>
    <div class="step"><div id="bar"><div id="fill"></div></div><button id="start" hidden>Play</button></div>
  </div>
  <p id="tip"></p>
  <p id="note"></p>
  <a id="back" href="../">Back to the website</a>
</div>
<script type="module" src="play.js?v={v}"></script>
</body>
</html>
"""

# meme habillage que le site : ses images et sa police (site/img, site/fonts), un cran plus haut
CSS = """@font-face { font-family: px; font-weight: 400; src: url(../fonts/px.woff) format("woff"); font-display: swap; }
@font-face { font-family: px; font-weight: 700; src: url(../fonts/px-b.woff) format("woff"); font-display: swap; }
html, body { margin: 0; height: 100%; background: #000; overflow: hidden; }
[hidden] { display: none !important; }
canvas#game { display: block; position: relative; width: 100vw; height: 100vh; outline: none; touch-action: none; transform-origin: 0 0; }
body > #night { position: fixed; inset: 0; width: 100%; height: 100%; }
#overlay { position: fixed; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: safe center; overflow: auto;
  gap: 14px; background: #08081c; color: #f8f8f8; font: 700 32px/32px px, system-ui, sans-serif; text-shadow: 2px 2px 0 rgba(8, 4, 24, .85);
  text-align: center; padding: 16px; box-sizing: border-box; }
#overlay > * { position: relative; }
#overlay > #night { position: absolute; inset: 0; width: 100%; height: 100%; }
#night, h1 img, #scene, .win, #start { image-rendering: pixelated; }
p, h1 { margin: 0; }
h1 { line-height: 0; }
h1 img { width: min(762px, 94vw); height: auto; }
.win { box-sizing: border-box; width: min(760px, 100%); padding: 0 8px 4px; border: 24px solid transparent; border-image: url(../img/window.png) 8 / 24px repeat;
  background: linear-gradient(#08081c, #08081c) 50% 50% / calc(100% - 24px) calc(100% - 24px) no-repeat border-box; }
#scene { display: block; width: 100%; max-width: 696px; height: auto; margin: 0 auto 12px; }
.step { display: grid; place-items: center; min-height: 72px; }
#bar { box-sizing: border-box; width: min(440px, 100% - 24px); height: 26px; padding: 4px; border: 4px solid #f8f8f8; border-radius: 6px; background: #14143c; box-shadow: 0 0 0 4px #060610, 0 0 0 8px #4878e8; }
#fill { width: 0; height: 100%; background: linear-gradient(#c8f890 4px, #38c040 4px 7px, #188838 7px); transition: width .15s; }
#start { min-height: 60px; padding: 0 22px; border: solid transparent; border-width: 15px 15px 18px; border-image: url(../img/b-green.png) 5 5 6 5 fill / 15px 15px 18px;
  background: none; font: inherit; line-height: 24px; color: #fff; text-shadow: 2px 0 #060610, -2px 0 #060610, 0 2px #060610, 0 -2px #060610; cursor: pointer; }
#start:hover, #start:focus-visible { filter: brightness(1.16); outline: none; }
#start:active { border-image-source: url(../img/b-green-on.png); }
#tip { max-width: 760px; font-weight: 400; color: #ffd860; }
#note { max-width: 640px; font: 15px/1.5 system-ui, sans-serif; color: #b8c0e8; }
#back { font-weight: 400; color: #b8c0e8; text-decoration: none; }
#back:hover, #back:focus-visible { color: #fff; text-decoration: underline; text-underline-offset: 6px; }
.error { color: #ff8a80; white-space: pre-wrap; overflow-wrap: anywhere; }
/* japonais : corps plus petit, lettres du jeu ramenees a la meme taille */
@font-face { font-family: pxj; font-weight: 400; src: url(../fonts/px.woff) format("woff"); font-display: swap; size-adjust: 145.4545%; }
@font-face { font-family: pxj; font-weight: 700; src: url(../fonts/px-b.woff) format("woff"); font-display: swap; size-adjust: 145.4545%; }
:lang(ja) #overlay { font-family: pxj, system-ui, sans-serif; font-size: 22px; }
@media (max-width: 600px) { .win { padding: 0 0 2px; border-width: 16px; border-image-width: 16px; } #tip, #back { font-size: 24px; line-height: 26px; } :lang(ja) #tip, :lang(ja) #back { font-size: 18px; } }
/* ecrans bas, puis telephones couches : la scene passe a cote du bouton */
@media (min-height: 726px) and (max-height: 800px) { #scene { max-width: 464px; } }
@media (max-height: 725px) { #overlay { gap: 8px; padding: 8px; } h1 img { width: min(381px, 94vw); } #tip { display: none; } }
@media (max-height: 580px) and (min-width: 540px) {
  h1 img { width: min(381px, 72vh); }
  .win { display: grid; grid-template-columns: 1fr 230px; align-items: center; column-gap: 16px; padding: 0 4px; border-width: 16px; border-image-width: 16px; }
  #scene { grid-row: 1 / 3; margin: 0; }
  #note { font-size: 14px; line-height: 1.35; }
}
"""

JS = """// Page de lancement : telecharge le paquet du jeu, puis demarre au clic (le son demande un clic).
import init from './game.js?v={v}';

const T = {
  en: { load: 'Loading...', ready: 'Ready!', play: 'Play',
        gl: 'This browser does not offer WebGL 2, which the game needs to draw. Turn it on in the settings, or try Chrome, Edge or Firefox.', back: 'Back to the website', err: 'The game could not start.',
        note: 'Keyboard, mouse or gamepad. Best on a computer, in Chrome, Edge or Firefox. Your progress is saved in this browser.',
        tap: 'On a phone, tap the screen three times in the menus to play in full screen.' },
  fr: { load: 'Chargement...', ready: 'Prêt !', play: 'Jouer',
        gl: "Ce navigateur ne propose pas WebGL 2, dont le jeu a besoin pour s'afficher. Activez-le dans ses réglages, ou essayez Chrome, Edge ou Firefox.", back: 'Retour au site', err: "Le jeu n'a pas pu démarrer.",
        note: 'Clavier, souris ou manette. Idéal sur ordinateur, dans Chrome, Edge ou Firefox. Votre progression est enregistrée dans ce navigateur.',
        tap: "Sur téléphone, touchez trois fois l'écran dans les menus pour jouer en plein écran." },
  de: { load: 'Wird geladen...', ready: 'Bereit!', play: 'Spielen',
        gl: 'Dieser Browser bietet kein WebGL 2, das das Spiel zum Zeichnen braucht. Aktiviere es in den Einstellungen oder nimm Chrome, Edge oder Firefox.', back: 'Zurück zur Website', err: 'Das Spiel konnte nicht starten.',
        note: 'Tastatur, Maus oder Controller. Am besten am Computer, in Chrome, Edge oder Firefox. Dein Fortschritt wird in diesem Browser gespeichert.',
        tap: 'Auf dem Handy tippe in den Menüs dreimal auf den Bildschirm, um im Vollbild zu spielen.' },
  es: { load: 'Cargando...', ready: '¡Listo!', play: 'Jugar',
        gl: 'Este navegador no ofrece WebGL 2, que el juego necesita para dibujar. Actívalo en los ajustes o prueba con Chrome, Edge o Firefox.', back: 'Volver al sitio web', err: 'El juego no pudo iniciarse.',
        note: 'Teclado, ratón o mando. Mejor en ordenador, en Chrome, Edge o Firefox. Tu progreso se guarda en este navegador.',
        tap: 'En el móvil, toca la pantalla tres veces en los menús para jugar a pantalla completa.' },
  it: { load: 'Caricamento...', ready: 'Pronto!', play: 'Gioca',
        gl: 'Questo browser non offre WebGL 2, che serve al gioco per disegnare. Attivalo nelle impostazioni o prova Chrome, Edge o Firefox.', back: 'Torna al sito', err: 'Il gioco non è riuscito ad avviarsi.',
        note: 'Tastiera, mouse o controller. Meglio su computer, con Chrome, Edge o Firefox. I progressi sono salvati in questo browser.',
        tap: 'Sul telefono, tocca tre volte lo schermo nei menu per giocare a schermo intero.' },
  pt: { load: 'Carregando...', ready: 'Pronto!', play: 'Jogar',
        gl: 'Este navegador não oferece WebGL 2, de que o jogo precisa para desenhar. Ative-o nas configurações ou tente Chrome, Edge ou Firefox.', back: 'Voltar ao site', err: 'O jogo não conseguiu iniciar.',
        note: 'Teclado, mouse ou controle. Melhor no computador, no Chrome, Edge ou Firefox. Seu progresso fica salvo neste navegador.',
        tap: 'No celular, toque três vezes na tela nos menus para jogar em tela cheia.' },
  zh: { load: '加载中…', ready: '准备就绪！', play: '开始游戏',
        gl: '游戏需要 WebGL 2。请在浏览器设置中启用，或尝试使用 Chrome、Edge 或 Firefox。', back: '返回网站', err: '游戏启动失败。',
        note: '支持键盘、鼠标和手柄。建议在电脑上使用 Chrome、Edge 或 Firefox 游玩。进度保存在当前浏览器中。',
        tap: '在手机上，连点菜单三次即可全屏游玩。' },
  ja: { load: 'よみこみちゅう...', ready: 'じゅんび OK!', play: 'プレイ',
        gl: 'この ブラウザでは WebGL 2 が つかえません。せっていで オンにするか、Chrome、Edge、Firefox を おためしください。', back: 'サイトに もどる', err: 'ゲームを はじめられませんでした。',
        note: 'キーボード、マウス、コントローラー。パソコンの Chrome、Edge、Firefox がおすすめ。しんこうは このブラウザに ほぞんされます。',
        tap: 'スマホでは メニューで がめんを 3かい タップすると フルスクリーンに なります。' },
};
const TIPS = {"en": "No Nintendo lawyers approved this game!", "fr": "Aucun avocat de Nintendo n'a approuvé ce jeu !", "de": "Kein Nintendo-Anwalt hat dieses Spiel genehmigt!", "es": "¡Ningún abogado de Nintendo ha aprobado este juego!", "it": "Nessun avvocato di Nintendo ha approvato questo gioco!", "pt": "Nenhum advogado da Nintendo aprovou este jogo!", "zh": "任天堂的律师可没批准过这款游戏！", "ja": "このゲームは 任天堂の べんごしに みとめられていません！"};
const params = new URLSearchParams(location.search);
const code = (params.get('lang') || navigator.language || 'en').slice(0, 2).toLowerCase();
const t = T[code] || T.en;
document.documentElement.lang = T[code] ? code : 'en';

const $ = (id) => document.getElementById(id);
// ciel etoile, redessine seulement si la largeur change (telephone tourne)
function night() {
  const sky = $('night'), w = Math.ceil(innerWidth / 4), h = Math.ceil(innerHeight / 4), c = sky.getContext('2d');
  if (sky.width === w) return;
  sky.width = w;
  sky.height = h;
  for (let i = 0; i < w * h / 520; i++) {
    c.fillStyle = ['#30386c', '#50589c', '#8890d0', '#f8f8f8'][Math.random() ** 2 * 4 | 0];
    c.fillRect(Math.random() * w | 0, Math.random() * h | 0, 1, 1);
  }
}
night();
addEventListener('resize', night);
// ordinateur, hors plein ecran : le jeu garde la forme voulue (16:9 d'origine), dessinee a sa vraie taille (360 points de haut fois un
// nombre entier) puis ajustee a la fenetre. Trop large : le jeu remplit les cotes (contours) ; trop haute : ciel etoile dessus et dessous.
let ratio = 0;
function fit() {
  const full = document.fullscreenElement || document.webkitFullscreenElement, c = $('game').style;
  window.astpPage = full ? 2 : matchMedia('(pointer: coarse)').matches || matchMedia('(display-mode: fullscreen)').matches ? 0 : 1;
  if (window.astpPage !== 1 || !ratio) { c.width = c.height = c.transform = ''; return; }
  const w = innerWidth, h = innerHeight, d = devicePixelRatio || 1, high = Math.min(h, w / ratio);
  const k = Math.max(1, Math.ceil(high * d / 360 - .08));
  // zoom du navigateur a virgule : un point de marge, l'arrondi ne doit pas faire perdre un cran d'echelle
  const H = (360 * k + (d % 1 ? 1 : 0)) / d, W = H * Math.max(ratio, w / h), s = Math.min(w / W, h / H);
  c.width = W + 'px';
  c.height = H + 'px';
  c.transform = `translate(${(w - W * s) / 2}px, ${(h - H * s) / 2}px) scale(${s})`;
}
window.astpFit = (r) => { ratio = r; fit(); };
fit();
for (const e of ['resize', 'fullscreenchange', 'webkitfullscreenchange']) addEventListener(e, fit);
const status = $('status'), fill = $('fill'), start = $('start'), overlay = $('overlay');
status.textContent = t.load;
start.textContent = t.play;
$('note').textContent = t.note;
$('back').textContent = t.back;
// telephone (sauf iPhone, ou Safari refuse le plein ecran) : le triple tape des menus
const el0 = document.documentElement;
if (matchMedia('(pointer: coarse)').matches && (el0.requestFullscreen || el0.webkitRequestFullscreen)) {
  $('note').textContent = t.tap + ' ' + t.note;
}

function fail(msg) {
  failed = true;
  overlay.hidden = false;
  $('bar').hidden = true;
  start.hidden = true;
  status.textContent = t.err;
  status.className = 'error';
  $('note').textContent = /webgl2/i.test(msg) ? t.gl : String(msg);
  $('note').className = 'error';
}
window.astpCrash = fail;

// --- petite scene : Link court sur la barre, poursuivi par la horde ; une fois pret, il se retourne ---
$('tip').textContent = TIPS[code] || TIPS.en;

const L = {loader};
const sheet = new Image();
sheet.src = 'loader.png?v={v}';
const cv = $('scene'), g = cv.getContext('2d');
const W = cv.width, H = cv.height, GY = 50;
let prog = 0, shown = 0, ready = 0, arrive = 0, failed = false, last = performance.now(), clock = 0;
const horde = [
  { s: 'soldier_green.walk_side', off: 30, flip: false },
  { s: 'octorok.walk_side', off: 52, flip: true },
  { s: 'moblin.walk_side', off: 72, flip: false },
  { s: 'bobomb.walk_side', off: 94, flip: true },
  { s: 'ganon.walk_side', off: 134, flip: false },
];
horde.forEach((h, i) => { h.x = -30 - h.off; h.seed = i * 1.7; });
const dust = [];
// decor de la poursuite : chemin de nuit devant un chateau, dessine une fois
const land = document.createElement('canvas');
{
  land.width = W;
  land.height = H;
  const c = land.getContext('2d'), box = (k, x, y, w = 1, h = 1) => { c.fillStyle = k; c.fillRect(x, y, w, h); }, any = (n) => Math.random() * n | 0;
  ['#0c0c34', '#141450', '#1c2068', '#2c3480', '#404c98'].forEach((k, i) => {
    box(k, 0, i * 8, W, 20);
    if (i) for (let x = i % 2; x < W; x += 2) box(k, x, i * 8 - 1);
  });
  for (let i = 0; i < 26; i++) box(i % 4 ? '#8890d0' : '#f8f8f8', any(W), any(26));
  for (let y = -6; y <= 6; y++) for (let x = -6; x <= 6; x++) if (x * x + y * y < 40) box((x + 3) ** 2 + (y - 1) ** 2 < 5 || (x - 2) ** 2 + (y + 3) ** 2 < 2 ? '#d8c890' : '#f8f0c0', 38 + x, 12 + y);
  for (const [x, y, w] of [[118, 22, 20], [110, 18, 8], [138, 18, 8], [124, 13, 8]]) {
    box('#0c1038', x, y, w, 24);
    for (let i = 0; i < w; i += 3) box('#0c1038', x + i, y - 2, 2, 2);
  }
  for (const [x, y] of [[113, 22], [141, 22], [127, 17], [122, 27], [132, 27]]) box('#f8c848', x, y, 2, 3);
  for (let x = 0; x < W; x++) {
    box('#183060', x, 33 + Math.sin(x / 17) * 3 + Math.sin(x / 6) | 0, 1, 14);
    box('#143c48', x, 38 + Math.sin(x / 11 + 2) * 2.4 | 0, 1, 9);
  }
  for (const [x, r] of [[12, 7], [25, 5], [66, 6], [92, 5], [158, 6], [171, 5], [196, 7], [222, 6]]) {
    box('#302018', x - 1, 42, 3, 6);
    for (let y = -r; y <= r; y++) for (let k = -r; k <= r; k++) {
      if (k * k + y * y <= r * r + 1) box(k + y < -r * .5 ? (k + y * 2) % 3 ? '#308848' : '#50a858' : k + y > r * .6 ? '#0c3828' : '#186038', x + k, 40 - r + y);
    }
  }
  box('#186038', 0, 46, W, 14);
  box('#604828', 0, 48, W, 7);
  box('#907040', 0, 49, W, 5);
  for (let x = 0; x < W; x++) {
    box(x % 3 ? '#308848' : '#50a858', x, 45 + any(3), 1, 3);
    if (any(3)) box(any(2) ? '#a88850' : '#785830', any(W), 49 + any(5), 1 + any(3));
    if (any(2)) box(any(3) ? '#308848' : '#50a858', x, 54 + any(5), 1, 2);
  }
}

function spr(name, t, x, y, flip) {
  const a = L[name];
  const [sx, sy, w, h, px, py] = a.frames[Math.floor(t * a.fps) % a.frames.length];
  g.save();
  g.translate(Math.round(x), Math.round(y));
  if (flip) g.scale(-1, 1);
  g.drawImage(sheet, sx, sy, w, h, -px, -py, w, h);
  g.restore();
}
function bang(x, y) {
  g.font = '700 16px px, system-ui, sans-serif';
  g.textAlign = 'center';
  g.lineWidth = 3;
  g.strokeStyle = '#10102a';
  g.strokeText('!', x, y);
  g.fillStyle = '#f8d858';
  g.fillText('!', x, y);
}
function frame(now) {
  const dt = Math.max(0, Math.min(0.1, (now - last) / 1000));  // la premiere image peut dater d'avant le script
  last = now;
  clock += dt;
  g.drawImage(land, 0, 0);
  if (sheet.complete && sheet.naturalWidth) {
    // vitesse plafonnee : meme si tout est deja en cache, la poursuite dure environ 3 s
    shown += Math.max(0, Math.min(prog - shown, dt * 0.33));
    if (!arrive && ready && shown >= 0.999) arrive = now;
    const lx = 14 + shown * (W - 28);
    const after = arrive ? (now - arrive) / 1000 : -1;
    // horde
    for (const h of horde) {
      let flip = h.flip, t = clock + h.seed;
      if (after < 0 || failed) {
        h.x += (lx - h.off - h.x) * Math.min(1, dt * 2.2);
      } else if (after < 0.8) {
        t = h.seed;  // figes
      } else {
        h.x -= dt * (h.s.startsWith('ganon') ? 140 : 190);
        flip = !flip;
        t = clock * 2 + h.seed;
      }
      const name = h.s === 'bobomb.walk_side' && Math.floor(clock * 4 + h.seed) % 6 === 0 ? 'bobomb.red' : h.s;
      const hop = after < 0 ? Math.abs(Math.sin(clock * 9 + h.seed)) * 1.5 : 0;
      spr(name, t, h.x, GY - hop, flip);
      if (after >= 0.15 && after < 1.4 && !failed) bang(h.x, GY - 30 - (h.s.startsWith('ganon') ? 14 : 0));
    }
    // poussiere derriere Link
    if (!arrive && prog - shown > 0.002 && Math.random() < dt * 14) dust.push({ x: lx - 6, y: GY - 2, t: 0 });
    for (let i = dust.length - 1; i >= 0; i--) {
      const d = dust[i];
      d.t += dt;
      if (d.t > 0.5) { dust.splice(i, 1); continue; }
      g.fillStyle = `rgba(220, 210, 180, ${0.6 * (1 - d.t * 2)})`;
      g.fillRect(Math.round(d.x - d.t * 10), Math.round(d.y - d.t * 8), 2, 2);
    }
    // Link
    if (failed) spr('link.idle_down', 0, lx, GY, false);
    else if (after < 0) spr('link.walk_side', clock, lx, GY - Math.abs(Math.sin(clock * 10)), false);
    else if (after < 1.8) spr('link.idle_side', 0, lx, GY, true);
    else {
      spr('link.idle_down', 0, lx, GY, false);
      const r = Math.min(1, (after - 1.8) * 2);
      spr('rupee_green.0', clock, lx, GY - 24 - r * 6, false);
    }
  }
  if (!overlay.hidden) requestAnimationFrame(frame);
}
requestAnimationFrame(frame);

async function download(url) {
  const r = await fetch(url);
  if (!r.ok) throw new Error(url + ' : HTTP ' + r.status);
  const total = Number(r.headers.get('content-length')) || {pak};
  const reader = r.body.getReader();
  const parts = [];
  let got = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    parts.push(value);
    got += value.length;
    prog = Math.min(1, got / total);
    fill.style.width = (prog * 100).toFixed(1) + '%';
  }
  const out = new Uint8Array(got);
  let at = 0;
  for (const p of parts) { out.set(p, at); at += p.length; }
  return out;
}

try {
  const wasmBytes = fetch('game_bg.wasm?v={v}').then((r) => {
    if (!r.ok) throw new Error('game_bg.wasm : HTTP ' + r.status);
    return r.arrayBuffer();
  });
  const [pak, wasm] = await Promise.all([download('game.pak?v={v}'), wasmBytes]);
  fill.style.width = '100%';
  prog = 1;
  ready = performance.now();
  status.textContent = t.ready;
  $('bar').hidden = true;  // le bouton prend la place de la barre
  start.hidden = false;
  start.focus();
  start.addEventListener('click', async () => {
    start.disabled = true;
    window.astpPak = pak;
    try {
      await init({ module_or_path: wasm });
      if (failed) return;  // l'erreur reste affichee
      overlay.hidden = true;
      document.body.prepend($('night'));
      $('game').focus();
      // telephone : triple tape = plein ecran (le navigateur cache sinon des zones du jeu)
      let taps = [];
      document.addEventListener('touchend', () => {
        // en partie, les doigts tapent sans cesse : seulement depuis les menus
        if (window.astpPlaying) { taps = []; return; }
        const now = performance.now();
        taps = taps.filter((x) => now - x < 600).concat(now);
        if (taps.length < 3) return;
        taps = [];
        const el = document.documentElement;
        if (document.fullscreenElement || document.webkitFullscreenElement) {
          (document.exitFullscreen || document.webkitExitFullscreen).call(document);
        } else {
          const go = el.requestFullscreen || el.webkitRequestFullscreen;
          if (go) go.call(el, { navigationUI: 'hide' });
        }
      }, { capture: true, passive: true });
    } catch (e) {
      fail(e && e.message ? e.message : e);
    }
  }, { once: true });
} catch (e) {
  fail(e && e.message ? e.message : e);
}
"""


def bindgen(out):
    subprocess.run(["wasm-bindgen", "--target", "web", "--no-typescript", "--out-dir", str(out),
                    "--out-name", "game", str(WASM)], cwd=ROOT, check=True)


def lab_pak(out):
    """Paquets du labo : le jeu entier, et les seules donnees pour les mesures sans image."""
    files = pak_files()
    write_pak(files, out / "game.pak")
    write_pak([f for f in files if f.endswith(".ron")], out / "data.pak")


def lab():
    """Banc d'essai du labo : le meme jeu, avec la feature `banc`. Le dossier n'est remplace qu'une fois tout pret."""
    out, new = ROOT / "dist/web-lab", ROOT / "dist/web-lab.new"
    subprocess.run(["cargo", "build", "--release", "--target", "wasm32-unknown-unknown", "-p", "game", "--features", "banc"],
                   cwd=ROOT, check=True)
    shutil.rmtree(new, ignore_errors=True)
    new.mkdir(parents=True)
    bindgen(new)
    lab_pak(new)
    shutil.rmtree(out, ignore_errors=True)
    new.rename(out)
    return out


def launch(out):
    """Page de lancement, d'apres le jeu deja en place dans `out`."""
    # version + empreinte du code et du paquet : chaque deploiement change les adresses, un onglet ou un
    # cache ne garde pas l'ancien jeu entre deux essais de la meme version
    wasm, pak = out / "game_bg.wasm", out / "game.pak"
    digest = hashlib.sha256(wasm.read_bytes() + pak.read_bytes()).hexdigest()[:8]
    v = f"{VERSION}-{digest}"
    (out / "index.html").write_text(PAGE.replace("{v}", v), encoding="utf-8", newline="\n")
    (out / "play.css").write_text(CSS, encoding="utf-8", newline="\n")
    loader = build_loader(out / "loader.png")
    if out.name in ("web-test", "web-essai"):  # servie seule, sans le site : ses images et sa police viennent avec elle
        for f in set(re.findall(r"\.\./((?:img|fonts)/[\w.-]+)", PAGE + CSS)):
            (out / f).parent.mkdir(exist_ok=True)
            shutil.copy(ROOT / "site" / f, out / f)
    js = JS.replace("{v}", v).replace("{pak}", str(pak.stat().st_size)).replace("{loader}", json.dumps(loader, separators=(",", ":")))
    (out / "play.js").write_text(js, encoding="utf-8", newline="\n")
    return f"web v{VERSION} ({digest}) : paquet {pak.stat().st_size / 1e6:.1f} Mo, wasm {wasm.stat().st_size / 1e6:.1f} Mo -> {out}"


def main():
    ap = argparse.ArgumentParser()
    global OUT
    ap.add_argument("--no-build", action="store_true")
    ap.add_argument("--page", action="store_true")
    ap.add_argument("--test", action="store_true")
    ap.add_argument("--essai", action="store_true")
    ap.add_argument("--lab", action="store_true")
    a = ap.parse_args()
    if a.lab:
        return print(lab())
    feats = ["--features", "test_unlock"] if a.test else []
    if a.test:
        OUT = ROOT / "dist" / "web-test"
    if a.essai:
        OUT = ROOT / "dist" / "web-essai"
    if a.page:
        return print(launch(OUT))
    if not a.no_build:
        subprocess.run(["cargo", "build", "--release", "--target", "wasm32-unknown-unknown", "-p", "game"] + feats,
                       cwd=ROOT, check=True)
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir(parents=True)
    # le banc du labo sort au meme endroit : jamais dans la version publiee
    if b"astpBanc" in WASM.read_bytes():
        sys.exit("cet executable web est celui du labo (feature banc) : relancer sans --no-build")
    bindgen(OUT)
    files = pak_files()
    write_pak(files, OUT / "game.pak")
    music = music_files()
    mdir = OUT / "assets/audio/music"
    mdir.mkdir(parents=True)
    for m in music:
        shutil.copy(ROOT / "assets/audio/music" / m, mdir / m)
    print(f"{launch(OUT)}, {len(files)} fichiers dans game.pak, {len(music)} musiques")


if __name__ == "__main__":
    sys.exit(main())
