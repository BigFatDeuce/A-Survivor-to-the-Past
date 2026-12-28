"""Serie de chaque personnage (1.3.3) : les pages de l'ecran des personnages sont triees par serie, puis par nom.

    python research/tools/gen_series.py

Source : OWNERS de make_readme.py (oeuvre -> personnages, la liste des ayants droit du README), noms anglais
de data/lang/en.ron ; SERIES range a la main ceux que les noms ne suffisent pas a ranger. Les personnages
Zelda et Communaute n'ont pas de serie (tries par nom). Ecrit data/series.ron et liste les personnages sans serie hors de ces deux pages."""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import make_readme  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]

# personnages que les noms ne suffisent pas a ranger : identifiant -> serie
SERIES = {
    "asmongold": "Twitch", "magikarp": "Pokémon",
    "crusader": "History", "adolf": "History", "emperor": "History", "joseph": "History",
    "three_of_a_kind": "The Legend of Zelda: Link's Awakening",
    "zspr_mallow_cat": "Super Mario", "zspr_mushy": "Super Mario", "zspr_pokey": "EarthBound",
    "zspr_megaman_x": "Mega Man X", "zspr_steamedhams": "The Simpsons", "zspr_tmnt": "Teenage Mutant Ninja Turtles",
    "zspr_trogdor": "Homestar Runner", "zspr_ty": "Ty the Tasmanian Tiger", "zspr_finn": "Adventure Time",
    "zspr_sora_kh1": "Kingdom Hearts", "zspr_slime": "Dragon Quest", "zspr_power_ranger": "Power Rangers",
    "zspr_powerpuff_girl": "The Powerpuff Girls", "zspr_sailormoon": "Sailor Moon", "zspr_rocko": "Rocko's Modern Life",
    "zspr_spongebob": "SpongeBob SquarePants",
}
STUDIOS = make_readme.STUDIOS


def norm(s):
    return re.sub(r"[^a-z0-9]", "", s.lower())


def main():
    by_name = {}
    for _, works in make_readme.owner_groups():
        for work, who in works:
            by_name.setdefault(norm(work), work)
            if who in STUDIOS:
                continue
            for part in who.split("; ") if who else []:
                if "; " in who:  # sous-oeuvres : « Serie: noms » (Cartoon Network, Adult Swim)
                    serie, names = part.split(": ", 1)
                else:  # « noms: studio »
                    serie, names = work, part.rsplit(": ", 1)[0]
                by_name.setdefault(norm(serie), serie)
                for n in names.split(", "):
                    n = re.sub(r"^(with|the) ", "", n.strip())
                    by_name.setdefault(norm(n), serie)
    en = (ROOT / "data/lang/en.ron").read_text(encoding="utf-8")
    names = dict(re.findall(r'"char\.([a-z0-9_]+)\.name": "([^"]*)"', en))
    groups = {}
    for f in list((ROOT / "data/characters").glob("*.ron")) + [ROOT / "data/zspr_characters.ron"]:
        text = f.read_text(encoding="utf-8")
        if f.name == "zspr_characters.ron":
            for cid, body in re.findall(r'^    "([a-z0-9_]+)": \((.*?)^    \),', text, re.M | re.S):
                groups[cid] = re.search(r'group: "([a-z]+)"', body).group(1)
        else:
            m = re.search(r'group: "([a-z]+)"', text)
            groups[f.stem] = m.group(1) if m else "zelda"
    series, missing = {}, []
    for cid, g in sorted(groups.items()):
        if g in ("zelda", "community") and cid not in SERIES:
            continue
        n = names.get(cid, cid)
        # le nom, puis sans variante (« Samus (Classic) », « Boo 2 », « Bowsette Red »), puis son premier mot
        base = re.sub(r" \(.*\)$| \d+$| (Red|Blue|Green|Mythic|Classic)$", "", n)
        s = SERIES.get(cid) or (cid.startswith("dq_") and "Dragon Quest") or by_name.get(norm(n)) or by_name.get(norm(base)) or by_name.get(norm(base.split(" ")[0]))
        if s:
            series[cid] = s
        else:
            missing.append(f"{cid} ({n}, {g})")
    lines = ["// Serie de chaque personnage (tri des pages par serie). Genere par research/tools/gen_series.py.", "{"]
    lines += [f'    "{c}": "{s}",' for c, s in sorted(series.items())]
    lines += ["}", ""]
    (ROOT / "data/series.ron").write_text("\n".join(lines), encoding="utf-8", newline="\n")
    print(f"{len(series)} personnages ranges, {len(missing)} sans serie :")
    for m in missing:
        print("  " + m)


main()
