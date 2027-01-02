"""Compare le jeu (data/, sprites) avec ce que le site montre, et refait seulement ce qui manque ou a vieilli.

    python research/tools/site_sync.py                       la liste, sans rien changer (quelques secondes)
    python research/tools/site_sync.py --faire <jeu>         filme et photographie cette liste (<jeu> : construit avec --features banc)
    python research/tools/site_sync.py --faire <jeu> bow boss-ganon     ceux-la seulement, meme a jour
    python research/tools/site_sync.py --noter [nom ...]     tient les films presents pour a jour (rien n'est refait)

Une arme, une fusion, un boss, un mini-boss ou un stage ajoute dans data/ apparait ici tout seul, avec une mise en scene tiree des
donnees (make_clips.py, make_shots.py). Chaque film et chaque vue garde l'empreinte de ce qu'il montre : l'entree du jeu, les images de
ses sprites et sa mise en scene. Empreintes : dist/clips/empreintes.json, a cote des films.
Les textes qui manquent (noms du jeu, sortes d'attaques, facons d'avancer) sont listes aussi : ceux-la s'ecrivent a la main.
Pas couvert : un changement de dessin fait dans le code du jeu (effets, menus), et les captures de media/ (make_shots.py).
"""
import hashlib
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import make_clips as mc  # noqa: E402
import make_shots as ms  # noqa: E402
import make_site as site  # noqa: E402
from site_text import TEXT  # noqa: E402

ROOT = site.ROOT
KNOWN = mc.OUT / "empreintes.json"
# ce qui ne se voit pas dans un film
UNSEEN = r"\b(?:unlock|evolution|ultimate): Some\((?:\(.*?\)|\".*?\")\),?|\b(?:weight|bestiary|xp): [\w.]+,?"


class Prints:
    """Empreinte de ce que montre chaque film et chaque vue."""

    def __init__(self):
        self.atlas = site.mm.Atlas()
        self.foes, self.arms = site.defs("data/enemies.ron"), site.defs("data/weapons.ron")
        self.rules = site.ron("data/rules.ron")

    def images(self, text):
        """Les images des sprites nommes dans ce texte."""
        out = hashlib.md5()
        for name in sorted(set(re.findall(r'"(\w+)"', text)) & self.atlas.sprites.keys()):
            for anim, frames in sorted(self.atlas.sprites[name].items()):
                for x, y, w, h, px, py in frames:
                    out.update(f"{name} {anim} {w} {h} {px} {py}".encode() + self.atlas.img.crop((x, y, x + w, y + h)).tobytes())
        return out.hexdigest()

    def of(self, text, scene, *more):
        text = " ".join(re.sub(UNSEEN, "", text).split())
        return hashlib.md5("|".join([text, self.images(text), repr(scene), *more]).encode()).hexdigest()[:12]

    def film(self, name):
        if not name.startswith("boss-"):
            return self.of(" ".join(self.arms[w] for w in (mc.SIX if name == "horde" else [name])), mc.scene(name))
        foe = name[5:]
        if foe not in mc.guests():
            return self.of(self.foes[foe], mc.duel(foe))
        rule = re.search(rf'"{foe}": \((who: [^)]*)\)', self.rules)[1]
        # leurs combats sont dans le code
        code = [" ".join(site.ron(f"crates/sim/src/{f}.rs").split()) for f in ("duel", "guardian", "kammy")]
        return self.of(self.foes[foe] + rule, mc.duel(foe), *code)

    def view(self, stage):
        t = site.ron(f"data/maps/{stage}.ron")
        look = " ".join(re.findall(r'\b(?:ground|weather|tint|cast): [^\n]*', t)) + (re.search(r"\bprops: \[.*?\n    \]", t, re.S) or [""])[0]
        return self.of(look, ms.view_of(stage))


def wanted():
    """Tout ce que le site montre : nom -> (empreinte, fichiers)."""
    p, out = Prints(), {}
    for n in mc.everything():
        ends = (".mp4", ".webp") if n == "horde" or n.startswith("boss-") else (".mp4", "-zones.mp4", ".webp")
        out[n] = (p.film(n), [mc.OUT / f"{n}{e}" for e in ends])
    for s in site.stage_ids() + site.dlc_ids() + site.TREE:
        if s not in site.CURTAIN:
            out[f"vue-{s}"] = (p.view(s), [ROOT / f"research/site/stages/{s}.webp"])
    return out


def unsaid():
    """Textes absents : noms du jeu (data/lang) et mots propres au site, dans chaque langue."""
    base, fusions, locks = site.arsenal()
    order, _, _ = site.heroes()
    bosses, beasts = (a + b + c for a, b, c in zip(site.bestiary(order, locks, base), site.bestiary(order, locks, base, True), site.bestiary(order, locks, base, "tree")))
    names = [f"weapon.{w}.{k}" for w in base + [f[0] for f in fusions] for k in ("name", "desc")] + [f"passive.{i}.{k}" for i in site.defs("data/passives.ron") for k in ("name", "desc")]
    names += [f"enemy.{f[0]}" for f in bosses + beasts] + [f"enemy.{i}" for i in site.helpers(bosses, beasts)] + [h[6] for h in order] + [f"char.{h[0]}.name" for h in order] + [f"map.{s}.name" for s in site.stage_ids() + site.dlc_ids() + site.TREE]
    names += [f"relic.{r['id']}.name" for r in site.mm.meta()["relics"]] + [f"changelog.{site.rd.VERSION}"]
    out = []
    for c, own in TEXT.items():
        d = site.lang_dict(c)
        out += [f"{c} : {n} (data/lang)" for n in names if not d.get(n)]
        out += [f"{c} : attaque « {k} » (site_text.py, m)" for k in sorted({m[0] for b in bosses for m in b[2]} - own["m"].keys())]
        out += [f"{c} : facon d'avancer « {k} » (site_text.py, k)" for k in sorted({b[3] for b in beasts} - own["k"].keys())]
    out += [f"mini-boss {b[0]} : attaques inconnues (make_site.py, DUELS)" for b in bosses if not b[2]]
    # la page d'itch.io n'est pas dans le depot : ses nombres se corrigent ici a la main
    page, n = ROOT / "dist/itch/description.html", site.ft.counts()
    for k, word in dict(chars="playable characters", weapons="weapons", fusions="fusions", trophies="trophies").items():
        if page.exists() and (m := re.search(rf"(\d+) {word}", page.read_text(encoding="utf-8"))) and int(m[1]) != n[k]:
            out.append(f"itch.io : {m[1]} {word}, {n[k]} dans le jeu ({page.name})")
    return out


def main():
    sys.stdout.reconfigure(encoding="utf8")
    args = sys.argv[1:]
    known = json.loads(KNOWN.read_text(encoding="utf8")) if KNOWN.exists() else {}
    now = wanted()

    def keep(name):
        known[name] = now[name][0]
        KNOWN.write_text(json.dumps(dict(sorted(known.items())), indent=0), encoding="utf8", newline="\n")

    if args[:1] == ["--noter"]:
        for n in args[1:] or now:
            if all(f.exists() for f in now[n][1]):
                keep(n)
        return print(f"{len(known)} empreintes notees : {KNOWN}")
    todo = {n: "absent" if not all(f.exists() for f in files) else "a vieilli" for n, (h, files) in now.items()
            if known.get(n) != h or not all(f.exists() for f in files)}
    if args[:1] == ["--faire"]:
        exe, names = str(Path(args[1]).resolve()), args[2:] or list(todo)
        if unknown := set(names) - now.keys():
            sys.exit(f"inconnu : {', '.join(sorted(unknown))}")
        films, stages = [n for n in names if not n.startswith("vue-")], [n[4:] for n in names if n.startswith("vue-")]
        mc.shoot_all(exe, films, keep)
        if stages:
            ms.shoot_views(exe, stages)
            for s in stages:
                keep(f"vue-{s}")
        return print(f"refait : {len(films)} films, {len(stages)} vues")
    print(f"{len(now)} films et vues, {len(todo)} a refaire", *(f"{n} : {why}" for n, why in todo.items()), sep="\n  ")
    texts = unsaid()
    print(f"{len(texts)} textes a ecrire", *texts, sep="\n  ")
    old = [f.name for f in mc.OUT.glob("*.mp4") if f not in {x for _, files in now.values() for x in files}]
    if old:
        print("ne servent plus :", *old)
    sys.exit(1 if todo or texts else 0)


if __name__ == "__main__":
    main()
