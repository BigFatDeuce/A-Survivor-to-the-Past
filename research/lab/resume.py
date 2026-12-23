"""Resume court du labo, pour etre lu en une minute : les tests filmes, la force de chaque arme, puis une fiche par probleme
(mesure en barres, reglage, avis), avec le resultat de l'essai s'il y en a un (`lab.py essayer`). Les seuils et les calculs
sont dans analyse.py."""
import base64
import html
from pathlib import Path

from analyse import WANT, WORD, every, findings, games, loot, real, weapons, who_or_where

esc = html.escape
# clips de `lab.py film` (une fois pour toutes : ils montrent les conditions des tests, pas la version du jour)
FILM = Path(__file__).resolve().parents[2] / 'notes/lab/film'
CLIPS = [('foule', 'La foule', 'Une minute, jusqu’à 500 ennemis deux fois plus résistants. Je compte les ennemis tués.'),
         ('seul', 'Un monstre seul', 'Vingt secondes. Il ne bouge pas et ne meurt pas. C’est un contrôle : il ne compte pas dans le tableau.'),
         ('boss', 'Le boss', 'Une minute au plus, avec sa horde autour. Je compte seulement les dégâts au boss.')]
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
.clip img{display:block;width:100%;border-radius:8px}.clip p{margin:8px 0 0}
.w{width:100%;border-collapse:separate;border-spacing:0 3px;font-size:15px;font-variant-numeric:tabular-nums}.w th{font-size:13px;color:var(--soft);font-weight:600;text-align:right;padding:2px 10px}.w td{padding:5px 10px;text-align:right;width:74px;border-left:3px solid var(--card)}
.w th:first-child,.w td:first-child{text-align:left;width:auto;padding-left:0;border:0}.p2,.k .p2{background:rgba(244,114,48,.62)}.p1{background:rgba(244,114,48,.26)}.m1{background:rgba(37,125,224,.22)}.m2{background:rgba(37,125,224,.52)}
.k{display:flex;flex-wrap:wrap;gap:4px 14px;font-size:13px;color:var(--soft);margin:0 0 8px}.k i{display:inline-block;width:14px;height:14px;border-radius:3px;margin-right:5px;vertical-align:-2px}
ul{margin:0;padding-left:20px}li{margin:3px 0}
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
    cap = f"Trait vertical : {'la fusion' if r['fusion'] else 'l’arme de base'} moyenne (100 %)."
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
    cap = f'Temps entre deux objets. Zone verte : voulu, {WANT[0]} à {WANT[1]} s.'
    if c:
        # les vrais joueurs n'ont connu que le stage d'avant
        return pairs('Simulé', a, c, top, ' s', band=WANT), cap
    return ''.join(pairs(t, v, None, top, ' s', band=WANT) for t, v in (('Simulé', a), ('Vrais', b)) if v), cap + ' « Vrais » : estimé d’après les buissons cassés par les vrais joueurs.'


def boss(fig, res):
    v = [b['secs'] for t in games(res)[(fig['id'], *fig['who'])] for b in t['bosses'] if b['last'] == fig['last'] and b['dead']]
    top = max(120, *v) * 1.03
    return line('Le plus court', min(v), top, ' s') + line('Moyenne', sum(v) / len(v), top, ' s') + line('Le plus long', max(v), top, ' s'), 'Durée du combat. Au-delà de 60 s, il traîne.'


def film():
    """Les conditions des tests, en images."""
    shown = [(k, t, d) for k, t, d in CLIPS if (FILM / f'{k}.webp').exists()]
    if not shown:
        return ''
    src = lambda k: 'data:image/webp;base64,' + base64.b64encode((FILM / f'{k}.webp').read_bytes()).decode()
    return ('<h2>Les tests, filmés</h2><p>Un joueur simulé joue avec une seule arme, au niveau maximal. Ici, le lance-pierre.</p>'
            + ''.join(f'<div class="fiche clip"><img alt="{esc(t)}" src="{src(k)}"><p><b>{t}.</b> {d}</p></div>' for k, t, d in shown))


def table(W):
    """Force de chaque arme, comparee a celles de son rang ; une couleur seulement si elle s'ecarte."""
    shade = lambda v: 'p2' if v >= 200 else 'p1' if v >= 135 else '' if v >= 75 else 'm1' if v >= 50 else 'm2'
    H = ['<h2>Toutes les armes</h2><p>100 % = l’arme moyenne de son groupe. De la plus forte à la plus faible.</p><p class=k><span><i class=p2></i>200 % et plus</span><span><i class=p1></i>135 à 200</span><span><i class=m1></i>50 à 75</span><span><i class=m2></i>moins de 50</span></p>']
    for fusion, title in ((False, 'Armes de base'), (True, 'Fusions')):
        rows = sorted((r for r in W.values() if r['fusion'] == fusion), key=lambda r: -r['rang'])
        body = ''.join(f'<tr><td>{esc(r["name"])}</td>' + ''.join(f'<td class="{shade(v)}">{v:.0f}</td>' for v in (r['foule_g'], r['boss_g'])) + '</tr>' for r in rows)
        H.append(f'<div class=fiche><h3>{title}</h3><table class=w><thead><tr><th></th><th>Foule</th><th>Boss</th></tr></thead><tbody>{body}</tbody></table></div>' if rows else '')
    return ''.join(H)


def card(kind, word, title, bars, cap, rows):
    rows = [(a, b) for a, b in rows if b]
    return (f'<div class=fiche><span class="tag {kind}">{word}</span><h3>{esc(title)}</h3>' + (f'<div class=m>{bars}</div>' if bars else '') + (f'<p class=cap>{esc(cap)}</p>' if cap else '')
            + ('<div class=r>' + ''.join(f'<p><span>{a}</span><b>{esc(b)}</b></p>' if a == 'Réglage' else f'<p><span>{a}</span>{esc(b)}</p>' for a, b in rows) + '</div>' if rows else '') + '</div>')


def write(res, path, new=None, notes=None, old=None):
    """`new` : sections rejouees avec les reglages essayes. `old` : resultat d'avant des reglages deja faits.
    `notes` : {nom, ou titre du verdict : {titre, reglage, avis}} ; avec `old`, ce sont les reglages faits."""
    F, new, notes = findings(res), new or {}, notes or {}
    W, L, X, Y = weapons(res), loot(res), weapons(new), loot(new)
    bars = lambda i, sec, a, b, c, d: arm(i, a, b) if sec == 'arms' else drops(i, c, d)
    done = ''
    if old:
        V, K = weapons(old), loot(old)
        for i, n in notes.items():
            sec = 'arms' if i in V else 'loot'
            done += card('ok', 'fait', n['titre'], *bars(i, sec, V, W, K, L), [('Réglage', n.get('reglage')), ('Effet', n.get('avis'))])
    # ce qui vient d'etre regle n'est plus a regarder
    todo = [x for x in F if x[0] != 'info' and not (old and (x[4] or {}).get('id') in notes)]
    bugs = sum(x[0] == 'bug' for x in F)
    left = len(todo) - bugs
    m = res['meta']
    H = [f'<h1>Labo, en bref</h1><p class=soft>{esc(m["date"])}</p><p class=big><b>{bugs or "Aucun"} bug{"s" if bugs > 1 else ""}.</b> {left} réglage{"s" if left > 1 else ""} à regarder.</p>', film()]
    if done:
        H.append('<h2>Ce qui vient de changer</h2>' + done)
    H.append(table(W) if len(W) > 5 else '')
    H.append('<h2>À regarder</h2>' if todo else '')
    for kind, _, title, detail, fig in todo:
        fig = fig or {}
        i, sec = fig.get('id'), fig.get('sec')
        shown = bars(i, sec, W, X, L, Y) if sec in ('arms', 'loot') else boss(fig, res) if sec == 'games' else ('', detail)
        n = notes.get(i or title, {})
        lead = detail.split('piste : ')[1] if 'piste : ' in detail else ''
        H.append(card(kind, WORD[kind], title, *shown, [('Réglage', n.get('reglage') or lead), ('Mon avis', n.get('avis'))]))
    odd, off = ({x[4]['id'] for x in F if x[0] != 'info' and x[4] and x[4]['sec'] == k} for k in ('arms', 'loot'))
    fine = ['Aucun bug, aucun plantage'] * ('bugs' in res and not bugs) + ['Aucune façon de jouer abusive'] * ('bugs' in res and not any(x[1] == 'Faille' for x in F))
    pace = [every(r['expert', 0.0]['found'].m) for r in L if r['map'] not in off and ('expert', 0.0) in r]
    fine += [f'{len(W) - len(odd)} armes sur {len(W)} dans la norme'] * bool(W) + ([f'{len(pace)} stages sur {len(L)} donnent un objet toutes les {min(pace):.0f} à {max(pace):.0f} s'] if pace else [])
    H.append('<h2>Ce qui va bien</h2><div class=fiche><ul>' + ''.join(f'<li>{x}' for x in fine) + '</ul></div>' if fine else '')
    H.append(f'<p class=cap>Chaque combat est refait 3 à 8 fois. Le joueur simulé est réglé et vérifié sur {len(real()) or "de"} vraies parties. La foule : Grand Marais et Pyramide. Les boss : Lanmola et Ganon.</p>')
    path = Path(path)
    path.write_text(f'<!DOCTYPE html><html lang=fr><head><meta charset=utf-8><meta name=viewport content="width=device-width"><title>Labo, en bref</title><style>{CSS}</style></head><body><main>{"".join(H)}</main></body></html>', encoding='utf8')
    return path
