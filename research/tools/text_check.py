"""1.4.1 : relecture automatique des textes du jeu (data/lang/*.ron), dans les 7 langues.

Usage : python research/tools/text_check.py [--lang fr,en] [--only ponctuation,majuscules] [--all]
Sortie : une ligne par probleme (langue, cle, controle, extrait). Code de retour 1 s'il reste une erreur
(cles, variables) ; les autres controles sont des avertissements a relire (--all montre aussi les
controles qui donnent beaucoup de faux positifs : majuscules).

Controles :
  cles        cle absente ou vide dans une langue (reference : fr)
  variables   variables {x} differentes de celles du francais
  valeur      nombre de mises en valeur *...* impair ou different du francais
  chiffres    nombres differents de ceux du francais (une valeur contradictoire d'une langue a l'autre)
  espaces     espace double, en debut ou en fin de texte
  ponctuation fr : espace avant : ; ! ? ; autres langues : pas d'espace avant , . : ; ! ? ; es : ¿ ¡
  phrase      minuscule apres une fin de phrase
  repetition  mot repete (« le le »)
  adresse     tu / vous (du / Sie...) : une seule forme hors dialogues de la fee et des marchands
  pourcent    espace avant % selon la langue (fr, de, es : oui ; en, it, pt : non)
  orthographe anglais americain (color, armor...)
  lexique     forme a eviter (LEXICON : « Kakariko » en francais...)
  noms        mot mis en valeur *...* qui n'est le nom d'aucune arme, relique, ennemi, stage... de la langue
  majuscules  (--all) majuscule au milieu d'un texte sur un mot qui n'est pas un nom du jeu (fr, es, it, pt)
Les glyphes absents de la police sont controles par release_check.py.
"""
import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LANGS = ["fr", "en", "de", "es", "it", "pt", "ja"]
# noms du Randomizer (plus de 300, non traduits) : hors relecture
SKIP = re.compile(r"^char\.zspr_")
# textes qui sont des noms (les autres textes peuvent les citer avec leur majuscule)
NAME_KEYS = re.compile(r"\.(name|title)$|^(map|enemy|weapon|passive|relic|seal|blessing|card|skin|wardrobe|group|stat|difficulty|trophy|act)\.")


def load(lang):
    text = (ROOT / "data" / "lang" / f"{lang}.ron").read_text(encoding="utf-8")
    out = {}
    for k, v in re.findall(r'^\s*"([^"]+)":\s*"((?:[^"\\]|\\.)*)",?\s*$', text, re.M):
        out[k] = v.replace('\\"', '"').replace("\\n", "\n")
    return out


def numbers(s):
    # 150 000 / 150,000 / 150.000 -> 150000 ; 0,5 / 0.5 -> 0.5
    s = re.sub(r"\{[^}]*\}", "", s)
    s = re.sub(r"(?<=\d)[\s\u00a0\u202f.,](?=\d{3}\b)", "", s)
    s = re.sub(r"(?<=\d),(?=\d)", ".", s)
    return sorted(re.findall(r"\d+(?:\.\d+)?", s))


def names_of(d):
    """Noms du jeu dans une langue : textes des cles de noms (armes, reliques, stages...)."""
    out = set()
    for k, v in d.items():
        if NAME_KEYS.search(k) and len(v) < 40 and "\n" not in v:
            out.add(v.strip().strip("*").lower())
        # libelles de menus (Boutique, Galerie, Defi du jour...)
        elif k.startswith(("ui.", "title.", "shop.")) and len(v) <= 28 and not re.search(r"[.:!?{]", v):
            out.add(v.strip().lower())
    # modes et lieux cites sans fiche (visee Auto / Manuelle, village de Kakariko)
    return out | {"auto", "a/m", "kakariko", "manuel", "manual", "manuell", "manuale"}


def capitalized_words(d):
    """Mots commencant par une majuscule dans les noms du jeu (Hyrule, Ganon, Sceau...)."""
    out = set()
    for k, v in d.items():
        if NAME_KEYS.search(k) or k.startswith("char.") or k.startswith("credits."):
            out.update(w for w in re.findall(r"\b[A-ZÀ-Ý][\w'’-]*", v))
    return out


# lexique : formes a eviter et forme retenue, par langue (noms du jeu, termes de la serie)
LEXICON = {
    "fr": {"Kakariko": "Cocorico"},
    "en": {"Cocorico": "Kakariko"},
    # « run » = Lauf ; « Level » = Stufe (niveau du joueur), les stages restent « Stage »
    "es": {"Desafío diario": "Reto del día", "desafío del día": "Reto del día", "reto del día": "Reto del día", "Carrera": "Esquivar"},
    "it": {"Kakariko": "Calbarico", "sfida del giorno": "Sfida del giorno", "stage": "livello", "Scatto": "Schivata"},
    # portugais du Bresil (você) : pas de formes du Portugal
    "pt": {"desafio do dia": "Desafio do dia", "classificação": "ranking", "Investida": "Esquiva", "Equipa": "Equipe", "Ligação": "Conexão",
           "estás": "está", "partilha": "compartilhamento", "A ligar": "Conectando", "placares": "rankings"},
    "ja": {"フュージョン": "がったい", "まいにちチャレンジ": "きょうの チャレンジ"},
    "de": {"Runde": "Lauf", "Runden": "Läufe", "Level": "Stufe ou Stage", "Bestenliste": "Rangliste", "Tagesherausforderung": "Tagesaufgabe"},
}

# adresse au joueur : une seule forme par langue hors dialogues (la fee et les marchands tutoient)
ADDRESS = {
    "fr": r"\b(tu|toi|te|ton|ta|tes)\b|\bt'|-toi\b|\b(choisis|cours|entre|approche)-",
    "de": r"(?<=[a-zäöüß,] )(Ihr\w*|Ihnen)\b",
    "it": r"(?<=[a-zàèéìòù,] )(Lei|Suo|Sua|Suoi|Sue)\b",
    "pt": r"\b(te|teu|tua|teus|tuas)\b|-te\b",
}
DIALOGUE = ("fairy.", "credits.", "ui.skin_ask")
# espace avant % : oui en fr, de, es (usage typographique), non en en, it, pt
PERCENT_SPACE = {"fr": True, "de": True, "es": True, "en": False, "it": False, "pt": False}
# anglais : orthographe americaine (color, armor, gray...)
EN_UK = re.compile(r"\b(colour|armour|grey|favourite|centre|behaviour|honour|defence|traveller|analyse)\w*", re.I)

FR_SPACE_BEFORE = re.compile(r"[^\s\d(«*\u00a0\u202f]([:;!?])(?![\d/])")
NO_SPACE_BEFORE = re.compile(r"\w[ \u00a0]([,.:;!?])(?!\.)")
SENTENCE = re.compile(r"(?<![.\w]\.\w)(?<!etc)(?<!ex)(?<!p)(?<!\.\.)(?<!\bSt)(?<!\bNr)(?<!\bca)(?<!\bz\.B)[.!?]\s+([a-zàâäéèêëîïôöùûüç])")
REPEAT = re.compile(r"\b(\w{2,})\s+\1\b", re.I)
# mots qui peuvent etre doubles (« nous nous », « vous vous », japonais...)
REPEAT_OK = {"nous", "vous", "que", "très", "muy", "so", "very", "sehr", "lon"}


def check(lang, d, ref, ref_names_counts, only, show_all):
    probs = []
    names = names_of(d)
    caps = capitalized_words(d)

    def add(k, what, msg):
        if not only or what in only:
            probs.append((lang, k, what, msg))

    for k in ref:
        if SKIP.match(k):
            continue
        if k not in d or (ref[k].strip() and not d[k].strip()):
            add(k, "cles", "absente ou vide")
    for k, v in d.items():
        if SKIP.match(k) or k not in ref:
            continue
        r = ref[k]
        if sorted(re.findall(r"\{\w*\}", v)) != sorted(re.findall(r"\{\w*\}", r)):
            add(k, "variables", f"{re.findall(r'{\w*}', v)} au lieu de {re.findall(r'{\w*}', r)}")
        nv, nr = v.count("*"), r.count("*")
        if nv % 2 or (lang != "fr" and nv != nr):
            add(k, "valeur", f"{nv} * (fr : {nr}) : {v[:90]}")
        # chiffres seuls (1, 2, 3) : souvent ecrits en lettres (« Primer puesto »)
        big = lambda t: [n for n in numbers(t) if len(n) > 1]
        if lang != "fr" and big(v) != big(r):
            add(k, "chiffres", f"{numbers(v)} / fr {numbers(r)} : {v[:90]}")
        # trois espaces et plus : separateurs voulus (aides de touches)
        if re.search(r"(?<! )  (?! )", v.replace("\n", " ")) and lang != "ja":
            add(k, "espaces", f"espace double : {v[:90]}")
        if v != v.strip(" ") and v.strip() and not k.startswith("char.auto."):
            add(k, "espaces", f"espace en debut ou fin : «{v[:60]}»")
        if lang == "fr":
            for m in FR_SPACE_BEFORE.finditer(v):
                # heures, raccourcis (« Echap:x ») et liens exceptes
                if "http" not in v:
                    add(k, "ponctuation", f"pas d'espace avant « {m.group(1)} » : …{v[max(0, m.start() - 25):m.end() + 15]}…")
                    break
        elif lang != "ja":
            m = NO_SPACE_BEFORE.search(v)
            if m and "http" not in v:
                add(k, "ponctuation", f"espace avant « {m.group(1)} » : …{v[max(0, m.start() - 25):m.end() + 15]}…")
        if lang == "es":
            # « ! » en tete de ligne : marque du journal des nouveautes
            if len(re.findall(r"\S\?", v)) > v.count("¿") or len(re.findall(r"\S!", v)) > v.count("¡"):
                add(k, "ponctuation", f"¿ ou ¡ manquant : {v[:90]}")
        if lang != "ja":
            m = SENTENCE.search(v)
            if m:
                add(k, "phrase", f"minuscule apres une fin de phrase : …{v[max(0, m.start() - 25):m.end() + 10]}…")
            for m in REPEAT.finditer(v):
                if m.group(1).lower() not in REPEAT_OK and not m.group(1).isdigit():
                    add(k, "repetition", f"« {m.group(0)} » : {v[:90]}")
        if lang in ADDRESS and not k.startswith(DIALOGUE):
            m = re.search(ADDRESS[lang], v, re.I if lang in ("fr", "pt") else 0)
            if m:
                add(k, "adresse", f"« {m.group(0)} » : le jeu dit {'vous' if lang == 'fr' else 'du' if lang == 'de' else 'tu' if lang == 'it' else 'você'} hors dialogues : {v[:90]}")
        if lang in PERCENT_SPACE:
            m = re.search(r"(\d|\})( ?)%", v)
            if m and bool(m.group(2)) != PERCENT_SPACE[lang] and "\u00a0%" not in v:
                add(k, "pourcent", f"{'espace manquante' if PERCENT_SPACE[lang] else 'pas d espace'} avant % : {v[:90]}")
        if lang == "en":
            m = EN_UK.search(v)
            if m:
                add(k, "orthographe", f"« {m.group(0)} » : orthographe americaine attendue : {v[:90]}")
        for bad, good in LEXICON.get(lang, {}).items():
            if re.search(rf"\b{re.escape(bad)}\b", re.sub(r"\{\w*\}", "", v)):
                add(k, "lexique", f"« {bad} » : ecrire « {good} » : {v[:90]}")
        for term in re.findall(r"\*([^*]+)\*", v):
            t = re.sub(r"\{\w*\}", "", term).strip(" .,!?:;¡¿").lower()
            # les valeurs chiffrees et les phrases mises en valeur ne sont pas des noms
            # seuls les termes a majuscule sont des noms (les autres : simple mise en valeur)
            if t and term.strip()[:1].isupper() and not re.search(r"\d", t) and len(t.split()) <= 4 and t not in names and not any(n and (t in n or n in t) for n in names):
                add(k, "noms", f"*{term}* n'est le nom de rien dans « {lang} »")
        if show_all and lang in ("fr", "es", "it", "pt") and not NAME_KEYS.search(k) and not k.startswith(("char.", "credits.", "lang.", "key.")):
            for m in re.finditer(r"(?<=[a-zà-ÿ,] )([A-ZÀ-Ý][a-zà-ÿ'’]{3,})", v):
                w = m.group(1)
                if w not in caps:
                    add(k, "majuscules", f"« {w} » : …{v[max(0, m.start() - 25):m.end() + 10]}…")
    return probs


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--lang", default=",".join(LANGS))
    ap.add_argument("--only", default="")
    ap.add_argument("--all", action="store_true")
    a = ap.parse_args()
    only = set(filter(None, a.only.split(",")))
    data = {l: load(l) for l in LANGS}
    ref = data["fr"]
    probs = []
    for l in a.lang.split(","):
        probs += check(l, data[l], ref, None, only, a.all)
    for lang, k, what, msg in probs:
        print(f"{lang} {what:11} {k}: {msg}")
    errors = [p for p in probs if p[2] in ("cles", "variables")]
    counts = {}
    for p in probs:
        counts[p[2]] = counts.get(p[2], 0) + 1
    print(f"\n{len(probs)} remarques ({', '.join(f'{k} {v}' for k, v in sorted(counts.items()))}), {len(errors)} erreurs")
    sys.exit(1 if errors else 0)


if __name__ == "__main__":
    main()
