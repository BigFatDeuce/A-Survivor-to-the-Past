"""Reequilibre les personnages (vraies valeurs : PV et bonus) d'apres char_power.rebalance.
Usage : python apply_char_balance.py <racine du projet>
Ecrit data/characters/*.ron (et la ligne de commentaire `// avantages ...`) et data/zspr_characters.ron
(gen_zspr_chars.py applique la meme fonction s'il est relance)."""
import glob
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
import char_power as cp  # noqa: E402

ROOT = sys.argv[1]
NAMES = dict(Might='degats', Area='zone', Cooldown='recharge', Duration='duree', Speed='vitesse des projectiles',
             MoveSpeed='marche', MaxHp='vie', Armor='armure', Magnet='attraction', DashCooldown='recharge du dash',
             Regen='regeneration', Luck='chance', Growth='experience')
GOOD_LOW = {'Cooldown', 'DashCooldown'}
# bonus cites en chiffres dans les descriptions (data/lang) : inchanges
FROZEN = dict(naruto={'Might'}, sasuke={'Might'}, sakura={'Area'}, kakashi={'Cooldown'}, gaara={'Armor'},
              rock_lee={'MoveSpeed', 'Area'}, might_guy={'Might'}, zabuza={'Might'}, jiraiya={'Magnet', 'Area'},
              konohamaru={'Luck', 'Growth'}, joseph={'Armor'}, emperor={'Might', 'Area'})
LANGS = ['fr', 'en', 'de', 'es', 'it', 'pt', 'ja']
hearts = {}
FR = open(os.path.join(ROOT, 'data', 'lang', 'fr.ron'), encoding='utf-8').read()


def trait(cid):
    """Ce que la description francaise affirme de la vie du personnage."""
    m = re.search(rf'"char\.{cid}\.desc": "(.*)"', FR)
    d = m.group(1).lower() if m else ''
    return 'fragile' if re.search(r'fragile|seulement|mais [^.]*[0-9] coeurs', d) else 'robust' if re.search(r'robuste|résistant|encaisse', d) else ''


def fmt(v):
    return f'{v:.1f}' if v == round(v, 1) else f'{v:g}'


def stats_ron(stats):
    return '[' + ', '.join(f'({s}, {fmt(v)})' for s, v in stats) + ']'


def word(s, v):
    if s == 'Amount':
        return f'+{v:g} projectile' + ('s' if v > 1 else '')
    if s in ('Armor', 'MaxHp', 'Regen'):
        return f'{NAMES[s]} {v:+g}'
    return f'{NAMES[s]} {v * 100:+.0f} %'


def comment(hp, stats):
    good = [word(s, v) for s, v in stats if (v < 0) == (s in GOOD_LOW)]
    bad = [word(s, v) for s, v in stats if (v < 0) != (s in GOOD_LOW)]
    hearts = f'{hp / 10:g} coeurs'
    return f"avantages : {', '.join(good) or 'aucun'} ; defauts : {', '.join(bad) or 'aucun'} ; {hearts} (1.1.0)"


def rewrite(block, hp, stats):
    block = re.sub(r'\bmax_hp: [0-9.]+', f'max_hp: {fmt(hp)}', block, count=1)
    return re.sub(r'\bstats: \[.*?\],', f'stats: {stats_ron(stats)},', block, count=1)


def load(path):
    raw = open(path, 'rb').read().decode('utf-8')
    return raw.replace('\r\n', '\n'), '\r\n' in raw


def save(path, text, crlf):
    open(path, 'wb').write((text.replace('\n', '\r\n') if crlf else text).encode('utf-8'))


changed = 0
for f in sorted(glob.glob(os.path.join(ROOT, 'data', 'characters', '*.ron'))):
    text, crlf = load(f)
    ch = cp.parse(text)
    cid = os.path.basename(f)[:-4]
    # coeurs entiers ou demi-coeurs gardes (les descriptions les citent)
    hp, stats = cp.rebalance(ch, cp.TARGET, False, FROZEN.get(cid, ()), 10.0, trait(cid))
    if (hp, stats) == (ch['max_hp'], ch['stats']):
        continue
    if hp != ch['max_hp']:
        hearts[cid] = (int(ch['max_hp'] // 10), int(hp // 10))
    text = rewrite(text, hp, stats)
    if re.search(r'^    // avantages.*$', text, re.M):
        text = re.sub(r'^    // avantages.*$', '    // ' + comment(hp, stats), text, count=1, flags=re.M)
    else:
        text = re.sub(r'^(    stats: )', '    // ' + comment(hp, stats) + '\n' + r'\1', text, count=1, flags=re.M)
    save(f, text, crlf)
    changed += 1
    print(f'{os.path.basename(f)[:-4]:20} {ch["max_hp"]:.0f} -> {hp:.0f} PV  {ch["stats"]} -> {stats}')

# nombre de coeurs cite dans les descriptions (partie entiere : 4,5 -> 5,5 ; 4 coeurs et demi -> 5 ...)
for lang in LANGS:
    lp = os.path.join(ROOT, 'data', 'lang', lang + '.ron')
    text, crlf = load(lp)
    for cid, (old, new) in hearts.items():
        m = re.search(rf'^(\s*"char\.{cid}\.desc": ")(.*)(",?)$', text, re.M)
        tok = rf'(?<![+\-0-9]){old}(?![0-9%]| %)'
        if not m or len(re.findall(tok, m.group(2))) != 1:
            if m and len(re.findall(tok, m.group(2))) > 1:
                print(f'  {lang} {cid} : plusieurs {old} : a corriger a la main')
            continue
        line = m.group(1) + re.sub(tok, str(new), m.group(2)) + m.group(3)
        text = text[:m.start()] + line + text[m.end():]
    save(lp, text, crlf)

zp = os.path.join(ROOT, 'data', 'zspr_characters.ron')
text, crlf = load(zp)


def fix(m):
    global changed
    ch = cp.parse('\n' + m.group(2))
    hp, stats = cp.rebalance(ch, cp.TARGET, True)
    if (hp, stats) == (ch['max_hp'], ch['stats']):
        return m.group(0)
    changed += 1
    return m.group(1) + rewrite(m.group(2), hp, stats) + m.group(3)


text = re.sub(r'(\n    "\w+": \()(.*?)(\n    \),)', fix, text, flags=re.S)
save(zp, text, crlf)
print(f'{changed} personnages modifies')
