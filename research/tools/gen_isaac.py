"""Isaac (The Binding of Isaac) : planche de SuperFlomm (assets/source/Custom - Isaac (The Binding of Isaac, sheet by
SuperFlomm).png), six couleurs (rose, noir, bleu, vert, rouge, blanc) dans la meme disposition.

La tete et le corps sont separes sur la planche : tetes 28 x 25 (face, profil droit, dos...), 10 images de marche
haut / bas et 10 de profil. Chaque image du jeu pose la tete sur le corps (le menton recouvre le haut du corps),
puis reduite par zones a HEIGHT px (`shrink`, couleurs de la planche, tete ronde, yeux gardes) : Isaac est un petit
enfant (Konohamaru en fait 20, Link 24).
Usage : python -I research/tools/gen_isaac.py .  ->  Derived - isaac.png + data/sprites/isaac.ron
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image


ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
SRC = ROOT / "assets/source/Custom - Isaac (The Binding of Isaac, sheet by SuperFlomm).png"
OUT = ROOT / "assets/source/Derived - isaac.png"
RON = ROOT / "data/sprites/isaac.ron"
HEIGHT = 21
OVERLAP = 5  # lignes du haut du corps cachees par le menton
# sprite -> decalage (y, x) du bloc de couleur sur la planche
COLORS = {"isaac": (0, 0), "isaac_black": (0, 339), "isaac_blue": (0, 678),
          "isaac_green": (405, 0), "isaac_red": (405, 339), "isaac_white": (405, 678)}
HEAD_X = {"down": 10, "side": 90, "up": 170}   # tete de face, profil droit, dos (bloc rose)
WALK_Y = {"down": 80, "side": 122}              # bande des corps (marche haut / bas, profil)
BODY_X = {"down": [15, 47, 80, 111, 143, 175, 207, 238, 271, 303],
          "side": [16, 48, 79, 111, 143, 176, 208, 239, 271, 303]}


def opaque_box(c):
    ys, xs = np.nonzero(c[..., 3] > 0)
    return ys.min(), ys.max() + 1, xs.min(), xs.max() + 1


def frames(img, oy, ox, d):
    """Images d'une direction (la premiere = repos) : tete posee sur chaque corps."""
    hx = HEAD_X[d]
    head = img[oy + 22:oy + 54, ox + hx - 2:ox + hx + 30]
    y0, y1, x0, x1 = opaque_box(head)
    head = head[y0:y1, x0:x1]
    band = WALK_Y["side" if d == "side" else "down"]
    out = []
    for bx in BODY_X["side" if d == "side" else "down"]:
        cell = img[oy + band - 2:oy + band + 22, ox + bx - 3:ox + bx + 19]
        _, _, c0, c1 = opaque_box(cell)
        body = cell[2:]  # la bande entiere : les pieds gardent leur hauteur d'une image a l'autre
        hh, hw = head.shape[:2]
        canvas = np.zeros((hh - OVERLAP + body.shape[0], 34, 4), np.uint8)
        cx = (c0 + c1) // 2
        bxo = 17 - cx
        canvas[hh - OVERLAP:, max(0, bxo):max(0, bxo) + body.shape[1]] = body[:, max(0, -bxo):][:, :34 - max(0, bxo)]
        hxo = 17 - hw // 2
        m = head[..., 3] > 0
        canvas[:hh, hxo:hxo + hw][m] = head[m]
        out.append(canvas)
    return out


def shrink(f, H, phase=(0.0, 0.0)):
    """Reduction par zones : chaque pixel du resultat prend la couleur dominante de sa zone sur la planche, ramenee
    a la palette d'origine. Les traits fins gagnent leur zone : le noir (contour, yeux, bouche) des 50 %, le reflet
    blanc des yeux des 30 %. Le bord de la silhouette est ensuite redessine avec le contour.
    `phase` : decalage de la grille (fraction de pixel du resultat)."""
    h, w = f.shape[:2]
    W = round(w * H / h)
    pal = np.unique(f[f[..., 3] > 0][:, :3], axis=0).astype(int)
    ink = pal[np.argmin(pal.sum(-1))]
    f = np.pad(f, ((2, 2), (2, 2), (0, 0)))
    oy, ox = 2 - phase[0] * h / H, 2 - phase[1] * w / W
    out = np.zeros((H, W, 4), np.uint8)
    for y in range(H):
        y0 = int(round(oy + y * h / H))
        y1 = max(y0 + 1, int(round(oy + (y + 1) * h / H)))
        for x in range(W):
            x0 = int(round(ox + x * w / W))
            x1 = max(x0 + 1, int(round(ox + (x + 1) * w / W)))
            blk = f[y0:y1, x0:x1]
            a = blk[..., 3] > 0
            if a.mean() < 0.5:
                continue
            px = blk[a][:, :3].astype(int)
            dark = px.sum(-1) < ink.sum() + 30
            white = (px > 235).all(-1)
            if white.mean() >= 0.3 and dark.any():
                c = px[white].mean(0)
            elif dark.mean() >= 0.5:
                c = px[dark].mean(0)
            else:
                c = px[~dark].mean(0) if (~dark).any() else px.mean(0)
            out[y, x, :3] = pal[np.argmin(((pal - c) ** 2).sum(-1))]
            out[y, x, 3] = 255
    op = out[..., 3] > 0
    p = np.pad(op, 1)
    out[op & ~(p[:-2, 1:-1] & p[2:, 1:-1] & p[1:-1, :-2] & p[1:-1, 2:]), :3] = ink
    return out


# decalage de grille par direction : celui qui garde les deux yeux et la bouche separes de face (choisi en
# comparant les 16 decalages au quart de pixel sur la planche rose)
PHASE = {"down": (0.0, 0.5), "side": (0.0, 0.0), "up": (0.0, 0.0)}


def crop_box(frames):
    m = np.any([f[..., 3] > 0 for f in frames], axis=0)
    ys, xs = np.nonzero(m)
    return ys.min(), ys.max() + 1, xs.min(), xs.max() + 1


def build(img, oy, ox):
    anims = {}
    for d in ("down", "side", "up"):
        fr = frames(img, oy, ox, d)
        y0, y1, x0, x1 = crop_box(fr)
        fr = [shrink(f[y0:y1, x0:x1], HEIGHT, PHASE[d]) for f in fr]
        anims[f"idle_{d}"] = fr[:1]
        anims[f"walk_{d}"] = fr
    return anims


def main():
    img = np.array(Image.open(SRC).convert("RGBA"))
    strips, boxes, x = [], {}, 0
    for name, (oy, ox) in COLORS.items():
        boxes[name] = {}
        for an, fr in build(img, oy, ox).items():
            boxes[name][an] = []
            for f in fr:
                strips.append((x, f))
                boxes[name][an].append((x, 0, f.shape[1], f.shape[0]))
                x += f.shape[1] + 1
    sheet = np.zeros((max(f.shape[0] for _, f in strips), x, 4), np.uint8)
    for sx, f in strips:
        sheet[:f.shape[0], sx:sx + f.shape[1]] = f
    Image.fromarray(sheet).save(OUT)
    lines = ["// Isaac (The Binding of Isaac). Genere par research/tools/gen_isaac.py, ne pas modifier.",
             "(", "    sheets: [", "        (", '            source: "Derived - isaac.png",', "            sprites: {"]
    for name, an in boxes.items():
        lines.append(f'                "{name}": {{')
        for a, bs in an.items():
            fr = ", ".join(f"({p}, {q}, {r}, {s})" for p, q, r, s in bs)
            fps = ", fps: 14" if len(bs) > 1 else ""
            lines.append(f'                    "{a}": (frames: [{fr}]{fps}, pivot: (0, -1), align: Bottom),')
        lines.append("                },")
    lines += ["            },", "        ),", "    ],", ")", ""]
    RON.write_text("\n".join(lines), encoding="utf-8")
    print({a: (v[0][3], v[0][2]) for a, v in boxes["isaac"].items() if a.startswith("idle")})


if __name__ == "__main__":
    main()
