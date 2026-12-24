"""Controle avant publication : ce qu'on oubliait de mettre a jour a la main.
Usage : python research/tools/release_check.py   (code de sortie 1 au premier probleme)

- versions : Cargo.toml du jeu et de l'appli Android identiques ; nom de code (title::CODENAME) change
  depuis la derniere version publiee (etiquette git) ;
- nombres affiches (personnages, armes, objets passifs) : recalcules depuis data/ et compares a chaque
  texte public (READMEs et leur generateur, site, description itch.io, textes du manuel), en 7 langues ;
- notes de version dist/notes-v<version>.md presentes ;
- atlas regenere apres la derniere modification des sprites ;
- fins de ligne : aucun fichier suivi passe de CRLF a LF (ou l'inverse) ;
- fichiers modifies depuis la derniere version : aucun chemin de dossier personnel ni adresse e-mail."""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
problems, notes = [], []


def text(rel):
    p = ROOT / rel
    return p.read_text(encoding="utf-8") if p.exists() else None


def git(*args):
    r = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    return r.stdout if r.returncode == 0 else None


def version(rel):
    m = re.search(r'^version\s*=\s*"([^"]+)"', text(rel), re.M)
    return m.group(1) if m else None


# versions
v = version("Cargo.toml")
if version("crates/android/Cargo.toml") != v:
    problems.append(f"version Android {version('crates/android/Cargo.toml')} != jeu {v}")
codename = re.search(r'CODENAME: &str = "([^"]*)"', text("crates/game/src/title.rs")).group(1)
# etiquettes : celles de GitHub (creees par les releases, souvent absentes en local) et les locales
tags = {}
refs = (git("ls-remote", "--tags", "origin") or "").splitlines()
refs += [f"{t} refs/tags/{t}" for t in (git("tag", "--list", "v*") or "").split()]
for line in refs:
    sha, ref = line.split()
    if re.fullmatch(r"refs/tags/v[\d.]+", ref) and ref != f"refs/tags/v{v}":
        tags.setdefault(ref[10:], sha)
last = max(tags, key=lambda t: tuple(int(x) for x in t[1:].split(".")), default=None)
if last:
    old = git("show", f"{tags[last]}:crates/game/src/title.rs") or ""
    m = re.search(r'CODENAME: &str = "([^"]*)"', old)
    if m and m.group(1) == codename:
        problems.append(f"nom de code {codename!r} inchange depuis {last} (title::CODENAME)")
notes.append(f"version {v} \"{codename}\", derniere publiee avant : {last or 'aucune'}")

# nombres reels
# personnage secret (AllTrophies) : jamais annonce, hors des comptes publics
chars = len([f for f in (ROOT / "data/characters").glob("*.ron") if "AllTrophies" not in f.read_text(encoding="utf-8")])
chars += len(re.findall(r'^    "\w+": \(', text("data/zspr_characters.ron") or "", re.M))
blocks = re.split(r'^    "\w+": \(', text("data/weapons.ron"), flags=re.M)[1:]
weapons = sum(1 for b in blocks if "evolved: true" not in b)
passives = len(re.findall(r'^    "\w+": \(', text("data/passives.ron"), re.M))
notes.append(f"donnees : {chars} personnages, {weapons} armes, {passives} objets passifs")
B = r"(?:\*\*|<strong>)"
COUNTS = [
    (chars, "personnages", [
        B + r"(\d+) ?(?:playable characters|personnages jouables|spielbare Figuren|personajes jugables|"
            r"personaggi giocabili|personagens jogáveis|人のプレイアブルキャラクター|人のキャラクター)",
        r"(?:des|of the|der|de los|dei|dos) (\d+) (?:personnages|characters|Figuren|personajes|personaggi|personagens)",
        r"(\d+)人のうち"]),
    (weapons, "armes", [B + r"(\d+) ?(?:weapons|armes|Waffen|armas|armi|種類の武器)"]),
    (passives, "objets passifs", [
        B + r"(\d+) ?(?:passive items|objets passifs|passive Gegenstände|objetos pasivos|oggetti passivi|"
            r"itens passivos|種類のパッシブ)"]),
]
FILES = sorted(str(p.relative_to(ROOT)) for p in ROOT.glob("README*.md")) + [
    "research/tools/make_readme.py", "site/index.html", "dist/itch/description.html",
    "research/tools/manual_text.py", "research/tools/manual_text_more.py"] + sorted(str(p.relative_to(ROOT)) for p in ROOT.glob("site/i18n/*.json"))
for rel in FILES:
    t = text(rel)
    if t is None:
        notes.append(f"absent (ignore) : {rel}")
        continue
    for real, what, pats in COUNTS:
        for pat in pats:
            for m in re.finditer(pat, t):
                if int(m.group(1)) != real:
                    line = t.count("\n", 0, m.start()) + 1
                    problems.append(f"{rel}:{line} : {m.group(1)} {what} affiches, {real} dans les donnees")

# notes de version
if not (ROOT / f"dist/notes-v{v}.md").exists():
    problems.append(f"notes de version absentes : dist/notes-v{v}.md")

# atlas a jour
atlas = ROOT / "assets/gen/atlas.ron"
sources = list((ROOT / "data/sprites").glob("*.ron")) + list((ROOT / "assets/source").glob("Derived - *.png"))
newest = max(sources, key=lambda p: p.stat().st_mtime)
if newest.stat().st_mtime > atlas.stat().st_mtime + 1:
    problems.append(f"atlas plus ancien que {newest.relative_to(ROOT)} : cargo run --release -p forge -- sprites")

# chaque caractere des textes existe dans la police (sinon un blanc a l'ecran) ; replis de base_letter
# (crates/assetkit/src/meta.rs) inclus, `{x}` et prefixes du changelog exclus
font = re.search(r'"main": \(\s*glyphs: \{(.*?)\},\s*line_height', atlas.read_text(encoding="utf-8"), re.S).group(1)
glyphs = set(re.findall(r"'(\\'|[^'])': \(x", font)) | set(" '*\n") | set("àáâäãåÀÁÂÄÃÅéèêëÉÈÊËíìîïÍÌÎÏóòôöõÓÒÔÖÕúùûüÚÙÛÜçÇñÑÿ’‘«»“”？！（）／：")
for f in sorted((ROOT / "data/lang").glob("*.ron")):
    for key, val in re.findall(r'^\s*"([^"]+)": "((?:[^"\\]|\\.)*)"', f.read_text(encoding="utf-8"), re.M):
        val = re.sub(r"\{[a-z_0-9]*\}", "", val.replace("\\n", "\n").replace('\\"', '"'))
        if key.startswith("changelog."):
            val = re.sub(r"(^|\n)[+~!-] ", r"\1", val)
        missing = {c for c in val if c not in glyphs and ord(c) >= 32}
        if missing:
            problems.append(f"{f.name} {key} : caracteres absents de la police {''.join(sorted(missing))}")

# generique (data/credits.ron, non traduit) : memes glyphes
for name in re.findall(r'^\s*"((?:[^"\\]|\\.)*)",', (ROOT / "data/credits.ron").read_text(encoding="utf-8"), re.M):
    missing = {c for c in name.removeprefix("# ") if c not in glyphs and ord(c) >= 32}
    if missing:
        problems.append(f"credits.ron {name[:30]} : caracteres absents de la police {''.join(sorted(missing))}")

# fins de ligne (git ls-files --eol : i/<index> w/<copie de travail>)
for line in (git("ls-files", "--eol") or "").splitlines():
    parts = line.split(None, 3)
    if len(parts) == 4 and parts[0] in ("i/crlf", "i/lf") and parts[1] in ("w/crlf", "w/lf") \
            and parts[0][2:] != parts[1][2:]:
        problems.append(f"fins de ligne changees ({parts[0]} -> {parts[1]}) : {parts[3].strip()}")

# donnees personnelles dans les fichiers modifies depuis la derniere version
since = tags[last] if last else None
changed = set(((git("diff", "--name-only", since) if since else None) or git("ls-files") or "").split())
changed |= set((git("ls-files", "--others", "--exclude-standard") or "").split())
PERSONAL = re.compile(r"[A-Za-z]:[\\/]+Users[\\/]+\w+|/home/\w+/|/Users/\w+/|\b[\w.+-]+@(?!users\.noreply\.github\.com|anthropic\.com)[\w-]+\.[a-z]{2,}\b")
for rel in sorted(changed):
    p = ROOT / rel
    if p.suffix.lower() in {".png", ".ogg", ".wasm", ".pak", ".ico", ".jpg", ".zip", ".apk", ".pdf"} or not p.is_file():
        continue
    try:
        t = p.read_text(encoding="utf-8")
    except (UnicodeDecodeError, OSError):
        continue
    for m in PERSONAL.finditer(t):
        line = t.count("\n", 0, m.start()) + 1
        problems.append(f"{rel}:{line} : donnee personnelle possible {m.group(0)!r}")

for n in notes:
    print("  " + n)
for p in problems:
    print("PROBLEME : " + p)
print("OK" if not problems else f"{len(problems)} probleme(s)")
sys.exit(1 if problems else 0)
