"""Le labo : le vrai jeu dans une page, et ses mesures. Tout tourne sans profil, sans serveur de jeu, et ne change rien au jeu.

    python research/tools/lab.py page [port]            la page : banc d'essai en direct, DPS, interactions, tests a lancer (reseau local)

    python research/tools/lab.py avant                  garde le jeu du banc d'essai comme version « avant », a comparer apres un changement

    python research/tools/lab.py                        tout mesurer
    python research/tools/lab.py rapide                 la meme chose, moins precise, pour un premier avis
    python research/tools/lab.py intensif               en plus : combinaisons extremes et parties au hasard (avant une version)
    python research/tools/lab.py armes [--seul bow,sword]
    python research/tools/lab.py bonus | duos | objets | stages | butin | anomalies | personnages | habitudes
    python research/tools/lab.py comparer HEAD~3 [armes butin ...]   donnees (data/) d'un commit, contre celles du dossier
    python research/tools/lab.py comparer avant.json apres.json      deux resultats deja ranges
    python research/tools/lab.py essayer essai.json                  des reglages essayes sur une copie des donnees
    python research/tools/lab.py export [resultat.json]              la page et ses resultats dans un seul fichier, a garder ou a envoyer

Options : --seul noms, --graines 3,8 (au moins, au plus), --precision 0.05, --parties 200 (chasse aux anomalies).
Resultats : notes/lab/ (jamais publie). Mode d'emploi et lecture des chiffres : research/lab/README.md."""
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
import results as rs  # noqa: E402 : research/lab/results.py

# le jeu de la page (`make_web.py --lab`)
WEB = ROOT / 'dist/web-lab'
# et celui d'avant les derniers changements, pour comparer
OLD = ROOT / 'dist/web-lab-avant'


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


def build(follow=None):
    """Compile le jeu et ses bancs (rien si rien n'a change) ; renvoie l'executable. `follow.proc` : de quoi l'arreter."""
    p = subprocess.Popen(['cargo', 'test', '--release', '-p', 'game', '--features', 'banc', '--no-run', '--message-format=json'], cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding='utf8', errors='replace')
    if follow:
        follow.proc = p
    out, err = p.communicate()
    told = [json.loads(x) for x in out.splitlines() if x.startswith('{')]
    if p.returncode:
        said = [m['message']['rendered'] for m in told if m.get('reason') == 'compiler-message' and m['message']['level'] == 'error']
        sys.exit('compilation impossible :\n' + ('\n'.join(said) or err[-1500:]))
    return [m['executable'] for m in told if m.get('reason') == 'compiler-artifact' and m.get('executable') and m['target']['name'] == 'a_survivor_to_the_past'][-1]


def built():
    """Date du dernier executable des bancs, 0 s'il n'y en a pas."""
    rel = Path(os.environ.get('CARGO_TARGET_DIR') or ROOT / 'target') / 'release'
    exes = [p for d in ('deps', 'build/game/*/out') for p in rel.glob(f'{d}/a_survivor_to_the_past-*') if p.suffix in ('', '.exe')]
    return max((p.stat().st_mtime for p in exes), default=0)


def run(exe, sections, opt, data=None, follow=None):
    """Lance les sections ; `data` : dossier contenant un autre data/ ; `follow` : suivi (celui du terminal sinon)."""
    env = dict(os.environ, LAB=','.join(rs.SECTIONS[s] for s in sections), LAB_SEEDS=opt.graines, LAB_GOAL=str(opt.precision), LAB_ONLY=opt.seul, LAB_GAMES=str(opt.parties), LAB_REPLAYS=str(rs.OUT / 'replays'))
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
        (rs.OUT / f'intensif_{name.strip("_")}.txt').write_text(p.stdout + p.stderr, encoding='utf8')
        print(f'  {name:16} ' + ('ok' if not p.returncode else 'ECHEC') + f' (notes/lab/intensif_{name.strip("_")}.txt)', flush=True)
        bad += [name] if p.returncode else []
    return bad


def git(*a):
    return subprocess.run(['git', *a], cwd=ROOT, capture_output=True, text=True, encoding='utf8').stdout.strip()


def stamp(res, opt, data=None):
    res['meta'] = {'date': datetime.datetime.now().strftime('%Y-%m-%d %H:%M'), 'commit': git('rev-parse', '--short', 'HEAD'), 'modifie': bool(git('status', '--porcelain', 'data', 'crates')), 'donnees': data or 'dossier', 'graines': opt.graines, 'seul': opt.seul}
    return res


def save(res, name):
    rs.OUT.mkdir(parents=True, exist_ok=True)
    p = rs.OUT / f'{name}.json'
    p.write_text(json.dumps(res, ensure_ascii=False, separators=(',', ':')), encoding='utf8')
    return p


def data_of(ref, tmp):
    """data/ d'un commit, dans un dossier temporaire."""
    tar = subprocess.run(['git', 'archive', ref, 'data'], cwd=ROOT, capture_output=True)
    if tar.returncode:
        sys.exit(f'commit inconnu : {ref}')
    subprocess.run(['tar', 'x', '-C', tmp], input=tar.stdout, check=True)
    return tmp


def tried(spec, tmp):
    """data/ avec des reglages a l'essai : `fichier`, `dans` (texte apres lequel chercher), `avant`, `apres`."""
    shutil.copytree(ROOT / 'data', Path(tmp) / 'data')
    for x in spec:
        p = Path(tmp) / x['fichier']
        text = p.read_text(encoding='utf8')
        i = text.index(x['avant'], text.index(x['dans']))
        p.write_text(text[:i] + x['apres'] + text[i + len(x['avant']):], encoding='utf8')
    return tmp


def show(new, old):
    """Ecarts entre deux resultats, au-dela du hasard."""
    import analyse
    rows = analyse.compare(new, old)
    for area, who, what, a, b, gap in rows:
        print(f'  {area:8} {who[:44]:44} {what[:34]:34} {a:9.1f} -> {b:9.1f}  {gap:+5.0f} %')
    print(f'{len(rows)} ecarts nets.' if rows else 'Aucun ecart net.')


def main():
    sys.stdout.reconfigure(errors='replace')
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
    if what[0] == 'avant':
        if not WEB.exists():
            sys.exit('Le banc d\'essai n\'est pas encore prepare : ouvre la page une fois.')
        shutil.rmtree(OLD, ignore_errors=True)
        shutil.copytree(WEB, OLD)
        return print('Gardé : dans la page, « Avant » montre maintenant cette version.')
    if what[0] == 'page':
        import serve  # research/lab/serve.py
        return serve.main(int(what[1]) if len(what) > 1 else 8770)
    if what[0] == 'export':
        import serve
        return print(rs.export(serve.Pictures(), rs.export_name(), Path(what[1]).stem if len(what) > 1 else None))
    if what[0] in ('comparer', 'essayer'):
        read = lambda p: json.loads(Path(p).read_text(encoding='utf8'))
        refs = [w for w in what[1:] if w not in rs.SECTIONS]
        sections = [w for w in what[1:] if w in rs.SECTIONS] or ['armes', 'objets', 'stages', 'butin']
        if what[0] == 'comparer' and len(refs) == 2 and all(r.endswith('.json') for r in refs):
            return show(read(refs[1]), read(refs[0]))
        exe = build()
        with tempfile.TemporaryDirectory() as tmp:
            if what[0] == 'comparer':
                print(f'avant : donnees de {refs[0]}')
                a = stamp(run(exe, sections, opt, data_of(refs[0], tmp)), opt, git('rev-parse', '--short', refs[0]))
                print('apres : donnees du dossier')
                b = stamp(run(exe, sections, opt), opt)
            else:
                spec = read(refs[0])
                sections = list(dict.fromkeys(x['section'] for x in spec if 'section' in x)) or sections
                print('avant : donnees du dossier')
                a = stamp(run(exe, sections, opt), opt)
                print('apres : avec les reglages a l\'essai')
                b = stamp(run(exe, sections, opt, tried(spec, tmp)), opt, 'essai')
        save(a, f'{now}_avant')
        save(b, f'{now}_apres')
        return show(b, a)
    sections = rs.ALL if what[0] in ('tout', 'rapide', 'intensif') else what
    bad = [s for s in sections if s not in rs.SECTIONS]
    if bad:
        sys.exit(f'inconnu : {bad} ; au choix : {", ".join(rs.SECTIONS)}, tout, rapide, intensif, comparer, essayer, export, page')
    k = [p[1] for p in rs.PRECISION].index(opt.graines) if opt.graines in [p[1] for p in rs.PRECISION] else 1
    took = sum(v for s, v in rs.estimate().items() if s[:-1] in sections and s[-1] == str(k))
    print('Préparation du jeu (quelques minutes si le code a changé)...', flush=True)
    exe = build()
    print('Mesures' + (f' : environ {clock(took)}' if took and not opt.seul else '') + '. Ctrl+C pour arrêter.', flush=True)
    res = stamp(run(exe, sections, opt), opt)
    p = save(res, f'{now}_{"rapide" if quick else "-".join(sections) if len(sections) < 4 else "complet"}')
    print(f'\nRésultats : {p}\nPour les voir : python research/tools/lab.py page (ou export, pour un fichier à envoyer)')
    if what[0] == 'intensif' and (bad := heavy(exe)):
        sys.exit(f'tests lourds en echec : {", ".join(bad)}')


if __name__ == '__main__':
    main()
