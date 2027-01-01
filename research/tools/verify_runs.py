"""Verificateur des scores (1.4.1) : rejoue chaque partie en attente avec le jeu, sans fenetre, et renvoie
le resultat au serveur (worker/verify.js). Lance par .github/workflows/verify.yml, ou a la main :

    VERIFY_KEY=... python research/tools/verify_runs.py <jeu> <version> [serveur] [minutes]

Une partie n'est refusee que si le jeu l'a rejouee jusqu'au bout et ne retrouve pas son score (ou s'ecarte
de la partie enregistree), ou si le replay est triche (--god, --give, regles changees). Un plantage ou un depassement de temps ne refuse rien : la partie reste en attente.
"""
import json, os, subprocess, sys, tempfile, time, urllib.error, urllib.request

WAITS = (10, 20, 40, 80)  # secondes entre deux essais : la base ne repond pas pendant une copie de sauvegarde

def call(server, key, path, body=None):
    """Un nouvel essai si le serveur est en panne ou injoignable ; un refus (4xx) remonte tout de suite."""
    for wait in WAITS:
        try:
            return ask(server, key, path, body)
        except OSError as e:  # HTTPError, URLError et delai depasse
            if isinstance(e, urllib.error.HTTPError) and e.code < 500:
                raise
            print(f"serveur indisponible ({e}), nouvel essai dans {wait} s", flush=True)
            time.sleep(wait)
    return ask(server, key, path, body)

def ask(server, key, path, body=None):
    req = urllib.request.Request(server + path, data=None if body is None else json.dumps(body).encode(),
                                 headers={"Authorization": f"Bearer {key}", "Content-Type": "application/json", "User-Agent": "astp-verify"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.loads(r.read())

def replay(game, run, tmp):
    path = os.path.join(tmp, "run.json")
    with open(path, "w", encoding="utf-8") as f:
        f.write(run["replay"])
    args = [game, "--verify", path]
    if run.get("difficulty") is not None and json.loads(run["replay"]).get("difficulty") is None:
        args += ["--rules", str(run["difficulty"]), run.get("seals") or ""]  # replays d'avant 1.4.1
    try:
        # le jeu n'a rien a demander au serveur : sans adresse, il n'y cree pas de sauvegarde en ligne a chaque partie rejouee
        env = {**os.environ, "ASTP_SERVER": "http://127.0.0.1:9"}
        out = subprocess.run(args, capture_output=True, text=True, timeout=900, env=env).stdout.strip().splitlines()
        return json.loads(out[-1]) if out else None
    except (subprocess.TimeoutExpired, json.JSONDecodeError):
        return None

def fair(run, rep):
    """Replay d'une vraie partie : ni invincible ni objets donnes, ennemis de sa difficulte et de ses Sceaux."""
    v = json.loads(run["replay"])
    # `fair` : jeu 1.4.5 et suivants (progression et choix possibles)
    # `custom` (1.5.1) : personnage modifie, impossible au defi du jour
    plain = run["table"] == "scores" or not rep.get("custom")
    return not v.get("god") and not v.get("give") and rep.get("mods_ok") is True and rep.get("fair", True) is True and plain

def times(run, rep):
    """1.5.1 : instants montres dans la fenetre de la partie (mort du boss final, ou des douze du Boss Rush) : ceux du replay."""
    p = json.loads(run.get("parts") or "{}")
    sent = p.get("marks") or ([p["down"]] if p.get("down") else [])
    got = (rep.get("marks") if p.get("marks") else [rep.get("down")]) or []
    return not sent or (len(sent) == len(got) and all(b is not None and abs(a - b) < 0.05 for a, b in zip(sent, got)))

def quest(run, rep):
    """1.7.0, Master Quest : la derniere partie est bien celle de cette quete (stage, rang, heros, equipement), et finit comme elle :
    mort ; jeu ferme deux fois pendant un stage : le dernier stage gagne."""
    q, got = run["quest"], rep.get("quest") or {}
    dead = got.get("game") == q["wins"] + 1 and got.get("dead") and rep["map"] == q["fell"]
    last = got.get("game") == q["wins"] and rep.get("won") and rep["map"] == q["stages"][-1]
    b = q.get("build") or {}
    gear = got.get("relics") == b.get("relics") and (bool(last) or (got.get("weapons") == b.get("weapons") and got.get("items") == b.get("items")))
    return bool(dead or last) and gear and rep.get("character") == q["character"] and rep["kills"] <= q["kills"] and rep["time"] <= q["time"] + 1 and got["level"] <= q["level"]

def main():
    game, version = sys.argv[1], sys.argv[2]
    server = sys.argv[3] if len(sys.argv) > 3 else "https://a-survivor-to-the-past.holy-c.men"
    stop = time.time() + 60 * float(sys.argv[4] if len(sys.argv) > 4 else 45)
    key = os.environ["VERIFY_KEY"]
    done = {"ok": 0, "refused": 0, "skipped": 0}
    seen = set()
    with tempfile.TemporaryDirectory() as tmp:
        while time.time() < stop:
            runs = [r for r in call(server, key, f"/api/verify/pending?version={version}&n=20")["runs"] if (r["table"], r["id"], r["score"]) not in seen]
            if not runs:
                break  # shortcut: plus de 20 parties sans bilan en tete bloquent la suite, a revoir si cela arrive
            for run in runs:
                if time.time() >= stop:
                    break
                seen.add((run["table"], run["id"], run["score"]))
                rep = replay(game, run, tmp)
                if rep is None:
                    done["skipped"] += 1
                    print(f"{run['table']} {run['id']}: pas de bilan (plantage ou trop long), laissee en attente")
                    continue
                seed = run.get("quest", {}).get("seed")
                mine = quest(run, rep) if seed else rep.get("score") == run["score"] and times(run, rep)
                ok = mine and not rep.get("desync") and fair(run, rep)
                try:
                    call(server, key, "/api/verify", {"table": run["table"], "id": run["id"], "ok": ok, "got": rep.get("score"), **({"seed": seed} if seed else {"score": run["score"]})})
                except urllib.error.HTTPError as e:
                    if e.code != 404:
                        raise
                    done["skipped"] += 1  # remplacee pendant la verification par une meilleure partie : a la prochaine passe
                    continue
                done["ok" if ok else "refused"] += 1
                print(f"{run['table']} {run['id']}: {'ok' if ok else 'REFUSEE'} (score {run['score']}, rejoue {rep.get('score')}, ecart {rep.get('desync')})")
    print(json.dumps(done))

if __name__ == "__main__":
    main()
