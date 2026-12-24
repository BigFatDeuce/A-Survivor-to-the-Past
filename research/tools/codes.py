"""Codes permanents des sauvegardes en ligne (1.5.1) : retrouver celui d'un joueur qui l'a perdu.

    python research/tools/codes.py             les 50 derniers joueurs qui ont une sauvegarde en ligne
    python research/tools/codes.py epona       ceux dont le pseudo contient « epona », avec de quoi les reconnaitre

Lit la base du site par wrangler (une premiere fois : npx wrangler login). Deux joueurs peuvent avoir le meme pseudo, et un
pseudo se voit au classement : demander d'abord au joueur ses rubis ou son nombre de parties, son code donne sa progression.

Sans ce script : tableau de bord Cloudflare, Storage & Databases, D1, astp-scores, Console :
    SELECT name, words FROM codes WHERE name = 'Epona'

Essais : --local <dossier> (base de `wrangler dev --local --persist-to <dossier>`)."""
import base64
import datetime
import gzip
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def ask(sql, local):
    where = ["--local", "--persist-to", local] if local else ["--remote"]
    npx = shutil.which("npx") or sys.exit("npx (Node.js) introuvable")
    r = subprocess.run([npx, "wrangler", "d1", "execute", "astp-scores", *where, "--json", "--command", sql], cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    try:
        return json.loads(r.stdout[r.stdout.index("["):])[0]["results"]
    except (ValueError, KeyError, IndexError):
        sys.exit((r.stderr or r.stdout).strip() or "pas de reponse de wrangler")


def facts(data):
    """Rubis, parties et victoires lus dans la sauvegarde (profil compresse, ou son code d'export avant la 1.5.1), en hexadecimal."""
    raw = bytes.fromhex(data)
    text = gzip.decompress(raw) if raw[:2] == b"\x1f\x8b" else base64.b64decode(raw.partition(b":")[2] + b"==")
    text = text.decode("utf-8", "replace")
    totals = text.partition("\n    totals: (")[2].partition("\n    )")[0]

    def n(where, key):
        found = re.search(rf"^ *{key}: (\d+)", where, re.M)
        return found[1] if found else "0"

    return f"{n(text, 'rupees')} rubis, {n(totals, 'runs')} parties, {n(totals, 'wins')} victoires"


def main():
    args = sys.argv[1:]
    local = None
    if "--local" in args:
        k = args.index("--local")
        local = args[k + 1]
        del args[k:k + 2]
    name = " ".join(args).strip()
    # pas de % (cmd.exe le prendrait pour une variable) : instr plutot que LIKE
    if not re.fullmatch(r"[A-Za-z0-9 .!?'+:-]*", name):
        sys.exit("pseudo : lettres, chiffres, espace et . ! ? ' + : -")
    where = "WHERE instr(lower(c.name), '{}') > 0".format(name.lower().replace("'", "''")) if name else ""
    data = ", hex(s.data) AS data" if name else ""
    rows = ask(f"SELECT c.name, c.words, s.updated{data} FROM codes c JOIN saves s ON s.id = c.save {where} ORDER BY s.updated DESC LIMIT {20 if name else 50}", local)
    for r in rows:
        when = datetime.datetime.fromtimestamp(r["updated"]).strftime("%d/%m/%Y %H:%M")
        print(f"{r['name'] or '(sans nom)':<14} {r['words']:<44} {when}{'   ' + facts(r['data']) if name else ''}")
    if not rows:
        print("aucun joueur de ce nom" if name else "aucun code")


if __name__ == "__main__":
    main()
