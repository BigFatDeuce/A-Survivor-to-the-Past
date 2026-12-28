"""1.4.0 : stats des personnages d'apres leur « ADN » (univers d'origine), equilibrees au bareme de points.
Usage : python char_dna.py <racine du projet> [--write]  -> tableau (et ecrit les .ron avec --write).

Tous les personnages ont les caracteristiques de base de Link (60 PV, marche 86, attraction 34, dash 330 /
0,15 s / 1,8 s, rayon 5) ; seuls leurs bonus et malus les distinguent. Chacun a 1 a 3 bonus et 1 ou 2 malus,
jamais la meme stat des deux cotes, autant de points en bonus qu'en malus et la meme intensite pour tous.
L'arme de depart ne compte pas (le marchand d'armes en vend d'autres).
Points : `balance_stats3` (game/src/balance.rs), survie pour moitie, horde et boss pour un quart chacun.
gen_zspr_chars.py reprend `solve` pour les personnages du Randomizer."""
import os
import re
import sys

BASE = dict(max_hp=60.0, speed=86.0, magnet=34.0, dash="(speed: 330.0, duration: 0.15, cooldown: 1.8)")
STAT = dict(MIG="Might", ARE="Area", CD="Cooldown", DUR="Duration", PSP="Speed", MOV="MoveSpeed", HP="MaxHp",
            ARM="Armor", MAG="Magnet", DCD="DashCooldown", REG="Regen", LCK="Luck", XP="Growth")
LOW = {"CD", "DCD"}  # plus bas = mieux
# pas d'arrondi et plafonds (bonus, malus) en valeur absolue
# 1.5.0 : bonus de recharge plafonne a 4 % (0.2 avant) : trop forte cumulee avec les objets et la boutique
STEP = dict(MIG=0.05, ARE=0.05, CD=0.01, DUR=0.05, PSP=0.05, MOV=0.05, HP=5.0, ARM=1.0, MAG=0.1, DCD=0.05,
            REG=0.05, LCK=0.05, XP=0.05)
# et ceux de l'attraction et de la recharge du dash baisses un peu (demande du joueur)
CAP = dict(MIG=(0.3, 0.25), ARE=(0.3, 0.25), CD=(0.04, 0.15), DUR=(0.4, 0.3), PSP=(0.4, 0.3), MOV=(0.2, 0.15),
           HP=(30.0, 20.0), ARM=(4.0, 3.0), MAG=(0.5, 0.4), DCD=(0.3, 0.3), REG=(0.3, 0.0), LCK=(0.4, 0.3),
           XP=(0.25, 0.2))
# points par unite (bonus, malus) : balance_stats3 du 2026-12-19 (40 graines x 3 stages, Link neutre).
# Mesure de survie (chutes, en log) sur toute la partie, qui compte aussi la vitesse a vider la horde, plus
# 0,3 x le gain de degats/s sur un boss (calcule : degats, recharge ; un peu pour zone, duree, chance), x 10.
# Chaque cote moyenne a moitie avec l'autre (erreur type ~0,025 par mesure). Le robot esquive mal : marche,
# dash et vitesse des projectiles sont estimes pour un joueur : 10 % de marche = 5 % de degats, 10 % de
# recharge du dash = 2,5 %, 10 % de vitesse des projectiles = 1,5 %. Vie, armure et regeneration ne jouent
# que sur la survie : leur mesure compte pour moitie (la survie fait la moitie du bareme).
# 1.5.0 : poids recalcules avec la nouvelle recharge des armes (additionnee, plafonnee), les paquets de monstres et leur vie :
# nouvelle mesure (2026-12-21) moyennee avec l'ancienne, meme poids des deux cotes. Reliques : `meta::relic_power`, x 10.
_P = dict(MIG=6.0, ARE=6.5, CD=8.0, DUR=2.5, PSP=1.2, MOV=4.5, HP=0.085, ARM=0.2, MAG=1.2, DCD=1.5, REG=0.5, LCK=1.0, XP=5.0)
POINTS = {k: (v, v) for k, v in _P.items()}
# 1.5.1 : bonus de chance baisses d'un quart et d'attraction d'un cinquieme, apres l'equilibrage (les autres lignes ne
# bougent pas ; malus gardes)
CUT = dict(LCK=0.75, MAG=0.8)
# points de chaque cote (bonus = malus = TARGET) et repartition entre les lignes
TARGET = 1.2
# cote trop faible au plafond (stats peu cheres) : ligne ajoutee, la premiere qui manque au personnage
FILL_GOOD = ["HP", "MIG", "CD", "ARE", "XP"]
FILL_BAD = ["HP", "MIG", "CD", "ARE", "XP"]
SHARE = {1: [1.0], 2: [0.6, 0.4], 3: [0.45, 0.3, 0.25]}

# id : (arme de depart, bonus du plus marque au moins marque, malus)
DNA = {
    "adolf": ("bow", "CD", "LCK"),  # (inconnu : sens gardes)
    "arwing": ("bow", "PSP CD MOV", "HP"),
    "asmongold": ("hammer", "XP MIG", "MOV"),
    "ashe": ("bow", "CD PSP", "HP ARM"),
    "aw_orange": ("bow", "MIG CD", "LCK"),
    "aw_blue": ("ice_rod", "ARM XP", "MOV"),
    "aw_yellow": ("fire_rod", "MIG HP", "CD"),
    "aw_green": ("boomerang", "MOV PSP", "ARM"),
    "aw_black": ("bombs", "ARE MIG", "DCD"),
    "crono": ("sword", "MIG PSP", "ARM"),
    "marle": ("bow", "REG PSP", "ARM"),
    "lucca": ("fire_rod", "ARE XP", "HP"),
    "frog": ("sword", "ARM DCD", "ARE"),
    "robo": ("hookshot", "HP MIG", "MOV"),
    "ayla": ("boomerang", "MIG MOV", "ARM"),
    "magus": ("cane_of_somaria", "ARE DUR", "MOV"),
    "dq_hero_m": ("sword", "MIG ARM", "XP"),
    "dq_hero_f": ("sword", "MIG REG", "DCD"),
    "dq_warrior_m": ("sword", "HP ARM", "MOV"),
    "dq_warrior_f": ("sword", "MIG ARM", "CD"),
    "dq_pilgrim_m": ("byrna", "REG ARM", "MIG"),
    "dq_pilgrim_f": ("byrna", "REG DUR", "MIG"),
    "dq_mage_m": ("fire_rod", "ARE CD", "ARM"),
    "dq_mage_f": ("ice_rod", "ARE MIG", "HP"),
    "dq_fighter_m": ("roc_feather", "MIG MOV", "ARM"),
    "dq_fighter_f": ("roc_feather", "MOV DCD", "ARM"),
    "dq_merchant_m": ("slingshot", "LCK MAG", "CD"),
    "dq_merchant_f": ("hookshot", "LCK XP", "MIG"),
    "dq_jester_m": ("ocarina", "LCK DUR", "MIG"),
    "dq_jester_f": ("boomerang", "LCK DCD", "ARM"),
    "dq_thief_m": ("boomerang", "MOV LCK", "HP"),
    "dq_thief_f": ("slingshot", "MOV MAG", "ARM"),
    "dq_sage_m": ("cane_of_somaria", "ARE REG", "MOV"),
    "dq_sage_f": ("cane_of_somaria", "ARE DUR", "HP"),
    "dq_elf_queen": ("magic_powder", "DUR REG", "MOV"),
    "dq_elf": ("bow", "PSP MOV", "HP"),
    "dq_dwarf": ("hammer", "MIG HP", "MOV"),
    "dq_priest": ("lantern", "REG HP", "MIG"),
    "dq_nun": ("ocarina", "REG XP", "MIG"),
    "dq_pirate_f": ("hookshot", "MIG PSP", "ARM"),
    "dq_pirate_m": ("bombs", "HP MIG", "LCK"),
    "nayru": ("ocarina", "REG DUR", "MIG"),
    "ralph": ("sword", "MIG CD", "LCK"),
    "crusader": ("sword", "MIG ARM", "DCD"),
    "paper_mario": ("hammer", "ARM DCD", "HP"),
    "gengar": ("magic_powder", "MIG DCD", "HP"),
    "celebi": ("ocarina", "REG LCK", "MIG"),
    "subrosian": ("hammer", "ARM HP", "MOV"),
    "blue_falcon": ("fire_rod", "MOV DCD", "HP"),
    "co_esquie": ("magic_powder", "HP ARE", "MOV"),
    "co_gustave": ("sword", "MIG CD", "MOV"),
    "co_lune": ("fire_rod", "ARE CD", "HP"),
    "co_maelle": ("sword", "MOV LCK", "HP"),
    "co_monoco": ("hammer", "MIG ARM", "MOV"),
    "co_sciel": ("boomerang", "LCK DUR", "MIG"),
    "co_verso": ("sword", "MIG LCK", "DCD"),
    "crewmate": ("bombs", "LCK MAG", "MIG"),
    "deku_link": ("bees", "DUR MAG", "HP"),
    "emperor": ("sword", "MIG ARE", "MOV"),
    "gaara": ("gust_jar", "ARM HP", "MOV"),
    "game_watch": ("hammer", "LCK MIG", "HP"),
    "ganondorf": ("sword", "MIG ARM HP", "MOV DCD"),
    "isaac": ("slingshot", "CD PSP", "HP"),
    "jiraiya": ("ocarina", "MAG ARE", "MOV"),
    "joseph": ("hammer", "ARM", "MOV"),  # (inconnu : sens gardes)
    "kakashi": ("hookshot", "CD DUR", "MIG"),
    "kirby_falcon": ("din_fire", "MIG", "MOV"),
    "kirby_gw": ("magic_powder", "LCK DUR", "MIG"),
    "koopa_bros": ("boomerang", "ARM MOV", "MIG"),
    "konohamaru": ("bombs", "LCK XP", "HP"),
    "link": ("sword", "MIG ARM", "LCK"),
    "link_awakening": ("magic_powder", "LCK MAG", "MIG"),
    "link_capless": ("bombs", "MIG ARE ARM", "CD MOV"),
    "link_fsa": ("sword", "CD", "MIG"),
    "link_gothic": ("bombs", "MIG LCK", "HP"),
    "link_minish": ("boomerang", "LCK MOV", "HP"),
    "link_nes": ("bow", "CD PSP", "MIG ARE"),
    "link_ooa": ("fire_rod", "ARE DUR", "PSP"),
    "link_oot": ("sword", "MIG HP", "MOV"),
    "luxo": ("lantern", "ARE MOV", "MIG"),
    "magikarp": ("roc_feather", "LCK MAG", "MOV MIG"),
    "mario": ("roc_feather", "DCD LCK", "ARM"),
    "might_guy": ("din_fire", "MIG MOV", "LCK"),
    "naruto": ("bees", "CD REG", "MIG"),
    "noob_saibot": ("hookshot", "DCD MIG", "HP"),
    "rock_lee": ("roc_feather", "MOV DCD", "ARE"),
    "sakura": ("hammer", "MIG REG", "DCD"),
    "sasuke": ("fire_rod", "MIG CD", "LCK"),
    "sea_zora": ("fire_rod", "ARM HP", "MOV"),
    "shaco": ("cane_of_somaria", "LCK DCD", "HP"),
    "shadow_link": ("sword", "MIG CD", "LCK XP"),
    "sheik": ("bow", "MOV DCD", "MIG"),
    "shy_guy": ("ice_rod", "LCK", "XP MIG"),  # (inconnu : sens gardes)
    "simon": ("hookshot", "MIG HP", "MOV"),
    "skull_kid": ("ocarina", "LCK DUR", "HP"),
    "sonic": ("roc_feather", "MOV DCD", "HP"),
    "stormtrooper": ("bow", "ARM CD", "LCK"),
    "three_of_a_kind": ("boomerang", "LCK MOV", "HP"),
    "toon_link": ("hookshot", "MOV DCD", "HP"),
    "triforce_trophy": ("sword", "MIG CD ARM", "MOV"),
    "vivi": ("fire_rod", "ARE CD", "HP"),
    "zabuza": ("sword", "MIG HP", "CD"),
    "zelda": ("cane_of_somaria", "DUR XP CD", "MIG"),
    "zelda_gothic": ("magic_powder", "ARE DUR", "ARM MIG"),
    "zspr_abigail": ("magic_powder", "DUR ARE", "MOV"),  # (inconnu : sens gardes)
    "zspr_adol": ("sword", "MIG MOV", "ARM"),
    "zspr_aggretsuko": ("ocarina", "MIG ARE", "ARM"),
    "zspr_alice": ("ice_rod", "XP DCD", "MOV"),  # (inconnu : sens gardes)
    "zspr_angry_video_game_nerd": ("bow", "CD PSP", "LCK"),
    "zspr_arcane": ("byrna", "XP REG", "MIG"),  # (inconnu : sens gardes)
    "zspr_ark": ("sword", "MOV DCD", "ARM"),
    "zspr_ark_dorana": ("sword", "MIG DCD", "HP"),
    "zspr_arrghus": ("byrna", "ARM HP", "MOV"),
    "zspr_astronaut": ("bow", "LCK REG", "MIG"),  # (inconnu : sens gardes)
    "zspr_asuna": ("sword", "CD MOV", "HP"),
    "zspr_badeline": ("fire_rod", "MIG DCD", "LCK"),
    "zspr_bananas_in_pyjamas": ("hammer", "PSP ARM", "DCD"),  # (inconnu : sens gardes)
    "zspr_bandit": ("byrna", "LCK MAG", "ARM"),
    "zspr_batman": ("boomerang", "ARM DCD", "MAG"),
    "zspr_beau": ("sword", "ARM MOV", "CD"),  # (inconnu : sens gardes)
    "zspr_bewp": ("cane_of_somaria", "MOV PSP", "CD"),  # (inconnu : sens gardes)
    "zspr_bigkey": ("cane_of_somaria", "LCK MAG", "PSP"),  # (inconnu : sens gardes)
    "zspr_birb": ("sword", "ARM ARE", "MOV"),  # (inconnu : sens gardes)
    "zspr_birdo": ("slingshot", "PSP CD", "MOV"),
    "zspr_blackmage": ("fire_rod", "ARE MIG", "HP"),
    "zspr_blacksmithlink": ("hammer", "MIG ARM", "MOV"),
    "zspr_blazer": ("sword", "MIG XP", "MOV"),
    "zspr_blossom": ("ice_rod", "CD MOV", "HP"),
    "zspr_bob": ("cane_of_somaria", "PSP LCK", "XP"),  # (inconnu : sens gardes)
    "zspr_bobross": ("magic_powder", "REG LCK", "MIG"),
    "zspr_boco": ("roc_feather", "MOV DCD", "MIG"),
    "zspr_boo": ("magic_powder", "DCD DUR", "MIG"),
    "zspr_boo_two": ("magic_powder", "DCD LCK", "HP"),
    "zspr_bottle_o_goo": ("cane_of_somaria", "ARE MAG", "DCD"),  # (inconnu : sens gardes)
    "zspr_botw_link": ("bow", "MIG DCD", "DUR"),
    "zspr_botw_zelda": ("cane_of_somaria", "XP MAG", "MIG"),
    "zspr_bowser": ("fire_rod", "MIG ARM HP", "MOV DCD"),
    "zspr_bowsette": ("fire_rod", "MIG ARM", "MOV"),
    "zspr_bowsette_red": ("din_fire", "MIG ARE", "DCD"),
    "zspr_branch": ("cane_of_somaria", "ARM HP", "LCK"),
    "zspr_brian": ("cane_of_somaria", "MAG MOV", "PSP"),  # (inconnu : sens gardes)
    "zspr_broccoli": ("bees", "PSP DUR", "ARE"),  # (inconnu : sens gardes)
    "zspr_bronzor": ("byrna", "ARM DUR", "MOV"),
    "zspr_bsboy": ("hookshot", "MIG ARE", "MOV"),  # (inconnu : sens gardes)
    "zspr_bsgirl": ("fire_rod", "PSP XP", "DCD"),  # (inconnu : sens gardes)
    "zspr_bubbles": ("ocarina", "LCK CD", "HP"),
    "zspr_bullet_bill": ("bombs", "MIG MOV", "DCD"),
    "zspr_buttercup": ("hammer", "MIG DCD", "XP"),
    "zspr_cactuar": ("slingshot", "DCD MOV", "HP"),
    "zspr_cadence": ("sword", "CD MIG", "DCD"),
    "zspr_carlsagan42": ("fire_rod", "CD LCK", "PSP"),  # (inconnu : sens gardes)
    "zspr_casual_zelda": ("sword", "MAG DUR", "CD"),  # (inconnu : sens gardes)
    "zspr_cat": ("sword", "ARE DUR", "XP"),  # (inconnu : sens gardes)
    "zspr_catboo": ("magic_powder", "MOV ARE", "PSP"),  # (inconnu : sens gardes)
    "zspr_cdilink": ("sword", "PSP LCK", "DCD"),  # (inconnu : sens gardes)
    "zspr_celes": ("ice_rod", "MIG ARM", "LCK"),
    "zspr_charizard": ("fire_rod", "MIG ARE", "ARM"),
    "zspr_cheepcheep": ("ice_rod", "MOV PSP", "HP"),
    "zspr_chibity": ("ice_rod", "MIG ARM", "DCD"),  # (inconnu : sens gardes)
    "zspr_chrizzz": ("sword", "ARM MAG", "MOV"),  # (inconnu : sens gardes)
    "zspr_cinna": ("fire_rod", "ARE MIG", "PSP"),  # (inconnu : sens gardes)
    "zspr_cirno": ("ice_rod", "MIG ARE", "XP"),
    "zspr_clifford": ("hammer", "HP ARE", "MOV"),
    "zspr_clyde": ("byrna", "LCK MOV", "MIG"),
    "zspr_conker": ("slingshot", "LCK MIG", "ARM"),
    "zspr_cornelius": ("sword", "CD PSP", "XP"),  # (inconnu : sens gardes)
    "zspr_corona": ("magic_powder", "PSP CD", "ARE"),  # (inconnu : sens gardes)
    "zspr_cucco": ("bees", "CD MOV", "HP"),
    "zspr_cursor": ("cane_of_somaria", "ARM LCK", "MIG"),  # (inconnu : sens gardes)
    "zspr_d_owls": ("byrna", "ARM DCD", "LCK"),  # (inconnu : sens gardes)
    "zspr_dark_panda": ("hookshot", "REG MAG", "DCD"),  # (inconnu : sens gardes)
    "zspr_darkboy": ("cane_of_somaria", "ARE MOV", "DCD"),  # (inconnu : sens gardes)
    "zspr_darklink_tunic": ("sword", "MIG CD", "LCK"),
    "zspr_darkswatchy": ("bees", "REG CD", "PSP"),  # (inconnu : sens gardes)
    "zspr_darkzelda": ("magic_powder", "MIG DUR", "ARE"),  # (inconnu : sens gardes)
    "zspr_darkzora": ("fire_rod", "MAG CD", "DCD"),
    "zspr_deadpool": ("bow", "REG CD", "ARM"),
    "zspr_deadpool_mythic": ("sword", "REG MIG", "ARM"),
    "zspr_deadrock": ("sword", "PSP XP", "ARE"),  # (inconnu : sens gardes)
    "zspr_decidueye": ("bow", "PSP DCD", "HP"),
    "zspr_dekar": ("sword", "MIG HP", "XP"),
    "zspr_demonlink": ("ice_rod", "XP MAG", "ARE"),  # (inconnu : sens gardes)
    "zspr_dipper": ("lantern", "XP LCK", "MIG"),
    "zspr_dragonite": ("ocarina", "MIG HP", "DCD"),
    "zspr_drake": ("bombs", "DUR MIG", "ARE"),  # (inconnu : sens gardes)
    "zspr_eggplant": ("sword", "REG CD", "XP"),  # (inconnu : sens gardes)
    "zspr_ema_skye": ("magic_powder", "LCK XP", "MIG"),
    "zspr_emosaru": ("hookshot", "CD ARM", "MIG"),  # (inconnu : sens gardes)
    "zspr_ezlo": ("magic_powder", "XP DUR", "HP"),
    "zspr_fierce_deity_link": ("sword", "MIG ARE", "MOV"),
    "zspr_finn": ("sword", "MIG MOV", "LCK"),
    "zspr_finny_bear": ("ice_rod", "CD LCK", "PSP"),  # (inconnu : sens gardes)
    "zspr_fish_floodgate": ("fire_rod", "MIG DUR", "DCD"),  # (inconnu : sens gardes)
    "zspr_flavor_guy": ("sword", "DUR DCD", "MOV"),  # (inconnu : sens gardes)
    "zspr_foxlink": ("fire_rod", "LCK ARE", "MIG"),  # (inconnu : sens gardes)
    "zspr_freya": ("roc_feather", "MIG MOV", "ARM"),
    "zspr_frisk": ("byrna", "REG DCD", "MIG"),
    "zspr_froglink": ("hookshot", "MAG XP", "HP"),
    "zspr_fujin": ("boomerang", "ARE CD", "HP"),
    "zspr_future_trunks": ("sword", "MIG MOV", "ARM"),
    "zspr_gamer": ("sword", "DCD LCK", "ARE"),  # (inconnu : sens gardes)
    "zspr_ganon": ("boomerang", "MIG ARM", "MOV"),
    "zspr_garfield": ("hammer", "HP REG", "MOV"),
    "zspr_garnet": ("bees", "REG XP", "HP"),
    "zspr_garomaster": ("bow", "REG CD", "DCD"),  # (inconnu : sens gardes)
    "zspr_gbc_link": ("sword", "MOV CD", "XP"),  # (inconnu : sens gardes)
    "zspr_geno": ("bow", "PSP LCK", "HP"),
    "zspr_gliitchwiitch": ("fire_rod", "PSP XP", "MIG"),  # (inconnu : sens gardes)
    "zspr_gobli": ("ice_rod", "XP ARM", "MOV"),  # (inconnu : sens gardes)
    "zspr_gooey": ("hookshot", "REG HP", "MIG"),
    "zspr_goomba": ("slingshot", "XP HP", "MIG"),
    "zspr_goose": ("ocarina", "MOV LCK", "ARM"),
    "zspr_grandpoobear": ("magic_powder", "XP REG", "PSP"),  # (inconnu : sens gardes)
    "zspr_gretis": ("bees", "ARE CD", "LCK"),  # (inconnu : sens gardes)
    "zspr_grunclestan": ("hammer", "LCK MAG", "XP"),
    "zspr_guiz": ("sword", "MOV LCK", "ARE"),  # (inconnu : sens gardes)
    "zspr_hanna": ("sword", "ARE DUR", "MIG"),  # (inconnu : sens gardes)
    "zspr_hardhat_beetle": ("byrna", "ARM HP", "MIG"),
    "zspr_hat_kid": ("sword", "MOV DCD", "HP"),
    "zspr_headlesslink": ("ice_rod", "CD MIG", "ARE"),  # (inconnu : sens gardes)
    "zspr_hello_kitty": ("bees", "LCK REG", "MIG"),
    "zspr_hero_of_hyrule": ("sword", "XP MIG", "DCD"),
    "zspr_hidari": ("bees", "MAG PSP", "ARE"),  # (inconnu : sens gardes)
    "zspr_hint_tile": ("cane_of_somaria", "ARE MAG", "XP"),  # (inconnu : sens gardes)
    "zspr_hoarder_bush": ("byrna", "LCK MAG", "MIG"),
    "zspr_hoarder_pot": ("byrna", "LCK MAG", "MIG"),
    "zspr_hoarder_rock": ("bombs", "LCK MAG", "MIG"),
    "zspr_hollow_knight": ("sword", "DCD MIG", "HP"),
    "zspr_hollow_knight_winter": ("sword", "DCD CD", "HP"),
    "zspr_homer": ("magic_powder", "HP LCK", "MOV"),
    "zspr_hotdog": ("bees", "REG ARM", "PSP"),  # (inconnu : sens gardes)
    "zspr_hyruleknight": ("sword", "ARM HP", "MOV"),
    "zspr_ibazly": ("ice_rod", "PSP MOV", "ARE"),  # (inconnu : sens gardes)
    "zspr_ignignokt": ("bow", "PSP CD", "HP"),
    "zspr_informant_woman": ("fire_rod", "DCD MAG", "CD"),  # (inconnu : sens gardes)
    "zspr_inkling": ("bow", "CD MOV", "ARM"),
    "zspr_invisibleman": ("byrna", "ARM XP", "PSP"),  # (inconnu : sens gardes)
    "zspr_jack_frost": ("ice_rod", "CD MIG", "XP"),
    "zspr_jason_frudnick": ("bow", "PSP MAG", "MOV"),
    "zspr_jasp": ("bombs", "MAG PSP", "MIG"),  # (inconnu : sens gardes)
    "zspr_jogurt": ("ice_rod", "REG DCD", "PSP"),  # (inconnu : sens gardes)
    "zspr_kain": ("roc_feather", "MIG DCD", "ARE"),
    "zspr_katsura": ("bees", "DUR MIG", "CD"),  # (inconnu : sens gardes)
    "zspr_kecleon": ("hookshot", "LCK DCD", "MIG"),
    "zspr_kefka": ("fire_rod", "MIG ARE", "HP"),
    "zspr_kenny_mccormick": ("bees", "XP REG", "HP"),
    "zspr_ketchup": ("bombs", "LCK CD", "MIG"),  # (inconnu : sens gardes)
    "zspr_kholdstare": ("ice_rod", "ARM ARE", "MOV"),
    "zspr_king_gothalion": ("bees", "MOV MIG", "XP"),  # (inconnu : sens gardes)
    "zspr_king_graham": ("slingshot", "LCK XP", "MIG"),
    "zspr_kinu": ("cane_of_somaria", "CD LCK", "MIG"),  # (inconnu : sens gardes)
    "zspr_kirby_d3": ("gust_jar", "DUR REG", "MOV"),
    "zspr_kirby_meta": ("gust_jar", "XP HP", "MIG"),
    "zspr_kore8": ("hookshot", "MOV LCK", "PSP"),  # (inconnu : sens gardes)
    "zspr_korok": ("gust_jar", "LCK MAG", "HP"),
    "zspr_kriv": ("fire_rod", "MOV DUR", "DCD"),  # (inconnu : sens gardes)
    "zspr_lakitu": ("bombs", "MOV ARE", "HP"),
    "zspr_lapras": ("ice_rod", "HP ARM", "MOV"),
    "zspr_lest": ("cane_of_somaria", "DUR MAG", "MIG"),  # (inconnu : sens gardes)
    "zspr_lily": ("ice_rod", "ARE MOV", "PSP"),  # (inconnu : sens gardes)
    "zspr_linja": ("sword", "ARE DUR", "DCD"),  # (inconnu : sens gardes)
    "zspr_link_redrawn": ("magic_powder", "ARE ARM", "MIG"),  # (inconnu : sens gardes)
    "zspr_linkhatcolor": ("ice_rod", "MOV DUR", "DCD"),  # (inconnu : sens gardes)
    "zspr_linktuniccolor": ("cane_of_somaria", "DUR REG", "LCK"),  # (inconnu : sens gardes)
    "zspr_little_hylian": ("sword", "CD MAG", "LCK"),  # (inconnu : sens gardes)
    "zspr_littlepony": ("byrna", "DUR LCK", "XP"),  # (inconnu : sens gardes)
    "zspr_locke": ("sword", "LCK MOV", "HP"),
    "zspr_locke_merchant": ("sword", "LCK MAG", "MIG"),
    "zspr_lucario": ("lantern", "MIG DCD", "ARM"),
    "zspr_luffy": ("hookshot", "HP MIG", "XP"),
    "zspr_luigi": ("gust_jar", "DCD MAG", "ARM"),
    "zspr_luna_maindo": ("byrna", "ARE DCD", "CD"),  # (inconnu : sens gardes)
    "zspr_lynel_botw": ("bow", "MIG HP", "DCD"),
    "zspr_madeline": ("sword", "DCD MOV", "HP"),
    "zspr_magus": ("magic_powder", "ARE MIG", "HP"),
    "zspr_maiden": ("fire_rod", "ARE CD", "MIG"),  # (inconnu : sens gardes)
    "zspr_mallow_cat": ("hammer", "PSP ARM", "XP"),  # (inconnu : sens gardes)
    "zspr_mangalink": ("hammer", "MIG DCD", "LCK"),  # (inconnu : sens gardes)
    "zspr_maplequeen": ("hammer", "PSP REG", "MOV"),  # (inconnu : sens gardes)
    "zspr_marin": ("ocarina", "REG LCK", "MIG"),
    "zspr_mario_tanooki": ("roc_feather", "ARM DCD", "MIG"),
    "zspr_mariocappy": ("boomerang", "MOV DCD", "ARM"),
    "zspr_marisa": ("fire_rod", "MIG LCK", "ARM"),
    "zspr_matthias": ("boomerang", "LCK REG", "DCD"),  # (inconnu : sens gardes)
    "zspr_meatwad": ("bees", "HP REG", "XP"),
    "zspr_medallions": ("cane_of_somaria", "DUR PSP", "MIG"),  # (inconnu : sens gardes)
    "zspr_medli": ("flute", "DUR MOV", "HP"),
    "zspr_megaman_x": ("bow", "PSP XP", "HP"),
    "zspr_metroid": ("magic_powder", "REG HP", "MOV"),
    "zspr_mew": ("boomerang", "DUR MOV", "XP"),  # (inconnu : sens gardes)
    "zspr_mike_jones": ("fire_rod", "REG PSP", "MOV"),  # (inconnu : sens gardes)
    "zspr_minish_link": ("sword", "CD MAG", "MIG"),  # (inconnu : sens gardes)
    "zspr_missingno": ("sword", "LCK MAG", "HP"),
    "zspr_moblin": ("bow", "HP MIG", "LCK"),
    "zspr_modernlink": ("cane_of_somaria", "XP MAG", "DCD"),  # (inconnu : sens gardes)
    "zspr_mog": ("ocarina", "LCK REG", "HP"),
    "zspr_momiji": ("sword", "ARM DCD", "XP"),
    "zspr_moosh": ("roc_feather", "HP MIG", "MOV"),
    "zspr_mouse": ("sword", "MAG LCK", "MOV"),  # (inconnu : sens gardes)
    "zspr_ms_paintdog": ("bow", "ARM PSP", "DCD"),  # (inconnu : sens gardes)
    "zspr_mushy": ("byrna", "DUR DCD", "MOV"),  # (inconnu : sens gardes)
    "zspr_naturelink": ("sword", "DCD DUR", "ARE"),  # (inconnu : sens gardes)
    "zspr_navi": ("byrna", "XP DCD", "HP"),
    "zspr_navirou": ("magic_powder", "ARM REG", "MOV"),  # (inconnu : sens gardes)
    "zspr_ned_flanders": ("sword", "REG LCK", "MIG"),
    "zspr_negativelink": ("boomerang", "MIG DUR", "XP"),  # (inconnu : sens gardes)
    "zspr_neosad": ("bow", "LCK MAG", "PSP"),  # (inconnu : sens gardes)
    "zspr_ness": ("fire_rod", "LCK ARE", "HP"),
    "zspr_nia": ("byrna", "MOV ARE", "LCK"),  # (inconnu : sens gardes)
    "zspr_niddraig": ("hammer", "MAG DCD", "MOV"),  # (inconnu : sens gardes)
    "zspr_niko": ("lantern", "LCK XP", "HP"),
    "zspr_oldman": ("lantern", "XP MAG", "MOV"),
    "zspr_ori": ("byrna", "DCD MOV", "HP"),
    "zspr_outlinelink": ("fire_rod", "PSP ARE", "LCK"),  # (inconnu : sens gardes)
    "zspr_parallelworldslink": ("byrna", "ARM REG", "LCK"),  # (inconnu : sens gardes)
    "zspr_paula": ("fire_rod", "ARE CD", "HP"),
    "zspr_peach": ("bombs", "LCK DCD", "MIG"),
    "zspr_penguinlink": ("ice_rod", "XP MIG", "MOV"),
    "zspr_pete": ("ice_rod", "DCD MOV", "ARE"),  # (inconnu : sens gardes)
    "zspr_phoenix_wright": ("magic_powder", "MAG MIG", "XP"),  # (inconnu : sens gardes)
    "zspr_pikachu": ("magic_powder", "MOV CD", "HP"),
    "zspr_pinkribbonlink": ("hammer", "PSP DUR", "CD"),  # (inconnu : sens gardes)
    "zspr_piranha_plant": ("fire_rod", "HP ARM", "MOV"),
    "zspr_plagueknight": ("bombs", "ARE MIG", "HP"),
    "zspr_pokey": ("cane_of_somaria", "MOV ARE", "MIG"),  # (inconnu : sens gardes)
    "zspr_popoi": ("boomerang", "LCK CD", "XP"),  # (inconnu : sens gardes)
    "zspr_poppy": ("sword", "ARE XP", "MOV"),  # (inconnu : sens gardes)
    "zspr_porg_knight": ("hammer", "PSP CD", "MOV"),  # (inconnu : sens gardes)
    "zspr_power_ranger": ("sword", "REG DUR", "ARE"),  # (inconnu : sens gardes)
    "zspr_powerpuff_girl": ("bombs", "PSP LCK", "XP"),  # (inconnu : sens gardes)
    "zspr_pridelink": ("boomerang", "CD ARM", "ARE"),  # (inconnu : sens gardes)
    "zspr_primm": ("bombs", "MOV LCK", "PSP"),  # (inconnu : sens gardes)
    "zspr_princess_bubblegum": ("byrna", "MIG MAG", "XP"),  # (inconnu : sens gardes)
    "zspr_professor": ("sword", "LCK ARE", "DCD"),  # (inconnu : sens gardes)
    "zspr_psyduck": ("ice_rod", "ARE DUR", "XP"),
    "zspr_pug": ("bow", "DUR CD", "ARE"),  # (inconnu : sens gardes)
    "zspr_purplechest_bottle": ("cane_of_somaria", "DUR MOV", "LCK"),  # (inconnu : sens gardes)
    "zspr_pyro": ("fire_rod", "ARE DUR", "ARM"),
    "zspr_quadbanger": ("bees", "MIG CD", "ARE"),  # (inconnu : sens gardes)
    "zspr_rainbowlink": ("sword", "DUR REG", "MOV"),  # (inconnu : sens gardes)
    "zspr_rat": ("bees", "XP ARM", "MOV"),  # (inconnu : sens gardes)
    "zspr_red_mage": ("fire_rod", "ARE MIG", "DCD"),  # (inconnu : sens gardes)
    "zspr_remeer": ("cane_of_somaria", "ARM REG", "ARE"),  # (inconnu : sens gardes)
    "zspr_remus_ruldufus_black": ("sword", "DUR XP", "ARE"),  # (inconnu : sens gardes)
    "zspr_rick": ("bow", "XP CD", "HP"),
    "zspr_robotlink": ("bow", "ARE CD", "XP"),  # (inconnu : sens gardes)
    "zspr_rocko": ("cane_of_somaria", "LCK REG", "MIG"),  # (inconnu : sens gardes)
    "zspr_rottytops": ("bees", "REG HP", "MOV"),
    "zspr_rover": ("magic_powder", "ARE LCK", "MOV"),  # (inconnu : sens gardes)
    "zspr_roykoopa": ("hammer", "MIG HP", "MOV"),
    "zspr_rumia": ("magic_powder", "DUR ARE", "LCK"),
    "zspr_rydia": ("bees", "DUR XP", "HP"),
    "zspr_ryu": ("fire_rod", "MIG CD", "LCK"),
    "zspr_sailormoon": ("boomerang", "LCK DUR", "ARM"),
    "zspr_saitama": ("hammer", "MIG ARM", "XP"),
    "zspr_samus": ("bow", "PSP MIG", "DCD"),
    "zspr_samus_classic": ("bombs", "ARM ARE", "MOV"),
    "zspr_samus_sm": ("bow", "ARM PSP", "MOV"),
    "zspr_santahat_link": ("cane_of_somaria", "ARE DCD", "MIG"),  # (inconnu : sens gardes)
    "zspr_santalink": ("byrna", "DCD ARM", "XP"),  # (inconnu : sens gardes)
    "zspr_scholar": ("fire_rod", "CD ARM", "DCD"),  # (inconnu : sens gardes)
    "zspr_selan": ("bow", "MOV CD", "PSP"),  # (inconnu : sens gardes)
    "zspr_sevens1ns": ("ice_rod", "ARE CD", "MIG"),  # (inconnu : sens gardes)
    "zspr_shadow": ("bow", "MOV CD", "LCK"),
    "zspr_shadowsaku": ("bees", "MIG DUR", "PSP"),  # (inconnu : sens gardes)
    "zspr_shantae": ("hookshot", "MOV DUR", "ARM"),
    "zspr_shuppet": ("magic_powder", "DCD DUR", "HP"),
    "zspr_shy_gal": ("hookshot", "DCD MIG", "PSP"),  # (inconnu : sens gardes)
    "zspr_sighn_waive": ("fire_rod", "MAG PSP", "MIG"),  # (inconnu : sens gardes)
    "zspr_skunk": ("magic_powder", "ARE DUR", "LCK"),
    "zspr_slime": ("roc_feather", "LCK XP", "MIG"),
    "zspr_slowpoke": ("ice_rod", "HP REG", "MOV"),
    "zspr_snes_controller": ("cane_of_somaria", "MOV ARM", "ARE"),  # (inconnu : sens gardes)
    "zspr_sodacan": ("cane_of_somaria", "MIG REG", "LCK"),  # (inconnu : sens gardes)
    "zspr_solaire": ("sword", "ARM MIG", "MOV"),
    "zspr_soldiersprite": ("sword", "ARM HP", "MOV"),
    "zspr_sora": ("sword", "MOV MIG", "LCK"),
    "zspr_sora_kh1": ("sword", "ARE MAG", "XP"),
    "zspr_spongebob": ("bees", "REG LCK", "MIG"),
    "zspr_squall": ("sword", "MIG LCK", "XP"),
    "zspr_squirrel": ("bees", "PSP DUR", "XP"),  # (inconnu : sens gardes)
    "zspr_squirtle": ("ice_rod", "ARM CD", "MOV"),
    "zspr_stalfos": ("boomerang", "REG MIG", "ARM"),
    "zspr_stan": ("sword", "MOV ARM", "PSP"),  # (inconnu : sens gardes)
    "zspr_staticlink": ("hookshot", "DCD MAG", "PSP"),  # (inconnu : sens gardes)
    "zspr_steamedhams": ("magic_powder", "LCK MIG", "CD"),  # (inconnu : sens gardes)
    "zspr_stick_man": ("bees", "MOV MAG", "XP"),  # (inconnu : sens gardes)
    "zspr_superbomb": ("bombs", "MIG ARE", "MOV"),
    "zspr_superbunny": ("bees", "MOV ARE", "XP"),  # (inconnu : sens gardes)
    "zspr_supermeatboy": ("roc_feather", "MOV DCD", "HP"),
    "zspr_susie": ("hammer", "MIG HP", "LCK"),
    "zspr_swatchy": ("byrna", "ARM ARE", "PSP"),  # (inconnu : sens gardes)
    "zspr_tasbot": ("bow", "REG XP", "DCD"),  # (inconnu : sens gardes)
    "zspr_teatime": ("cane_of_somaria", "MAG MIG", "MOV"),  # (inconnu : sens gardes)
    "zspr_terra": ("fire_rod", "MIG ARE", "HP"),
    "zspr_terry": ("hammer", "MIG HP", "DCD"),
    "zspr_tetra": ("bombs", "LCK MAG", "HP"),
    "zspr_tgh": ("sword", "REG PSP", "LCK"),  # (inconnu : sens gardes)
    "zspr_thief": ("boomerang", "LCK MAG", "MIG"),
    "zspr_thinkdorm": ("bow", "ARM PSP", "MIG"),  # (inconnu : sens gardes)
    "zspr_thomcrow": ("byrna", "XP ARE", "PSP"),  # (inconnu : sens gardes)
    "zspr_tile": ("cane_of_somaria", "CD DCD", "MOV"),  # (inconnu : sens gardes)
    "zspr_tingle": ("magic_powder", "MAG XP", "HP"),
    "zspr_tmnt": ("sword", "ARM DCD", "LCK"),
    "zspr_toad": ("bombs", "MOV CD", "MIG"),
    "zspr_toadette": ("bombs", "MOV LCK", "HP"),
    "zspr_toadette_captain": ("bombs", "LCK MAG", "DCD"),
    "zspr_totem_links": ("hookshot", "MOV CD", "ARE"),  # (inconnu : sens gardes)
    "zspr_trogdor": ("din_fire", "MIG ARE", "DCD"),
    "zspr_twilightprincesszelda": ("bow", "PSP LCK", "MIG"),
    "zspr_two_faced": ("bees", "LCK DUR", "MIG"),  # (inconnu : sens gardes)
    "zspr_ty": ("boomerang", "CD MOV", "ARM"),
    "zspr_ultros": ("hookshot", "ARE HP", "XP"),
    "zspr_valeera": ("sword", "LCK DCD", "HP"),
    "zspr_vanillalink": ("ice_rod", "XP ARE", "MIG"),  # (inconnu : sens gardes)
    "zspr_vaporeon": ("ice_rod", "ARM REG", "MOV"),
    "zspr_vegeta": ("fire_rod", "MIG XP", "LCK"),
    "zspr_vera": ("cane_of_somaria", "REG MOV", "PSP"),  # (inconnu : sens gardes)
    "zspr_vitreous": ("bees", "ARE ARM", "MOV"),
    "zspr_vivian": ("fire_rod", "DCD ARE", "HP"),
    "zspr_wario": ("hammer", "MIG MAG", "MOV"),
    "zspr_whitemage": ("byrna", "REG DUR", "MIG"),
    "zspr_will": ("flute", "DCD XP", "MIG"),
    "zspr_wizzrobe": ("fire_rod", "DCD ARE", "HP"),
    "zspr_wolf_link": ("fire_rod", "DCD REG", "LCK"),  # (inconnu : sens gardes)
    "zspr_wolf_link_tp": ("sword", "MOV MIG", "ARM"),
    "zspr_yoshi": ("hookshot", "MAG DCD", "ARM"),
    "zspr_yunica": ("hammer", "MIG HP", "MOV"),
    "zspr_zandra": ("sword", "PSP DCD", "LCK"),  # (inconnu : sens gardes)
    "zspr_zebraunicorn": ("ice_rod", "XP REG", "ARE"),  # (inconnu : sens gardes)
    "zspr_zeck": ("bombs", "REG DUR", "DCD"),  # (inconnu : sens gardes)
    "zspr_zerosuitsamus": ("hookshot", "MOV DCD", "HP"),
}


def lines_of(cid):
    """Lignes (stat, cote, part) ; une ligne de renfort si un cote ne peut pas atteindre TARGET au plafond."""
    _, good, bad = DNA[cid]
    good, bad = good.split(), bad.split()
    reach = lambda ks, side: sum(POINTS[k][side] * CAP[k][side] for k in ks)
    if reach(good, 0) < TARGET:
        good.append(next(k for k in FILL_GOOD if k not in good + bad))
    if reach(bad, 1) < TARGET:
        bad.append(next(k for k in FILL_BAD if k not in good + bad))
    return [(k, +1, sh) for k, sh in zip(good, SHARE[len(good)])] + [(k, -1, sh) for k, sh in zip(bad, SHARE[len(bad)])]


def solve(cid):
    """(arme, [(Stat, valeur)], points des bonus, points des malus) : valeurs arrondies au pas, totaux au plus
    pres de TARGET et egaux entre eux."""
    weapon = DNA[cid][0]
    lines = lines_of(cid)
    pts = lambda k, side, n: n * POINTS[k][0 if side > 0 else 1] * STEP[k]
    # part ideale de chaque ligne, le surplus d'une ligne au plafond passe aux autres du meme cote
    ideal = {}
    for side in (1, -1):
        ls = [l for l in lines if l[1] == side]
        left, free = TARGET, list(ls)
        while free:
            tot = sum(l[2] for l in free)
            capped = [l for l in free if left * l[2] / tot > pts(l[0], side, CAP[l[0]][0 if side > 0 else 1] / STEP[l[0]])]
            if not capped:
                for l in free:
                    ideal[l] = left * l[2] / tot
                break
            for l in capped:
                ideal[l] = pts(l[0], side, CAP[l[0]][0 if side > 0 else 1] / STEP[l[0]])
                left -= ideal[l]
                free.remove(l)
    cands = []
    for l in lines:
        k, side, _ = l
        top = int(round(CAP[k][0 if side > 0 else 1] / STEP[k]))
        n = ideal[l] / pts(k, side, 1)
        cands.append(sorted({min(top, max(1, int(n) + d)) for d in (-1, 0, 1, 2)}))
    best = None

    def walk(i, picked):
        nonlocal best
        if i == len(lines):
            g = sum(pts(k, s, n) for (k, s, _), n in zip(lines, picked) if s > 0)
            b = sum(pts(k, s, n) for (k, s, _), n in zip(lines, picked) if s < 0)
            off = sum((pts(k, s, n) - ideal[l]) ** 2 for l, n in zip(lines, picked) for k, s, _ in [l])
            cost = 10 * (g - b) ** 2 + (g - TARGET) ** 2 + (b - TARGET) ** 2 + 0.3 * off
            if best is None or cost < best[0]:
                best = (cost, list(picked), g, b)
            return
        for n in cands[i]:
            walk(i + 1, picked + [n])

    walk(0, [])
    out = []
    for (k, side, _), n in zip(lines, best[1]):
        v = round(n * STEP[k], 2) * side * (-1 if k in LOW else 1)
        if side > 0 and k in CUT:
            v = int(v * CUT[k] * 100 + 0.5001) / 100
        out.append((STAT[k], v))
    return weapon, out, best[2], best[3]


def fmt(v):
    return f"{v:.1f}" if abs(v - round(v, 1)) < 1e-9 else f"{v:g}"


def stats_ron(stats):
    return ", ".join(f"({s}, {fmt(v)})" for s, v in stats)


def write(root):
    for f in sorted(os.listdir(os.path.join(root, "data", "characters"))):
        cid = f[:-4]
        p = os.path.join(root, "data", "characters", f)
        s = open(p, encoding="utf-8", newline="").read()
        weapon, stats, _, _ = solve(cid)
        s = re.sub(r"(\n\s*max_hp: )[0-9.]+", rf"\g<1>{fmt(BASE['max_hp'])}", s, count=1)
        s = re.sub(r"(\n\s*speed: )[0-9.]+", rf"\g<1>{fmt(BASE['speed'])}", s, count=1)
        s = re.sub(r"(\n\s*magnet: )[0-9.]+", rf"\g<1>{fmt(BASE['magnet'])}", s, count=1)
        s = re.sub(r"\n\s*radius: [0-9.]+,\r?", "", s)
        s = re.sub(r"dash: \([^)]*\)", "dash: " + BASE["dash"], s, count=1)
        s = re.sub(r'weapon: "\w+"', f'weapon: "{weapon}"', s, count=1)
        s = re.sub(r"stats: \[.*?\],", f"stats: [{stats_ron(stats)}],", s, count=1, flags=re.S)
        s = re.sub(r"\n([ \t]*)//[^\n]*\n([ \t]*stats: \[)",
                   r"\n\1// 1.4.0 : stats tirees de son univers, autant de bonus que de malus (research/tools/char_dna.py)\n\2", s, count=1)
        open(p, "w", encoding="utf-8", newline="").write(s)
    p = os.path.join(root, "data", "zspr_characters.ron")
    z = open(p, encoding="utf-8", newline="").read()

    def one(m):
        cid, body = m.group(1), m.group(2)
        weapon, stats, _, _ = solve(cid)
        body = re.sub(r"max_hp: [0-9.]+, speed: [0-9.]+, magnet: [0-9.]+,",
                      f"max_hp: {fmt(BASE['max_hp'])}, speed: {fmt(BASE['speed'])}, magnet: {fmt(BASE['magnet'])},", body)
        body = re.sub(r"dash: \([^)]*\)", "dash: " + BASE["dash"], body)
        body = re.sub(r'weapon: "\w+"', f'weapon: "{weapon}"', body)
        body = re.sub(r"stats: \[.*?\],", f"stats: [{stats_ron(stats)}],", body, flags=re.S)
        return f'\n    "{cid}": ({body}\n    ),'
    z = re.sub(r'\n    "(\w+)": \((.*?)\n    \),', one, z, flags=re.S)
    open(p, "w", encoding="utf-8", newline="").write(z)


def load_points(csv):
    """Points par unite d'apres balance_stats3 : survie pour moitie, horde et boss pour un quart."""
    rows = [l.split(",") for l in open(csv, encoding="utf-8").read().strip().split("\n")[1:]]
    sc = {}
    for name, stat, val, falls, _, kills, _, boss, _, _ in rows:
        if stat == "Neutral":
            continue
        v = float(val)
        gain = -0.5 * float(falls) + 0.25 * float(kills) - 0.25 * float(boss)
        sc[(stat, v > 0)] = gain / v
    return sc


if __name__ == "__main__":
    root = sys.argv[1]
    assert all(set(g.split()).isdisjoint(b.split()) for _, g, b in DNA.values())
    for cid in sorted(DNA) if POINTS else []:
        w, st, g, b = solve(cid)
        print(f"{cid:28} {w:16} {g:4.2f} {b:4.2f} {stats_ron(st)}")
    if "--write" in sys.argv:
        write(root)
