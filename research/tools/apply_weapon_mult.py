"""Reporte dans data/weapons.ron les multiplicateurs de puissance du calibrage (`balance_arena`).
Usage : python apply_weapon_mult.py <racine du projet> <fichier avec des lignes `MULT arme x`>
m >= 1 : degats x m (base, bonus Damage des niveaux, flammes au sol, brulure) ;
m < 1  : degats x m^0,75 et recharge de base / m^0,25 (comme `scale_power`).
Lignes `BOSS arme x` (1.5.0) : multiplicateur de degats contre les boss, multiplie celui deja ecrit."""
import re
import sys

ROOT, MULTS = sys.argv[1], sys.argv[2]
mult, boss = {}, {}
for line in open(MULTS, encoding='utf-8'):
    p = line.split()
    if len(p) == 3 and p[0] == 'MULT':
        mult[p[1]] = float(p[2])
    if len(p) == 3 and p[0] == 'BOSS':
        boss[p[1]] = float(p[2])

path = f'{ROOT}/data/weapons.ron'
raw = open(path, 'rb').read()
crlf = b'\r\n' in raw
text = raw.decode('utf-8').replace('\r\n', '\n')


def rnd(x):
    return f'{round(x):.1f}' if x >= 10 else f'{round(x * 2) / 2:.1f}'


def num(m, f, key):
    return lambda g: f'{key}{rnd(float(g.group(1)) * f)}'


out, cur = [], None
for line in text.split('\n'):
    h = re.match(r'^    "([a-z_]+)": \($', line)
    if h:
        cur = h.group(1)
    m = mult.get(cur, 1.0)
    if cur and abs(m - 1.0) > 0.01 and not line.lstrip().startswith('//'):
        dmg = m if m >= 1 else m ** 0.75
        if 'base: (' in line or (line.startswith('               ') and 'damage:' in line and 'beam' not in line):
            line = re.sub(r'\bdamage: ([0-9.]+)', num(m, dmg, 'damage: '), line)
            if m < 1:
                line = re.sub(r'\bcooldown: ([0-9.]+)', lambda g: f'cooldown: {float(g.group(1)) / m ** 0.25:.2f}', line)
        line = re.sub(r'\bDamage\(([0-9.]+)\)', lambda g: f'Damage({rnd(float(g.group(1)) * dmg)})', line)
        if 'zone:' in line or 'Burn(' in line:
            line = re.sub(r'\bdps: ([0-9.]+)', num(m, dmg, 'dps: '), line)
    # deuxieme ligne de l'arme (kind) : reglage des boss
    if cur in boss and line.startswith('        kind:'):
        old = re.search(r' boss: ([0-9.]+),', line)
        x = round((float(old.group(1)) if old else 1.0) * boss[cur], 1)
        line = re.sub(r' boss: [0-9.]+,', '', line)
        line += f' boss: {x},' if x > 1.05 else ''
    out.append(line)
res = '\n'.join(out)
if crlf:
    res = res.replace('\n', '\r\n')
open(path, 'wb').write(res.encode('utf-8'))
print(f'{len(mult)} multiplicateurs appliques')
