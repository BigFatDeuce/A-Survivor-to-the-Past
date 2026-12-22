"""Classements d'avant une remise a zero, figes dans un fichier pour la page d'archives du site (archive.html) : memes
listes que /api/scores (500 premiers, une partie par pseudo) et /api/legends, sans aucune requete a la base.

    python research/tools/make_archive.py <copie.sql>   -> research/archive_1.4.json (copie : wrangler d1 export)"""
import json
import sqlite3
import sys
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "archive_1.4.json"
FIELDS = "name, score, character, time, kills, won, difficulty, title".split(", ")
BEST = """SELECT * FROM (SELECT x.*, ROW_NUMBER() OVER (PARTITION BY map, players ORDER BY score DESC, created ASC) AS rk FROM (
  SELECT s.map, s.players, s.name, s.score, s.character, s.time, s.kills, s.won, s.difficulty, s.created,
         CASE WHEN s.players = 1 THEN max(s.title, COALESCE(t.title, 0)) ELSE s.title END AS title,
         ROW_NUMBER() OVER (PARTITION BY s.map, s.players, lower(s.name) ORDER BY s.score DESC, s.created ASC) AS rn
  FROM scores s LEFT JOIN titles t ON t.name = lower(s.name) WHERE COALESCE(s.verified, 1) = 1) x WHERE rn = 1)
  WHERE rk <= 500 ORDER BY map, players, rk"""


def main():
    db = sqlite3.connect(":memory:")
    db.row_factory = sqlite3.Row
    db.executescript(Path(sys.argv[1]).read_text(encoding="utf-8"))
    boards, by = {}, {}
    for r in db.execute(BEST):
        e = {"rank": r["rk"], **{k: r[k] for k in FIELDS}, "won": bool(r["won"]), "time": round(r["time"], 1)}
        boards.setdefault(f"{r['map']}|{r['players']}", []).append(e)
        if r["rk"] <= 3:
            for n in r["name"].split(" + "):
                m = by.setdefault(n.lower(), {"name": n, "gold": 0, "silver": 0, "bronze": 0})
                m[("gold", "silver", "bronze")[r["rk"] - 1]] += 1
    titles = {r["name"]: r["title"] for r in db.execute("SELECT name, title FROM titles")}
    legends = sorted(by.values(), key=lambda e: (-e["gold"], -e["silver"], -e["bronze"], e["name"].lower()))
    legends = [{"rank": i + 1, **e, "title": titles.get(e["name"].lower(), 0)} for i, e in enumerate(legends)]
    OUT.write_text(json.dumps({"legends": legends, "boards": boards}, ensure_ascii=False, separators=(",", ":")), encoding="utf-8", newline="\n")
    print(f"{OUT.name} : {len(boards)} classements, {sum(map(len, boards.values()))} parties, {len(legends)} legendes, {OUT.stat().st_size // 1024} Ko")


main()
