"""Filme les bancs du labo avec le vrai jeu (option de compilation `film`, jamais publiee) : ce que la page courte montre.
A lancer une fois, ou quand une condition de test change ; les mesures n'en ont pas besoin."""
import _winapi
import base64
import json
import os
import re
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FILM = ROOT / 'notes/lab/film'


def build():
    subprocess.run(['cargo', 'build', '--release', '-p', 'game', '--features', 'film', '--target-dir', 'target/film'], cwd=ROOT, check=True)
    return ROOT / 'target/film/release/a_survivor_to_the_past.exe'


def shoot(exe, weapon, scenes, out, zoom=0, secs=5, zones=False, look='fps=15,scale=640:360:flags=area'):
    """Un clip WebP anime (plusieurs scenes : cote a cote). Le jeu tourne dans un dossier a part, sans profil : aucun achat ne
    change le banc. Rend le nombre d'ennemis touches par scene (damier)."""
    out.parent.mkdir(parents=True, exist_ok=True)
    hit = []
    with tempfile.TemporaryDirectory() as tmp:
        links = [os.path.join(tmp, d) for d in ('assets', 'data')]
        for k in links:
            _winapi.CreateJunction(str(ROOT / os.path.basename(k)), k)
        try:
            raws = []
            for scene in scenes:
                raws.append(os.path.join(tmp, f'{scene}.mkv'))
                cmd = [str(exe), '--film', weapon, scene, str(zoom), '--lang', 'fr', '--window', '1280x720', '--seconds', str(secs), '--record', raws[-1]] + ['--hits'] * zones
                run = subprocess.run(cmd, cwd=tmp, env=dict(os.environ, ASTP_SERVER='http://127.0.0.1:9'), stdin=subprocess.DEVNULL, capture_output=True, text=True, check=True, timeout=300)
                hit.append(max([int(x.split()[1]) for x in run.stdout.splitlines() if x.startswith('touches ')], default=0))
            each = ';'.join(f'[{k}:v]{look}[v{k}]' for k in range(len(raws)))
            side = ''.join(f'[v{k}]' for k in range(len(raws))) + (f'hstack={len(raws)}' if len(raws) > 1 else 'null')
            subprocess.run(['ffmpeg', '-v', 'error', '-y', *[a for f in raws for a in ('-i', f)], '-filter_complex', f'{each};{side}', '-c:v', 'libwebp_anim', '-quality', '42', '-loop', '0', str(out)], check=True)
        finally:
            # les liens d'abord : effacer le dossier ne doit jamais suivre un lien
            for k in links:
                if os.path.lexists(k):
                    os.rmdir(k)
    return hit


def tests(weapon='slingshot'):
    """Les trois sortes de tests, avec la meme arme."""
    exe = build()
    for name, scene, zoom in (('foule', 'fin', 0), ('seul', 'cible_90', 2), ('boss', 'boss_fin', 0)):
        shoot(exe, weapon, [scene], FILM / f'{name}.webp', zoom)


def arsenal():
    """Armes dans l'ordre du jeu : {arme de base: [ses fusions]}."""
    s = (ROOT / 'data/weapons.ron').read_text(encoding='utf8')
    blocks = re.findall(r'^    "(\w+)": \((.*?)^    \),', s, re.S | re.M)
    return {i: re.findall(r'into: "(\w+)"', b) for i, b in blocks if 'evolved: true' not in b}


def zones(only=()):
    """Zone vraiment touchee par chaque arme en 4 secondes, sur un damier d'ennemis immobiles : niveau 1, niveau maximal, puis
    avec la Lanterne au maximum. Les clips deja faits restent ; `only` limite aux armes nommees."""
    exe, book = build(), FILM / 'zones.json'
    hits = json.loads(book.read_text(encoding='utf8')) if book.exists() else {}
    todo = [(w, w not in arsenal()) for b, f in arsenal().items() for w in (b, *f) if not only or w in only]

    def one(job):
        w, fusion = job
        scenes = ['zone_max', 'zone_plus'] if fusion else ['zone_1', 'zone_max', 'zone_plus']
        hits[w] = shoot(exe, w, scenes, FILM / f'zones/{w}.webp', secs=4, look='fps=12,crop=680:680,scale=340:340:flags=area')
    with ThreadPoolExecutor(4) as pool:
        for _ in pool.map(one, todo):
            book.write_text(json.dumps(dict(hits)), encoding='utf8')
    return page(hits, ROOT / 'notes/lab/zones.html')


def page(hits, path, top=''):
    """La page des zones : une fiche par arme, sa fusion dessous, tout a la meme echelle."""
    from analyse import names
    from resume import CSS, esc
    text = names()

    def row(w, fusion):
        n = hits[w]
        src = 'data:image/webp;base64,' + base64.b64encode((FILM / f'zones/{w}.webp').read_bytes()).decode()
        cells = lambda xs: f'<div class=z>{"".join(f"<span>{x}</span>" for x in xs)}</div>'
        flat = '<p class=cap>Pas plus d’ennemis touchés avec la Lanterne.</p>' if n[-1] < 1.15 * n[-2] else ''
        return (f'<div class="{"zf" if fusion else ""}"><h3>{esc(text[f"weapon.{w}.name"])}{" <span class=soft>fusion</span>" if fusion else ""}</h3><p>{esc(text[f"weapon.{w}.desc"])}</p>'
                f'<div class=z{len(n)}>{cells(["Niveau 1", "Niveau max", "+ Lanterne"][-len(n):])}<img alt="" src="{src}">{cells(f"<b>{x}</b> ennemi{"s" if x > 1 else ""}" for x in n)}</div>{flat}</div>')
    H = ''.join('<div class=fiche>' + ''.join(row(w, w != b) for w in (b, *f) if w in hits) + '</div>' for b, f in arsenal().items() if b in hits)
    css = CSS + '.z{display:flex}.z span{flex:1;text-align:center;font-size:14px;padding:4px 0}.z2{width:66.67%}img{display:block;width:100%;border-radius:6px}.zf{margin-top:18px;padding-top:14px;border-top:1px solid var(--line)}h3 .soft{font-weight:400;font-size:14px}.k .on{background:#e8432a}.k .was{background:#c4701a}.k .off{background:#24262c}'
    path.write_text(f'''<!DOCTYPE html><html lang=fr><head><meta charset=utf-8><meta name=viewport content="width=device-width"><title>Zones des armes</title><style>{css}</style></head><body><main>{top}<h2>Toutes les armes</h2>
<p>Chaque case est un ennemi qui ne bouge pas. Quatre secondes par arme, toutes à la même échelle.</p>
<p class=k><span><i class=off></i>jamais touché</span><span><i class=on></i>touché à l’instant</span><span><i class=was></i>déjà touché</span></p>
<p><b>+ Lanterne</b> : l’arme au niveau max, avec la Lanterne au max (+50 % de zone).</p>
<p class=cap>La foule est ici très serrée : l’épée, les flèches et les abeilles, qui s’arrêtent après quelques ennemis, vont plus loin en vraie partie.</p>{H}</main></body></html>''', encoding='utf8')
    return path
