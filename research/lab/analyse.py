"""Analyse des mesures du labo : force des armes, effets des bonus, verdicts, comparaison de deux versions, accord avec les parties
de vrais joueurs. Aucune page ici : `results.py` prepare ce que la page montre."""
import collections
import json
import math
import re
import statistics as st
from pathlib import Path

import game

ROOT = Path(__file__).resolve().parents[2]
REAL = ROOT / 'notes/lab/replays'
# rythme voulu pour un personnage sans Chance : un objet special toutes les 90 a 120 s
WANT = (90, 120)
# ecart sans importance autour de ce rythme
NEAR = 1.2
# faibles expres : elles figent les ennemis, ce qui aide a finir un stage mais pas a faire un gros score
WANTED = {'ice_rod', 'ether'}
WORD = {'bug': 'à corriger', 'alerte': 'à vérifier', 'fort': 'trop fort', 'faible': 'trop faible', 'info': 'à savoir'}
ORDER = {k: i for i, k in enumerate(WORD)}
PLAYER = {('debutant', 'en route'): 'débutant en cours d\'aventure', ('moyen', 'en route'): 'joueur moyen en cours d\'aventure', ('moyen', 'complet'): 'joueur moyen qui a tout acheté', ('expert', 'heros'): 'expert, tout acheté, difficulté Héros'}
N = game.names()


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


def median(v):
    v = [x for x in v if x > 0]
    return st.median(v) if v else 1.0


# ---------------------------------------------------------------- armes
def power(res):
    """Une ligne par arme et par etat (« 1 » a « 4 », « cap », « libre ») : degats par seconde de chaque situation."""
    if 'power' not in res:
        return []
    d = res['power']['data']
    k = {m: i for i, m in enumerate(d['metrics'])}
    out = []
    for r in d['rows']:
        s = r['scenes']
        col = lambda scene, m: M(x[k[m]] for x in s[scene])
        out.append({'id': r['id'], 'state': r['state'], 'near': r['near'], 'reach': r['reach'], 'zone': r['zone'], 'foule': col('foule', 'dps'), 'boss': col('boss', 'boss'), 'melee': col('boss_foule', 'boss'),
                    'melee_tout': col('boss_foule', 'dps'), 'cible': col('cible', 'dps'), 'bosses': [x[k['boss']] for x in s['boss']], **{m: col('foule', m).m for m in ('hits', 'crit', 'volley', 'held', 'taken')}})
    return out


def top(rows):
    """L'arme au dernier niveau, sans bonus."""
    out = {}
    for r in rows:
        if r['state'].isdigit() and (r['id'] not in out or int(r['state']) > int(out[r['id']]['state'])):
            out[r['id']] = r
    return out


def groups(ids):
    """Armes de base et fusions : chacune se compare aux siennes."""
    fusion = {w['id']: w['fusion'] for w in game.facts()['weapons']}
    return [('fusions' if f else 'armes de base', [i for i in ids if fusion.get(i) == f]) for f in (False, True)]


def hint(what, factor, goal):
    """Changement qui ramenerait la mesure dans la norme : a regler sur le banc, puis a mesurer."""
    return f' ; piste : {what} x{factor:.2f} ({goal})'


def weapon_findings(rows):
    f, best = [], top(rows)
    if len(best) < 30:
        return f
    for group, ids in groups(best):
        mid = {k: median(best[i][k].m for i in ids) for k in ('foule', 'boss')}
        for i in ids:
            r, n = best[i], name('weapon', i)
            foule, boss = (100 * r[k].m / mid[k] for k in ('foule', 'boss'))
            rank, err = math.sqrt(foule * boss), math.hypot(r['foule'].rel, 0.05)
            what = f'foule {foule:.0f} %, boss {boss:.0f} % de la médiane des {group}'
            if rank * (1 - err) > 150 and i != 'master_sword':
                f.append(('fort', 'Armes', f'{n} au-dessus du lot', what + hint('dégâts', 125 / rank, 'environ 125 %'), i, (foule, boss, 125 / rank)))
            elif rank * (1 + err) < 62 and i not in WANTED:
                f.append(('faible', 'Armes', f'{n} en dessous du lot', what + hint('dégâts', 80 / rank, 'environ 80 %'), i, (foule, boss, 80 / rank)))
            for a, b, where, other in ((boss, foule, 'au boss', 'dans la foule'), (foule, boss, 'dans la foule', 'au boss')):
                if a > 230 and rank <= 150 and i != 'master_sword':
                    f.append(('fort', 'Armes', f'{n} : très au-dessus {where}', f'{a:.0f} % de la médiane des {group}, contre {b:.0f} % {other}', i))
            for k, where in (('foule', 'dans la foule'), ('boss', 'à un boss'), ('cible', 'sur une cible')):
                if r[k].m <= 0:
                    f.append(('bug', 'Armes', f'{n} ne fait aucun dégât {where}', 'au dernier niveau, sans bonus', i))
    by = collections.defaultdict(dict)
    for r in rows:
        by[r['id']][r['state']] = r
    for i, s in by.items():
        lv = sorted((k for k in s if k.isdigit()), key=int)
        for a, b in zip(lv, lv[1:]):
            g = {k: s[b][k].m / s[a][k].m - 1 if s[a][k].m else 0 for k in ('foule', 'boss', 'cible')}
            txt = f"foule {g['foule']:+.0%}, boss {g['boss']:+.0%}, cible {g['cible']:+.0%}"
            if max(g.values()) < 0.03:
                worse = min(g.values()) < -0.05
                f.append(('bug' if worse else 'faible', 'Niveaux', f"{name('weapon', i)} : niveau {b} " + ('affaiblit l\'arme' if worse else 'presque sans effet sur les dégâts'), txt, i))
            elif g['cible'] < -0.1 and g['boss'] < -0.1:
                f.append(('info', 'Niveaux', f"{name('weapon', i)} : le niveau {b} frappe moins fort une cible seule", txt, i))
    for w in game.facts()['weapons']:
        if w['id'] in best and w['source'] in best:
            a, b = best[w['source']], best[w['id']]
            x, y = b['foule'].m / max(a['foule'].m, 1e-9), b['boss'].m / max(a['boss'].m, 1e-9)
            if math.sqrt(x * y) < 1.25:
                f.append(('faible', 'Fusions', f"{w['name']} n'apporte presque rien", f"foule x{x:.2f}, boss x{y:.2f} par rapport à {name('weapon', w['source'])}", w['id']))
    return f


# ---------------------------------------------------------------- effet des bonus, duos
def bonus_name(b):
    return next((s['name'] for s in game.facts()['stats'] if s['id'] == b), None) or name('passive', b)


def link_findings(res):
    if 'links' not in res:
        return []
    d = res['links']['data']
    k = {m: i for i, m in enumerate(d['metrics'])}
    f, idle = [], collections.defaultdict(list)
    stats = {s['id'] for s in game.facts()['stats']}
    for r in d['rows']:
        base = r['values'][0]
        for b, v in list(zip(d['boosts'], r['values']))[1:]:
            g = [(x / y - 1) if y else 0.0 for x, y in zip(v, base)]
            if g[k['foule']] < -0.05 and g[k['cible']] < -0.05:
                f.append(('alerte', 'Bonus', f"{bonus_name(b)} affaiblit {name('weapon', r['id'])}", f"autour {g[k['foule']]:+.0%}, sur une cible {g[k['cible']]:+.0%}", r['id']))
            if b in stats and max(map(abs, g)) < 0.01:
                idle[b].append(r['id'])
    n = len(d['rows'])
    if n > 30:
        for b, who in sorted(idle.items(), key=lambda x: -len(x[1])):
            some = ', '.join(name('weapon', i) for i in who[:6]) + ('…' if len(who) > 6 else '')
            f.append(('info', 'Bonus', f"{bonus_name(b)} : aucun effet sur {len(who)} arme{'s' if len(who) > 1 else ''} sur {n}", some, None))
    return f


def duos(res):
    """Paires d'armes : degats ensemble, rapportes a la somme des deux seules : (arme, arme, foule, boss, degats, au boss)."""
    if 'duos' not in res:
        return []
    d = res['duos']['data']
    a = d['alone']
    return [(d['ids'][i], d['ids'][j], c / max(a[i][0] + a[j][0], 1e-9), b / max(a[i][1] + a[j][1], 1e-9), c, b) for i, j, c, b in d['pairs']]


# ---------------------------------------------------------------- objets passifs
def ratio(a, b):
    """Ecart en % entre deux series jouees avec les memes graines : rapport des sommes, erreur par retrait d'une graine. Une serie
    plus longue (mesure plus precise) : ses graines en plus n'ont pas de vis-a-vis, elles ne comptent pas."""
    f = lambda x, y: (sum(x) / sum(y) - 1) * 100 if sum(y) else 0.0
    n = min(len(a), len(b))
    a, b = a[:n], b[:n]
    r = M([f(a, b)])
    if n > 1:
        drop = [f(a[:k] + a[k + 1:n], b[:k] + b[k + 1:n]) for k in range(n)]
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
    return [('info', 'Objets', 'Sans effet net au combat : ' + ', '.join(idle), 'leur intérêt est ailleurs : vie, vitesse, expérience', None)] if idle else []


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
            f.append(('faible', 'Stages', 'Plus aucun danger en Normal une fois tout acheté', f"au pire {max(x['falls'].m for _, x in seq):.1f} chute par partie (joueur moyen, tout le jeu acheté)", None))
            continue
        for i, (r, x) in enumerate(seq):
            for q, y in seq[:max(0, i - 1)]:
                gap = y['falls'].m - x['falls'].m
                if gap > 2 * math.hypot(x['falls'].se, y['falls'].se) + 1.5:
                    f.append(('info', 'Stages', f"{r['name']} plus facile que {q['name']}, qui vient avant", f"{x['falls'].m:.1f} chutes contre {y['falls'].m:.1f} ({PLAYER[who]})", None))
                    break
            for k, b in (('mid', 'boss'), ('final', 'last')):
                v = x[k]
                if v.v and v.m < 6:
                    f.append(('faible', 'Boss', f"{name('enemy', x[b])} tombe en {v.m:.0f} s", f"{r['name']}, {PLAYER[who]}", None))
                elif v.v and v.m - 2 * v.se > max(90 if who[1] == 'heros' else 60, 1.4 * median([y[k].m for _, y in seq if y[k].v])):
                    f.append(('fort', 'Boss', f"{name('enemy', x[b])} tient {v.m:.0f} s", f"{r['name']}, {PLAYER[who]}" + hint('vie du boss', 60 / v.m, 'environ 60 s'), None))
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
            f.append(('fort', 'Butin', f"{r['name']} : beaucoup d'objets", what, None))
        elif every(n + se) > WANT[1] * NEAR:
            f.append(('faible', 'Butin', f"{r['name']} : peu d'objets", what, None))
    return f


# ---------------------------------------------------------------- vraies parties
_real = [None, None]


def real():
    """Bilans des vrais joueurs (notes/lab/replays/*.trace), s'ils sont la."""
    files = sorted(REAL.glob('*.trace'))
    if _real[0] != files:
        _real[:] = files, [json.loads(p.read_text(encoding='utf8')) for p in files]
    return _real[1]


def true_power(kind):
    """Force de chaque arme chez les vrais joueurs (`foule` ou `boss`) : degats par seconde ou elle est portee, corriges de la partie
    (joueur, stage, objets). Modele log(debit) = partie + arme, par moindres carres. Rend {arme: (force, parties)}."""
    into = collections.defaultdict(list)
    for w in game.facts()['weapons']:
        if w['source']:
            into[w['source']].append(w['id'])
    G, H = collections.defaultdict(list), collections.defaultdict(list)
    for g, t in enumerate(real()):
        W = {w['id']: w for w in t['weapons']}

        def end(i):
            """Une arme s'arrete quand sa fusion la remplace."""
            return next((end(f) - W[f]['secs'] for f in into[i] if f in W), t['secs'])

        for i, w in W.items():
            b = end(i)
            a = max(0, b - w['secs'])
            if kind == 'boss':
                secs, dmg = sum(max(0, min(b, x['at'] + x['secs']) - max(a, x['at'])) for x in t['bosses']), w['boss']
            else:
                secs, dmg = w['secs'], w['damage'] - w['boss']
            if secs >= 8:
                y, p = math.log(max(dmg / secs, 0.5)), min(secs, 60)
                G[g].append((i, y, p))
                H[i].append((g, y, p))
    a, b = collections.defaultdict(float), collections.defaultdict(float)
    for _ in range(200):
        for g, L in G.items():
            a[g] = sum(p * (y - b[w]) for w, y, p in L) / sum(p for *_, p in L)
        for w, L in H.items():
            b[w] = sum(p * (y - a[g]) for g, y, p in L) / sum(p for *_, p in L)
    return {w: (math.exp(b[w]), len(L)) for w, L in H.items()}


def agreement(rows):
    """Le banc classe-t-il les armes comme les parties de vrais joueurs ? Accord de rang (1 : le meme ordre, 0 : aucun rapport), par
    situation et par groupe ; None sans assez de parties."""
    if len(real()) < 20:
        return None
    best, out = top(rows), []
    rank = lambda v: [sorted(v).index(x) for x in v]
    for scene in ('foule', 'boss'):
        T = true_power(scene)
        for group, ids in groups(best):
            ids = [i for i in ids if i in T and T[i][1] >= 6]
            if len(ids) > 7:
                x, y = [best[i][scene].m for i in ids], [T[i][0] for i in ids]
                out.append({'scene': scene, 'group': group, 'n': len(ids), 'rank': round(st.correlation(rank(x), rank(y)), 2), 'dots': [[i, round(a, 1), round(b, 1)] for i, a, b in zip(ids, x, y)]})
    return {'games': len(real()), 'rows': out} if out else None


# ---------------------------------------------------------------- anomalies
def bug_findings(res):
    f = []
    if 'bugs' not in res:
        return f
    d = res['bugs']['data']
    f += [('bug', 'Plantage', m, tag, None) for tag, m in d['crashes']]
    f += [('bug', 'Replays', 'Partie qui ne se rejoue pas à l\'identique', x, None) for x in d['replays']]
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
        f.append(('alerte', 'Anomalie', f'{kind} : {L[0][0]}', f"{len(L)} fois ; par exemple {L[0][1]}", None))
    if lost:
        n = sum(map(len, lost.values()))
        f.append(('info', 'Boss', 'Un joueur qui ne fait que fuir sème les boss (plus de 900 px)', f"{n} fois en {d['games']} parties : {', '.join(name('enemy', k) for k in lost)}", None))
    live = {}
    for c in d['cheese']:
        live.setdefault(c['pilot'], {})[c['map']] = c
    novice = live.get('debutant', {})
    for p, maps in live.items():
        if p in ('expert', 'moyen', 'debutant', 'ascete', 'casseur'):
            continue
        for m, c in maps.items():
            if c['won'] or c['secs'] > 1.15 * novice[m]['secs']:
                f.append(('alerte', 'Faille', f"« {p.replace('_', ' ')} » survit {c['secs']:.0f} s sur {name('map', m)}", f"un débutant : {novice[m]['secs']:.0f} s ; victoires : {c['won']} sur {c['runs']}", None))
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
            f.append(('info', 'Données', x[0].upper() + x[1:], '', None))
    return f + [('info', 'Données', f"{k[0].upper() + k[1:]} plus basse qu'au stage d'avant" if 'vie' in k else f"{k[0].upper() + k[1:]} plus bas qu'au stage d'avant", ' ; '.join(v), None) for k, v in drops.items()]


def findings(res):
    """Verdicts : (sorte, domaine, titre, detail, arme concernee ou None), et pour une arme loin de la mediane (foule %, boss %, piste)."""
    f = weapon_findings(power(res)) + link_findings(res) + item_findings(items(res)) + stage_findings(stage_rows(res)) + loot_findings(loot(res)) + bug_findings(res)
    fr = lambda s: re.sub(r'\bx(?=\d)', '×', re.sub(r'(?<=\d)\.(?=\d)', ',', s))
    return sorted(((k, area, fr(title), fr(detail), *rest) for k, area, title, detail, *rest in f), key=lambda x: ORDER[x[0]])


# ---------------------------------------------------------------- comparaison
STATE = {'cap': 'bonus au maximum', 'libre': 'sans maximum'}


def heroes(res, facts):
    """Personnages et lots : degats/s du personnage avec son arme de depart, ecart (%) avec la meme arme sans bonus, coeurs utiles.
    Un lot : ecart moyen sur toutes les armes de depart."""
    d = res['heroes']['data']
    bare = dict(zip(d['arms'], d['bare']))
    gap = lambda runs, k, i: ratio([x[i] for x in runs], [x[i] for x in bare[k]]).m
    look = {c['id']: c for c in facts['chars']}, {s['id']: s for s in facts['sets']}
    out = []
    for c in d['chars']:
        who = look[0].get(c['id'], {'name': c['id'], 'icon': 'link'})
        out.append({'id': c['id'], 'set': False, 'name': who['name'], 'icon': who['icon'], 'weapon': name('weapon', c['weapon']), 'hearts': c['hearts'],
                    **{m: round(st.mean(x[i] for x in c['runs']), 1) for i, m in enumerate(d['metrics'])}, 'gain': round(st.mean(gap(c['runs'], c['weapon'], i) for i in (0, 1)), 1)})
    for s in d['sets']:
        who = look[1].get(s['id'], {'name': s['id'], 'icon': 'link'})
        out.append({'id': 'custom.' + s['id'], 'set': True, 'name': who['name'], 'icon': who['icon'], 'hearts': round((s['hearts'] / d['hearts'] - 1) * 100, 1),
                    **{m: round(st.mean(gap(x, k, i) for x, k in zip(s['runs'], d['arms'])), 1) for i, m in enumerate(('foule', 'boss'))}})
    return out


def compare(new, old):
    """Ce qui a change au-dela du hasard : (domaine, nom, mesure, avant, apres, ecart %). Memes graines des deux cotes : les parties se
    comparent deux a deux."""
    out = []

    def add(area, who, what, a, b):
        a, b = list(a), list(b)
        if not a or not b:
            return
        n = min(len(a), len(b))
        r = ratio(b, a)
        x, y = st.mean(a[:n]), st.mean(b[:n])
        # deux ou trois parties disent mal leur propre hasard, une seule n'en dit rien : il faut un ecart plus net
        if x and abs(r.m) >= (5 if n > 1 else 10) and abs(r.m) > (2.5 if n > 3 else 5) * r.se:
            out.append((area, who, what, x, y, r.m))

    def rows(res):
        d = res.get('power', {}).get('data')
        return ({(r['id'], r['state']): r['scenes'] for r in d['rows']}, d['metrics']) if d else ({}, [])

    (a, ma), (b, mb) = rows(old), rows(new)
    for k in b:
        if k not in a:
            continue
        for scene, m, label in (('foule', 'dps', 'dans la foule'), ('boss', 'boss', 'au boss, seul à seul'), ('boss_foule', 'boss', 'au boss, dans la foule'), ('cible', 'dps', 'sur une cible')):
            add('Armes', f"{name('weapon', k[0])} · {STATE.get(k[1], 'niveau ' + k[1])}", 'dégâts/s ' + label, (x[ma.index(m)] for x in a[k][scene]), (x[mb.index(m)] for x in b[k][scene]))

    def cells(res):
        d = res.get('items', {}).get('data')
        return {c['id']: {m: [x[i] for x in c['runs']] for i, m in enumerate(d['metrics'])} for c in d['cells']} if d else {}

    a, b = cells(old), cells(new)
    label = {'dps': 'dégâts/s autour', 'boss_dps': 'dégâts/s sur une cible', 'kills': 'vaincus/min', 'taken': 'dégâts subis', 'rupees': 'rubis/min'}
    for k in b:
        for m in label:
            if k in a and m in a[k]:
                add('Objets', name('passive', k), label[m], a[k][m], b[k][m])
    a, b = ({c['id']: c for c in r['heroes']['data']['chars']} if 'heroes' in r else {} for r in (old, new))
    for k in b.keys() & a.keys():
        if a[k]['weapon'] == b[k]['weapon']:
            for i, m in enumerate(('dégâts/s dans la foule', 'dégâts/s au boss', 'dégâts/s au départ')):
                add('Personnages', name('char', k), m, (x[i] for x in a[k]['runs']), (x[i] for x in b[k]['runs']))
    fields = {'niveau à 9 min': lambda t: at_minute(t, 9), 'chutes': lambda t: t['falls'], 'vaincus/min': lambda t: t['kills'], 'objets spéciaux/min': lambda t: special(t) / t['secs'] * 60,
              'décor cassé/min': lambda t: t['broken'], 'rubis/min': lambda t: t['gained'] / t['secs'] * 60, 'coups reçus/min': lambda t: t['hurts']}
    for sec, area in (('games', 'Stages'), ('loot', 'Butin')):
        a, b = games(old, sec), games(new, sec)
        for k in b:
            if k in a:
                for n, fn in fields.items():
                    add(area, f"{name('map', k[0])} · {k[1]} · " + (f'Chance {k[2]:+.0%}' if sec == 'loot' else f'profil {k[2]}'), n, map(fn, a[k]), map(fn, b[k]))
    return sorted(out, key=lambda x: (x[0], -abs(x[5])))


if __name__ == '__main__':
    # verification : une mesure plus courte des memes parties ne montre aucun ecart ; un vrai ecart se voit
    one = [100.0, 130.0, 80.0, 110.0, 95.0, 120.0]
    assert ratio(one[:3], one).m == 0 and abs(ratio([x * 1.2 for x in one], one).m - 20) < 1e-9
    res = lambda k, n: {'power': {'data': {'metrics': ['dps', 'boss'], 'rows': [{'id': 'bow', 'state': '1', 'scenes': {s: [[x * k, x * k] for x in one[:n]] for s in ('foule', 'boss', 'boss_foule', 'cible')}}]}}}
    assert compare(res(1, 3), res(1, 6)) == []
    assert [round(x[5]) for x in compare(res(1.2, 3), res(1, 6))] == [20] * 4
    print('ok')
