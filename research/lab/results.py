"""Resultats du labo ranges dans notes/lab : ce que la page montre d'une mesure, ou de la plus recente de chaque chose, et la page
d'un seul fichier a garder ou a envoyer (`export`)."""
import base64
import json
import re
import statistics as st
from datetime import datetime
from pathlib import Path

import analyse as an
import game

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).parent
OUT = ROOT / 'notes/lab'
# partie du labo -> (section du banc, nom affiche, secondes en precision normale tant qu'aucune mesure ne les donne)
PARTS = {
    'armes': ('power', 'DPS des armes', 90),
    'bonus': ('links', 'Effet des bonus', 40),
    'duos': ('duos', 'Duos d\'armes', 80),
    'objets': ('items', 'Objets en partie', 120),
    'stages': ('games', 'Stages et boss', 900),
    'butin': ('loot', 'Butin', 300),
    'anomalies': ('bugs', 'Bugs et abus', 180),
    'personnages': ('chars', 'Personnages et lots', 900),
    'habitudes': ('habits', 'Joueurs simulés contre vrais joueurs', 300),
}
SECTIONS = {k: v[0] for k, v in PARTS.items()}
LABEL = {k: v[1] for k, v in PARTS.items() if k != 'habitudes'}
ALL = [k for k in LABEL if k != 'personnages']
# parties ou l'on peut ne choisir que quelques armes
ARMS = ('armes', 'bonus', 'duos')
# precision : (nom, graines au moins et au plus, parties de la chasse aux bugs)
PRECISION = [('Rapide', '2,3', 36), ('Normale', '3,8', 144), ('Fine', '8,16', 144)]


# ---------------------------------------------------------------- fichiers
_cache = {}


def load(p):
    t = p.stat().st_mtime
    if _cache.get(p, (0,))[0] != t:
        _cache[p] = (t, json.loads(p.read_text(encoding='utf8')))
    return _cache[p][1]


def runs():
    """Mesures rangees, de la plus recente a la plus ancienne ; pas les comparaisons (autres donnees), ni celles de l'ancien labo."""
    known = set(SECTIONS.values())
    files = sorted((p for p in OUT.glob('20*.json') if not re.search(r'_(essai|avant|apres)$', p.stem)), key=lambda p: p.name, reverse=True)
    return [p for p in files if known & load(p).keys()]


def sections(res):
    back = {v: k for k, v in SECTIONS.items()}
    return [back[k] for k in res if k in back]


def measured(res):
    """Nombre d'armes vraiment mesurees (une mesure de quelques armes ne donne pas de moyenne)."""
    return len({r['id'] for r in res['power']['data']['rows']}) if 'power' in res else 0


def history():
    out = []
    for p in runs():
        res = load(p)
        m = res['meta']
        only = [an.name('weapon', w) for w in m.get('seul', '').split(',') if w and f'weapon.{w}.name' in an.N]
        out.append({'id': p.stem, 'date': taken(res), 'sections': sections(res), 'graines': m['graines'], 'seul': only or (['mesure partielle'] if m.get('seul') else []), 'secs': sum(v['secs'] for k, v in res.items() if k != 'meta')})
    return out


def estimate():
    """Secondes par partie et par precision, d'apres les dernieres mesures completes."""
    out = {}
    for s in LABEL:
        key, _, guess = PARTS[s]
        for k, (_, seeds, _) in enumerate(PRECISION):
            known = next((r[key]['secs'] for r in map(load, runs()) if key in r and r['meta']['graines'] == seeds and not r['meta'].get('seul')), None)
            out[f'{s}{k}'] = known or guess * (0.4, 1, 2.2)[k]
    return out


# ---------------------------------------------------------------- ce que la page montre
_views = {}


def view(only=None):
    """Une mesure precise, ou la plus recente de chaque chose. Refait quand un fichier change."""
    now = (tuple((p.name, p.stat().st_mtime) for p in runs()), game.source_time())
    if _views.get(only, (None,))[0] != now:
        _views[only] = (now, gather(only))
    return _views[only][1]


def pair(m, k=1):
    """Moyenne et incertitude (deux erreurs types), arrondies."""
    r = lambda v: round(v * k, 1 if v * k < 100 else 0)
    return [r(m.m), r(2 * m.se)]


def taken(res):
    return datetime.strptime(res['meta']['date'], '%Y-%m-%d %H:%M').timestamp()


def gather(only):
    res = [(taken(load(p)), load(p)) for p in runs() if only in (None, p.stem)]
    first = lambda key: next(((t, r) for t, r in res if key in r), (None, None))
    F = game.facts()
    out = {'dates': {}, 'power': None, 'links': None, 'duos': None, 'items': [], 'stages': [], 'loot': [], 'want': an.WANT, 'chars': [], 'findings': [], 'agreement': None}

    # armes : chaque ligne vient de la mesure la plus recente qui l'a
    rows, when = {}, 0
    for t, r in res:
        for x in an.power(r):
            rows.setdefault((x['id'], x['state']), dict(x, when=t))
    if rows:
        t, r = first('power')
        d = r['power']['data']
        when = max(x['when'] for x in rows.values())
        out['dates']['armes'] = when
        out['power'] = {
            'bosses': d['bosses'], 'spots': d['spots'], 'secs': d['secs'], 'stale': game.source_time() > when,
            'rows': [{'id': x['id'], 'state': x['state'], 'near': x['near'], 'tiles': round(x['zone']['tiles'], 1), 'edge': round(x['zone']['edge']), 'reach': x['reach'], 'bosses': [round(v, 1) for v in x['bosses']],
                      **{k: pair(x[k]) for k in ('foule', 'boss', 'melee', 'melee_tout', 'cible')}, 'hits': round(x['hits'], 1), 'crit': round(100 * x['crit']), 'volley': round(x['volley'], 1), 'held': round(100 * x['held']), 'taken': round(x['taken'])} for x in rows.values()],
        }
        out['agreement'] = an.agreement(list(rows.values()))
    t, r = first('links')
    if r:
        out['dates']['bonus'] = t
        out['links'] = r['links']['data']
    t, r = first('duos')
    if r:
        out['dates']['duos'] = t
        out['duos'] = [[a, b, round(100 * c - 100), round(100 * d - 100), round(x), round(y)] for a, b, c, d, x, y in an.duos(r)]
    t, r = first('items')
    if r:
        out['dates']['objets'] = t
        icon = {i['id']: i['icon'] for i in F['items']}
        # les lignes sans dessin sont des bonus seuls (+20 % de degats...), pour situer les objets
        good = lambda n: n[0].upper() + n[1:].replace('egats', 'égâts').replace('uree', 'urée')
        out['items'] = [{'id': x['id'], 'name': good(x['name']), 'icon': icon.get(x['id']), **{k: [round(x[k].m, 1), round(2 * x[k].se, 1)] for k in ('kills', 'dps', 'boss_dps', 'taken', 'rupees')}} for x in an.items(r)]
    t, r = first('games')
    if r:
        out['dates']['stages'] = t
        for s in an.stage_rows(r):
            who = [k for k in (('moyen', 'en route'), ('moyen', 'complet'), ('expert', 'heros')) if k in s]
            foe = lambda k: next((F['foes'].get(s[w][k]) for w in who if s[w][k]), None)
            out['stages'].append({'id': s['map'], 'name': s['name'], 'boss': foe('boss'), 'last': foe('last'), 'who': {k[1]: {'falls': round(s[k]['falls'].m, 1), 'mid': round(s[k]['mid'].m), 'final': round(s[k]['final'].m), 'level': round(s[k]['level'].m, 1)} for k in who}})
    t, r = first('loot')
    if r:
        out['dates']['butin'] = t
        out['loot'] = [{'id': x['map'], 'name': x['name'], 'secs': round(an.every(x['expert', 0.0]['found'].m))} for x in an.loot(r) if ('expert', 0.0) in x]
    seen, look = {}, {c['id']: c for c in F['chars']} | {f"custom.{s['id']}": s for s in F['sets']}
    for t, r in res:
        for c in r.get('chars', {}).get('data', {}).get('cells', []):
            if c['id'] not in seen and len(c['runs']) > 3:
                k = [round(st.mean(v), 1) for v in zip(*c['runs'])]
                who = look.get(c['id'], {'name': 'Sans lot' if c['id'] == 'custom.' else c['id'], 'icon': 'link'})
                seen[c['id']] = {'id': c['id'], 'set': c['id'].startswith('custom'), 'name': who['name'], 'icon': who['icon'], 'weapon': an.name('weapon', c['weapon']), 'kills': k[0], 'taken': k[1], 'falls': k[2], 'level': k[3]}
                out['dates'].setdefault('personnages', t)
    out['chars'] = list(seen.values())
    # verdicts : tout ce que la mesure (ou l'ensemble des plus recentes) permet de dire
    merged = {}
    for _, r in res:
        for k, v in r.items():
            if k != 'power' or measured(r) > 30:
                merged.setdefault(k, v)
    if merged.keys() - {'meta', 'chars', 'habits'}:
        out['dates']['verdicts'] = res[0][0]
        out['findings'] = [{'kind': k, 'area': a, 'title': n, 'detail': d, 'id': w, 'far': far[0] if far else None} for k, a, n, d, w, *far in an.findings(merged)]
        out['checked'] = 'bugs' in merged
    return out


def versus(new, old):
    """Ce qui a change au-dela du hasard entre deux mesures rangees."""
    book = {p.stem: p for p in runs()}
    rows = an.compare(load(book[new]), load(book[old]))
    return [{'area': a, 'who': w, 'what': m, 'old': round(x, 1), 'new': round(y, 1), 'gap': round(d)} for a, w, m, x, y, d in rows]


# ---------------------------------------------------------------- page d'un seul fichier
def export(pics, dest, only=None):
    """La page du labo avec ses resultats et ses images, dans un seul fichier : s'ouvre partout, sans le labo (ni banc en direct)."""
    V, F = view(only), dict(game.facts())
    seen = {c['icon'] for c in V['chars']}
    F['chars'], F['sets'] = [], []
    icons = {i['icon'] for k in ('weapons', 'items', 'bosses') for i in F[k]} | seen | {f['icon'] for f in F['foes'].values()} | {'chest_big/closed', 'icon_triforce_full/0', 'link/walk_down', 'link/idle_down'}
    images = {i: 'data:image/webp;base64,' + base64.b64encode(p).decode() for i in sorted(icons) if (p := pics.get(*i.split('/')))}
    word = 'data:image/png;base64,' + base64.b64encode(pics.word('Le Labo')).decode()
    data = {'setup': {**F, 'sections': LABEL, 'history': [h for h in history() if only in (None, h['id'])]}, 'view': V, 'pics': images}
    page = (HERE / 'page.html').read_text(encoding='utf8')
    page = page.replace('/word?t=Le%20Labo', word).replace('src="/icon/link/walk_down"', f'src="{images["link/walk_down"]}"').replace('<link rel="icon" href="/icon/icon_triforce_full/0">', '')
    page = page.replace('<link rel="stylesheet" href="/page.css">', f"<style>{(HERE / 'page.css').read_text(encoding='utf8')}</style>")
    code = json.dumps(data, ensure_ascii=False, separators=(',', ':')).replace('</', '<\\/')
    script = (HERE / 'page.js').read_text(encoding='utf8')
    page = re.sub(r'<script src="/bench\.js"></script>\s*<script src="/page\.js"></script>', lambda _: f'<script>window.STATIC={code}</script>\n<script>{script}</script>', page)
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(page, encoding='utf8')
    return dest


def export_name():
    return OUT / f'{datetime.now():%Y-%m-%d_%Hh%M}_page.html'
