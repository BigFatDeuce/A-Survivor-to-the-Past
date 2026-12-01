"""Shaco (League of Legends) : planches du personnage jouable (4 couleurs, face/profil/dos, course).
Usage : python -I research/tools/gen_shaco.py <racine du projet> [apercu.gif]

Face : le sprite de face du jeu (assets/source/Custom - Shaco (League of Legends).png, agrandi x4 avec
une grille ; on lit le centre de chaque bloc). Dos et profil : dessines ici dans la meme palette (dos
retourne de la face, capuche a la place du visage, corset lace ; profil maigre, dos rond en course).
Contour eclairci (noir pur -> gris-violet fonce) pour coller aux autres personnages.
Couleurs : rouge (d'origine), vert, bleu, jaune. Avec [apercu.gif], ecrit aussi l'animation des 4
couleurs et une planche fixe a cote (meme nom, .png)."""
import os
import sys
import numpy as np
from PIL import Image

ROOT = sys.argv[1]
SRC = os.path.join(ROOT, "assets", "source")

# palette du sprite de face (caracteres des grilles ci-dessous)
PAL = {
    "0": (0, 0, 0), "1": (96, 78, 87), "2": (250, 47, 24), "3": (184, 0, 0), "4": (255, 255, 255),
    "5": (99, 59, 107), "6": (169, 170, 188), "7": (107, 0, 0), "8": (27, 14, 21), "9": (156, 74, 35),
    "a": (239, 185, 71), "b": (80, 13, 184), "c": (66, 27, 48), "d": (40, 24, 32), "e": (210, 44, 214),
    "f": (7, 224, 192), "g": (96, 111, 147),
}
OUTLINE = (44, 32, 48)
SKINS = {  # rouge clair, rouge, rouge fonce -> chaque couleur (le vert vient de la planche d'origine)
    "shaco": [(250, 47, 24), (184, 0, 0), (107, 0, 0)],
    "shaco_green": [(106, 190, 48), (30, 138, 43), (15, 87, 87)],
    "shaco_blue": [(72, 144, 255), (32, 72, 208), (20, 32, 112)],
    "shaco_yellow": [(248, 216, 64), (216, 148, 16), (132, 76, 8)],
}


def fronts():
    """Les deux sprites de face (rouge, vert), a leur taille reelle, fond transparent."""
    a = np.array(Image.open(os.path.join(SRC, "Custom - Shaco (League of Legends).png")).convert("RGBA"))
    # blocs de 4 px dont le premier est un melange : on lit le 3e pixel de chaque bloc
    nat = a[3::4, 3::4].copy()
    bg = (nat[..., :3] == (69, 47, 52)).all(-1)
    nat[bg] = 0
    nat[~bg, 3] = 255
    red = nat[25:71, 20:49].copy()
    # la dague du Shaco vert touche le bord droit du rouge : on l'enleve (sa main gauche et le grelot restent)
    red[33:39, 26:29] = 0
    return red


def grid(text):
    rows = text.strip("\n").split("\n")
    w = max(len(r) for r in rows)
    g = np.zeros((len(rows), w, 4), np.uint8)
    for y, r in enumerate(rows):
        for x, ch in enumerate(r):
            if ch not in ".,":
                g[y, x, :3] = PAL[ch]
                g[y, x, 3] = 255
    return g


def put(img, text, x, y):
    """Peint une grille : '.' laisse le pixel, ',' l'efface."""
    rows = text.strip("\n").split("\n")
    for yy, r in enumerate(rows):
        for xx, ch in enumerate(r):
            if ch == ".":
                continue
            img[y + yy, x + xx] = (0, 0, 0, 0) if ch == "," else PAL[ch] + (255,)


def slim(img, y0, y1, dels, a):
    """Torse plus fin : les colonnes dels disparaissent des lignes y0..y1 ; ce qui est a gauche avance de a,
    ce qui est a droite recule de len(dels) - a (les bras se rapprochent du corps)."""
    o = img.copy()
    keep = [x for x in range(img.shape[1]) if x not in dels]
    o[y0:y1 + 1] = 0
    o[y0:y1 + 1, a:a + len(keep)] = img[y0:y1 + 1, keep]
    return o


def checker(img, y0, y1, x0, x1):
    """Pantalon a carreaux comme de face : cases de 2x2, bandes de 2 lignes qui alternent blanc/violet
    (4/5) et sombre/gris (c/6), le blanc au-dessus du sombre ; la bande du bas (ligne y1) est sombre.
    Seules les couleurs du damier changent (contours, ombres, gants et dague restent)."""
    o = img.copy()
    pal = {k: np.array(PAL[k], np.uint8) for k in "456c"}
    for y in range(y0, y1 + 1):
        light, dark = ("c", "6") if (y1 - y) // 2 % 2 == 0 else ("4", "5")
        for x in range(x0, x1 + 1):
            if o[y, x, 3] and any((o[y, x, :3] == pal[k]).all() for k in "456c"):
                o[y, x, :3] = pal[light if (x // 2) % 2 == 0 else dark]
    return o


def longer_skirt(img, row):
    """Jupe plus longue d'une ligne (copie de la ligne row), jambes plus courtes d'une ligne (la 38 part) :
    meme hauteur, jambes aussi courtes que de face (4 lignes sous l'ourlet, puis la chaussure)."""
    return np.concatenate([img[:row + 1], img[row:row + 1], img[row + 1:38], img[39:]])


def back(front):
    b = front[:, ::-1][:, 1:].copy()  # la colonne en trop (main gauche de face) est redessinee plus bas
    # capuche vue de dos a la place du visage (rouge a gauche, violet a droite une fois retournee)
    # visage de la face retournee : contour en x 6 et 14, lignes 11..16
    put(b, """
0732255c0
0732255c0
0733255c0
0733c55c0
0773c5cc0
0077cc000
""", 6, 11)
    # sous la tete, tout est redessine de dos : collerette vue de derriere, dos de la tunique (violet a
    # gauche, rouge a droite, la ceinture seule en or), gants, jupe, mollets, talons
    b[17:] = 0
    b[17:] = grid(BACK_LOWER)[:, :b.shape[1]]
    # Shaco est maigre : 4 colonnes de moins au dos et a la jupe (une periode entiere du damier), bras serres
    b = slim(b, 17, 17, {10, 13, 16, 17}, 2)
    b = slim(b, 18, 30, {10, 11, 14, 15}, 2)
    b = slim(b, 31, 36, {10, 11, 12, 13}, 2)
    # corset comme de face : bande sombre sous la poitrine, laçage d'or en zigzag, taille pincee
    for y, row in enumerate(("ddd777", "dca237", "0c5a30", "0ca230", "dc5a37", "dc5327"), 24):
        put(b, row, 10, y)
    # la dague pend de la main droite (morceau de la face, retourne)
    dag = front[32:39, 3:10][:, ::-1]
    m = dag[..., 3] > 0
    b[30:37, 15:22][m] = dag[m]
    b = longer_skirt(b, 32)  # ligne 32 : la poignee de la dague s'allonge, pas sa garde
    return checker(b, 32, 36, 6, 16)


BACK_LOWER="""
.......0061441600...........
....04660114441106640.......
...0114601111111064110.....
...001400c55c3223004110....
....0c00c555c3222300c0......
...0c5c0c555c322230300.....
...0c5c0c5c5c322330300.....
...0c5c0cc5cc337330300.....
...0c5c09aa9a9aa930300.....
...0c5c0c55c8322330330.....
...0c5c0c555c322230300.....
...0cc50c5c5c322330230.....
...0aa90c5c5c322230aa90....
...06460888577777006460....
....0460144554455410640.....
....01445544554455410.......
...0144554455445544110......
...0814455445544554480......
...0881166cc66cc6611880.....
....00000000000000000.......
.......0110...0110..........
.......0610...0160..........
.......0410...0140..........
......01410...01410.........
......01410...01410.........
......07730...03770.........
.....0733330.0333370........
.....0733330.0333370........
......000000.000000.........
"""


SIDE = """
............................
............................
............................
..............00....0000....
.............0550..032230...
............05555003222230..
...........055555032223320..
...........05c55c7332237370.
...........05c8887773337770.
...........0c88c52237370070.
............08c52222370..00.
............a0c5444640...9a.
...........9a0c54444640.9a9.
...........990c5644bb40..99.
.............0c5644bf440....
.............0c56444gg40....
..............0c6444460.....
...........00611411600......
..........0466044106640.....
.........01146011064110.....
.........0011405c04110......
...........0c555c52230......
...........0c55c552230......
...........0c5c55c53a30.....
...........0c5c5c5c3230.....
...........0c5c55c9a970.....
...........0c5cc5c53270.....
...........0cc55c5323700....
...........0c9aa9c332700....
............06460c33270.....
............04640c32230.....
...........01445544180......
..........0144554454480.....
..........0144554455480.....
..........0814455445581.....
..........0881166cc6680.....
...........000066660000.....
.............0110110........
.............0610610........
.............0410410........
............01410141........
.............0770.0770......
............027730277300....
............0222302223330...
............0222302222230...
............0000000000000...
"""


def outline(img):
    """Contour eclairci : le noir pur devient OUTLINE (le noir interieur aussi, comme le contour)."""
    o = img.copy()
    m = (o[..., 3] > 0) & (o[..., :3] == 0).all(-1)
    o[m, :3] = OUTLINE
    return o


def preview(path, views):
    gap = 4
    w = sum(v.shape[1] + gap for v in views)
    h = max(v.shape[0] for v in views)
    board = Image.new("RGBA", (w, h + 2), (110, 150, 90, 255))
    x = 0
    for v in views:
        board.alpha_composite(Image.fromarray(v), (x, h + 1 - v.shape[0]))
        x += v.shape[1] + gap
    board.resize((board.width * 6, board.height * 6), Image.NEAREST).save(path)


def lift(img, x0, x1, y0, y1, d=1):
    """Jambe levee : les lignes y0..y1 des colonnes x0..x1 remontent de d (le haut de la jambe passe
    sous la jupe)."""
    o = img.copy()
    part = img[y0:y1 + 1, x0:x1 + 1].copy()
    o[y0:y1 + 1, x0:x1 + 1] = 0
    dst = o[y0 - d:y1 + 1 - d, x0:x1 + 1]
    keep = dst[..., 3:] > 0
    keep[d:] = False  # au-dessus de y0, la jupe reste devant la cuisse
    o[y0 - d:y1 + 1 - d, x0:x1 + 1] = np.where(keep | (part[..., 3:] == 0), dst, part)
    return o


def feet(img, x0=0, x1=99, y0=37):
    """Contour propre des jambes apres deplacement (lignes >= y0, colonnes x0..x1) : un trou transparent
    qui touche une couleur des jambes recoit le contour, un pixel de contour qui ne touche plus aucune
    couleur est efface. Les colonnes limitent la passe aux jambes (pas a la dague, qui n'a pas de contour)."""
    o = img.copy()
    a = o[..., 3] > 0
    ink = a & ~(o[..., :3] == 0).all(-1)
    legs = ink.copy()
    legs[:y0] = False
    legs[:, :x0] = False
    legs[:, x1 + 1:] = False
    H, W = a.shape
    def near(m, y, x, diag):
        pts = [(-1, 0), (1, 0), (0, -1), (0, 1)] + ([(-1, -1), (-1, 1), (1, -1), (1, 1)] if diag else [])
        return any(0 <= y + dy < H and 0 <= x + dx < W and m[y + dy, x + dx] for dy, dx in pts)
    for y in range(y0, H):
        for x in range(x0, min(x1, W - 1) + 1):
            if not a[y, x] and near(legs, y, x, False):
                o[y, x] = (0, 0, 0, 255)
            elif a[y, x] and not ink[y, x] and not near(ink, y, x, True):
                o[y, x] = 0
    return o


def stride(img, split, y0, y1, d):
    """Profil : jambe proche (colonnes >= split) vers l'avant de d, jambe du fond vers l'arriere,
    de plus en plus vers le bas (la cuisse reste sous la jupe)."""
    o = img.copy()
    o[y0:y1 + 1] = 0
    n = y1 - y0 + 1
    for y in range(y0, y1 + 1):
        k = round(d * (y - y0 + 1) / n)
        row = img[y]
        for x in range(img.shape[1]):
            if not row[x, 3]:
                continue
            nx = x + k if x >= split else x - k
            if 0 <= nx < img.shape[1] and (x >= split or not o[y, nx, 3]):
                o[y, nx] = row[x]
    return o


def move(img, rows, dx, dy):
    """Deplace une partie (bras) : rows = {ligne: (x0, x1)}. Une place laissee vide au milieu du corps
    (voisins opaques a gauche et a droite, ou en haut et en bas) prend la couleur du corps voisin."""
    o = img.copy()
    pts = [(y, x) for y, (x0, x1) in rows.items() for x in range(x0, x1 + 1) if img[y, x, 3]]
    for y, x in pts:
        o[y, x] = 0
    for y, x in pts:
        o[y + dy, x + dx] = img[y, x]
    for y, x in pts:
        if o[y, x, 3]:
            continue
        h, w = o.shape[:2]
        for a, b in (((y, x - 1), (y, x + 1)), ((y - 1, x), (y + 1, x))):
            if min(a + b) < 0 or max(a[0], b[0]) >= h or max(a[1], b[1]) >= w:
                continue
            if o[a][3] and o[b][3]:
                o[y, x] = o[b] if o[b][:3].any() else o[a]
                break
    return o


def bob(img, y1, d=1):
    """Le haut du corps (lignes 0..y1) descend de d : appui sur les deux pieds."""
    o = img.copy()
    o[d:y1 + 1 + d] = np.where(img[:y1 + 1, ..., 3:] > 0, img[:y1 + 1], o[d:y1 + 1 + d] * (np.arange(d, y1 + 1 + d)[:, None, None] > y1))
    o[:d] = 0
    return o


def sway(img, y1, dx):
    """Deplace le haut du corps (lignes 0..y1) de dx : le poids passe sur la jambe d'appui."""
    o = img.copy()
    o[:y1 + 1] = 0
    o[:y1 + 1, max(dx, 0):img.shape[1] + min(dx, 0)] = img[:y1 + 1, max(-dx, 0):img.shape[1] - max(dx, 0)]
    return o


def span(d):
    return {y: tuple(v) for y, v in d.items()}


# bras de face : main de la dague (a gauche de l'image) et main gauche (a droite)
F_DAGGER = span({24: (10, 13), 25: (9, 13), 26: (8, 13), 27: (8, 13), 28: (8, 13), 29: (8, 14), 30: (8, 13),
                 31: (9, 14), 32: (8, 12), 33: (6, 12), 34: (5, 8), 35: (4, 8), 36: (3, 7), 37: (3, 6), 38: (3, 5)})
F_HAND = span({y: (22, 28) for y in range(24, 32)})
# bras de dos (grille BACK_LOWER, lignes de l'image) : gauche, droit avec la dague
B_LEFT = span({y: (5, 9) for y in range(20, 32)})
B_DAGGER = span({**{y: (15, 19) for y in range(20, 30)}, **{y: (16, 22) for y in range(30, 37)}, 37: (18, 22)})
# profil : main proche (manchette et gant) et main du fond avec la dague, poses a part sur le corps
NEAR_HAND = """
0c9aa90
.06460.
.04640.
..000..
"""


def side_parts(red):
    """Profil sans les mains (le corps est complete dessous) ; main proche et dague a poser."""
    side = np.pad(grid(SIDE), ((0, 0), (0, 6), (0, 0)))  # place devant pour la dague tendue
    put(side, "c5c5c", 12, 28)
    put(side, "0c5c5c", 11, 29)  # torse plein sous le bras : la main peut avancer ou reculer sans trou
    put(side, "0cc5cc", 11, 30)
    # profil maigre : le dos avance de 2 colonnes (poitrine et visage ne bougent pas), la collerette reste
    side = slim(side, 21, 30, {14, 15}, 2)
    side = slim(side, 31, 36, {12, 13}, 2)
    # corset de profil : bande sombre sous la poitrine, laçage d'or en zigzag, ventre pince d'un pixel
    for y, row in enumerate(("dd770", "d2a70", "da270", "d2a0,,", "da20,,", "d2a70"), 24):
        put(side, row, 18, y)
    side = checker(longer_skirt(side, 33), 31, 36, 12, 21)
    dag = red[32:39, 3:10][:, ::-1]
    return side, grid(NEAR_HAND), dag


def over(img, part, x, y):
    o = img.copy()
    m = part[..., 3] > 0
    o[y:y + part.shape[0], x:x + part.shape[1]][m] = part[m]
    return o


def side_pose(red, legs=None, near=0, far=0, lean=0, low=0, ny=0, fy=0):
    """Une pose de profil : jambes (fonction sur l'image), mains decalees (near/ny main proche, far/fy
    dague), buste penche de lean colonnes, corps abaisse de low lignes (genoux plies)."""
    body, hand, dag = side_parts(red)
    img = body if legs is None else legs(body)
    img = over(img, dag, 19 + far, 29 + fy)
    img = over(img, hand, 13 + near, 28 + ny)
    if lean:
        img = hunch(img, lean)
    return bob(img, 37, low) if low else img


def hunch(img, d, hip=38, neck=17, drop=1, butt=31):
    """Dos rond de Shaco qui court : les fesses reculent d'une colonne (lignes butt..hip), le dos se courbe
    vers l'avant (decalage en courbe : peu a la taille, beaucoup aux epaules, d colonnes au cou) et la tete,
    qui suit d'un bloc, rentre de drop lignes dans les epaules."""
    o = np.zeros_like(img)
    o[hip:] = img[hip:]
    W = img.shape[1]
    for y in range(hip):
        if y >= butt:
            dx = -1
        elif y < neck:
            dx = d
        else:
            dx = round(d * ((butt - y) / (butt - neck)) ** 1.5)
        if dx >= 0:
            o[y, dx:] = img[y, :W - dx]
        else:
            o[y, :W + dx] = img[y, -dx:]
    return duck(o, neck, drop) if drop else o


def duck(img, neck=17, drop=1):
    """Tete rentree dans les epaules : les lignes au-dessus du cou descendent de drop."""
    o = img.copy()
    head = img[:neck]
    o[drop:neck + drop] = np.where(head[..., 3:] > 0, head, o[drop:neck + drop])
    o[:drop] = 0
    return o


def air(img, d=1):
    """Phase en l'air de la course : tout le personnage monte de d (les deux pieds quittent le sol)."""
    o = np.zeros_like(img)
    o[:-d] = img[d:]
    return o


# jambes de profil, dessinees pose par pose (lignes 38..45, sous l'ourlet) : jambe du fond sombre (bas 8/1,
# chaussure 7/3), jambe proche claire (bas 6/4/1, chaussure 2/3/7), chacune avec son contour. Courtes comme de
# face : 4 lignes de jambe puis la chaussure ; en foulee, le pied arriere reste a 2 pixels de la hanche.
FAR_BACK = """
............0880
............0810
...........0810
...........0810
..........0770
.........077730
.........0733330
.........0000000
"""
NEAR_FRONT = """
...............0640
................0640
.................0640
.................0410
.................0770
.................0277300
.................02223330
.................00000000
"""
FAR_FRONT = """
..............0880
...............0810
................0810
................0810
................0770
................0773300
................07333330
................00000000
"""
NEAR_BACK = """
.............0640
.............0640
............0410
............0410
...........0770
..........027730
..........0222230
..........0000000
"""
# jambe d'appui verticale, l'autre repliee derriere (talon vers les fesses, pied cache en haut par la jupe)
NEAR_DOWN = """
..............0640
..............0640
..............0410
..............0410
..............0770
..............0277300
..............02223330
..............00000000
"""
FAR_KNEE = """
............0810
..........077810
..........073330
..........000000
"""
FAR_DOWN = """
.............0880
.............0810
.............0810
.............0810
.............0770
.............0773300
.............07333330
.............00000000
"""
NEAR_KNEE = """
............0640
..........027410
..........022230
..........000000
"""


# bond : genou avant monte haut et depasse devant la jupe (cuisse a l'horizontale, tibia vertical)
NEAR_KNEE_UP = """
...............064444410
................00000410
....................0410
....................0770
....................0277300
....................02223330
....................00000000
"""
FAR_KNEE_UP = """
..............088888810
...............00000810
...................0810
...................0770
...................0773300
...................07333330
...................00000000
"""


def legs(*parts):
    """Remplace les jambes du profil (lignes 38..45) par les grilles donnees, du fond vers l'avant."""
    def f(im):
        o = im.copy()
        o[38:46] = 0
        for g in parts:
            o = over(o, grid(g), 0, 38)
        return o
    return f


def run_side(red):
    """Course de profil comme en jeu, en bonds : en l'air, genou avant monte haut et jambe arriere tendue,
    dague vers l'avant et l'autre main en arriere ; a la reception, accroupi, jambes repliees dessous. Dos
    rond de 4 colonnes. Amplitudes de 1 pixel (2 pour les mains), comme la course de face, pour garder le
    meme calme a 12 images/s."""
    return [air(side_pose(red, legs(FAR_BACK, NEAR_KNEE_UP), near=-2, far=2, fy=-1, lean=4)),
            side_pose(red, legs(FAR_KNEE, NEAR_DOWN), near=0, far=1, lean=4, low=1),
            air(side_pose(red, legs(NEAR_BACK, FAR_KNEE_UP), near=2, far=-1, ny=-1, lean=4)),
            side_pose(red, legs(FAR_DOWN, NEAR_KNEE), near=1, far=0, lean=4, low=1)]


def walks(red):
    """Course en 4 poses par direction. De face et de dos : genou gauche leve (bras opposes, corps bas),
    envol (tout monte d'un pixel), genou droit leve, envol. Rend {direction: (pose immobile, [poses])}."""
    bk = back(red)
    down = [bob(sway(move(move(lift(red, 10, 16, 37, 45, 2), F_DAGGER, 0, 1), F_HAND, 0, -1), 36, 1), 36), air(red),
            bob(sway(move(move(lift(red, 18, 25, 37, 45, 2), F_DAGGER, 0, -1), F_HAND, 0, 1), 36, -1), 36), air(red)]
    # de dos, comme en jeu mais au calme de la face : bond d'un pixel genou leve, reception d'un pixel
    # plus bas avec le poids d'un cote, bras qui balancent d'un pixel ; tete rentree dans les epaules
    up = [duck(air(move(move(lift(bk, 5, 11, 38, 45, 2), B_LEFT, 0, -1), B_DAGGER, 0, 1))),
          duck(bob(sway(bk, 36, 1), 36)),
          duck(air(move(move(lift(bk, 13, 19, 38, 45, 2), B_LEFT, 0, 1), B_DAGGER, 0, -1))),
          duck(bob(sway(bk, 36, -1), 36))]
    return {"down": (red, [feet(f, 10, 26) for f in down]), "side": (side_pose(red), [feet(f) for f in run_side(red)]),
            "up": (bk, [feet(f, 4, 18) for f in up])}


def recolor(img, to):
    o = img.copy()
    for s, t in zip(SKINS["shaco"], to):
        m = (o[..., :3] == s).all(-1) & (o[..., 3] > 0)
        o[m, :3] = t
    return o


def centered(img, axis, half):
    """Image recadree autour de l'axe du corps (le personnage ne saute pas en se retournant)."""
    h = img.shape[0]
    out = np.zeros((h, 2 * half, 4), np.uint8)
    for x in range(img.shape[1]):
        nx = x - axis + half
        if 0 <= nx < 2 * half:
            out[:, nx] = img[:, x]
    return out


AXES = {"down": 17, "side": 16, "up": 10}  # colonne du milieu du corps (entre les jambes)


def body_shift(img, ref, hip=30):
    """Decalage entier (dy, dx) du haut du corps (lignes < hip de ref) entre ref et img."""
    best, arg = None, (0, 0)
    ra = ref[:hip, ..., 3] > 0
    for dy in range(-3, 4):
        for dx in range(-5, 6):
            sh = np.zeros_like(img[..., 3] > 0)
            y0, y1 = max(0, -dy), min(hip, img.shape[0] - dy)
            x0, x1 = max(0, -dx), min(img.shape[1], img.shape[1] - dx)
            sh = (img[y0 + dy:y1 + dy, x0 + dx:x1 + dx, 3] > 0) != ra[y0:y1, x0:x1]
            cost = sh.sum() + abs(dy) + abs(dx)
            if best is None or cost < best:
                best, arg = cost, (dy, dx)
    return arg


def shrink(img, ax, ref=None, num=2, den=3, hip=37):
    """Reduit une pose a num/den (le sprite de face d'origine fait 44 pixels de haut, les autres
    personnages 24 a 28). Chaque pixel source vote pour une case de sortie (ancree en bas et sur l'axe ax
    du corps) ; la case prend la couleur majoritaire des pixels opaques s'ils couvrent au moins 40 %
    de la case. Pour que l'animation ne scintille pas, le haut du corps d'une pose est echantillonne comme
    celui de la pose de reference ref (son decalage entier est retire avant le vote et remis, arrondi,
    apres) ; les jambes (lignes >= hip) restent sur la grille du sol. Puis le bord de la silhouette
    repasse au contour (noir, eclairci par outline()). Rend (image, nouvel axe)."""
    H, W = img.shape[:2]
    dy, dx = body_shift(img, ref) if ref is not None else (0, 0)
    oy_off, ox_off = round(dy * num / den), round(dx * num / den)
    ax2 = W
    oh = (H * num + den - 1) // den
    ow = 2 * W

    def bin_of(y, x):
        oy = oh - 1 - ((H - 1 - y) * num) // den
        ox = ax2 + ((x - ax) * num) // den if x >= ax else ax2 - ((ax - x) * num + den - 1) // den
        return oy, ox

    votes = {}
    for y in range(H):
        for x in range(W):
            if y - dy < hip:
                oy, ox = bin_of(y - dy, x - dx)
                oy, ox = oy + oy_off, ox + ox_off
            else:
                oy, ox = bin_of(y, x)
            if 0 <= oy < oh:
                votes.setdefault((oy, ox), []).append(tuple(img[y, x]) if img[y, x, 3] else None)
    o = np.zeros((oh, ow, 4), np.uint8)
    for (oy, ox), v in votes.items():
        solid = [c for c in v if c is not None]
        eye = [c for c in solid if c[:3] == PAL["f"]]
        if eye:
            o[oy, ox] = eye[0]  # l'oeil (1 pixel cyan) passe avant tout, sinon le visage s'efface
        elif solid and len(solid) * 5 >= len(v) * 2:
            # majorite ; a egalite, la plus claire
            o[oy, ox] = max(set(solid), key=lambda c: (solid.count(c), sum(int(t) for t in c[:3])))
    a = o[..., 3] > 0
    pa = np.pad(a, 1)
    edge = a & ~(pa[2:, 1:-1] & pa[:-2, 1:-1] & pa[1:-1, 2:] & pa[1:-1, :-2])
    o[edge, :3] = 0
    return o, ax2


def sheet(name, rows):
    """Planche Derived - <name>.png : les 12 poses cote a cote, + le bloc RON."""
    cells, spec = [], {}
    for dname in ("down", "side", "up"):
        idle, walk = rows[dname]
        frs = [outline(f) for f in [idle] + walk]
        ys = [np.nonzero(f[..., 3].any(1))[0] for f in frs]
        top, bot = min(y.min() for y in ys), max(y.max() for y in ys)
        xs = [np.nonzero(f[..., 3].any(0))[0] for f in frs]
        half = max(max(AXES[dname] - x.min(), x.max() + 1 - AXES[dname]) for x in xs)
        spec[dname] = []
        for f in frs:
            c = centered(f[top:bot + 1], AXES[dname], half)
            spec[dname].append(len(cells))
            cells.append(c)
    H = max(c.shape[0] for c in cells)
    W = sum(c.shape[1] + 1 for c in cells)
    out = np.zeros((H, W, 4), np.uint8)
    pos, x = [], 0
    for c in cells:
        out[H - c.shape[0]:, x:x + c.shape[1]] = c
        pos.append((x, H - c.shape[0], c.shape[1], c.shape[0]))
        x += c.shape[1] + 1
    fname = f"Derived - {name}.png"
    Image.fromarray(out).save(os.path.join(SRC, fname))
    fr = lambda ids: "[" + ", ".join("(%d, %d, %d, %d)" % pos[i] for i in ids) + "]"
    lines = [f'                "{name}": {{']
    for d in ("down", "side", "up"):
        ids = spec[d]
        lines.append(f'                    "idle_{d}": (frames: {fr(ids[:1])}, pivot: (0, -1), align: Bottom),')
        lines.append(f'                    "walk_{d}": (frames: {fr(ids[1:])}, fps: 12, pivot: (0, -1), align: Bottom),')
    lines.append("                },")
    return fname, "\n".join(lines), cells


def gif(path, sets):
    """Apercu anime : chaque couleur marche vers le bas, la droite, le haut, la gauche."""
    frames = []
    cw = max(c.shape[1] for cs in sets for c in cs) + 4
    ch = max(c.shape[0] for cs in sets for c in cs) + 4
    for k in range(4):
        board = Image.new("RGBA", (cw * 4, ch * len(sets)), (110, 150, 90, 255))
        for r, cs in enumerate(sets):
            for c, im in enumerate((cs[1 + k], cs[6 + k], cs[11 + k], cs[6 + k][:, ::-1])):
                board.alpha_composite(Image.fromarray(np.ascontiguousarray(im)),
                                      (c * cw + (cw - im.shape[1]) // 2, r * ch + ch - 2 - im.shape[0]))
        frames.append(board.resize((board.width * 4, board.height * 4), Image.NEAREST).convert("RGB"))
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=83, loop=0)


if __name__ == "__main__":
    red = fronts()
    rows = {}
    for d, (idle, run) in walks(red).items():
        si, axis = shrink(idle, AXES[d])
        ref = run[0] if d == "side" else idle  # de profil, toute la course est penchee : reference = 1re pose
        rows[d] = (si, [shrink(f, AXES[d], ref)[0] for f in run])
        AXES[d] = axis
    blocks, sets = [], []
    for name, cols in SKINS.items():
        f, blk, cells = sheet(name, {d: (recolor(i, cols), [recolor(x, cols) for x in v]) for d, (i, v) in rows.items()})
        blocks.append((f, blk))
        sets.append(cells)
    ron = ["// Shaco (League of Legends). Genere par research/tools/gen_shaco.py, ne pas modifier.",
           "(", "    sheets: ["]
    for f, blk in blocks:
        ron += ["        (", f'            source: "{f}",', "            sprites: {", blk, "            },", "        ),"]
    ron += ["    ],", ")", ""]
    with open(os.path.join(ROOT, "data", "sprites", "shaco.ron"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(ron))
    if len(sys.argv) > 2:
        out = sys.argv[2]
        gif(out, sets)
        side = rows["side"][0]
        preview(os.path.splitext(out)[0] + ".png",
                [outline(red), outline(back(red)), outline(side), outline(side[:, ::-1])])
