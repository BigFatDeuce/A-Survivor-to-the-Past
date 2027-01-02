"""Rebuild data/lang/zh.{glyphs,png} from the repository root.

Use Python 3.10+, Pillow 11.3.0 and fontTools 4.59.0.
python zh/font.py path/to/fusion-pixel-12px-monospaced-zh_hans.ttf

The generated files are checked in. The game does not need Python or the TTF.
"""
import argparse
import json
import re
from pathlib import Path

from fontTools.ttLib import TTFont
from PIL import Image, ImageDraw, ImageFilter, ImageFont

LANG = Path("data/lang")
CELL = 13


def read(code):
    raw = (LANG / f"{code}.ron").read_text(encoding="utf8")
    entries = re.findall(r'^\s*("[^"]+"): (".*"),\s*$', raw, re.M)
    texts = {json.loads(k): json.loads(v) for k, v in entries}
    assert texts and len(texts) == len(entries), code
    return texts


def tokens(text):
    return sorted(re.findall(r"\{[^}]+\}|\*|\n|▶", text))


def glyphs(strings):
    return "".join(sorted({c for text in strings for c in text if ord(c) >= 128 and c != "▶"}))


def build(source):
    en, zh = read("en"), read("zh")
    assert en.keys() == zh.keys(), en.keys() ^ zh.keys()
    for key, text in zh.items():
        assert bool(text) == bool(en[key]) and tokens(text) == tokens(en[key]), key
        if key.startswith("changelog."):
            assert [s[:2] for s in text.splitlines()] == [s[:2] for s in en[key].splitlines()], key

    tracks = json.loads((LANG / "zh.tracks.ron").read_text(encoding="utf8"))
    main = glyphs([*zh.values(), *tracks.values(), "海拉鲁幸存者"])
    ink = glyphs([zh["ui.poster_title"], zh["ui.captured"]])
    with TTFont(source) as ttf:
        cmap = ttf.getBestCmap()
        missing = [c for c in main if ord(c) not in cmap]
        assert not missing, missing

    font = ImageFont.truetype(source, 12)
    chars = main + ink
    with Image.open("assets/gen/atlas.png") as atlas:
        width, height = atlas.size
    cols = width // CELL
    out = Image.new("RGBA", (width, (len(chars) + cols - 1) // cols * CELL))
    assert max(width, height, out.height) <= 4096  # The engine places glyphs inside unused cells.
    for i, c in enumerate(chars):
        cell = Image.new("L", (CELL, CELL))
        ImageDraw.Draw(cell).text((1, 0), c, font=font, fill=255)
        assert cell.getbbox(), c
        pos = (i % cols * CELL, i // cols * CELL)
        if i < len(main):
            out.paste((0, 0, 112, 255), pos, cell.filter(ImageFilter.MaxFilter(3)))
        out.paste((248, 248, 248, 255), pos, cell)
    out.save(LANG / "zh.png")
    (LANG / "zh.glyphs").write_text(f"{main}\n{ink}\n", encoding="utf8", newline="\n")
    print(f"{len(zh)} keys, {len(tracks)} tracks, {len(main)} main and {len(ink)} ink glyphs")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("font")
    build(parser.parse_args().font)
