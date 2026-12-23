"""Resume court du labo, pour etre lu en une minute : une fiche par probleme (mesure en barres, reglage, avis), avec le
resultat de l'essai s'il y en a un (`lab.py essayer`). Les seuils et les calculs sont dans analyse.py."""
import html
from pathlib import Path

from analyse import WANT, WORD, every, findings, games, loot, real, weapons, who_or_where

esc = html.escape
CSS = """
:root{color-scheme:light;--bg:#f6f6f4;--card:#fff;--ink:#191919;--soft:#666;--line:#e3e3df;--now:#257de0;--old:#a9adb3;--bad:#dc3c3d;--ser:#f18a59;--warn:#fbb315;--good:#0aac23;--track:#eef1f4;--band:#cfeed4}
@media (prefers-color-scheme:dark){:root{color-scheme:dark;--bg:#111;--card:#191919;--ink:#efefef;--soft:#9c9c9c;--line:#2c2c2c;--now:#338ced;--old:#6b7078;--track:#23272d;--band:#1d4526}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.45 system-ui,Segoe UI,sans-serif}
main{max-width:680px;margin:0 auto;padding:22px 16px 60px}h1{font-size:25px;margin:0}h2{font-size:19px;margin:34px 0 10px}h3{font-size:17px;margin:2px 0 10px}p{margin:8px 0 0}
.soft{color:var(--soft)}.big{font-size:19px;margin:10px 0 0}.fiche{background:var(--card);border:1px solid var(--line);border-radius:12px;padding:14px 16px;margin:12px 0}
.tag{font-size:13px;font-weight:600}.tag::before{content:'';display:inline-block;width:10px;height:10px;border-radius:50%;margin-right:6px;background:var(--c)}
.bug{--c:var(--bad)}.alerte{--c:var(--ser)}.fort{--c:var(--warn)}.faible{--c:var(--now)}.info{--c:var(--soft)}.ok{--c:var(--good)}
.m{display:grid;grid-template-columns:112px 1fr 58px;gap:5px 10px;align-items:center;font-size:14px}.m b{text-align:right;font-variant-numeric:tabular-nums}
.t{position:relative;height:16px;background:var(--track);border-radius:0 4px 4px 0;overflow:hidden}.t i{position:absolute;inset:3px auto 3px 0;border-radius:0 4px 4px 0;background:var(--now)}.t i.a{background:var(--old)}
.t u{position:absolute;top:0;bottom:0;background:var(--band)}.t s{position:absolute;top:0;bottom:0;width:2px;background:var(--ink)}
.cap{font-size:13px;color:var(--soft);margin-top:8px}.r{border-top:1px solid var(--line);margin-top:12px;padding-top:4px}.r p{display:grid;grid-template-columns:72px 1fr;gap:10px}.r span{color:var(--soft)}
ol{margin:0;padding:0;list-style:none;counter-reset:n}ol li{counter-increment:n;display:grid;grid-template-columns:30px 1fr;padding:9px 0;border-bottom:1px solid var(--line)}ol li:last-child{border:0}ol li::before{content:counter(n);font-weight:700;color:var(--now);font-size:18px}
ul{margin:0;padding-left:20px}li{margin:3px 0}ol li{margin:0}
"""


def line(label, v, top, unit, old=False, mark=None, band=None):
    """Une barre : `mark` : repere ; `band` : zone voulue."""
    x = lambda q: f'{100 * min(q / top, 1):.1f}%'
    zone = f'<u style="left:{x(band[0])};width:{100 * (band[1] - band[0]) / top:.1f}%"></u>' if band else ''
    return f'<span>{label}</span><div class=t>{zone}<i{" class=a" if old else ""} style="width:{x(v)}"></i>' + (f'<s style="left:{x(mark)}"></s>' if mark else '') + f'</div><b>{v:.0f}{unit}</b>'


def pairs(label, a, b, *rest, **kw):
    """La mesure seule, ou avant et apres l'essai si elle a bouge."""
    if b is None or abs(b / a - 1) < 0.08:
        return line(label, a, *rest, **kw)
    return line(f'{label} avant', a, *rest, old=True, **kw) + line(f'{label} après', b, *rest, **kw)


def arm(i, W, X):
    r, x = W[i], X.get(i, {})
    vals = [q[k] for q in (r, x) if q for k in ('foule_g', 'boss_g')]
    top = max(200, *vals) * 1.03
    body = ''.join(pairs(t, r[k], x.get(k), top, ' %', mark=100) for t, k in (('Boss', 'boss_g'), ('Foule', 'foule_g')))
    cap = f"Trait noir : {'la fusion' if r['fusion'] else 'l’arme de base'} moyenne (100 %)."
    group = [q['taken'] for q in W.values() if q['fusion'] == r['fusion']]
    less = 1 - r['taken'] / sorted(group)[len(group) // 2]
    return body, cap + (f' Elle protège : {less:.0%} de dégâts reçus en moins que les autres.' if less > 0.25 else '')


def drops(m, L, X):
    """Secondes entre deux objets : le joueur simule, puis les vrais joueurs (leur decor casse, au rythme mesure)."""
    broken = (who_or_where(real()) or {'by': {}})['by'].get(m)

    def two(rows):
        a = next((r['expert', 0.0] for r in rows if r['map'] == m), None)
        if not a:
            return None, None
        d, o, n = a['decor'].m, a['other'].m, a['found'].m
        return every(n), every((broken / a['broken'].m * d + o) * n / (d + o)) if broken else None

    (a, b), (c, d) = two(L), two(X)
    top = max(150, *(v for v in (a, b, c, d) if v)) * 1.03
    return ''.join(pairs(t, v, w, top, ' s', band=WANT) for t, v, w in (('Simulé', a, c), ('Vrais', b, d)) if v), f'Temps entre deux objets. Zone verte : voulu, {WANT[0]} à {WANT[1]} s. « Vrais » : estimé d’après les buissons cassés par les vrais joueurs.'


def boss(fig, res):
    v = [b['secs'] for t in games(res)[(fig['id'], *fig['who'])] for b in t['bosses'] if b['last'] == fig['last'] and b['dead']]
    top = max(120, *v) * 1.03
    return line('Le plus court', min(v), top, ' s') + line('Moyenne', sum(v) / len(v), top, ' s') + line('Le plus long', max(v), top, ' s'), 'Durée du combat. Au-delà de 60 s, il traîne.'


def write(res, path, new=None, notes=None):
    """`new` : sections rejouees avec les reglages essayes ; `notes` : {nom, ou titre du verdict : {reglage, avis}}."""
    F, new, notes = findings(res), new or {}, notes or {}
    W, L, X, Y = weapons(res), loot(res), weapons(new), loot(new)
    todo = [x for x in F if x[0] != 'info']
    bugs = sum(x[0] == 'bug' for x in F)
    m = res['meta']
    H = [f'<h1>Labo, en bref</h1><p class=soft>{esc(m["date"])}</p><p class=big><b>{bugs or "Aucun"} bug{"s" if bugs > 1 else ""}.</b> {len(todo) - bugs} réglage{"s" if len(todo) - bugs > 1 else ""} à regarder.</p>']
    H.append('<h2>Comment je mesure</h2><div class=fiche><ol>'
             f'<li><div><b>Un joueur simulé</b> joue à ta place. Il voit l’écran, esquive et ramasse. Il est réglé et vérifié sur {len(real()) or "de"} vraies parties.</div>'
             '<li><div><b>Une seule arme</b>, au niveau maximal, avec quelques objets moyens.</div>'
             '<li><div><b>Quatre combats d’une minute</b> : deux foules (Grand Marais, Pyramide) aux ennemis deux fois plus résistants, et deux boss (Lanmola, Ganon).</div>'
             '<li><div><b>Une note.</b> 100 % = l’arme moyenne. 300 % = trois fois plus forte. Chaque combat est refait 3 à 8 fois.</div>'
             '</ol><p class=cap>Pour les objets : le même joueur simulé joue chaque stage en entier, et on compte ce qu’il ramasse.</p></div>')
    H.append('<h2>À regarder</h2>' if todo else '')
    for kind, _, title, detail, fig in todo:
        fig = fig or {}
        i, sec = fig.get('id'), fig.get('sec')
        bars, cap = arm(i, W, X) if sec == 'arms' else drops(i, L, Y) if sec == 'loot' else boss(fig, res) if sec == 'games' else ('', detail)
        n = notes.get(i or title, {})
        lead = detail.split('piste : ')[1] if 'piste : ' in detail else ''
        rows = [('Réglage', n.get('reglage') or lead), ('Mon avis', n.get('avis'))]
        H.append(f'<div class=fiche><span class="tag {kind}">{WORD[kind]}</span><h3>{esc(title)}</h3>' + (f'<div class=m>{bars}</div>' if bars else '') + f'<p class=cap>{esc(cap)}</p>'
                 + ('<div class=r>' + ''.join(f'<p><span>{a}</span><b>{esc(b)}</b></p>' if a == 'Réglage' else f'<p><span>{a}</span>{esc(b)}</p>' for a, b in rows if b) + '</div>' if any(b for _, b in rows) else '') + '</div>')
    odd = {x[4]['id'] for x in todo if x[4] and x[4]['sec'] == 'arms'}
    off = {x[4]['id'] for x in todo if x[4] and x[4]['sec'] == 'loot'}
    fine = ['Aucun bug, aucun plantage'] * ('bugs' in res and not bugs) + ['Aucune façon de jouer abusive'] * ('bugs' in res and not any(x[1] == 'Faille' for x in F))
    pace = [every(r['expert', 0.0]['found'].m) for r in L if r['map'] not in off and ('expert', 0.0) in r]
    fine += [f'{len(W) - len(odd)} armes sur {len(W)} dans la norme'] * bool(W) + ([f'{len(pace)} stages sur {len(L)} donnent un objet toutes les {min(pace):.0f} à {max(pace):.0f} s'] if pace else [])
    H.append('<h2>Ce qui va bien</h2><div class=fiche><ul>' + ''.join(f'<li>{x}' for x in fine) + '</ul></div>' if fine else '')
    path = Path(path)
    path.write_text(f'<!DOCTYPE html><html lang=fr><head><meta charset=utf-8><meta name=viewport content="width=device-width"><title>Labo, en bref</title><style>{CSS}</style></head><body><main>{"".join(H)}</main></body></html>', encoding='utf8')
    return path
