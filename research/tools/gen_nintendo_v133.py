"""Personnages Nintendo de la 1.3.3 : Blue Falcon, Kirby Captain Falcon, Kirby Game & Watch, Arwing,
Mr. Game & Watch.

    python research/tools/gen_nintendo_v133.py <racine du depot> [apercu.png]

Planches sources (assets/source, fournies par l'auteur du jeu) :
- « Custom - Blue Falcon (F-Zero Climax, ripped by Solink).png » : vues tournantes sur fond vert ;
  arriere (nord), avant (sud) et profil (tourne a droite). Pas d'animation : le vaisseau flotte (1 px).
- « Custom - Kirby Captain Falcon (by SpriterTrooper).png » : marche de profil (tourne a gauche)
  dans les quatre directions, pose « Stance » a l'arret, dos a l'arret vers le nord.
- « Custom - Kirby Game & Watch (by SpriterTrooper).png » : marche de profil (tourne a gauche) dans
  les quatre directions, pose « stance » a l'arret (silhouette plate, pas de dos).
- « Custom - Arwing (16 directions).png » : agrandie x10 ; 16 px, 16 directions, deux modeles, bleu
  (colonnes 0-3) et orange (4-7) ; seul le nez a deux pointes (rangs 8 a 11 : nord, ouest, sud, est), double
  et qui flotte.
- « Custom - Mr. Game & Watch (by Tanman).png » : silhouette noire tournee a droite, reduite a 65 % (noir moyenne
  puis contour clair redessine) ; la marche
  alterne la garde et la pose bras ecartes.
Ecrit « Derived - nintendo_v133.png » et data/sprites/nintendo_v133.ron.
Puis : cargo run -q -p forge"""
import os
import sys

from PIL import Image

ROOT = sys.argv[1] if len(sys.argv) > 1 else "."
SRC = os.path.join(ROOT, "assets/source")


def load(name):
    return Image.open(os.path.join(SRC, name)).convert("RGBA")


def key(im, bg, tol=0):
    """Rend transparentes les couleurs `bg` reliees au bord de l'image (pas celles a l'interieur)."""
    im = im.copy()
    px = im.load()
    w, h = im.size

    def is_bg(p):
        return any(all(abs(p[i] - c[i]) <= tol for i in range(3)) for c in bg)

    stack = [(x, y) for x in range(w) for y in (0, h - 1)] + [(x, y) for y in range(h) for x in (0, w - 1)]
    seen = set()
    while stack:
        x, y = stack.pop()
        if (x, y) in seen or not (0 <= x < w and 0 <= y < h):
            continue
        seen.add((x, y))
        if px[x, y][3] and is_bg(px[x, y]):
            px[x, y] = (0, 0, 0, 0)
            stack += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    return im


def trim(im):
    return im.crop(im.getbbox())


def cut(sheet, box, bg, pad=2):
    x, y, w, h = box
    return trim(key(sheet.crop((x - pad, y - pad, x + w + pad, y + h + pad)), bg))


def bob(im):
    """Deux images : posee, puis 1 px plus haut (vaisseaux et poses fixes qui flottent)."""
    up = Image.new("RGBA", (im.width, im.height + 1), (0, 0, 0, 0))
    up.alpha_composite(im, (0, 0))
    down = Image.new("RGBA", (im.width, im.height + 1), (0, 0, 0, 0))
    down.alpha_composite(im, (0, 1))
    return [down, up]


GREEN, WHITE, BLACK, BOX = (0, 248, 0), (255, 255, 255), (0, 0, 0), (177, 0, 0)

# ---- Blue Falcon ----
fz = load("Custom - Blue Falcon (F-Zero Climax, ripped by Solink).png")
falcon = {
    "down": bob(cut(fz, (539, 9, 19, 23), [GREEN, WHITE])),
    "up": bob(cut(fz, (6, 11, 29, 19), [GREEN, WHITE])),
    "side": bob(cut(fz, (269, 9, 31, 19), [GREEN, WHITE])),
}

# ---- Kirby Captain Falcon ----
kb = load("Custom - Kirby Captain Falcon (by SpriterTrooper).png")
KW = [(193, 80, 19, 19), (223, 80, 19, 19), (251, 79, 17, 18), (278, 79, 18, 19), (303, 80, 18, 19), (331, 80, 19, 19)]
# vers le haut et le bas aussi, la marche de profil (pas de marche de face ou de dos sur la planche ; un simple
# flottement faisait des sautillements, retour de l'auteur du jeu)
KF_WALK = [cut(kb, b, [WHITE, BOX]) for b in KW]
kirby = {
    "down": KF_WALK,
    "up": KF_WALK,
    "side": KF_WALK,
    "idle_up": cut(kb, (251, 43, 21, 19), [WHITE, BOX]),
    # a l'arret : la vraie pose « Stance » de la planche (de face, tournee un peu a gauche comme la marche),
    # pas une image de marche (retour de l'auteur du jeu) ; vers le nord, le dos reste
    "idle": cut(kb, (298, 9, 20, 18), [WHITE, BOX]),
    "idle_dirs": ("down", "side"),
}

# ---- Kirby Game & Watch (meme auteur, silhouette noire a contour gris) ----
kg = load("Custom - Kirby Game & Watch (by SpriterTrooper).png")
KGW = [(4, 34, 20, 18), (28, 33, 21, 19), (80, 33, 19, 16), (104, 33, 19, 17), (128, 33, 17, 18), (150, 33, 21, 19),
       (175, 33, 20, 18), (200, 35, 19, 16)]
# marche de profil dans les quatre directions, pose « stance » a l'arret (silhouette plate, pas de dos)
KG_WALK = [cut(kg, b, [WHITE], pad=1) for b in KGW]
kirby_gw = {"down": KG_WALK, "up": KG_WALK, "side": KG_WALK,
            "idle": cut(kg, (5, 8, 20, 18), [WHITE], pad=1), "idle_dirs": ("down", "up", "side")}

# ---- Arwing (planche x10 -> 16 px) ----
aw = load("Custom - Arwing (16 directions).png")
aw = aw.resize((aw.width // 10, aw.height // 10), Image.NEAREST)


def ship(r, c):
    # modele au nez a deux pointes seulement (rangs 8 a 11, choix de l'auteur du jeu), double (x2, pixels
    # nets : a 16 px il etait bien plus petit que les autres) et qui flotte comme le Blue Falcon
    f = trim(aw.crop((c * 16, r * 16, c * 16 + 16, r * 16 + 16)))
    return bob(f.resize((f.width * 2, f.height * 2), Image.NEAREST))


def arwing(c0):
    # rang 8 nord, 9 ouest, 10 sud, 11 est : la vraie vue de chaque cote (walk_side_flip pour l'ouest)
    return {"up": ship(8, c0), "side": ship(11, c0), "side_flip": ship(9, c0), "down": ship(10, c0)}


# ---- Mr. Game & Watch (planche de Tanman, reduite a 65 %, contour clair redessine) ----
gw = load("Custom - Mr. Game & Watch (by Tanman).png")


def gw_frame(box):
    x, y, w, h = box
    # marge de 2 px : les cases sont mesurees sur le noir, le contour clair depasse
    im = trim(gw.crop((x - 2, y - 2, x + w + 2, y + h + 2)))
    # 65 % (25 px ; a 80 %, 31 px, il etait bien plus grand que les autres, retour de l'auteur du jeu). Retirer
    # des rangees cassait la silhouette a ce taux : on moyenne le noir seul (seuil 150, le contour clair
    # d'origine compte comme vide, ce qui garde des encoches entre bras et corps), puis contour clair d'1 px.
    black = im.getchannel("A").point(lambda v: 255 if v else 0)
    black.putdata([255 if p[3] and p[:3] == (0, 0, 0) else 0 for p in im.get_flattened_data()])
    W, H = round(im.width * 0.65), round(im.height * 0.65)
    m = black.resize((W, H), Image.BOX).point(lambda v: 255 if v >= 150 else 0).load()
    out = Image.new("RGBA", (W + 2, H + 2), (0, 0, 0, 0))
    o = out.load()
    for j in range(H):
        for i in range(W):
            if m[i, j]:
                o[i + 1, j + 1] = (0, 0, 0, 255)
    for j in range(H + 2):
        for i in range(W + 2):
            if not o[i, j][3] and any(0 <= i + dx < W + 2 and 0 <= j + dy < H + 2 and o[i + dx, j + dy] == (0, 0, 0, 255)
                                      for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                o[i, j] = (209, 209, 209, 255)
    return trim(out)


# pas de marche sur la planche : la pose de garde alterne avec la pose bras ecartes
GW_IDLE = gw_frame((9, 7, 29, 37))
GW_STEP = gw_frame((58, 8, 31, 35))
gamewatch = {"down": [GW_IDLE, GW_STEP], "up": [GW_IDLE, GW_STEP], "side": [GW_IDLE, GW_STEP]}

SPRITES = [
    ("blue_falcon", falcon, 8),
    ("kirby_falcon", kirby, 10),
    ("kirby_gw", kirby_gw, 10),
    ("arwing", arwing(0), 8),
    ("arwing_orange", arwing(4), 8),
    ("game_watch", gamewatch, 4),
]

# contour exterieur au gris des autres personnages (41, 41, 41, celui d'ALttP et de la plupart des sprites
# du Randomizer) : pixels du bord, gris ou noirs (pas les couleurs vives d'une flamme ou d'un aileron)
OUTLINE = (41, 41, 41, 255)


def outline(im):
    im = im.copy()
    px = im.load()
    w, h = im.size
    edge = [(x, y) for y in range(h) for x in range(w) if px[x, y][3] and any(
        not (0 <= x + dx < w and 0 <= y + dy < h) or not px[x + dx, y + dy][3] for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))]
    # le contour d'origine peut faire 2 px : on suit sa couleur vers l'interieur (les yeux, enfermes, restent)
    stack = [(x, y, px[x, y][:3]) for x, y in edge]
    seen = set()
    while stack:
        x, y, c = stack.pop()
        if (x, y) in seen or not (0 <= x < w and 0 <= y < h) or not px[x, y][3] or px[x, y][:3] != c:
            continue
        r, g, b = c
        if not (max(r, g, b) - min(r, g, b) <= 24 and max(r, g, b) <= 170):
            continue
        seen.add((x, y))
        px[x, y] = OUTLINE
        stack += [(x + dx, y + dy, c) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))]
    return im


DIRS = ("down", "up", "side", "side_flip")
for name, anims, _ in SPRITES:
    if name == "game_watch":  # garde son contour clair d'origine : en gris fonce, les bras disparaissent
        continue
    for k, v in anims.items():
        if k in DIRS:
            anims[k] = [outline(f) for f in v]
        elif k.startswith("idle") and k != "idle_dirs":
            anims[k] = outline(v)

# ---- planche : une ligne par sprite, images cote a cote (1 px d'ecart) ----
rows, W, y = [], 0, 0
for name, anims, fps in SPRITES:
    x, h, placed = 0, 0, {}
    for d in (d for d in DIRS if d in anims):
        frames = anims[d]
        # meme case pour toutes les images d'une direction (alignees en bas, centrees)
        cw = max(f.width for f in frames)
        ch = max(f.height for f in frames)
        boxes = []
        for f in frames:
            boxes.append((x, y, cw, ch, f))
            x += cw + 1
        placed[d] = boxes
        h = max(h, ch)
    for k in (k for k in anims if k.startswith("idle") and k != "idle_dirs"):
        f = anims[k]
        placed[k] = [(x, y, f.width, f.height, f)]
        x += f.width + 1
        h = max(h, f.height)
    rows.append((name, placed, fps))
    W = max(W, x)
    y += h + 1
sheet = Image.new("RGBA", (W, y), (0, 0, 0, 0))
for name, placed, fps in rows:
    for d, boxes in placed.items():
        for bx, by, cw, ch, f in boxes:
            sheet.alpha_composite(f, (bx + (cw - f.width) // 2, by + ch - f.height))
OUT = "Derived - nintendo_v133.png"
sheet.save(os.path.join(SRC, OUT))

lines = ["// Personnages Nintendo (1.3.3). Genere par research/tools/gen_nintendo_v133.py, ne pas modifier.",
         "(", "    sheets: [", "        (", f'            source: "{OUT}",', "            sprites: {"]
for name, placed, fps in rows:
    lines.append(f'                "{name}": {{')
    for d in (d for d in DIRS if d in placed):
        boxes = placed[d]
        fr = lambda bs: ", ".join(f"({bx}, {by}, {cw}, {ch})" for bx, by, cw, ch, _ in bs)
        # l'arret est la 1re image (ou la pose « idle » donnee)
        walk = boxes
        anims = next(a for n, a, _ in SPRITES if n == name)
        idle = placed.get(f"idle_{d}") or (placed["idle"] if d in anims.get("idle_dirs", ()) else boxes[:1])
        lines.append(f'                    "idle_{d}": (frames: [{fr(idle)}], pivot: (0, -1), align: Bottom),')
        lines.append(f'                    "walk_{d}": (frames: [{fr(walk)}], fps: {fps}, pivot: (0, -1), align: Bottom),')
    lines.append("                },")
lines += ["            },", "        ),", "    ],", ")", ""]
with open(os.path.join(ROOT, "data/sprites/nintendo_v133.ron"), "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(lines))

for name, placed, _ in rows:
    print(name, {d: [(b[2], b[3]) for b in bs][:1] for d, bs in placed.items()})

if len(sys.argv) > 2:
    bg = Image.new("RGBA", sheet.size, (60, 60, 90, 255))
    bg.alpha_composite(sheet)
    bg.resize((sheet.width * 4, sheet.height * 4), Image.NEAREST).save(sys.argv[2])
