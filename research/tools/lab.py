"""Le labo : lance les bancs d'essai du jeu (crates/game/src/lab), en tire des verdicts, compare deux versions et ecrit un
rapport HTML. Tout tourne sans fenetre, sans profil et sans serveur.

    python research/tools/lab.py                        tout (armes, niveaux, objets, stages, butin, anomalies)
    python research/tools/lab.py rapide                 la meme chose, moins precise, pour un premier avis
    python research/tools/lab.py intensif               en plus : combinaisons extremes et parties au hasard (avant une version)
    python research/tools/lab.py armes [--seul bow,sword]
    python research/tools/lab.py butin | stages | niveaux | objets | anomalies | personnages | habitudes
    python research/tools/lab.py comparer HEAD~3 [armes butin ...]   donnees (data/) d'un commit, contre celles du dossier
    python research/tools/lab.py comparer avant.json apres.json      deux resultats deja ranges
    python research/tools/lab.py essayer essai.json [avant.json]     des reglages essayes sur une copie des donnees : le jeu ne change pas
    python research/tools/lab.py page [port]            la page interactive : lancer, suivre, explorer (reseau local seulement, lien avec cle)
    python research/tools/lab.py film [arme]            filme une fois les trois sortes de tests, pour la page courte (Windows, ffmpeg)
    python research/tools/lab.py zones [armes]         filme la zone touchee par chaque arme : niveau 1, max, avec bonus de zone
    python research/tools/lab.py rapport resultat.json [avant.json reglages.json]     reecrit les pages ; avec les reglages faits entre les deux

Options : --seul noms, --graines 3,8 (au moins, au plus), --precision 0.05, --parties 200 (chasse aux anomalies).
Resultats et rapports : notes/lab/ (jamais publie) ; `_resume.html` : l'essentiel en une minute. Mode d'emploi et lecture des chiffres : research/lab/README.md."""
import argparse
import datetime
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'research/lab'))
OUT = ROOT / 'notes/lab'
SECTIONS = {'armes': 'arms', 'niveaux': 'levels', 'objets': 'items', 'stages': 'games', 'butin': 'loot', 'anomalies': 'bugs', 'personnages': 'chars', 'habitudes': 'habits'}
ALL = ['armes', 'niveaux', 'objets', 'stages', 'butin', 'anomalies']


def clock(s):
    return f'{s:.0f} s' if s < 60 else f'{s // 60:.0f} min {s % 60:02.0f}'


class Follow:
    """Suivi en direct : l'etape en cours et son temps, puis une ligne par etape finie."""

    def __init__(self, sections):
        self.todo, self.n, self.t0 = list(sections), 0, time.time()
        self.live, self.stop, self.lock = sys.stdout.isatty(), threading.Event(), threading.Lock()
        self.show()
        if self.live:
            threading.Thread(target=self.tick, daemon=True).start()

    def show(self, end=''):
        head = f'  {self.n + 1}/{len(self.todo)} {self.todo[self.n]}'
        text = f'{head} : {end or "en cours, " + clock(time.time() - self.t0)}'
        print(('\r' if self.live else '') + text.ljust(48), end='' if self.live and not end else '\n', flush=True)

    def tick(self):
        while not self.stop.wait(1):
            with self.lock:
                if self.n < len(self.todo):
                    self.show()

    def next(self):
        with self.lock:
            self.show(f'fini en {clock(time.time() - self.t0)}')
            self.n, self.t0 = self.n + 1, time.time()
            if self.n < len(self.todo):
                self.show()


def build():
    """Compile le jeu et ses bancs (rien si rien n'a change) ; renvoie l'executable."""
    r = subprocess.run(['cargo', 'test', '--release', '-p', 'game', '--no-run', '--message-format=json'], cwd=ROOT, capture_output=True, text=True, encoding='utf8', errors='replace')
    if r.returncode:
        sys.exit('compilation impossible :\n' + '\n'.join(m['message']['rendered'] for m in map(json.loads, filter(None, r.stdout.splitlines())) if m.get('reason') == 'compiler-message' and m['message']['level'] == 'error'))
    exes = [m['executable'] for m in map(json.loads, filter(None, r.stdout.splitlines())) if m.get('reason') == 'compiler-artifact' and m.get('executable') and m['target']['name'] == 'a_survivor_to_the_past']
    return exes[-1]


def run(exe, sections, opt, data=None, follow=None):
    """Lance les sections ; `data` : dossier contenant un autre data/ ; `follow` : suivi (celui du terminal sinon)."""
    env = dict(os.environ, LAB=','.join(SECTIONS[s] for s in sections), LAB_SEEDS=opt.graines, LAB_GOAL=str(opt.precision), LAB_ONLY=opt.seul, LAB_GAMES=str(opt.parties), LAB_REPLAYS=str(OUT / 'replays'))
    if data:
        env['LAB_ROOT'] = str(data)
    with tempfile.TemporaryDirectory() as tmp:
        env['LAB_OUT'] = f = os.path.join(tmp, 'lab.json')
        p = subprocess.Popen([exe, 'lab_run', '--ignored', '--nocapture'], cwd=ROOT / 'crates/game', env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf8', errors='replace')
        tail, follow = [], follow or Follow(sections)
        follow.proc = p
        for line in p.stdout:
            tail = tail[-30:] + [line]
            if line.startswith('LAB '):
                follow.next()
        follow.stop.set()
        if p.wait():
            print()
            sys.exit('le labo s\'est arrete :\n' + ''.join(tail))
        return json.load(open(f, encoding='utf8'))


def heavy(exe):
    """Tests lourds du jeu : combinaisons extremes, attaques et portees, puis des centaines de parties au hasard."""
    bad = []
    for name, env in (('abuse_', {}), ('soak_random', {'SOAK_RUNS': '400'}), ('soak_endgame', {}), ('soak_stage_end', {})):
        p = subprocess.run([exe, name, '--ignored', '--nocapture', '--test-threads=2'], cwd=ROOT / 'crates/game', env={**os.environ, **env}, capture_output=True, text=True, encoding='utf8', errors='replace')
        (OUT / f'intensif_{name.strip("_")}.txt').write_text(p.stdout + p.stderr, encoding='utf8')
        print(f'  {name:16} ' + ('ok' if not p.returncode else 'ECHEC') + f' (notes/lab/intensif_{name.strip("_")}.txt)', flush=True)
        bad += [name] if p.returncode else []
    return bad


def git(*a):
    return subprocess.run(['git', *a], cwd=ROOT, capture_output=True, text=True, encoding='utf8').stdout.strip()


def stamp(res, opt, data=None):
    res['meta'] = {'date': datetime.datetime.now().strftime('%Y-%m-%d %H:%M'), 'commit': git('rev-parse', '--short', 'HEAD'), 'modifie': bool(git('status', '--porcelain', 'data', 'crates')), 'donnees': data or 'dossier', 'graines': opt.graines, 'seul': opt.seul}
    return res


def save(res, name):
    OUT.mkdir(parents=True, exist_ok=True)
    p = OUT / f'{name}.json'
    p.write_text(json.dumps(res, ensure_ascii=False, separators=(',', ':')), encoding='utf8')
    return p


def data_of(ref, tmp):
    """data/ d'un commit, dans un dossier temporaire."""
    tar = subprocess.run(['git', 'archive', ref, 'data'], cwd=ROOT, capture_output=True)
    if tar.returncode:
        sys.exit(f'commit inconnu : {ref}')
    subprocess.run(['tar', 'x', '-C', tmp], input=tar.stdout, check=True)
    return tmp


def attempt(exe, spec, opt):
    """Rejoue les sections touchees par les reglages, chacune sur sa copie de data/. Un reglage : `section`, `fichier`, `dans`
    (texte apres lequel chercher), `avant`, `apres`."""
    res = {}
    for sec in dict.fromkeys(x['section'] for x in spec if 'section' in x):
        with tempfile.TemporaryDirectory() as tmp:
            shutil.copytree(ROOT / 'data', Path(tmp) / 'data')
            for x in (x for x in spec if x.get('section') == sec):
                p = Path(tmp) / x['fichier']
                text = p.read_text(encoding='utf8')
                i = text.index(x['avant'], text.index(x['dans']))
                p.write_text(text[:i] + x['apres'] + text[i + len(x['avant']):], encoding='utf8')
            res |= run(exe, [sec], opt, tmp)
    return res


def main():
    sys.stdout.reconfigure(errors='replace')
    import resume  # research/lab/resume.py
    from report import write  # research/lab/report.py
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('quoi', nargs='*')
    ap.add_argument('--seul', default='')
    ap.add_argument('--graines', default='')
    ap.add_argument('--precision', type=float, default=0.05)
    ap.add_argument('--parties', type=int, default=0)
    opt = ap.parse_args()
    what = opt.quoi or ['tout']
    quick = what[0] == 'rapide'
    opt.graines = opt.graines or ('2,3' if quick else '3,8')
    opt.parties = opt.parties or (36 if quick else 144)
    now = datetime.datetime.now().strftime('%Y-%m-%d_%Hh%M')
    if what[0] == 'rapport':
        p = Path(what[1])
        res = json.loads(p.read_text(encoding='utf8'))
        old, notes = (json.loads(Path(f).read_text(encoding='utf8')) for f in what[2:4]) if len(what) > 3 else (None, None)
        return print(write(res, old, p.with_suffix('.html')), resume.write(res, p.with_name(f'{p.stem}_resume.html'), notes=notes, old=old), sep='\n')
    if what[0] == 'page':
        import serve  # research/lab/serve.py
        return serve.main(int(what[1]) if len(what) > 1 else 8770)
    if what[0] == 'film':
        import film  # research/lab/film.py
        return film.tests(*what[1:2])
    if what[0] == 'zones':
        import film
        return print(film.zones(what[1:]))
    if what[0] == 'essayer':
        spec = json.loads(Path(what[1]).read_text(encoding='utf8'))
        old = Path(what[2]) if len(what) > 2 else max(OUT.glob('*_complet.json'))
        new = attempt(build(), spec, opt)
        save(new, f'{now}_essai')
        return print(resume.write(json.loads(old.read_text(encoding='utf8')), OUT / f'{now}_essai_resume.html', new, {x['quoi']: x for x in spec}))
    if what[0] == 'comparer':
        refs = [w for w in what[1:] if w not in SECTIONS]
        sections = [w for w in what[1:] if w in SECTIONS] or ['armes', 'objets', 'stages', 'butin']
        if len(refs) == 2 and all(r.endswith('.json') for r in refs):
            a, b = (json.loads(Path(r).read_text(encoding='utf8')) for r in refs)
        else:
            exe = build()
            with tempfile.TemporaryDirectory() as tmp:
                print(f'avant : donnees de {refs[0]}')
                a = stamp(run(exe, sections, opt, data_of(refs[0], tmp)), opt, git('rev-parse', '--short', refs[0]))
            print('apres : donnees du dossier')
            b = stamp(run(exe, sections, opt), opt)
            save(a, f'{now}_avant')
            save(b, f'{now}_apres')
        return print(write(b, a, OUT / f'{now}_comparaison.html'))
    sections = ALL if what[0] in ('tout', 'rapide', 'intensif') else what
    bad = [s for s in sections if s not in SECTIONS]
    if bad:
        sys.exit(f'inconnu : {bad} ; au choix : {", ".join(SECTIONS)}, tout, rapide, comparer, rapport')
    old = max(OUT.glob('*_rapide.json' if quick else '*_complet.json'), default=None) if sections is ALL else None
    took = sum(v['secs'] for v in json.loads(old.read_text(encoding='utf8')).values() if 'secs' in v) if old else 0
    print('Préparation du jeu (quelques minutes si le code a changé)...', flush=True)
    exe = build()
    print('Mesures' + (f' : environ {clock(took)} la dernière fois' if took else '') + '. Ctrl+C pour arrêter.', flush=True)
    res = stamp(run(exe, sections, opt), opt)
    p = save(res, f'{now}_{"rapide" if quick else "-".join(sections) if len(sections) < 3 else "complet"}')
    page, short = write(res, None, p.with_suffix('.html')), resume.write(res, p.with_name(f'{p.stem}_resume.html'))
    print(f'\nPage courte : {short}\nRapport complet : {page}')
    if what[0] == 'intensif' and (bad := heavy(exe)):
        sys.exit(f'tests lourds en echec : {", ".join(bad)}')


if __name__ == '__main__':
    main()
