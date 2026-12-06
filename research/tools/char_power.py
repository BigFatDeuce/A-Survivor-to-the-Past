"""Note de chaque personnage d'apres la valeur mesuree de ses caracteristiques (`balance_stats`).
Usage : python char_power.py <racine du projet>  -> tableau trie (note = gain en log(1 + chutes) ; negatif = plus fort).
Module : `read_all(root)` et `power(ch)` servent aussi a reequilibrer."""
import glob
import os
import re
import sys

# Personnage neutre : Link sans bonus.
NEUTRAL = dict(max_hp=60.0, speed=86.0, magnet=34.0, dash_speed=330.0, dash_cd=1.8, radius=5.0, weapon='sword')
# Effet par unite sur log(1 + chutes) (negatif = mieux), rempli d'apres balance_stats.
# balance_stats (1.1.0, 3 stages x 10 parties, erreur type ~0,045 par ligne) : pentes combinees bonus/malus ;
# vitesse de marche et dash : nuls pour le robot (il esquive mal), utiles a un joueur : moitie d'une estimation a la main
# (verifie par balance_chars : avec l'estimation entiere, les lents et robustes restaient trop forts).
VALUES = dict(hp=-0.009, speed=-0.002, magnet=-0.008, dash_cd=0.055, dash_speed=-0.0002, radius=0.087,
              Might=-0.40, Area=-0.48, Cooldown=0.25, Amount=-0.148, Duration=-0.35, Speed=-0.25, MoveSpeed=-0.20,
              MaxHp=-0.009, Armor=-0.045, Magnet=-0.25, DashCooldown=0.125, Regen=-0.07, Luck=-0.23, Growth=-0.31)
# arme de depart : debut de partie seulement (armes calibrees par balance_arena) ; mesure divisee par deux, sauf
# l'arc (balance_chars : les quatre personnages a l'arc restaient faibles de 0,1 a 0,3 une fois le projectile en plus retire)
WEAPON = dict(bombs=-0.02, magic_powder=-0.013, fire_rod=-0.026, bow=0.10, boomerang=0.013, ice_rod=0.026,
              hookshot=0.014, hammer=-0.017, cane_of_somaria=-0.022, byrna=-0.01, bees=0.024, flute=-0.052,
              ocarina=-0.01, slingshot=0.028, lantern=-0.03, gust_jar=-0.048, din_fire=-0.03, roc_feather=-0.073)


def parse(block):
    num = lambda k: float(re.search(rf'\b{k}: ([0-9.]+)', block).group(1))
    dash = re.search(r'dash: \(speed: ([0-9.]+), duration: ([0-9.]+), cooldown: ([0-9.]+)\)', block)
    rad = re.search(r'\bradius: ([0-9.]+)', block)
    st = re.search(r'\bstats: \[(.*?)\],', block)
    stats = [(a, float(b)) for a, b in re.findall(r'\((\w+), (-?[0-9.]+)\)', st.group(1))] if st else []
    return dict(name=re.search(r'name: "([^"]*)"', block).group(1), max_hp=num('max_hp'),
                speed=float(re.search(r'\n\s*(?:max_hp: [0-9.]+, )?speed: ([0-9.]+)', block).group(1)),
                magnet=num('magnet'), dash_speed=float(dash.group(1)), dash_cd=float(dash.group(3)),
                radius=float(rad.group(1)) if rad else 5.0, weapon=re.search(r'weapon: "(\w+)"', block).group(1), stats=stats)


def read_all(root):
    out = {}
    for f in sorted(glob.glob(os.path.join(root, 'data', 'characters', '*.ron'))):
        out[os.path.basename(f)[:-4]] = parse(open(f, encoding='utf-8').read())
    z = open(os.path.join(root, 'data', 'zspr_characters.ron'), encoding='utf-8').read()
    for m in re.finditer(r'\n    "(\w+)": \((.*?)\n    \),', z, re.S):
        out[m.group(1)] = parse('\n' + m.group(2))
    return out


def power(ch):
    p = (ch['max_hp'] - NEUTRAL['max_hp']) * VALUES['hp'] + (ch['speed'] - NEUTRAL['speed']) * VALUES['speed']
    p += (ch['magnet'] - NEUTRAL['magnet']) * VALUES['magnet'] + (ch['dash_cd'] - NEUTRAL['dash_cd']) * VALUES['dash_cd']
    p += (ch['dash_speed'] - NEUTRAL['dash_speed']) * VALUES['dash_speed'] + (ch['radius'] - NEUTRAL['radius']) * VALUES['radius']
    for s, v in ch['stats']:
        p += stat_value(s, v)
    return p + WEAPON.get(ch['weapon'], 0.0)


def stat_value(s, v):
    """Valeur d'un bonus : pente du cote positif ou negatif (mesures separees quand elles existent)."""
    pos, neg = VALUES[s] if isinstance(VALUES[s], tuple) else (VALUES[s], VALUES[s])
    return v * (pos if v > 0 else neg)


if __name__ == '__main__':
    chars = read_all(sys.argv[1])
    rows = sorted(((power(c), k, c) for k, c in chars.items()), key=lambda r: r[0])
    for p, k, c in rows:
        print(f"{p:+.3f}  {k:28} {c['name']:24} {c['max_hp']:5.0f} PV {c['weapon']:16} {c['stats']}")


# Valeurs rondes permises pour chaque bonus (en valeur absolue ; le signe d'origine est garde).
LADDER = dict(Might=[0.05, 0.1, 0.15, 0.2, 0.25, 0.3], Area=[0.05, 0.1, 0.15, 0.2, 0.25], Cooldown=[0.05, 0.08, 0.1, 0.12, 0.15],
              Duration=[0.1, 0.15, 0.2, 0.25], Speed=[0.1, 0.15, 0.2, 0.25], MoveSpeed=[0.03, 0.05, 0.08, 0.1, 0.12, 0.15, 0.2],
              Armor=[1.0, 2.0, 3.0], Magnet=[0.1, 0.2, 0.3, 0.4], DashCooldown=[0.1, 0.15, 0.2, 0.25, 0.3], Regen=[0.1, 0.15, 0.2],
              Luck=[0.05, 0.1, 0.15, 0.2, 0.25, 0.3], Growth=[0.05, 0.1, 0.15], MaxHp=[5.0, 10.0, 15.0, 20.0])
TOLERANCE = 0.02
# cout d'un cran de plus sur une caracteristique deja modifiee (repartit les changements)
SPREAD = 0.03
# note visee : la mediane des 375 personnages avant le reequilibrage de 1.1.0 (environ Link)
TARGET = -0.068


def hp_bounds(orig, free, trait=''):
    """PV permis : libres (30-100) pour les personnages du Randomizer ; pour les autres, 40-100, sauf ce que
    la description affirme : `fragile` (sous 60) ou `robust` (60 ou plus)."""
    if free:
        return 30.0, 100.0
    return {'fragile': (40.0, 55.0), 'robust': (60.0, 100.0)}.get(trait, (40.0, 100.0))


def rebalance(ch, target, free, frozen=(), hp_step=5.0, trait=''):
    """Rapproche la note du personnage de `target` par petits pas (PV de `hp_step` en `hp_step`, bonus d'un
    cran sur leur echelle, sans en retirer ni changer de signe ; `frozen` : bonus cites en chiffres dans la
    description, inchanges). Les pas se repartissent sur toutes les caracteristiques (chaque cran deja fait
    sur l'une la rend moins prioritaire) : le personnage garde son profil, en plus ou moins marque.
    Renvoie (PV, bonus)."""
    hp, stats = ch['max_hp'], list(ch['stats'])
    lo, hi = hp_bounds(ch['max_hp'], free, trait)
    moved = {}
    note = lambda h, st: power(dict(ch, max_hp=h, stats=st))
    for _ in range(40):
        gap = abs(note(hp, stats) - target)
        if gap <= TOLERANCE:
            break
        moves = [('hp', hp + d, stats) for d in (-hp_step, hp_step) if lo <= hp + d <= hi]
        for i, (s, v) in enumerate(stats):
            lad = LADDER.get(s)
            if s in frozen or not lad or abs(v) not in lad:
                continue
            k = lad.index(abs(v))
            for j in (k - 1, k + 1):
                if 0 <= j < len(lad):
                    moves.append((s, hp, stats[:i] + [(s, lad[j] if v > 0 else -lad[j])] + stats[i + 1:]))
        moves = [m for m in moves if abs(note(m[1], m[2]) - target) < gap]
        if not moves:
            break
        key, hp, stats = min(moves, key=lambda m: abs(note(m[1], m[2]) - target) + SPREAD * (moved.get(m[0], 0) + 1))
        moved[key] = moved.get(key, 0) + 1
    return hp, stats
