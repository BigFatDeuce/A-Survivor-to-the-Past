"""Ce que la page du labo doit savoir du jeu : armes, objets, bonus, personnages, boutique, reliques, boss, stages. Lu dans data/,
refait des qu'un fichier change."""
import re
from pathlib import Path

import ron

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / 'data'
# caracteristiques, dans l'ordre d'affichage : (cle du nom, en pourcent) ; les premieres changent les degats
STATS = {'Might': ('might', 1), 'Area': ('area', 1), 'Cooldown': ('cooldown', 1), 'Amount': ('amount', 0), 'Speed': ('speed', 1), 'Duration': ('duration', 1), 'Luck': ('luck', 1),
         'MoveSpeed': ('move_speed', 1), 'MaxHp': ('max_hp', 0), 'Armor': ('armor', 0), 'Regen': ('regen', 0), 'Magnet': ('magnet', 1), 'DashCooldown': ('dash_cd', 1), 'Growth': ('growth', 1)}
FIGHT = 7
RARITY = ('legendary', 'rare', 'common')


def names():
    text = (DATA / 'lang/fr.ron').read_text(encoding='utf8')
    return dict(re.findall(r'"((?:weapon|passive|relic|map|enemy|char|custom|shop|blessing|stat|difficulty)\.[A-Za-z_0-9]+(?:\.(?:name|desc))?)": "([^"]+)"', text))


def source_time():
    return max(p.stat().st_mtime for p in DATA.rglob('*.ron') if 'sprites' not in p.parts)


_facts = (0, None)


def facts():
    global _facts
    now = source_time()
    if _facts[0] != now:
        _facts = (now, read())
    return _facts[1]


def read():
    N = names()
    name = lambda kind, i: N.get(f'{kind}.{i}.name') or N.get(f'{kind}.{i}') or i.replace('_', ' ')
    W, P, E, M, R = (ron.load(DATA / f'{f}.ron') for f in ('weapons', 'passives', 'enemies', 'meta', 'rules'))
    source = {}
    for i, w in W.items():
        for k in ('evolution', 'ultimate'):
            if w.get(k):
                source.setdefault(w[k]['into'], (i, w[k]['passive']))
    # une famille par arme de base : elle, puis ses fusions
    weapons = [{'id': i, 'name': name('weapon', i), 'desc': N.get(f'weapon.{i}.desc', ''), 'icon': w['icon'], 'levels': 1 + len(w.get('levels') or []), 'fusion': bool(w.get('evolved')),
                'source': source.get(i, (None,))[0], 'with': source.get(i, (0, None))[1]} for i, w in W.items()]
    caps = dict(R['caps'])
    stats = [{'id': s, 'name': N.get(f'stat.{k}', s), 'pct': bool(p), 'cap': caps.get(s), 'fight': n < FIGHT} for n, (s, (k, p)) in enumerate(STATS.items())]
    items = [{'id': i, 'name': name('passive', i), 'desc': N.get(f'passive.{i}.desc', ''), 'icon': p['icon'], 'levels': p['levels']} for i, p in P.items()]
    maps = {p.stem: ron.load(p) for p in (DATA / 'maps').glob('*.ron')}
    final = {m['final_boss']['enemy'] for m in maps.values() if m.get('final_boss')}
    bosses = [{'id': i, 'name': name('enemy', i), 'icon': e['sprite'], 'final': i in final} for i, e in E.items() if e.get('boss') or i in R['guests']['list']]
    stages = [{'id': i, 'name': name('map', i), 'secs': m['duration']} for i, m in sorted(maps.items(), key=lambda x: x[1].get('order', 99)) if m.get('final_boss') and i not in ('pyramid_wtf', 'boss_rush', 'arena_test')]
    C = {p.stem: ron.load(p) for p in (DATA / 'characters').glob('*.ron')} | ron.load(DATA / 'zspr_characters.ron')
    chars = [{'id': i, 'name': N.get(f'char.{i}.name') or c['name'], 'icon': c['sprite'], 'weapon': c['weapon'], 'stats': c.get('stats') or []} for i, c in sorted(C.items(), key=lambda x: x[1].get('order', 0))]
    # sans dessin choisi, un lot prend celui de l'ennemi du meme nom
    look = lambda s: '/'.join(s['icon']) if s.get('icon') else E[s['id']]['sprite'] if s['id'] in E else 'link'
    sets = [{'id': s['id'], 'name': name('custom', s['id']), 'icon': look(s), 'stats': s['stats']} for s in M['custom']['stats']]
    shop = [[s['stat'], round(s['per_level'] * s['max'], 4)] for s in M['shop'] if s.get('stat')]
    # une benediction donne un bonus (`Stat`) ou deux (`Stats`)
    fairy = [s for b in M['blessings'] for s in ([b['effect'][1]] if b['effect'][0] == 'Stat' else b['effect'][1] if b['effect'][0] == 'Stats' else [])]
    relics = [{'id': r['id'], 'name': name('relic', r['id']), 'icon': r['icon'], 'stats': r['stats']} for r in M['relics'] if r.get('stats')]
    foes = {i: {'name': name('enemy', i), 'icon': e['sprite'], 'radius': e['radius']} for i, e in E.items()}
    return {'weapons': weapons, 'items': items, 'stats': stats, 'bosses': bosses, 'stages': stages, 'chars': chars, 'sets': sets, 'shop': shop, 'fairy': fairy, 'relics': relics, 'foes': foes,
            'difficulties': [[N.get(f"difficulty.{d['id']}.name", d['id']), d['enemy_hp']] for d in M['difficulties']], 'limits': [R['max_weapons'], R['max_passives']]}


if __name__ == '__main__':
    F = facts()
    print({k: len(v) for k, v in F.items()})
    print(F['weapons'][1], F['stats'][2], F['bosses'][-1], F['stages'][:2], F['shop'], F['fairy'], F['relics'][6], F['sets'][0], F['chars'][0], F['difficulties'], sep='\n')
