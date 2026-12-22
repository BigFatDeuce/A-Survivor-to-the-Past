"""1.5.0 : decor de la « Pyramide de WTF ? » : arbre et buisson de la plaine d'Hyrule, feuillage aux couleurs de
l'arc-en-ciel qui defile doucement (12 images), et l'eclat du buisson coupe assorti. Le bois et les contours ne changent pas.

    python research/tools/gen_pride_props.py <racine du depot>

Ecrit « Derived - pride_props.png » et data/sprites/pride_props.ron. Puis : cargo run --release -p forge -- sprites"""
import colorsys
import os
import sys

from PIL import Image

root = sys.argv[1] if len(sys.argv) > 1 else "."
src = os.path.join(root, "assets/source")
props = Image.open(os.path.join(src, "props/stage_props.png")).convert("RGBA")
sfx = Image.open(os.path.join(src, "SNES - The Legend of Zelda_ A Link to the Past - Effects - Bush & Pot SFX.png")).convert("RGBA")
STEPS = 12


def pride(im, phase, span, bottom=999):
    """`bottom` : sous cette ligne, l'herbe entre les racines reste verte."""
    out = im.copy()
    px = out.load()
    for y in range(im.height):
        for x in range(im.width):
            r, g, b, a = px[x, y]
            h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
            roots = y >= bottom or (y >= bottom - 11 and not 8 < x < 55)
            if a and not roots and 0.18 < h < 0.5 and s > 0.15 and v > 0.12:
                hue = ((x * 0.6 + y) / span + phase) % 1.0
                # jamais fluo : la lumiere du dessin est gardee, un peu eclaircie
                c = colorsys.hsv_to_rgb(hue, min(0.78, s * 0.6 + 0.3), min(1.0, v * 1.25 + 0.08))
                px[x, y] = tuple(round(q * 255) for q in c) + (a,)
    return out


bg = sfx.getpixel((9, 18))
burst = []
for k in range(8):
    im = sfx.crop((8 + 30 * k, 17, 37 + 30 * k, 60))
    p = im.load()
    for y in range(im.height):
        for x in range(im.width):
            if p[x, y][:3] in ((0, 128, 128), (0, 64, 64), bg[:3]):
                p[x, y] = (0, 0, 0, 0)
    burst.append(pride(im, k / 24, 43))
rows = [
    ("prop_tree_pride", "0", [pride(props.crop((0, 0, 64, 80)), -k / STEPS, 70, 57) for k in range(STEPS)], "fps: 5, pivot: (0, -3), align: Bottom"),
    ("prop_bush_pride", "0", [pride(props.crop((100, 0, 116, 16)), -k / STEPS, 22) for k in range(STEPS)], "fps: 5, pivot: (0, -1), align: Bottom"),
    ("fx_bush_pride", "0", burst, "fps: 18, mode: Once, pivot: (0, 0), align: Center"),
]
W = max(sum(f.width + 2 for f in r[2]) for r in rows)
out = Image.new("RGBA", (W, sum(r[2][0].height + 2 for r in rows)), (0, 0, 0, 0))
y, ron = 0, ""
for name, anim, frames, how in rows:
    x, rects = 0, []
    for f in frames:
        out.alpha_composite(f, (x, y))
        rects.append(f"({x}, {y}, {f.width}, {f.height})")
        x += f.width + 2
    y += frames[0].height + 2
    ron += f'                "{name}": {{ "{anim}": (frames: [{", ".join(rects)}], {how}) }},\n'
out.save(os.path.join(src, "Derived - pride_props.png"))
open(os.path.join(root, "data/sprites/pride_props.ron"), "w", encoding="utf-8", newline="\n").write(f"""// Decor arc-en-ciel de la Pyramide de WTF ? Genere par research/tools/gen_pride_props.py, ne pas modifier.
(
    sheets: [
        (
            source: "Derived - pride_props.png",
            sprites: {{
{ron}            }},
        ),
    ],
)
""")
