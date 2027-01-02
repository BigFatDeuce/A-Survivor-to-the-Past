"""1.4.1 : compresse une fois pour toutes les replays gardes en texte (worker/replays.js lit les deux), par le
serveur lui-meme (POST /api/verify/pack, quelques-uns a chaque appel).

    VERIFY_KEY=... python research/tools/pack_replays.py [serveur]

Sauvegarder la base avant (npx wrangler d1 export).
"""
import json, os, sys, urllib.request

server = sys.argv[1] if len(sys.argv) > 1 else "https://a-survivor-to-the-past.holy-c.men"
req = lambda: urllib.request.Request(server + "/api/verify/pack", data=b"{}", method="POST",
                                     headers={"Authorization": f"Bearer {os.environ['VERIFY_KEY']}", "Content-Type": "application/json", "User-Agent": "astp-pack"})
total = 0
while True:
    with urllib.request.urlopen(req(), timeout=60) as r:
        out = json.loads(r.read())
    total += out["packed"]
    print(f"{total} compresses, {out['left']} restants", end="\r")
    if out["packed"] == 0:
        break
print()
