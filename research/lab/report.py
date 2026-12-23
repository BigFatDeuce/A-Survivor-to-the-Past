"""Rapport HTML autonome du labo (une seule page, sans rien charger) et resume texte. Les calculs sont dans analyse.py."""
import html
import math
import statistics as st
from pathlib import Path

from analyse import N, ORDER, PLAYER, SCENES, WANT, WORD, at_minute, compare, every, findings, gain, items, levels, loot, name, real, stage_rows, weapons, who_or_where

esc = html.escape
CSS = """
:root{color-scheme:light;--bg:#f6f6f4;--card:#fff;--ink:#191919;--soft:#666;--line:#e3e3df;--s1:#257de0;--s2:#f47230;--good:#0aac23;--warn:#fbb315;--ser:#f18a59;--bad:#dc3c3d;--track:#e9eef5}
@media (prefers-color-scheme:dark){:root{color-scheme:dark;--bg:#111;--card:#191919;--ink:#efefef;--soft:#9c9c9c;--line:#2c2c2c;--s1:#338ced;--s2:#e76624;--track:#262b33}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:15px/1.5 system-ui,Segoe UI,sans-serif}
main{max-width:1120px;margin:0 auto;padding:24px 16px 80px}h1{font-size:26px;margin:0 0 4px}h2{font-size:20px;margin:40px 0 8px}h3{font-size:15px;margin:20px 0 6px}
p{margin:6px 0 12px;max-width:75ch}.soft{color:var(--soft)}.card{background:var(--card);border:1px solid var(--line);border-radius:10px;padding:14px 16px;margin:12px 0;overflow-x:auto}
nav{display:flex;flex-wrap:wrap;gap:6px 14px;margin:14px 0}nav a{color:var(--s1)}
table{border-collapse:collapse;width:100%;font-variant-numeric:tabular-nums;font-size:14px}th,td{padding:5px 8px;text-align:right;border-bottom:1px solid var(--line);white-space:nowrap}
th{color:var(--soft);font-weight:600;cursor:pointer}th:first-child,td:first-child,td.l{text-align:left}td.w{white-space:normal;min-width:220px}tr:last-child td{border-bottom:0}
.bar{display:inline-block;height:8px;border-radius:0 4px 4px 0;background:var(--s1);vertical-align:middle;margin-right:6px}.fus .bar{background:var(--s2)}
.tag{display:inline-block;font-size:12px;font-weight:600;white-space:nowrap}.tag::before{content:'';display:inline-block;width:9px;height:9px;border-radius:50%;margin-right:6px;background:var(--c)}
.bug{--c:var(--bad)}.alerte{--c:var(--ser)}.fort{--c:var(--warn)}.faible{--c:var(--s1)}.info{--c:var(--soft)}.ok{--c:var(--good)}
.kpi{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:10px}.kpi div{background:var(--card);border:1px solid var(--line);border-radius:10px;padding:10px 14px}.kpi b{display:block;font-size:24px}
svg{min-width:720px}svg text{fill:var(--soft);font-size:12px}svg .n{fill:var(--ink)}#tip{position:fixed;pointer-events:none;background:var(--ink);color:var(--bg);padding:6px 9px;border-radius:6px;font-size:13px;max-width:300px;display:none;z-index:9}
@media(max-width:700px){.verdicts td{display:block;border:0;padding:1px 0;text-align:left}.verdicts tr{display:block;padding:9px 0;border-bottom:1px solid var(--line)}}
.key{display:flex;gap:16px;font-size:13px;color:var(--soft)}.key i{display:inline-block;width:10px;height:10px;border-radius:50%;margin-right:5px}
"""
JS = """
const tip=document.getElementById('tip');
document.addEventListener('pointermove',e=>{const t=e.target.closest('[data-tip]');if(!t){tip.style.display='none';return}tip.textContent=t.dataset.tip;tip.style.display='block';tip.style.left=Math.max(4,Math.min(e.clientX+12,innerWidth-tip.offsetWidth-8))+'px';tip.style.top=(e.clientY+tip.offsetHeight+24>innerHeight?e.clientY-tip.offsetHeight-10:e.clientY+14)+'px'});
document.querySelectorAll('th').forEach(h=>h.onclick=()=>{const b=h.closest('table').tBodies[0],i=h.cellIndex,d=h.dataset.d=h.dataset.d=='1'?'-1':'1';const v=r=>{const c=r.cells[i],x=c.dataset.v??c.textContent;return isNaN(parseFloat(x))?x:parseFloat(x)};[...b.rows].sort((p,q)=>{const x=v(p),y=v(q);return (x>y?-1:x<y?1:0)*d}).forEach(r=>b.append(r))});
"""


def tab(head, rows, cls=None):
    """Tableau triable ; une case : texte, ou (texte, valeur de tri)."""
    body = ''
    for k, r in enumerate(rows):
        body += f'<tr class="{cls[k] if cls else ""}">' + ''.join(f'<td data-v="{c[1]}">{c[0]}</td>' if isinstance(c, tuple) else f'<td>{c}</td>' for c in r) + '</tr>'
    return f'<div class=card><table><thead><tr>{"".join(f"<th>{esc(x)}</th>" for x in head)}</tr></thead><tbody>{body}</tbody></table></div>'


def bar(v, top, text):
    return (f'<span class=bar style="width:{max(1, min(v / max(top, 1e-9), 1) * 90):.0f}px"></span>{text}', round(v, 3))


def num(v, f='.0f', unit=''):
    return (f'{v:{f}}{unit}', v)


def key(*pairs):
    return '<div class=key>' + ''.join(f'<span><i style="background:var(--s{i + 1})"></i>{t}</span>' for i, t in enumerate(pairs)) + '</div>'


def scatter(W):
    """Foule contre boss, en part de la mediane des armes de base (echelles logarithmiques)."""
    wd, ht, m = 1060, 560, 50
    lim = lambda v: (math.log(max(min(v), 5) * 0.85), math.log(max(v) * 1.15))
    (x0, x1), (y0, y1) = lim([r['foule_i'] for r in W.values()]), lim([r['boss_i'] for r in W.values()])
    X = lambda v: m + (math.log(max(v, 5)) - x0) / (x1 - x0) * (wd - m - 20)
    Y = lambda v: ht - m - (math.log(max(v, 5)) - y0) / (y1 - y0) * (ht - m - 24)
    s = f'<svg viewBox="0 0 {wd} {ht}" width="100%" role="img" aria-label="Force dans la foule et au boss de chaque arme">'
    for t in (25, 50, 100, 200, 400, 800):
        if x0 < math.log(t) < x1:
            s += f'<line x1="{X(t):.0f}" x2="{X(t):.0f}" y1="24" y2="{ht - m}" stroke="var(--line)"/><text x="{X(t):.0f}" y="{ht - m + 16}" text-anchor="middle">{t} %</text>'
        if y0 < math.log(t) < y1:
            s += f'<line x1="{m}" x2="{wd - 20}" y1="{Y(t):.0f}" y2="{Y(t):.0f}" stroke="var(--line)"/><text x="{m - 6}" y="{Y(t) + 4:.0f}" text-anchor="end">{t} %</text>'
    s += f'<text x="{wd / 2}" y="{ht - 10}" text-anchor="middle">Ennemis vaincus dans la foule</text><text x="4" y="14">Dégâts au boss</text>'
    dots = {r['id']: (X(r['foule_i']), Y(r['boss_i'])) for r in W.values()}
    used = [(x - 6, y - 6, x + 6, y + 6) for x, y in dots.values()]
    for r in sorted(W.values(), key=lambda r: -abs(math.log(max(r['global'], 1) / 100))):
        x, y = dots[r['id']]
        tip = f"{r['name']} : foule {r['foule_i']:.0f} %, boss {r['boss_i']:.0f} %, dégâts subis {r['taken']:.1f}/s"
        s += f'<circle cx="{x:.0f}" cy="{y:.0f}" r="6" fill="var(--s{2 if r["fusion"] else 1})" stroke="var(--card)" stroke-width="2" data-tip="{esc(tip)}"/>'
        w = len(r['name']) * 6.4
        for dx, dy, a in ((9, 4, 'start'), (-9, 4, 'end'), (0, -10, 'middle'), (0, 19, 'middle')):
            left = x + dx - (0 if a == 'start' else w if a == 'end' else w / 2)
            box = (left, y + dy - 10, left + w, y + dy + 2)
            if box[0] > 4 and box[2] < wd and all(box[2] < q[0] or box[0] > q[2] or box[3] < q[1] or box[1] > q[3] for q in used):
                used.append(box)
                s += f'<text class=n x="{x + dx:.0f}" y="{y + dy:.0f}" text-anchor="{a}">{esc(r["name"])}</text>'
                break
    return f'<div class=card>{key("arme de base", "fusion")}{s}</svg></div>'


def spacing(rows):
    """Secondes entre deux objets speciaux, par stage ; bande : ce qui est voulu."""
    rows = [r for r in rows if ('expert', 0.0) in r]
    vals = [every(r['expert', 0.0]['found'].m) for r in rows]
    wd, step, x0, top = 1060, 30, 200, max(180, min(max(vals) * 1.1, 600))
    X = lambda v: x0 + min(v, top) / top * (wd - x0 - 40)
    ht = 34 + step * len(rows) + 24
    s = f'<svg viewBox="0 0 {wd} {ht}" width="100%" role="img" aria-label="Secondes entre deux objets"><rect x="{X(WANT[0]):.0f}" y="24" width="{X(WANT[1]) - X(WANT[0]):.0f}" height="{step * len(rows)}" fill="var(--track)"/><text x="{X(sum(WANT) / 2):.0f}" y="16" text-anchor="middle">voulu</text>'
    for t in range(0, int(top) + 1, 60 if top > 200 else 30):
        s += f'<text x="{X(t):.0f}" y="{ht - 8}" text-anchor="middle">{t} s</text>'
    for i, r in enumerate(rows):
        y = 24 + step * i + step / 2
        a, b = r['expert', 0.0], r.get(('expert', 1.0))
        va = every(a['found'].m)
        s += f'<text class=n x="{x0 - 12}" y="{y + 4}" text-anchor="end">{esc(r["name"])}</text>'
        if b:
            vb = every(b['found'].m)
            s += f'<line x1="{X(va):.0f}" x2="{X(vb):.0f}" y1="{y}" y2="{y}" stroke="var(--line)" stroke-width="2"/><circle cx="{X(vb):.0f}" cy="{y}" r="6" fill="var(--s2)" stroke="var(--card)" stroke-width="2" data-tip="Chance +100 % : un toutes les {vb:.0f} s"/>'
        s += f'<circle cx="{X(va):.0f}" cy="{y}" r="6" fill="var(--s1)" stroke="var(--card)" stroke-width="2" data-tip="Sans Chance : un toutes les {va:.0f} s, {a["broken"].m:.0f} éléments cassés par minute"/>'
    return f'<div class=card>{key("sans Chance", "Chance +100 %")}{s}</svg></div>'


def listing(F):
    if not F:
        return '<div class=card><span class="tag ok">rien à signaler</span></div>'
    return '<div class=card><table class=verdicts><tbody>' + ''.join(f'<tr><td><span class="tag {k}">{WORD[k]}</span></td><td class=l>{esc(a)}</td><td class="l w"><b>{esc(t)}</b></td><td class="l w soft">{esc(d)}</td></tr>' for k, a, t, d, _ in F) + '</tbody></table></div>'


def armes(W):
    H = ['<h2 id=armes>Armes</h2><p>Chaque arme seule, au niveau maximal, jouée par un expert simulé avec des objets moyens. 100 % = la médiane des armes de base. En haut à droite : bonne partout. Le boomerang part devant soi : un joueur simulé le lance moins bien qu\'un vrai, surtout au niveau 1.</p>', scatter(W)]
    order = sorted(W.values(), key=lambda r: -r['global'])
    top = order[0]['global']
    H.append(tab(['Arme', 'Rang', 'Global', 'Foule', 'Boss', 'Incertitude', 'Vaincus/min au niv. 1', 'Dégâts subis/s', 'Dégâts utiles', 'Portée (px)', 'Ennemis par coup', 'Temps figés'], [
        [esc(r['name']), 'fusion' if r['fusion'] else 'base', bar(r['global'], top, f"{r['global']:.0f} %"), num(r['foule_i'], unit=' %'), num(r['boss_i'], unit=' %'), (f"±{100 * r['err'] / max(r['rang'], 1):.0f} %", r['err'] / max(r['rang'], 1)),
         '–' if r['debut'] is None else num(r['debut']), num(r['taken'], '.1f'), num(r['useful'], '.0%'), num(r['reach']), num(r['volley'], '.1f'), num(r['held'], '.0%')] for r in order], ['fus' if r['fusion'] else '' for r in order]))
    H.append('<h3>Dégâts par seconde selon la situation</h3><p class=soft>Cible seule à 30, 90 et 160 px, 400 ennemis immobiles autour du héros, horde de milieu et de fin de partie, puis vrais boss.</p>')
    shown = [s for s in SCENES if s != 'debut']
    H.append(tab(['Arme', '30 px', '90 px', '160 px', 'Anneau', 'Milieu', 'Fin', 'Boss milieu', 'Boss fin'], [[esc(r['name'])] + [num(r['dps'].get(s, 0)) for s in shown] for r in sorted(W.values(), key=lambda r: r['name'])]))
    fus = sorted(((r, W[a], gain(r, W[a])) for r in W.values() for a in r['from'] if a in W), key=lambda x: -x[2][0])
    if fus:
        H.append('<h3>Ce que gagne chaque fusion</h3>' + tab(['Fusion', 'Vient de', 'Gain global', 'Foule', 'Boss'], [[esc(r['name']), esc(a['name']), bar(g, fus[0][2][0], f'x{g:.2f}'), (f'x{x:.2f}', x), (f'x{y:.2f}', y)] for r, a, (g, x, y) in fus]))
    return H


def niveaux(LV):
    n = max(len(v) for v in LV.values())

    def cell(v, i):
        if i >= len(v) or not v[i - 1][1] or not v[i - 1][2]:
            return '–'
        return f'{(v[i][1] / v[i - 1][1] - 1) * 100:+.0f} / {(v[i][2] / v[i - 1][2] - 1) * 100:+.0f}', v[i][1] / v[i - 1][1]

    x = lambda a, b: b / a if a else 0
    rows = [[esc(name('weapon', w))] + [cell(v, i) for i in range(1, n)] + [(f'x{x(v[0][1], v[-1][1]):.1f} / x{x(v[0][2], v[-1][2]):.1f}', x(v[0][1], v[-1][1]))] for w, v in LV.items() if len(v) > 1]
    return ['<h2 id=niveaux>Gain de chaque niveau</h2><p>En %, dans la foule puis sur une cible seule à 30 px. Un niveau à 0 peut agir autrement (portée, durée, recul).</p>', tab(['Arme'] + [f'Niv. {i + 1}' for i in range(1, n)] + ['Du premier au dernier'], rows)]


def objets(I):
    p = lambda x: (f'{x.m:+.0f} % <span class=soft>±{2 * x.se:.0f}</span>', x.m)
    return ['<h2 id=objets>Objets passifs et bonus</h2><p>Apport de chacun, seul et au maximum, à une panoplie de quatre armes (mêmes parties avec et sans).</p>',
            tab(['Objet', 'Dégâts', 'Boss', 'Vaincus', 'Dégâts subis', 'Rubis'], [[esc(r['name'])] + [p(r[m]) for m in ('dps', 'boss_dps', 'kills', 'taken', 'rupees')] for r in I])]


def stages(S):
    who = [k for k in S[0] if isinstance(k, tuple)]
    top = max(1, max(q[k]['falls'].m for q in S for k in who))
    foe = lambda i, m: (f"{esc(name('enemy', i))} {m.m:.0f} s", m.m) if m.v else '–'
    return ['<h2 id=stages>Stages et boss</h2><p>Parties entières en Normal, avec des fées sans fin : on compte les chutes. « En cours d\'aventure » : les achats, reliques et armes de quelqu\'un qui vient d\'arriver à ce stage.</p>',
            '<h3>Chutes par partie</h3>' + tab(['Stage'] + [PLAYER[k][0].upper() + PLAYER[k][1:] for k in who], [[esc(r['name'])] + [bar(r[k]['falls'].m, top, f"{r[k]['falls'].m:.1f}") for k in who] for r in S]),
            '<h3>Rythme et boss</h3>' + tab(['Stage', 'Joueur', 'Niveau à 3 min', 'Niveau à 9 min', 'Vaincus/min', 'Coups/min', 'Boss du milieu', 'Boss final', 'Boss non vaincus'], [
                [esc(r['name']), PLAYER[k], num(r[k]['lv3'].m), num(r[k]['level'].m), num(r[k]['kills'].m), num(r[k]['hurts'].m, '.1f'), foe(r[k]['boss'], r[k]['mid']), foe(r[k]['last'], r[k]['final']), (f"{r[k]['lost']} / {r[k]['fights']}", r[k]['lost'])] for r in S for k in who])]


def butin(L):
    H = ['<h2 id=butin>Butin</h2><p>Le même joueur simulé sur chaque stage : ce qui diffère entre deux stages ne vient donc pas du joueur. Secondes entre deux objets spéciaux ramassés, toutes sources comprises.</p>', spacing(L)]
    rows = []
    for r in L:
        a, z, b = r['expert', 0.0], r.get(('expert', 1.0)), r.get(('casseur', 0.0))
        more = z['found'].m / a['found'].m if z and a['found'].m else 0
        rows.append([esc(r['name']), num(a['broken'].m), num(every(a['found'].m), unit=' s'), num(a['decor'].m, '.2f'), num(a['other'].m, '.2f'), (f'x{more:.2f}', more), num(every(b['found'].m), unit=' s') if b else '–', num(a['hearts'].m, '.1f'), num(a['share'], '.1%')])
    H.append(tab(['Stage', 'Décor cassé/min', 'Un objet toutes les', 'Du décor/min', 'Autres sources/min', 'À +100 % de Chance', 'Casseur : un toutes les', 'Cœurs/min', 'Part du décor dans les rubis'], rows))
    w = who_or_where(real())
    if w:
        sim = {r['map']: r['expert', 0.0]['broken'].m for r in L}
        H.append(f"<h3>Est-ce le stage ou le joueur ?</h3><p>Sur {w['n']} vraies parties, <b>{w['stage']:.0%}</b> de l'écart de décor cassé vient du stage, <b>{1 - w['stage']:.0%}</b> du joueur (détours, armes). Le joueur simulé, le même partout, retrouve les mêmes écarts entre stages.</p>")
        H.append(tab(['Stage', 'Vrais joueurs : décor cassé/min (médiane)', 'Joueur simulé'], [[esc(name('map', k)), num(v), num(sim[k]) if k in sim else '–'] for k, v in sorted(w['by'].items(), key=lambda x: -x[1])]))
    return H


def failles(d):
    maps = list(dict.fromkeys(c['map'] for c in d['cheese']))
    by = {}
    for c in d['cheese']:
        by.setdefault(c['pilot'], {})[c['map']] = c
    return [f"<h2 id=failles>Failles</h2><p>{d['games']} parties absurdes ou au hasard ont été jouées sous surveillance. Ci-dessous : combien de temps survit, mortel et sans aucun achat, un joueur qui ne fait qu'une seule chose. Il ne doit pas tenir plus longtemps qu'un débutant.</p>",
            tab(['Joueur'] + [name('map', x) for x in maps], [[esc(p.replace('_', ' '))] + [(f"{v[x]['secs']:.0f} s" + (f" · {v[x]['won']} gagnée(s)" if v[x]['won'] else ''), v[x]['secs']) for x in maps] for p, v in by.items()])]


def persos(d):
    rows = [(c, {m: st.mean(x[i] for x in c['runs']) for i, m in enumerate(d['metrics'])}) for c in d['cells']]
    mk, mt = (st.median(r[k] for _, r in rows) or 1 for k in ('kills', 'taken'))
    rows.sort(key=lambda x: -(x[1]['kills'] / mk - 0.5 * x[1]['taken'] / mt))
    return ['<h2 id=persos>Personnages</h2><p>Six premières minutes, deux stages, joueur moyen, profil neuf, en Difficile. Les lots de la Personnalisation sont portés par Link.</p>',
            tab(['Personnage', 'Arme', 'Vaincus/min', 'Dégâts subis/min', 'Chutes', 'Niveau à 6 min'], [[esc(N.get(f"char.{c['id']}.name") or N.get(c['id']) or c['id']), esc(name('weapon', c['weapon'])), num(r['kills']), num(r['taken']), num(r['falls'], '.1f'), num(r['level'], '.1f')] for c, r in rows])]


def methode(res):
    H = ["<h2 id=methode>Méthode</h2><p>Les joueurs simulés ne voient que l'écran, décident plusieurs fois par seconde, oublient une partie des dangers, ramassent, chassent et cassent des buissons. Leurs réglages viennent de vraies parties du classement et ont été vérifiés sur d'autres parties, jamais utilisées pour les régler. Une différence n'est signalée que si elle dépasse le hasard des parties.</p>"]
    D = [x for x in res.get('habits', {}).get('data', []) if x['reel']['secs'] > 400]
    if len(D) > 4:
        fields = [('Distance parcourue (px/min)', lambda t: t['path'], 0), ('Temps en mouvement (%)', lambda t: 100 * t['moving'], 0), ('Ennemi le plus proche (px)', lambda t: t['near'][1], 0), ('Distance du boss (px)', lambda t: t['boss_gap'], 0), ('Coups reçus/min', lambda t: t['hurts'], 1),
                  ('Vie moyenne (%)', lambda t: 100 * t['health'], 0), ('Vaincus/min', lambda t: t['kills'], 0), ('Décor cassé/min', lambda t: t['broken'], 0), ('Niveau à 3 min', lambda t: at_minute(t, 3), 0), ('Niveau à 9 min', lambda t: at_minute(t, 9), 0)]

        def cell(w, fn, k):
            v = [fn(x[w]) for x in D]
            q = st.quantiles(v, n=10)
            return f'{st.median(v):.{k}f} <span class=soft>({q[0]:.{k}f} à {q[-1]:.{k}f})</span>'

        H.append(f'<p>Médiane de {len(D)} parties, et la zone où tombent 8 parties sur 10.</p>' + tab(['', 'Vrais joueurs', 'Expert simulé', 'Moyen', 'Débutant'], [[n] + [cell(w, fn, k) for w in ('reel', 'expert', 'moyen', 'debutant')] for n, fn, k in fields]))
    return H


def write(res, old, path):
    F = findings(res)
    W, LV, I, S, L = weapons(res), levels(res), items(res), stage_rows(res), loot(res)
    m = res['meta']
    H = [f'<h1>Labo — A Survivor to the Past</h1><p class=soft>{esc(m["date"])} · commit {esc(m["commit"])}{" + changements en cours" if m["modifie"] else ""} · {sum(v["secs"] for k, v in res.items() if k != "meta"):.0f} s de calcul</p>']
    parts = [('armes', 'Armes', W, lambda: armes(W)), ('niveaux', 'Niveaux', LV, lambda: niveaux(LV)), ('objets', 'Objets', I, lambda: objets(I)), ('stages', 'Stages et boss', S, lambda: stages(S)), ('butin', 'Butin', L, lambda: butin(L)),
             ('failles', 'Failles', 'bugs' in res, lambda: failles(res['bugs']['data'])), ('persos', 'Personnages', 'chars' in res, lambda: persos(res['chars']['data'])), ('methode', 'Méthode', True, lambda: methode(res))]
    parts = [p for p in parts if p[2]]
    H.append('<nav><a href="#verdicts">Verdicts</a>' + ('<a href="#avant">Avant / après</a>' if old else '') + ''.join(f'<a href="#{k}">{t}</a>' for k, t, *_ in parts) + '</nav>')
    H.append('<h2 id=verdicts>Verdicts</h2><div class=kpi>' + ''.join(f'<div><span class="tag {k}">{WORD[k]}</span><b>{sum(x[0] == k for x in F)}</b></div>' for k in ORDER) + '</div>' + listing(F))
    lines = [f'{WORD[k]:12} {a:10} {t}' + (f' — {d}' if d else '') for k, a, t, d, _ in F]
    if old:
        C = compare(res, old)
        H.append(f'<h2 id=avant>Avant / après</h2><p>Avant : données {esc(old["meta"]["donnees"])}. Seuls les écarts plus grands que le hasard des parties sont montrés (5 % au moins).</p>')
        H.append(tab(['Domaine', 'Quoi', 'Mesure', 'Avant', 'Après', 'Écart'], [[a, esc(w), x, num(p, '.4g'), num(q, '.4g'), num(d, '+.0f', ' %')] for a, w, x, p, q, d in C]) if C else '<div class=card>Aucun écart au-delà du hasard.</div>')
        lines += ['', 'avant / après :'] + ([f'{a:7} {w} : {x} {p:.4g} -> {q:.4g} ({d:+.0f} %)' for a, w, x, p, q, d in C] or ['aucun écart au-delà du hasard'])
    for p in parts:
        H += p[3]()
    path = Path(path)
    path.write_text(f'<!DOCTYPE html><html lang=fr><head><meta charset=utf-8><meta name=viewport content="width=device-width"><title>Labo — A Survivor to the Past</title><style>{CSS}</style></head><body><main>{"".join(H)}</main><div id=tip></div><script>{JS}</script></body></html>', encoding='utf8')
    print('\n'.join(lines))
    return path
