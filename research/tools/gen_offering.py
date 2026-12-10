"""Version 1.1.5 : scene de l'offrande a la Grande Fee (cadres dores du classement).
Decor : salle du bassin de la Cascade des Voeux ; la Grande Fee (2 images) ; Link de dos (il lance les rubis)
et de face (il brandit le cadre). Sur les planches d'ALttP les sprites se touchent : chaque decoupe ne garde
que le plus grand bloc de pixels d'un seul tenant.

    python research/tools/gen_offering.py <racine du depot>
Puis : cargo run --release -p forge -- sprites"""
import glob
import os
import sys

from PIL import Image

root = sys.argv[1] if len(sys.argv) > 1 else "."
SRC = os.path.join(root, "assets/source")
P = "SNES - The Legend of Zelda_ A Link to the Past - "


def sheet(name):
    return Image.open(os.path.join(SRC, P + name)).convert("RGBA")


def cut(im, box, bg, whole=False):
    c = im.crop(box)
    c.putdata([(0, 0, 0, 0) if p[:3] in bg else p for p in c.get_flattened_data()])
    if whole:
        return c
    w, h = c.size
    px = c.load()
    seen, best = set(), []
    for y in range(h):
        for x in range(w):
            if px[x, y][3] and (x, y) not in seen:
                comp, st = [], [(x, y)]
                seen.add((x, y))
                while st:
                    a, b = st.pop()
                    comp.append((a, b))
                    for da in (-1, 0, 1):
                        for db in (-1, 0, 1):
                            q = (a + da, b + db)
                            if 0 <= q[0] < w and 0 <= q[1] < h and q not in seen and px[q][3]:
                                seen.add(q)
                                st.append(q)
                if len(comp) > len(best):
                    best = comp
    keep = set(best)
    for y in range(h):
        for x in range(w):
            if (x, y) not in keep:
                px[x, y] = (0, 0, 0, 0)
    return c.crop(c.getbbox())


link = sheet("Playable Characters - Link.png")
LBG = {(0, 64, 64), (0, 128, 128)}
fz = sheet("Non-Playable Characters - Princess Zelda, Maidens & Fairies.png")
room = Image.open(glob.glob(os.path.join(SRC, "*Waterfall of Wishing*"))[0]).convert("RGBA").crop((30, 296, 226, 500))
parts = {
    ("offering_room", "0"): [room],
    ("offering_fairy", "0"): [cut(fz, (11, 412, 45, 463), {(255, 0, 255)}), cut(fz, (50, 412, 75, 463), {(255, 0, 255)})],
    ("offering_link", "back"): [cut(link, (1, 112, 17, 133), LBG)],
    ("offering_link", "front"): [cut(link, (394, 167, 410, 189), LBG)],
}
x, H = 0, max(im.height for ims in parts.values() for im in ims)
out = Image.new("RGBA", (sum(im.width + 1 for ims in parts.values() for im in ims), H), (0, 0, 0, 0))
rects = {}
for key, ims in parts.items():
    rects[key] = []
    for im in ims:
        out.alpha_composite(im, (x, 0))
        rects[key].append((x, 0, im.width, im.height))
        x += im.width + 1
out.save(os.path.join(SRC, "Derived - offering.png"))
# decor et fee centres ; Link pose sur ses pieds
spr = {}
for (name, anim), rs in rects.items():
    fr = ", ".join(f"({a}, {b}, {c}, {d})" for a, b, c, d in rs)
    if name == "offering_link":
        spec = f"(frames: [{fr}], pivot: (0, -1), align: Bottom)"
    elif name == "offering_fairy":
        spec = f"(frames: [{fr}], fps: 4, pivot: (0, 0), align: Center)"
    else:
        spec = f"(frames: [{fr}], pivot: (0, 0), align: Center)"
    spr.setdefault(name, []).append(f'"{anim}": {spec}')
body = "\n".join(f'                "{n}": {{ {", ".join(a)} }},' for n, a in spr.items())
open(os.path.join(root, "data/sprites/v115_offering.ron"), "w", newline="\n").write(
    "// Scene de l'offrande a la Grande Fee. Genere par research/tools/gen_offering.py, ne pas modifier.\n(\n    sheets: [\n        (\n"
    '            source: "Derived - offering.png",\n            sprites: {\n' + body + "\n            },\n        ),\n    ],\n)\n")
print("ok", out.size)
