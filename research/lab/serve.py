"""La page du labo (`lab.py page`) : le banc d'essai (le vrai jeu dans la page), les mesures, et de quoi en lancer. Reseau local
seulement : une adresse qui n'est pas privee est refusee. La page ne sait rien lancer d'autre que les bancs du labo."""
import io
import ipaddress
import json
import secrets
import socket
import subprocess
import sys
import threading
import time
from argparse import Namespace
from datetime import datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

import analyse as an
import game
import results as rs

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).parent
KEPT = rs.OUT / 'essais/panoplies.json'
sys.path.insert(0, str(ROOT / 'research/tools'))
import lab  # noqa: E402

# fichiers servis tels quels
FILES = {'page.css': 'text/css', 'page.js': 'text/javascript', 'bench.js': 'text/javascript', 'live.html': 'text/html', 'measure.js': 'text/javascript'}
LIVE = {'game.js': 'text/javascript', 'game_bg.wasm': 'application/wasm', 'game.pak': 'application/octet-stream', 'data.pak': 'application/octet-stream'}


# ---------------------------------------------------------------- le jeu de la page
class Bench:
    """Le banc d'essai du navigateur (`make_web.py --lab`, dans dist/web-lab) : refait tout seul quand le jeu ou ses donnees ont
    change. En attendant, l'ancien reste servi."""

    def __init__(self):
        self.lock, self.work, self.error, self.failed, self.since = threading.Lock(), None, '', 0, 0

    def newest(self):
        code = [p for d in ('engine', 'assetkit', 'sim', 'game') for p in (ROOT / 'crates' / d).rglob('*') if p.suffix in ('.rs', '.toml', '.wgsl')]
        gen = list((ROOT / 'assets/gen').iterdir()) + list((ROOT / 'assets/audio/sfx').iterdir())
        return max(game.source_time(), *(p.stat().st_mtime for p in [*code, *gen, ROOT / 'Cargo.lock']))

    def built(self, where=lab.WEB):
        f = [where / n for n in LIVE]
        return min(p.stat().st_mtime for p in f) if all(p.exists() for p in f) else 0

    def check(self):
        """Lance la preparation si le jeu a change depuis (une seule a la fois ; un echec attend le prochain changement)."""
        with self.lock:
            now = self.newest()
            if not (self.work and self.work.is_alive()) and now > max(self.built(), self.failed):
                self.since = time.time()
                self.work = threading.Thread(target=self.make, args=(now,), daemon=True)
                self.work.start()

    def make(self, now):
        r = subprocess.run([sys.executable, ROOT / 'research/tools/make_web.py', '--lab'], cwd=ROOT, capture_output=True, text=True, encoding='utf8', errors='replace')
        self.error, self.failed = (r.stdout + r.stderr)[-3000:] if r.returncode else '', now if r.returncode else 0

    def public(self):
        busy = bool(self.work and self.work.is_alive())
        name = lambda t: f'{int(t):x}' if t else ''
        # `old` : la version gardee pour comparer (`lab.py avant`)
        return {'v': name(self.built()), 'old': name(self.built(lab.OLD)), 'busy': busy, 'secs': time.time() - self.since if busy else 0, 'error': self.error}


BENCH = Bench()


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


def share(weapons, part):
    """Part des mesures a refaire quand on ne choisit que quelques armes (le filtre est un morceau de nom)."""
    if not weapons:
        return 1
    ids = [w['id'] for w in game.facts()['weapons']]
    k = sum(any(w in i for w in weapons) for i in ids) / len(ids)
    return k * k if part == 'duos' else k


def start(q):
    want = [s for s in rs.LABEL if s in q.get('sections', [])]
    k = int(q.get('precision', 1))
    ids = {w['id'] for w in game.facts()['weapons']}
    weapons = [w for w in q.get('weapons', []) if w in ids]
    if not want or not 0 <= k < len(rs.PRECISION):
        raise ValueError('Choisis au moins un test.')
    if weapons and not set(want) <= set(rs.ARMS):
        raise ValueError('Le choix des armes ne marche qu\'avec les tests d\'armes.')
    est = rs.estimate()
    _, seeds, count = rs.PRECISION[k]
    opt = Namespace(graines=seeds, seul=','.join(weapons), precision=0.05, parties=count)
    full = len(want) >= len(rs.ALL)

    def work(job):
        exe = lab.build(job)
        job.next()
        job.check()
        res = lab.stamp(lab.run(exe, want, opt, follow=job), opt)
        base = f'{datetime.now():%Y-%m-%d_%Hh%M}_{("complet" if k else "rapide") if full else "-".join(want)}'
        name = next(n for n in (base, *(f'{base}-{i}' for i in range(2, 99))) if not (rs.OUT / f'{n}.json').exists())
        lab.save(res, name)
        return {'run': name, 'weapons': weapons}

    title = 'Tous les tests' if full else ', '.join(rs.LABEL[s] for s in want)
    if weapons:
        title += ' : ' + ', '.join(an.name('weapon', w) for w in weapons[:3]) + (f' et {len(weapons) - 3} de plus' if len(weapons) > 3 else '')
    # quelques minutes si le code a change depuis la derniere fois
    return LAB.begin(title, [('Préparation du jeu', 4 if lab.built() > BENCH.newest() else 150)] + [(rs.LABEL[s], max(4, est[f'{s}{k}'] * share(weapons, s))) for s in want], work)


# ---------------------------------------------------------------- panoplies gardees
def kept():
    return json.loads(KEPT.read_text(encoding='utf8')) if KEPT.exists() else []


def keep(q):
    """Garde une panoplie du banc sous un nom (`drop` : en retire une)."""
    with LAB.lock:
        L = [k for k in kept() if k['id'] != q.get('drop')]
        if 'set' in q:
            if not isinstance(q['set'], dict) or not str(q.get('name', '')).strip():
                raise ValueError('Il manque un nom.')
            L = [{'id': secrets.token_hex(4), 'name': str(q['name']).strip()[:80], 'set': q['set'], 'date': time.time()}, *L][:200]
        KEPT.parent.mkdir(parents=True, exist_ok=True)
        KEPT.write_text(json.dumps(L, ensure_ascii=False), encoding='utf8')
    return L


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
def private(ip):
    try:
        return ipaddress.ip_address(ip).is_private
    except ValueError:
        return False


class Page(BaseHTTPRequestHandler):
    pics, timeout = None, 30

    def log_message(self, *_):
        pass

    def send(self, body, kind='application/json', code=200, keep=0):
        body = body if isinstance(body, bytes) else (body if isinstance(body, str) else json.dumps(body, ensure_ascii=False)).encode('utf8')
        self.send_response(code)
        self.send_header('Content-Type', kind + ('; charset=utf-8' if kind.startswith('text') or kind == 'application/json' else ''))
        self.send_header('Content-Length', str(len(body)))
        self.send_header('Cache-Control', f'private, max-age={keep}' if keep else 'no-store')
        self.send_header('X-Content-Type-Options', 'nosniff')
        # la page montre le jeu dans un cadre ; aucun autre site ne peut l'encadrer
        self.send_header('X-Frame-Options', 'SAMEORIGIN')
        self.end_headers()
        self.wfile.write(body)

    def allowed(self):
        """Reseau local seulement ; l'adresse demandee doit etre celle d'un appareil du reseau, pas le nom d'un site (une page
        web exterieure ne peut donc pas se servir du navigateur d'ici pour entrer)."""
        host = urlparse('//' + self.headers.get('Host', '')).hostname or ''
        if private(self.client_address[0]) and (host == 'localhost' or private(host)):
            return True
        self.send('Réseau local seulement.', 'text/plain', 403)
        return False

    def do_GET(self):
        u = urlparse(self.path)
        q = {k: v[0] for k, v in parse_qs(u.query).items()}
        if not self.allowed():
            return
        part = u.path.strip('/').split('/')
        if u.path == '/':
            return self.send((HERE / 'page.html').read_bytes(), 'text/html')
        if len(part) == 1 and part[0] in FILES:
            return self.send((HERE / part[0]).read_bytes(), FILES[part[0]])
        where = {'bench': lab.WEB, 'avant': lab.OLD}.get(part[0])
        if where and len(part) == 2 and part[1] in LIVE and (where / part[1]).exists():
            # l'adresse change a chaque version (`?v=`)
            return self.send((where / part[1]).read_bytes(), LIVE[part[1]], keep=30 * 86400 if q.get('v') else 0)
        if u.path == '/api/setup':
            BENCH.check()
            return self.send({**game.facts(), 'sections': rs.LABEL, 'all': rs.ALL, 'arms': rs.ARMS, 'precision': [p[0] for p in rs.PRECISION], 'estimate': rs.estimate(), 'history': rs.history(), 'kept': kept(), 'bench': BENCH.public()})
        if u.path == '/api/view':
            return self.send(rs.view(q.get('run')))
        if u.path == '/api/state':
            return self.send({**(LAB.job.public() if LAB.job else {'state': 'libre'}), 'bench': BENCH.public()})
        if u.path == '/api/compare':
            try:
                return self.send(rs.versus(q['new'], q['old']))
            except KeyError:
                return self.send({'error': 'Mesure introuvable.'}, code=404)
        if u.path == '/export':
            with self.pics.lock:
                return self.send(rs.export(self.pics, rs.export_name(), q.get('run')).read_bytes(), 'text/html')
        if part[0] == 'icon' and len(part) in (2, 3):
            with self.pics.lock:
                pic = self.pics.get(*part[1:])
            return self.send(pic, 'image/webp', keep=86400) if pic else self.send('', 'text/plain', 404)
        if u.path == '/word':
            return self.send(self.pics.word(q.get('t', '')), 'image/png', keep=86400)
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
            if self.path == '/api/keep':
                return self.send(keep(q))
            if self.path == '/api/stop':
                if LAB.job:
                    LAB.job.halt()
                return self.send({'ok': True})
        except (ValueError, KeyError, TypeError, AttributeError) as e:
            return self.send({'error': str(e)}, code=400)
        self.send('', 'text/plain', 404)


class Server(ThreadingHTTPServer):
    daemon_threads = True
    # la page demande des centaines de vignettes d'un coup : les connexions attendent leur tour au lieu d'être refusées
    request_queue_size = 128

    def handle_error(self, request, client):
        # une page quittee pendant un telechargement n'est pas une erreur
        if not isinstance(sys.exc_info()[1], ConnectionError):
            super().handle_error(request, client)


def address():
    """Adresse de ce PC sur le reseau local (aucun paquet n'est envoye)."""
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
        try:
            s.connect(('192.168.255.255', 9))
            return s.getsockname()[0]
        except OSError:
            return '127.0.0.1'


def main(port):
    Page.pics = Pictures()
    BENCH.check()
    server = Server(('0.0.0.0', port), Page)
    print(f'Le Labo est ouvert, sur le réseau local seulement.\n\n  Depuis un autre appareil : http://{address()}:{port}\n  Sur ce PC :                http://localhost:{port}\n\nCtrl+C pour fermer.', flush=True)
    if not BENCH.built():
        print('\nLe banc d\'essai se prépare (quelques minutes la première fois) ; la page le montre dès qu\'il est prêt.', flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        if LAB.job:
            LAB.job.halt()
