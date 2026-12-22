"""1.5.0 : Asmongold (Community), dessine pixel par pixel sur les proportions et le cycle de course de Link
(8 images, bonds de 1 et 2 pixels), et sa couleur « Dark World » : le cafard (images fournies par l'auteur du jeu).

    python research/tools/gen_asmongold.py <racine du depot>

Tete, buste, bras et jambes sont des calques : la tete ne change pas d'une image a l'autre, comme dans le jeu d'origine.
Ecrit « Derived - asmongold.png » et data/sprites/asmongold.ron. Puis : cargo run --release -p forge -- sprites"""
import os
import sys

from PIL import Image

root = sys.argv[1] if len(sys.argv) > 1 else "."
PAL = {
    "k": (40, 40, 40), "H": (136, 96, 64), "D": (88, 60, 44), "L": (176, 136, 96),
    "S": (248, 200, 160), "s": (216, 144, 104), "W": (248, 248, 248), "B": (128, 80, 48), "b": (96, 56, 36),
    "M": (120, 32, 40), "T": (240, 224, 144),
    "G": (208, 208, 216), "g": (160, 160, 176), "d": (120, 120, 140), "K": (16, 16, 24),
    "P": (92, 92, 108), "p": (64, 64, 78),
}
W, H = 19, 30

HEAD = {
    "down": """
....kkkkk....
..kkHLSLHkk..
.kHLHSSSHLHk.
.kLHSSSSSHLk.
kHLSSSSSSSLHk
kLHDDSSSDDHLk
kHDWkSSSkWDHk
kLDWkSSSkWDLk
kHDsSSsSSsDHk
kLDBBBBBBBDLk
kHDBTkTTTBDHk
kLHkBBBBBkHLk
.kHkkBBBkkHk.
.kHk.kkk.kHk.
..k.......k..
""",
    "side": """
....kkkkkk....
..kkHLLSSkk...
.kHLLHLSSSSk..
.kLHHLSSSSSSk.
kHLHDDSSSSSSk.
kLHHDSSSSDDSk.
kHLHDsSSSWkSk.
kLHHDsSSSWkSSk
kHLHDsSSSSSSk.
kLHHDBsBBBBBk.
kHLHDBBBBTkTk.
kLHHDBBBBBBBk.
kHLHDkBBBBBk..
.kHHDkkkkkk...
..kkkk........
""",
    "up": """
....kkkkk....
..kkHLLLHkk..
.kHLSSSSSLHk.
.kLHLSSSLHLk.
kHLHHLSLHHLHk
kLHHLHLHLHHLk
kLHLHHLHHLHLk
kLHLHDLDHLHLk
kLHLHDLDHLHLk
kLHLHDLDHLHLk
kLHHHDLDHHHLk
kHLHDHLHDHLHk
kHHDHDHDHDHHk
.kHDkHHHkDHk.
..kk.kkk.kk..
""",
}
# profil gauche : la dent abimee est de l'autre cote
HEAD["side_flip"] = HEAD["side"].replace("BTkTk", "BTTTk")
TORSO = {
    "down": """
...kgGGGGGgk...
..kgGGGGGGGgk..
.kgGGgGGGgGGgk.
kgKKKGKKKGKGKgk
kgKGKGGKGGKKGgk
kgKKKGGKGGKGKgk
..GGGGGGGGGGG..
..kgGGgggGGgk..
..kkgggggggkk..
""",
    "up": """
...kgGGGGGgk...
..kgGGGGGGGgk..
.kgGGGGGGGGGgk.
kgGGggggggGGGgk
kgGGGGGGGGGGGgk
kgGGGGGGGGGGGgk
..GGGGGGGGGGG..
..kgGGGGGGGgk..
..kkgggggggkk..
""",
    "side": """
....kgGGGk....
...kggGGGGk...
...kggGGGGk...
...kggGGGGk...
...kggGGGGk...
...kggGGGGk...
...kggGGGGk...
...kggGGGgk...
...kkggggkk...
""",
}


def grid(text):
    return [r for r in text.strip("\n").split("\n")]


def put(im, rows, x, y, flip=False):
    if isinstance(rows, str):
        rows = grid(rows)
    for j, row in enumerate(rows):
        for i, c in enumerate(row[::-1] if flip else row):
            if c != "." and 0 <= x + i < W and 0 <= y + j < H:
                im.putpixel((x + i, y + j), PAL[c] + (255,))


# jambe de face : posee, avancee (plus longue), levee ; le pied au bout
LEG = {
    "stand": ["kPPpk", "kPPpk", "kPPpk", "kPPpk", "kWWWk", ".kkk."],
    "front": ["kPPPk", "kPPPk", "kPPPk", "kPPpk", "kPPpk", "kWWWk", "kWWWk", ".kkk."],
    "lift": ["kpppk", "kpppk", "kpppk", "kgggk", ".kkk."],
}
# bras de face : pendant, avance (main devant, plus bas), recule (manche seule)
ARM = {
    "stand": ["kg", "kg", "kg", "kg", "kS", "kS", ".k"],
    "front": ["kG", "kG", "kG", "kGk", "kGk", "kSSk", "kSSk", ".kk."],
    "back": ["kg", "kg", "kg", "kd", ".k"],
}
# profil : jambes (la proche plus claire)
STRIDE = """
...kPPPppk....
...kPPkppk....
..kPPk.kppk...
.kWPk...kppk..
.kWWk...kWWWk.
..kk.....kkk..
"""
PASS = """
...kpPPPk.....
...kppPPPk....
..kppkkPPk....
.kWpk..kPPk...
.kWk...kWWWk..
..k.....kkk...
"""
SIDE_LEGS = {
    "stand": """
...kpPPPk.....
...kpPPPk.....
...kpPPPk.....
...kpPPPk.....
...kgWWWWk....
....kkkkk.....
""",
    "stride": STRIDE,
    "pass": PASS,
    "stride2": STRIDE.translate(str.maketrans("Pp", "pP")),
    "pass2": PASS.translate(str.maketrans("Pp", "pP")),
}
SIDE_ARM = {
    "mid": (5, ["kGGk", "kGGk", "kGGk", "kGGk", "kSSk", ".kk."]),
    "fore": (5, ["kGGk...", "kGGk...", ".kGGk..", ".kGGGk.", "..kGSSk", "...kkk."]),
    "aft": (1, ["....kGGk", "...kGGGk", "..kGGGk.", ".kGGGk..", "kSSkk...", ".kk....."]),
}


def front(face, left, right, la, ra, up):
    """Une image de face ou de dos ; `left` / `right` : jambes, `la` / `ra` : bras, `up` : hauteur du bond."""
    im = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ox = 2
    torso = H - up - 6 - 9
    # la jambe avancee par-dessus l'autre
    for name, x, flip in sorted(((left, ox + 3, False), (right, ox + 7, True)), key=lambda q: q[0] == "front"):
        rows = LEG[name]
        put(im, rows, x, min(torso + 9, H - len(rows)), flip)
    put(im, TORSO[face], ox, torso)
    for name, right_side in ((la, False), (ra, True)):
        for y, row in enumerate(ARM[name]):
            put(im, [row], ox + 15 - len(row) if right_side else ox, torso + 3 + y, right_side)
    put(im, HEAD[face], ox + 1, torso - 12)
    return im


def side(legs, arm, up, face="side"):
    im = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ox = 2
    torso = H - up - 6 - 9
    rows = grid(SIDE_LEGS[legs])
    put(im, rows, ox, torso + 9)
    put(im, TORSO["side"], ox, torso)
    x, a = SIDE_ARM[arm]
    put(im, a, ox + x, torso + 2)
    put(im, HEAD[face], ox, torso - 12)
    return im


cells, anims = [], []


def anim(name, frames, fps):
    k = len(cells)
    cells.extend(frames)
    anims.append((name, range(k, k + len(frames)), fps))


CYCLE = [("front", "lift", "back", "front", 0), ("front", "lift", "back", "front", 1), ("stand", "lift", "stand", "stand", 2), ("stand", "stand", "stand", "stand", 0)]
for face in ("down", "up"):
    anim(f"idle_{face}", [front(face, "stand", "stand", "stand", "stand", 0)], 1)
    half = [front(face, *c) for c in CYCLE]
    other = [front(face, r, le, ra, la, up) for le, r, la, ra, up in CYCLE]
    anim(f"walk_{face}", half + other, 16)
SIDE = (("stride", "aft", 0), ("stride", "aft", 1), ("pass2", "mid", 2), ("pass2", "mid", 0), ("stride2", "fore", 0), ("stride2", "fore", 1), ("pass", "mid", 2), ("pass", "mid", 0))
for face in ("side", "side_flip"):
    anim(f"idle_{face}", [side("stand", "mid", 0, face)], 1)
    anim(f"walk_{face}", [side(*c, face) for c in SIDE], 16)

roach = []
for d, name in (("south", "down"), ("north", "up"), ("east", "side")):
    fr = [Image.open(os.path.join(root, f"assets/source/Custom - Cockroach/{d}/frame_00{k}.png")).convert("RGBA").crop((3, 3, 25, 24)) for k in range(9)]
    roach.append((name, fr))

out_h = H + 1 + 22
total = max((W + 1) * len(cells), 23 * 27)
out = Image.new("RGBA", (total, out_h), (0, 0, 0, 0))
for k, c in enumerate(cells):
    out.alpha_composite(c, (k * (W + 1), 0))
lines = "".join(f'                    "{n}": (frames: [{", ".join(f"({k * (W + 1)}, 0, {W}, {H})" for k in r)}], fps: {fps}, pivot: (0, -1), align: Bottom),\n' for n, r, fps in anims)
bugs = ""
for j, (name, fr) in enumerate(roach):
    for k, f in enumerate(fr):
        out.alpha_composite(f, ((j * 9 + k) * 23, H + 1))
    rect = [f"({(j * 9 + k) * 23}, {H + 1}, 22, 21)" for k in range(9)]
    bugs += f'                    "idle_{name}": (frames: [{rect[0]}], pivot: (0, -1), align: Bottom),\n'
    bugs += f'                    "walk_{name}": (frames: [{", ".join(rect)}], fps: 16, pivot: (0, -1), align: Bottom),\n'
out.save(os.path.join(root, "assets/source/Derived - asmongold.png"))
ron = f"""// Asmongold et son cafard. Genere par research/tools/gen_asmongold.py, ne pas modifier.
(
    sheets: [
        (
            source: "Derived - asmongold.png",
            sprites: {{
                "asmongold": {{
{lines}                }},
                "asmongold_dark": {{
{bugs}                }},
            }},
        ),
    ],
)
"""
open(os.path.join(root, "data/sprites/asmongold.ron"), "w", encoding="utf-8", newline="\n").write(ron)
if len(sys.argv) > 2:  # apercu agrandi
    o = Image.new("RGBA", (10 * W, 4 * (H + 1)), (72, 144, 72, 255))
    for k, c in enumerate(cells):
        o.alpha_composite(c, ((k % 9) * W, (k // 9) * (H + 1)))
    o.resize((o.width * 8, o.height * 8), 0).save(sys.argv[2])
