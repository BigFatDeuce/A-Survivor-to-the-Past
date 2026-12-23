"""La page interactive du labo (`lab.py page`) : choisir des tests, les lancer, suivre l'avancement, explorer les mesures et
essayer un reglage sur une copie des donnees. Reseau local seulement : une adresse qui n'est pas privee est refusee, et le
lien porte une cle (notes/lab/.cle). La page ne sait rien lancer d'autre que les bancs du labo."""
import hmac
import io
import ipaddress
import json
import re
import secrets
import shutil
import socket
import statistics as st
import sys
import tempfile
import threading
import time
from argparse import Namespace
from datetime import datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

import analyse as an

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'notes/lab'
FILM = OUT / 'film'
TRIES = OUT / 'essais/page.json'
sys.path.insert(0, str(ROOT / 'research/tools'))
import lab  # noqa: E402

LABEL = {'armes': 'Armes', 'niveaux': 'Niveaux des armes', 'objets': 'Objets', 'stages': 'Stages et boss', 'butin': 'Butin', 'anomalies': 'Bugs et abus', 'personnages': 'Personnages et lots'}
# precision : (nom, graines au moins et au plus, parties de la chasse aux bugs)
PRECISION = [('Rapide', '2,3', 36), ('Normale', '3,8', 144), ('Fine', '8,16', 144)]
# secondes par section en precision normale, tant qu'aucune mesure ne les donne
GUESS = {'armes': 180, 'niveaux': 22, 'objets': 380, 'stages': 1460, 'butin': 150, 'anomalies': 180, 'personnages': 900}
# reglages qu'on peut essayer sur une arme : bornes du multiplicateur
KNOBS = {'degats': (0.25, 4), 'boss': (0.25, 4), 'zone': (0.5, 2), 'recharge': (0.5, 2)}


# ---------------------------------------------------------------- donnees du jeu
def blocks(rel):
    return re.findall(r'^    "(\w+)": \((.*?)^    \),', (ROOT / rel).read_text(encoding='utf8'), re.S | re.M)


def arsenal():
    out, parent = [], {}
    for i, b in blocks('data/weapons.ron'):
        for f in re.findall(r'into: "(\w+)"', b):
            parent.setdefault(f, i)
        out.append({'id': i, 'name': an.name('weapon', i), 'desc': an.N.get(f'weapon.{i}.desc', ''), 'icon': re.search(r'icon: "(\w+)"', b)[1], 'fusion': 'evolved: true' in b})
    return [dict(w, source=parent.get(w['id'])) for w in out]


def tuned(text, weapon, knobs):
    """weapons.ron avec une arme changee : chaque reglage multiplie la valeur de base (et les degats gagnes par niveau)."""
    m = re.search(rf'^    "{weapon}": \(.*?^    \),', text, re.S | re.M)
    b = m[0]
    times = lambda pat, k, s: re.sub(pat, lambda x: f'{x[1]}{float(x[2]) * k:.4g}', s)
    if knobs.get('degats', 1) != 1:
        b = times(r'(\bdamage: )([\d.]+)', knobs['degats'], times(r'(\bDamage\()([\d.]+)', knobs['degats'], b))
    if knobs.get('zone', 1) != 1:
        b = times(r'(\barea: )([\d.]+)', knobs['zone'], b)
    if knobs.get('recharge', 1) != 1:
        b = times(r'(\bcooldown: )([\d.]+)', knobs['recharge'], b)
    if knobs.get('boss', 1) != 1:
        b = times(r'(\bboss: )([\d.]+)', knobs['boss'], b) if re.search(r'\bboss: [\d.]', b) else re.sub(r'(kind: \w+,)', rf'\1 boss: {knobs["boss"]:.4g},', b, count=1)
    # les nombres entiers restent des nombres a virgule pour RON
    b = re.sub(r'(\b(?:damage|area|cooldown|boss): |\bDamage\()(\d+)(?![\d.])', r'\1\2.0', b)
    return text[:m.start()] + b + text[m.end():]


# ---------------------------------------------------------------- resultats
_cache = {}


def load(p):
    t = p.stat().st_mtime
    if _cache.get(p, (0,))[0] != t:
        _cache[p] = (t, json.loads(p.read_text(encoding='utf8')))
    return _cache[p][1]


def runs():
    """Mesures rangees, de la plus recente a la plus ancienne ; pas les essais ni les comparaisons (autres donnees)."""
    return sorted((p for p in OUT.glob('20*.json') if not re.search(r'_(essai|avant|apres)$', p.stem)), key=lambda p: -p.stat().st_mtime)


def armory(res):
    """Nombre d'armes vraiment mesurees (une mesure d'une seule arme ne donne pas de moyenne)."""
    return len({c['id'] for c in res['arms']['data']['cells']}) if 'arms' in res else 0


def sections(res):
    back = {v: k for k, v in lab.SECTIONS.items()}
    return [back[k] for k in res if k in back]


def history():
    out = []
    for p in runs():
        res = load(p)
        m = res['meta']
        only = [an.name('weapon', w) for w in m.get('seul', '').split(',') if w and f'weapon.{w}.name' in an.N]
        out.append({'id': p.stem, 'date': p.stat().st_mtime, 'sections': sections(res), 'graines': m['graines'], 'seul': only or (['lots de statistiques' if m['seul'].startswith('custom') else 'quelques personnages'] if m.get('seul') else []), 'secs': sum(v['secs'] for k, v in res.items() if k != 'meta'),
                    'arms': armory(res)})
    return out


def estimate():
    """Secondes par section et par precision, d'apres les dernieres mesures completes."""
    out = {}
    for s, key in lab.SECTIONS.items():
        if s not in LABEL:
            continue
        for k, (_, seeds, _) in enumerate(PRECISION):
            known = next((r[key]['secs'] for r in map(load, runs()) if key in r and r['meta']['graines'] == seeds and not r['meta'].get('seul')), None)
            out[f'{s}{k}'] = known or GUESS[s] * (0.3, 1, 2.2)[k]
    return out


def pct(rows, ref):
    """Part de l'arme moyenne de son groupe (mediane), d'apres la derniere mesure de toutes les armes."""
    med = {(f, k): st.median([r[k] for r in ref if r['fusion'] == f and r[k] > 0] or [1]) for f in (False, True) for k in ('foule', 'boss')}
    return [{'id': r['id'], 'fusion': r['fusion'], **{k: round(100 * r[k] / med[r['fusion'], k], 1) for k in ('foule', 'boss')}, **{k + '_e': round(100 * r[k] / med[r['fusion'], k] * r[k + '_e'], 1) for k in ('foule', 'boss')},
             'taken': round(r['taken'], 1), 'reach': round(r['reach']), 'when': r['when']} for r in rows]


_views = {}


def view(only=None):
    """Tout ce que la page montre : une mesure precise, ou la plus recente de chaque chose. Refait quand un fichier change."""
    now = (tuple((p.name, p.stat().st_mtime) for p in runs()), (ROOT / 'data/weapons.ron').stat().st_mtime)
    if _views.get(only, (None,))[0] != now:
        _views[only] = (now, gather(only))
    return _views[only][1]


def gather(only):
    files = [p for p in runs() if only in (None, p.stem)]
    res = [(p.stat().st_mtime, load(p)) for p in files]
    W = {}
    for t, r in res:
        for i, w in an.weapons(r).items():
            W.setdefault(i, dict(w, when=t))
    every = runs()
    full = next((an.weapons(load(p)) for p in ([*files, *every]) if armory(load(p)) > 30), W)
    first = lambda key: next(((t, r) for t, r in res if key in r), (None, None))
    out = {'weapons': pct(W.values(), list(full.values())) if W else [], 'dates': {}, 'findings': [], 'stages': [], 'loot': [], 'items': [], 'chars': []}
    out['stale'] = bool(W) and (ROOT / 'data/weapons.ron').stat().st_mtime > max(w['when'] for w in W.values())
    enemy = {i: (re.search(r'sprite: "(\w+)"', b) or [0, i])[1] for i, b in blocks('data/enemies.ron')}
    t, r = first('games')
    if r:
        out['dates']['stages'] = t
        for s in an.stage_rows(r):
            who = [k for k in (('moyen', 'en route'), ('moyen', 'complet'), ('expert', 'heros')) if k in s]
            foe = lambda k: next(({'name': an.name('enemy', s[w][k]), 'icon': enemy.get(s[w][k], 'link')} for w in who if s[w][k]), None)
            out['stages'].append({'id': s['map'], 'name': s['name'], 'boss': foe('boss'), 'last': foe('last'), 'who': {k[1]: {'falls': round(s[k]['falls'].m, 1), 'mid': round(s[k]['mid'].m), 'final': round(s[k]['final'].m), 'level': round(s[k]['level'].m, 1)} for k in who}})
    t, r = first('loot')
    if r:
        out['dates']['butin'] = t
        out['want'] = an.WANT
        out['loot'] = [{'id': x['map'], 'name': x['name'], 'secs': round(an.every(x['expert', 0.0]['found'].m))} for x in an.loot(r) if ('expert', 0.0) in x]
    t, r = first('items')
    if r:
        out['dates']['objets'] = t
        icon = {i: re.search(r'icon: "(\w+)"', b)[1] for i, b in blocks('data/passives.ron')}
        # les lignes sans dessin sont des bonus seuls (+20 % de degats...), pour situer les objets
        good = lambda n: n[0].upper() + n[1:].replace('egats', 'égâts').replace('uree', 'urée')
        out['items'] = [{'id': x['id'], 'name': good(x['name']), 'icon': icon.get(x['id']), **{k: round(x[k].m, 1) for k in ('kills', 'dps', 'boss_dps', 'taken', 'rupees')}} for x in an.items(r)]
    seen = {}
    for t, r in res:
        for c in r.get('chars', {}).get('data', {}).get('cells', []):
            if c['id'] not in seen and len(c['runs']) > 3:
                k = [round(st.mean(v), 1) for v in zip(*c['runs'])]
                seen[c['id']] = {'id': c['id'], 'set': c['id'].startswith('custom'), 'name': an.N.get(f"char.{c['id']}.name") or an.N.get(c['id']) or ('Sans lot' if c['id'] == 'custom.' else c['id']), 'weapon': an.name('weapon', c['weapon']), 'kills': k[0], 'taken': k[1], 'falls': k[2], 'level': k[3]}
                out['dates'].setdefault('personnages', t)
    out['chars'] = list(seen.values())
    look = {f.stem: re.search(r'^    sprite: "(\w+)"', f.read_text(encoding='utf8'), re.M)[1] for f in (ROOT / 'data/characters').glob('*.ron')}
    sets = {i: f'{x}/{y}' for i, x, y in re.findall(r'\(id: "(\w+)",\s+stats: \[.*?icon: Some\(\("(\w+)", "(\w+)"\)\)', (ROOT / 'data/meta.ron').read_text(encoding='utf8'))}
    for c in out['chars']:
        i = c['id'].removeprefix('custom.')
        # sans dessin choisi, un lot prend celui de l'ennemi du meme nom
        c['icon'] = (sets.get(i) or enemy.get(i) if c['set'] else look.get(i, i)) or 'link'
    t, r = next(((t, r) for t, r in res if 'games' in r or 'bugs' in r or armory(r) > 30), (None, None))
    if r:
        out['dates']['verdicts'] = t
        out['findings'] = [{'kind': k, 'area': a, 'title': n, 'detail': d, 'id': (f or {}).get('id') if (f or {}).get('sec') == 'arms' else None} for k, a, n, d, f in an.findings(r)]
        out['checked'] = 'bugs' in r
    return out


def versus(new, old):
    """Ce qui a change au-dela du hasard entre deux mesures rangees."""
    book = {p.stem: p for p in runs()}
    rows = an.compare(load(book[new]), load(book[old]))
    return [{'area': a, 'who': w, 'what': m, 'old': round(x, 1), 'new': round(y, 1), 'gap': round(d)} for a, w, m, x, y, d in rows]


# ---------------------------------------------------------------- travail en cours
class Job:
    """Un seul a la fois. Sert aussi de suivi a `lab.run` (`next`, `stop`, `proc`)."""

    def __init__(self, title, steps, work):
        self.title, self.steps, self.work = title, [{'label': a, 'est': e, 'secs': None} for a, e in steps], work
        self.n, self.t0, self.start, self.proc, self.stop = 0, time.time(), time.time(), None, threading.Event()
        self.id, self.state, self.error, self.result, self.halted = secrets.token_hex(4), 'cours', '', None, False
        threading.Thread(target=self.go, daemon=True).start()

    def next(self):
        self.steps[self.n]['secs'] = time.time() - self.t0
        self.n, self.t0 = self.n + 1, time.time()

    def check(self):
        if self.halted:
            raise SystemExit

    def go(self):
        try:
            self.result = self.work(self)
            self.state = 'fini'
        except BaseException as e:  # noqa: BLE001 : la page affiche tout ce qui arrete un test
            self.state, self.error = ('arrete', '') if self.halted else ('rate', str(e)[-1500:])

    def halt(self):
        self.halted = True
        if self.proc and self.proc.poll() is None:
            self.proc.kill()

    def public(self):
        now = time.time() - self.t0
        return {'id': self.id, 'title': self.title, 'state': self.state, 'error': self.error, 'result': self.result, 'n': self.n, 'now': now if self.state == 'cours' else 0, 'total': time.time() - self.start, 'steps': self.steps}


class Lab:
    job, lock = None, threading.Lock()

    def begin(self, *a):
        with self.lock:
            if self.job and self.job.state == 'cours':
                raise ValueError('Un test est déjà en cours.')
            self.job = Job(*a)
        return self.job.public()


LAB = Lab()


def share(weapons):
    """Part des mesures d'armes a refaire quand on n'en choisit que quelques-unes (le filtre est un morceau de nom)."""
    ids = [w['id'] for w in arsenal()]
    return sum(any(w in i for w in weapons) for i in ids) / len(ids) if weapons else 1


def options(k, weapons=()):
    _, seeds, games = PRECISION[k]
    return Namespace(graines=seeds, seul=','.join(weapons), precision=0.05, parties=games)


def start(q):
    want = [s for s in LABEL if s in q.get('sections', [])]
    k = int(q.get('precision', 1))
    ids = {w['id'] for w in arsenal()}
    weapons = [w for w in q.get('weapons', []) if w in ids]
    if not want or not 0 <= k < len(PRECISION):
        raise ValueError('Choisis au moins un test.')
    if weapons and not set(want) <= {'armes', 'niveaux'}:
        raise ValueError('Le choix des armes ne marche qu\'avec « Armes » et « Niveaux ».')
    est = estimate()
    opt = options(k, weapons)

    def work(job):
        exe = lab.build()
        job.next()
        job.check()
        res = lab.stamp(lab.run(exe, want, opt, follow=job), opt)
        base = f'{datetime.now():%Y-%m-%d_%Hh%M}_{"complet" if len(want) >= 6 and k else "rapide" if len(want) >= 6 else "-".join(want)}'
        name = next(n for n in (base, *(f'{base}-{i}' for i in range(2, 99))) if not (OUT / f'{n}.json').exists())
        lab.save(res, name)
        return {'run': name, 'weapons': weapons}

    title = ', '.join(LABEL[s] for s in want) if len(want) < 6 else 'Tous les tests'
    if weapons:
        title += ' : ' + ', '.join(an.name('weapon', w) for w in weapons[:3]) + (f' et {len(weapons) - 3} de plus' if len(weapons) > 3 else '')
    return LAB.begin(title, [('Préparation du jeu', 4)] + [(LABEL[s], max(4, est[f'{s}{k}'] * share(weapons))) for s in want], work)


def attempt(q):
    """Une arme, mesuree telle quelle puis avec les reglages, sur les memes parties ; le jeu ne change pas."""
    w = next((x for x in arsenal() if x['id'] == q.get('weapon')), None)
    knobs = {k: min(max(float(q[k]), lo), hi) for k, (lo, hi) in KNOBS.items() if abs(float(q.get(k, 1)) - 1) > 0.004}
    if not w or not knobs:
        raise ValueError('Bouge au moins un réglage.')
    opt = options(1, [w['id']])
    each = max(5, estimate()['armes1'] * share([w['id']]))

    def work(job):
        exe = lab.build()
        job.next()
        got = []
        for new in (False, True):
            job.check()
            with tempfile.TemporaryDirectory() as tmp:
                if new:
                    shutil.copytree(ROOT / 'data', Path(tmp) / 'data')
                    p = Path(tmp) / 'data/weapons.ron'
                    p.write_text(tuned(p.read_text(encoding='utf8'), w['id'], knobs), encoding='utf8')
                r = an.weapons(lab.run(exe, ['armes'], opt, tmp if new else None, job))[w['id']]
            got.append(dict(r, when=0))
        ref = next(an.weapons(load(p)) for p in runs() if armory(load(p)) > 30)
        a, b = pct(got, list(ref.values()))
        row = {'weapon': w['id'], 'knobs': knobs, 'before': a, 'after': b, 'date': time.time()}
        TRIES.parent.mkdir(parents=True, exist_ok=True)
        TRIES.write_text(json.dumps([row, *tries()][:200], ensure_ascii=False), encoding='utf8')
        return {'attempt': row}

    return LAB.begin(f"Essai : {w['name']}", [('Préparation du jeu', 4), ('Réglage actuel', each), ('Nouveau réglage', each)], work)


def tries():
    return json.loads(TRIES.read_text(encoding='utf8')) if TRIES.exists() else []


# ---------------------------------------------------------------- images
class Pictures:
    def __init__(self):
        from make_manual import Atlas
        self.atlas, self.made, self.lock = Atlas(), {}, threading.Lock()

    def get(self, sprite, anim=None):
        """Dessin du jeu en WebP sans perte, anime s'il a plusieurs images ; sans animation nommee, de face si possible."""
        have = self.atlas.sprites.get(sprite, {})
        anim = anim or next((a for a in ('walk_down', 'idle_down', 'walk', 'idle', 'fly', '0', *sorted(have)) if a in have), None)
        if (sprite, anim) not in self.made:
            from PIL import Image
            frames = self.atlas.sprites.get(sprite, {}).get(anim)
            if not frames:
                return None
            left, top = max(f[4] for f in frames), max(f[5] for f in frames)
            w, h = left + max(f[2] - f[4] for f in frames), top + max(f[3] - f[5] for f in frames)
            pics = []
            for k, f in enumerate(frames):
                im = Image.new('RGBA', (w, h))
                im.paste(self.atlas.frame(sprite, anim, k), (left - f[4], top - f[5]))
                pics.append(im)
            buf = io.BytesIO()
            pics[0].save(buf, 'WEBP', lossless=True, exact=True, **({'save_all': True, 'append_images': pics[1:], 'duration': 80, 'loop': 0} if len(pics) > 1 else {}))
            self.made[sprite, anim] = buf.getvalue()
        return self.made[sprite, anim]

    def word(self, s):
        """Titre dans la police du jeu."""
        buf = io.BytesIO()
        self.atlas.text(s[:40], color=(250, 226, 140), dark=(16, 12, 60)).save(buf, 'PNG')
        return buf.getvalue()


# ---------------------------------------------------------------- serveur
class Page(BaseHTTPRequestHandler):
    key, pics, timeout = '', None, 30

    def log_message(self, *_):
        pass

    def send(self, body, kind='application/json', code=200, keep=0, **head):
        body = body if isinstance(body, bytes) else (body if isinstance(body, str) else json.dumps(body, ensure_ascii=False)).encode('utf8')
        self.send_response(code)
        self.send_header('Content-Type', kind + ('; charset=utf-8' if kind[:4] in ('text', 'appl') else ''))
        self.send_header('Content-Length', str(len(body)))
        self.send_header('Cache-Control', f'private, max-age={keep}' if keep else 'no-store')
        self.send_header('X-Content-Type-Options', 'nosniff')
        self.send_header('X-Frame-Options', 'DENY')
        for k, v in head.items():
            self.send_header(k.replace('_', '-'), v)
        self.end_headers()
        self.wfile.write(body)

    def allowed(self):
        """Reseau local seulement, avec la cle (cookie pose par le lien)."""
        if not ipaddress.ip_address(self.client_address[0]).is_private:
            self.send('Réseau local seulement.', 'text/plain', 403)
            return False
        given = re.search(r'(?:^|; )labo=([\w-]+)', self.headers.get('Cookie', ''))
        if given and hmac.compare_digest(given[1], self.key):
            return True
        self.send('Ouvre la page avec le lien complet (il contient la clé).', 'text/plain', 403)
        return False

    def do_GET(self):
        u = urlparse(self.path)
        q = {k: v[0] for k, v in parse_qs(u.query).items()}
        if u.path == '/' and 'k' in q and ipaddress.ip_address(self.client_address[0]).is_private and hmac.compare_digest(q['k'].encode(), self.key.encode()):
            return self.send('', 'text/plain', 302, Location='/', Set_Cookie=f'labo={self.key}; Path=/; HttpOnly; SameSite=Lax; Max-Age=31536000')
        if not self.allowed():
            return
        part = u.path.strip('/').split('/')
        if u.path == '/':
            return self.send((Path(__file__).parent / 'page.html').read_bytes(), 'text/html')
        if u.path == '/api/setup':
            book = FILM / 'zones.json'
            return self.send({'weapons': arsenal(), 'sections': LABEL, 'precision': [p[0] for p in PRECISION], 'estimate': estimate(), 'touched': json.loads(book.read_text(encoding='utf8')) if book.exists() else {}, 'history': history(), 'tries': tries()})
        if u.path == '/api/view':
            return self.send(view(q.get('run')))
        if u.path == '/api/state':
            return self.send(LAB.job.public() if LAB.job else {'state': 'libre'})
        if u.path == '/api/compare':
            try:
                return self.send(versus(q['new'], q['old']))
            except KeyError:
                return self.send({'error': 'Mesure introuvable.'}, code=404)
        if part[0] == 'icon' and len(part) in (2, 3):
            with self.pics.lock:
                pic = self.pics.get(*part[1:])
            return self.send(pic, 'image/webp', keep=86400) if pic else self.send('', 'text/plain', 404)
        if u.path == '/word':
            return self.send(self.pics.word(q.get('t', '')), 'image/png', keep=86400)
        if part[0] == 'film' and len(part) == 2 and any(part[1] == w['id'] for w in arsenal()) and (FILM / f'zones/{part[1]}.webp').exists():
            return self.send((FILM / f'zones/{part[1]}.webp').read_bytes(), 'image/webp', keep=3600)
        self.send('', 'text/plain', 404)

    def do_POST(self):
        if not self.allowed():
            return
        size = self.headers.get('Content-Length', '')
        if self.headers.get_content_type() != 'application/json' or not size.isdecimal() or int(size) > 20000:
            return self.send('', 'text/plain', 400)
        try:
            q = json.loads(self.rfile.read(int(size)) or b'{}')
            if self.path == '/api/start':
                return self.send(start(q))
            if self.path == '/api/try':
                return self.send(attempt(q))
            if self.path == '/api/stop':
                if LAB.job:
                    LAB.job.halt()
                return self.send({'ok': True})
        except (ValueError, KeyError, TypeError, AttributeError) as e:
            return self.send({'error': str(e)}, code=400)
        self.send('', 'text/plain', 404)


def address():
    """Adresse de ce PC sur le reseau local (aucun paquet n'est envoye)."""
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
        try:
            s.connect(('192.168.255.255', 9))
            return s.getsockname()[0]
        except OSError:
            return '127.0.0.1'


def main(port):
    p = OUT / '.cle'
    if not p.exists():
        OUT.mkdir(parents=True, exist_ok=True)
        p.write_text(secrets.token_urlsafe(9), encoding='utf8')
    Page.key, Page.pics = p.read_text(encoding='utf8').strip(), Pictures()
    server = ThreadingHTTPServer(('0.0.0.0', port), Page)
    server.daemon_threads = True
    print(f'Le Labo est ouvert, sur le réseau local seulement.\n\n  Depuis un autre appareil : http://{address()}:{port}/?k={Page.key}\n  Sur ce PC :                http://localhost:{port}/?k={Page.key}\n\nCtrl+C pour fermer.', flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        if LAB.job:
            LAB.job.halt()
