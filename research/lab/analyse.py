"""Analyse des resultats du labo : indices, verdicts, comparaison de deux versions. Le rapport HTML est dans report.py."""
import json
import math
import re
import statistics as st
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCENES = ['cible_30', 'cible_90', 'cible_160', 'anneau', 'debut', 'milieu', 'fin', 'boss_milieu', 'boss_fin']
# rythme voulu pour un personnage sans Chance : un objet special toutes les 90 a 120 s
WANT = (90, 120)
# ecart sans importance autour de ce rythme
NEAR = 1.2
# faibles expres : elles figent les ennemis, ce qui aide a finir un stage mais pas a faire un gros score
WANTED = {'ice_rod', 'ether'}
WORD = {'bug': 'à corriger', 'alerte': 'à vérifier', 'fort': 'trop fort', 'faible': 'trop faible', 'info': 'à savoir'}
ORDER = {k: i for i, k in enumerate(WORD)}
PLAYER = {('debutant', 'en route'): 'débutant en cours d\'aventure', ('moyen', 'en route'): 'joueur moyen en cours d\'aventure', ('moyen', 'complet'): 'joueur moyen qui a tout acheté', ('expert', 'heros'): 'expert, tout acheté, difficulté Héros'}


def names():
    s = (ROOT / 'data/lang/fr.ron').read_text(encoding='utf8')
    return dict(re.findall(r'"((?:weapon|passive|map|enemy|char|custom)\.[A-Za-z_0-9]+(?:\.(?:name|desc))?)": "([^"]+)"', s))


N = names()


def name(kind, i):
    return N.get(f'{kind}.{i}.name') or N.get(f'{kind}.{i}') or i.replace('_', ' ')


class M:
    """Moyenne et erreur type."""

    def __init__(self, vals):
        self.v = list(vals)
        self.m = st.mean(self.v) if self.v else 0.0
        self.se = st.stdev(self.v) / len(self.v) ** 0.5 if len(self.v) > 1 else 0.0

    @property
    def rel(self):
        return self.se / abs(self.m) if self.m else 0.0


def geo(*ms):
    """Moyenne geometrique de plusieurs mesures : (valeur, erreur relative)."""
    if not ms or any(not m or m.m <= 0 for m in ms):
        return 0.0, 0.0
    return math.exp(sum(math.log(m.m) for m in ms) / len(ms)), math.sqrt(sum(m.rel ** 2 for m in ms)) / len(ms)


def median(v):
    v = [x for x in v if x > 0]
    return st.median(v) if v else 1.0


# ---------------------------------------------------------------- armes
def weapons(res):
    if 'arms' not in res:
        return {}
    d = res['arms']['data']
    cells = {(c['id'], c['scene']): {m: M(r[i] for r in c['runs']) for i, m in enumerate(d['metrics'])} for c in d['cells']}
    out = {}
    for w in d['weapons']:
        g = lambda s, m: cells.get((w['id'], s), {}).get(m)
        if not g('milieu', 'dps'):
            continue
        r = dict(w, name=name('weapon', w['id']))
        r['foule'], r['foule_e'] = geo(g('milieu', 'kills'), g('fin', 'kills'))
        r['boss'], r['boss_e'] = geo(g('boss_milieu', 'boss_dps'), g('boss_fin', 'boss_dps'))
        r['debut'] = g('debut', 'kills').m if g('debut', 'kills') else None
        r['dps'] = {s: g(s, 'boss_dps' if 'boss' in s else 'dps').m for s in SCENES if g(s, 'dps')}
        r['taken'] = st.mean([g('milieu', 'taken').m, g('fin', 'taken').m])
        r['useful'] = st.mean([g('milieu', 'useful').m, g('fin', 'useful').m])
        r['reach'], r['held'], r['volley'] = (g('fin', k).m for k in ('reach95', 'held', 'volley'))
        out[w['id']] = r
    base = [r for r in out.values() if not r['fusion']]
    fus = [r for r in out.values() if r['fusion']]
    for r in out.values():
        for k in ('foule', 'boss'):
            r[k + '_i'] = 100 * r[k] / median([b[k] for b in (base or fus)])
            # verdict entre armes du meme rang
            r[k + '_g'] = 100 * r[k] / median([b[k] for b in (fus if r['fusion'] else base)])
        r['global'] = math.sqrt(r['foule_i'] * r['boss_i'])
        r['rang'] = math.sqrt(r['foule_g'] * r['boss_g'])
        r['err'] = math.sqrt(r['foule_e'] ** 2 + r['boss_e'] ** 2) / 2 * r['rang']
    return out


def gain(r, a):
    """Gain d'une fusion sur son arme d'origine : (global, foule, boss)."""
    x, y = r['foule'] / max(a['foule'], 1e-9), r['boss'] / max(a['boss'], 1e-9)
    return math.sqrt(x * y), x, y


def levels(res):
    out = {}
    for w, l, ring, lone in res.get('levels', {}).get('data', []):
        out.setdefault(w, []).append((l, ring, lone))
    return out


def hint(what, factor, goal):
    """Changement qui ramenerait la mesure dans la norme : a regler, puis a mesurer avec `comparer`."""
    return f' ; piste : {what} x{factor:.2f} ({goal})'


def weapon_findings(W, res):
    f = []
    for r in W.values():
        lo, hi = r['rang'] - 2 * r['err'], r['rang'] + 2 * r['err']
        group = 'fusions' if r['fusion'] else 'armes de base'
        fig = {'sec': 'arms', 'id': r['id']}
        what = f"foule {r['foule_g']:.0f} %, boss {r['boss_g']:.0f} % de la médiane des {group}"
        if lo > 135 and r['id'] != 'master_sword':
            f.append(('fort', 'Armes', f"{r['name']} au-dessus du lot", what + hint('dégâts', 125 / r['rang'], 'environ 125 %'), fig))
        elif hi < 72 and r['id'] not in WANTED:
            f.append(('faible', 'Armes', f"{r['name']} en dessous du lot", what + hint('dégâts', 80 / r['rang'], 'environ 80 %'), fig))
        for k, other, where in (('boss_g', 'foule_g', 'au boss'), ('foule_g', 'boss_g', 'dans la foule')):
            if r[k] > 220 and r['id'] != 'master_sword':
                f.append(('fort', 'Armes', f"{r['name']} : très au-dessus {where}", f"{r[k]:.0f} % de la médiane des {group}, contre {r[other]:.0f} % {'dans la foule' if k == 'boss_g' else 'au boss'}" + (hint('réglage `boss` de l\'arme', 180 / r[k], 'environ 180 %') if k == 'boss_g' else hint('dégâts', 180 / r[k], 'environ 180 %')), fig))
        for src in r['from']:
            if src in W:
                g, x, y = gain(r, W[src])
                if g < 1.25:
                    f.append(('faible', 'Fusions', f"{r['name']} n'apporte presque rien", f"x{g:.2f} par rapport à {W[src]['name']} (foule x{x:.2f}, boss x{y:.2f})"))
        zero = [s for s in ('cible_30', 'anneau', 'milieu') if r['dps'].get(s, 1) <= 0]
        if zero:
            f.append(('bug', 'Armes', f"{r['name']} ne fait aucun dégât", ', '.join(zero)))
    for w, rows in levels(res).items():
        for (_, a0, b0), (l1, a1, b1) in zip(rows, rows[1:]):
            ga, gb = a1 / a0 - 1 if a0 else 0, b1 / b0 - 1 if b0 else 0
            if ga > 0.03 and gb < -0.1:
                f.append(('info', 'Niveaux', f"{name('weapon', w)} : le niveau {l1} frappe moins fort une cible seule", f'foule {ga:+.0%}, cible seule {gb:+.0%}'))
            if max(ga, gb) < 0.03:
                worse = min(ga, gb) < -0.05
                f.append(('bug' if worse else 'faible', 'Niveaux', f"{name('weapon', w)} : niveau {l1} " + ('affaiblit l\'arme' if worse else 'presque sans effet sur les dégâts'), f'foule {ga:+.0%}, cible seule {gb:+.0%}'))
    return f


# ---------------------------------------------------------------- objets passifs
def ratio(a, b):
    """Ecart en % entre deux series jouees avec les memes graines : rapport des sommes, erreur par retrait d'une graine."""
    f = lambda x, y: (sum(x) / sum(y) - 1) * 100 if sum(y) else 0.0
    r, n = M([f(a, b)]), len(a)
    if n > 2:
        drop = [f(a[:k] + a[k + 1:], b[:k] + b[k + 1:]) for k in range(n)]
        mean = sum(drop) / n
        r.se = math.sqrt((n - 1) / n * sum((d - mean) ** 2 for d in drop))
    return r


def items(res):
    if 'items' not in res:
        return []
    d = res['items']['data']
    ref = d['cells'][0]['runs']
    out = []
    for c in d['cells'][1:]:
        r = {'id': c['id'], 'name': name('passive', c['id'])}
        for i, m in enumerate(d['metrics']):
            r[m] = ratio([a[i] for a in c['runs']], [b[i] for b in ref])
        out.append(r)
    return sorted(out, key=lambda r: -(r['dps'].m + r['boss_dps'].m))


def item_findings(I):
    idle = []
    for r in I:
        best = max((-r[m].m if m == 'taken' else r[m].m) - 2 * r[m].se for m in ('kills', 'dps', 'taken', 'rupees', 'boss_dps'))
        if best < 2:
            idle.append(r['name'])
    return [('info', 'Objets', 'Sans effet net au combat : ' + ', '.join(idle), 'leur intérêt est ailleurs : vie, vitesse, expérience')] if idle else []


# ---------------------------------------------------------------- parties
def special(t):
    return sum(t['picked'][6:])


def at_minute(t, n):
    return (t['level'] + [t['level'][-1] if t['level'] else 1] * 12)[n - 1]


def games(res, key='games'):
    last = 'luck' if key == 'loot' else 'profil'
    return {(g['tag']['map'], g['tag']['pilot'], g['tag'][last]): g['runs'] for g in res.get(key, {}).get('data', [])}


def stage_rows(res):
    G = games(res)
    rows = []
    for m in dict.fromkeys(k[0] for k in G):
        r = {'map': m, 'name': name('map', m)}
        for k, runs in G.items():
            if k[0] != m:
                continue
            f = lambda fn: M(fn(t) for t in runs)
            fights = [b for t in runs for b in t['bosses']]
            r[k[1:]] = {
                'falls': f(lambda t: t['falls']), 'won': f(lambda t: float(t['won'])), 'hurts': f(lambda t: t['hurts']), 'kills': f(lambda t: t['kills']),
                'level': f(lambda t: at_minute(t, 9)), 'lv3': f(lambda t: at_minute(t, 3)),
                'mid': M(b['secs'] for b in fights if not b['last'] and b['dead']), 'final': M(b['secs'] for b in fights if b['last'] and b['dead']),
                'lost': sum(1 for b in fights if not b['dead']), 'fights': len(fights),
                'boss': next((b['id'] for b in fights if not b['last']), ''), 'last': next((b['id'] for b in fights if b['last']), ''),
            }
        rows.append(r)
    return rows


def stage_findings(rows):
    f = []
    for who in (('moyen', 'en route'), ('moyen', 'complet'), ('expert', 'heros')):
        seq = [(r, r[who]) for r in rows if who in r]
        if who[1] == 'complet' and seq and max(x['falls'].m for _, x in seq) < 0.5:
            f.append(('faible', 'Stages', 'Plus aucun danger en Normal une fois tout acheté', f"au pire {max(x['falls'].m for _, x in seq):.1f} chute par partie (joueur moyen, tout le jeu acheté)"))
            continue
        for i, (r, x) in enumerate(seq):
            for q, y in seq[:max(0, i - 1)]:
                gap = y['falls'].m - x['falls'].m
                if gap > 2 * math.hypot(x['falls'].se, y['falls'].se) + 1.5:
                    f.append(('info', 'Stages', f"{r['name']} plus facile que {q['name']}, qui vient avant", f"{x['falls'].m:.1f} chutes contre {y['falls'].m:.1f} ({PLAYER[who]})"))
                    break
            for k, b in (('mid', 'boss'), ('final', 'last')):
                v = x[k]
                if v.v and v.m < 6:
                    f.append(('faible', 'Boss', f"{name('enemy', x[b])} tombe en {v.m:.0f} s", f"{r['name']}, {PLAYER[who]}"))
                elif v.v and v.m - 2 * v.se > max(90 if who[1] == 'heros' else 60, 1.4 * median([y[k].m for _, y in seq if y[k].v])):
                    f.append(('fort', 'Boss', f"{name('enemy', x[b])} tient {v.m:.0f} s", f"{r['name']}, {PLAYER[who]}" + hint('vie du boss', 60 / v.m, 'environ 60 s'), {'sec': 'games', 'id': r['map'], 'who': who, 'last': k == 'final'}))
    return f


# ---------------------------------------------------------------- butin
def loot(res):
    """Un objet special est rare (5 a 10 par partie) : son rythme se deduit du decor casse (toutes les parties du stage et
    du joueur, la Chance n'y change rien) et du taux mesure sur l'ensemble des stages, bien plus precis qu'un comptage."""
    G = games(res, 'loot')
    decor = lambda t: sum(t['dropped'][0][6:])
    other = lambda t: sum(t['dropped'][1][6:]) + sum(t['dropped'][2][6:])
    mins = lambda t: t['secs'] / 60
    total = lambda fn, L: sum(map(fn, L))
    lucks = sorted({k[2] for k in G})
    every_run = {l: [t for k, L in G.items() if k[2] == l for t in L] for l in lucks}
    rate = {l: total(decor, L) / max(1, total(lambda t: t['broken'] * mins(t), L)) for l, L in every_run.items()}
    freq = {l: total(other, L) / total(mins, L) for l, L in every_run.items()}
    picked = {l: total(special, L) / max(1, total(lambda t: decor(t) + other(t), L)) for l, L in every_run.items()}
    rows = []
    for m in dict.fromkeys(k[0] for k in G):
        r = {'map': m, 'name': name('map', m)}
        for who in dict.fromkeys(k[1] for k in G):
            runs = [t for l in lucks for t in G.get((m, who, l), [])]
            if not runs:
                continue
            broken = M(t['broken'] for t in runs)
            mine = M(other(t) / mins(t) for t in runs)
            for l in lucks:
                d, o = broken.m * rate[l], mine.m * freq[l] / max(1e-9, st.mean(freq.values()))
                found = M([(d + o) * picked[l]])
                found.se = math.hypot(broken.se * rate[l], mine.se) * picked[l]
                here = G.get((m, who, l), [])
                r[who, l] = {'broken': broken, 'rate': rate[l], 'decor': M([d]), 'other': M([o]), 'found': found, 'counted': total(special, here) / max(1e-9, total(mins, here)),
                             'hearts': M(t['picked'][3] / mins(t) for t in runs), 'share': total(lambda t: t['value'][0], runs) / max(1, total(lambda t: sum(t['value']), runs))}
        rows.append(r)
    return rows


def every(x):
    """Secondes entre deux objets, d'apres un rythme par minute."""
    return 60 / x if x > 0 else 999


def loot_findings(rows):
    f = []
    for r in rows:
        x = r.get(('expert', 0.0))
        if not x:
            continue
        n, se = x['found'].m, x['found'].se
        what = f'un toutes les {every(n):.0f} s sans Chance (voulu : {WANT[0]} à {WANT[1]} s)'
        # part du decor a changer pour tomber au milieu de la fourchette, les autres sources restant les memes
        goal = 60 / st.mean(WANT) * (x['decor'].m + x['other'].m) / n
        what += hint('objets spéciaux du décor de ce stage', max(0, goal - x['other'].m) / x['decor'].m, f'un toutes les {st.mean(WANT):.0f} s')
        if every(max(n - se, 0.01)) < WANT[0] / NEAR:
            f.append(('fort', 'Butin', f"{r['name']} : beaucoup d'objets", what, {'sec': 'loot', 'id': r['map']}))
        elif every(n + se) > WANT[1] * NEAR:
            f.append(('faible', 'Butin', f"{r['name']} : peu d'objets", what, {'sec': 'loot', 'id': r['map']}))
    return f


def real():
    """Bilans des vrais joueurs (notes/lab/replays/*.trace), s'ils sont la."""
    return [json.loads(p.read_text(encoding='utf8')) for p in sorted((ROOT / 'notes/lab/replays').glob('*.trace'))]


def who_or_where(T):
    """Decor casse par les vrais joueurs : part de l'ecart entre parties qui vient du stage (le reste : le joueur), et mediane
    par stage. Part ajustee : le hasard des petits groupes n'y compte pas."""
    T = [t for t in T if t['broken'] > 0 and t['secs'] > 400]
    by = {}
    for t in T:
        by.setdefault(t['map'], []).append(math.log(t['broken']))
    by = {k: v for k, v in by.items() if len(v) > 2}
    y = [x for v in by.values() for x in v]
    if len(y) < 20 or len(by) < 3:
        return None
    inside = sum((x - st.mean(v)) ** 2 for v in by.values() for x in v) / (len(y) - len(by))
    return {'stage': max(0.0, 1 - inside / st.variance(y)), 'n': len(y), 'by': {k: math.exp(st.median(v)) for k, v in by.items()}}


# ---------------------------------------------------------------- anomalies
def bug_findings(res):
    f = []
    if 'bugs' not in res:
        return f
    d = res['bugs']['data']
    f += [('bug', 'Plantage', m, tag) for tag, m in d['crashes']]
    f += [('bug', 'Replays', 'Partie qui ne se rejoue pas à l\'identique', x) for x in d['replays']]
    seen, lost = {}, {}
    for tag, odd in d['odd']:
        for o in odd:
            kind, detail = o.split('|', 1)
            if kind == 'boss perdu au loin':
                lost.setdefault(detail, []).append(tag)
                continue
            key = detail.split(' niveau')[0] if kind == 'arme muette' else '' if kind == 'intouchable' else re.sub(r'\d+(\.\d+)?', '#', detail)
            seen.setdefault((kind, key), []).append((detail, tag))
    for (kind, _), L in sorted(seen.items(), key=lambda x: -len(x[1])):
        f.append(('alerte', 'Anomalie', f'{kind} : {L[0][0]}', f"{len(L)} fois ; par exemple {L[0][1]}"))
    if lost:
        n = sum(map(len, lost.values()))
        f.append(('info', 'Boss', 'Un joueur qui ne fait que fuir sème les boss (plus de 900 px)', f"{n} fois en {d['games']} parties : {', '.join(name('enemy', k) for k in lost)}"))
    live = {}
    for c in d['cheese']:
        live.setdefault(c['pilot'], {})[c['map']] = c
    novice = live.get('debutant', {})
    for p, maps in live.items():
        if p in ('expert', 'moyen', 'debutant', 'ascete', 'casseur'):
            continue
        for m, c in maps.items():
            if c['won'] or c['secs'] > 1.15 * novice[m]['secs']:
                f.append(('alerte', 'Faille', f"« {p.replace('_', ' ')} » survit {c['secs']:.0f} s sur {name('map', m)}", f"un débutant : {novice[m]['secs']:.0f} s ; victoires : {c['won']} sur {c['runs']}"))
    return f + data_findings(d['data'])


def data_findings(L):
    """Relecture des donnees : noms du jeu a la place des identifiants, une seule ligne par sorte de baisse d'un stage au suivant."""
    f, drops = [], {}
    for x in L:
        m = re.fullmatch(r'(\w+) vient apres (\w+) mais baisse : (.+?) ([\d.]+) contre ([\d.]+)', x)
        if m:
            b, a, what, v, u = m.groups()
            drops.setdefault(what.replace('degats', 'dégâts'), []).append(f"{name('map', b)} {v} ({name('map', a)}, juste avant : {u})")
        else:
            f.append(('info', 'Données', x[0].upper() + x[1:], ''))
    return f + [('info', 'Données', f"{k[0].upper() + k[1:]} plus basse qu'au stage d'avant" if 'vie' in k else f"{k[0].upper() + k[1:]} plus bas qu'au stage d'avant", ' ; '.join(v)) for k, v in drops.items()]


def findings(res):
    """Verdicts : (sorte, domaine, titre, detail, ce que montre la fiche du resume ou None)."""
    f = weapon_findings(weapons(res), res) + item_findings(items(res)) + stage_findings(stage_rows(res)) + loot_findings(loot(res)) + bug_findings(res)
    return sorted(((*x, None)[:5] for x in f), key=lambda x: ORDER[x[0]])


# ---------------------------------------------------------------- comparaison
def compare(new, old):
    """Ce qui a change au-dela du hasard : (domaine, nom, mesure, avant, apres, ecart %)."""
    out = []

    def add(area, who, what, a, b):
        if a.m:
            d = (b.m / a.m - 1) * 100
            if abs(b.m - a.m) > 2.5 * math.hypot(a.se, b.se) and abs(d) >= 5:
                out.append((area, who, what, a.m, b.m, d))

    def cells(r, sec):
        d = r.get(sec, {}).get('data')
        return {(c['id'], c.get('scene', '')): {m: M(x[i] for x in c['runs']) for i, m in enumerate(d['metrics'])} for c in d['cells']} if d else {}

    label = {'dps': 'dégâts/s', 'boss_dps': 'dégâts/s au boss', 'kills': 'vaincus/min', 'taken': 'dégâts subis', 'rupees': 'rubis/min'}
    for sec, kind, area in (('arms', 'weapon', 'Armes'), ('items', 'passive', 'Objets')):
        a, b = cells(old, sec), cells(new, sec)
        for k in b:
            for m in label:
                if k in a and m in b[k]:
                    add(area, name(kind, k[0]), f'{label[m]} ({k[1]})' if k[1] else label[m], a[k][m], b[k][m])
    fields = {'niveau à 9 min': lambda t: at_minute(t, 9), 'chutes': lambda t: t['falls'], 'vaincus/min': lambda t: t['kills'], 'objets spéciaux/min': lambda t: special(t) / t['secs'] * 60,
              'décor cassé/min': lambda t: t['broken'], 'rubis/min': lambda t: t['gained'] / t['secs'] * 60, 'coups reçus/min': lambda t: t['hurts']}
    for sec, area in (('games', 'Stages'), ('loot', 'Butin')):
        a, b = games(old, sec), games(new, sec)
        for k in b:
            if k in a:
                for n, fn in fields.items():
                    add(area, f"{name('map', k[0])} · {k[1]} · " + (f'Chance {k[2]:+.0%}' if sec == 'loot' else f'profil {k[2]}'), n, M(map(fn, a[k])), M(map(fn, b[k])))
    return sorted(out, key=lambda x: (x[0], -abs(x[5])))
