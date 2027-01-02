"""Dossier de soumission PortMaster-MV (github.com/PortsMaster-MV/PortMaster-MV-New) : ports/<PORT_DIR>/.

A partir du paquet PortMaster deja construit (make_release.py --platform portmaster), ecrit
dist/portmaster-pr/ports/asurvivortothepast/ : lanceur .sh, dossier du jeu (avec licenses/), port.json,
gameinfo.xml, README.md, screenshot.png (640x480, impose) et cover.png. A copier tel quel dans un fork.
"""
import json
import shutil
import sys
import zipfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).parent))
from make_release import PORT_DIR  # noqa: E402

PKG = ROOT / "dist" / "A-Survivor-to-the-Past-portmaster.zip"
OUT = ROOT / "dist" / "portmaster-pr" / "ports" / PORT_DIR
SH = "A Survivor to the Past.sh"
PORTER = "GigaChud"
SITE = "https://a-survivor-to-the-past.holy-c.men/"
SOURCE = "https://github.com/BigFatDeuce/A-Survivor-to-the-Past"
DESC = ("An unofficial, free fan game: a survivors-like in the world of The Legend of Zelda: A Link to the Past. "
        "Your weapons attack on their own while endless hordes of Hyrule's monsters close in; every level brings "
        "new powers, chests, evolutions and bosses, with 30+ characters to unlock.")

PORT_JSON = {
    "version": 4,
    "name": f"{PORT_DIR}.zip",
    "items": [SH, PORT_DIR],
    "items_opt": [],
    "attr": {
        "title": "A Survivor to the Past",
        "porter": [PORTER],
        "desc": DESC,
        "desc_md": None,
        "inst": "Ready to run, no additional files needed.",
        "inst_md": None,
        "genres": ["action", "rpg"],
        "image": None,
        "rtr": True,
        "exp": False,
        "runtime": ["weston_pkg_0.2"],
        "store": [],
        "availability": "full",
        "reqs": [],
        "arch": ["aarch64"],
        # binaire compile sur un runner GitHub Ubuntu 22.04 ARM (GLIBC_2.34 le plus recent utilise)
        "min_glibc": "2.34",
    },
}

GAMEINFO = f"""<?xml version="1.0" encoding="utf-8"?>
<gameList>
  <game>
    <path>./{SH}</path>
    <name>A Survivor to the Past</name>
    <desc>{DESC}</desc>
    <releasedate>20261128T000000</releasedate>
    <developer>{PORTER}</developer>
    <publisher>{PORTER}</publisher>
    <genre>Action</genre>
    <image>./{PORT_DIR}/cover.png</image>
  </game>
</gameList>
"""

README = f"""## Notes

A Survivor to the Past is an unofficial, free and non-commercial fan game (selling it is forbidden), made by its
porter. Native ARM64 build (Rust, wgpu on OpenGL ES through Westonpack). Source code: {SOURCE} -
website and browser version: {SITE}

Saves stay in the port folder. Automatic updates are off on handhelds: PortMaster updates the port.
The game is available in 7 languages (Options).

## Controls

| Button | Action |
|--|--|
| D-pad / left stick | Move, menus |
| B (bottom) / L2 | Dash, confirm in menus |
| Y (left) / R2 | Attack (manual mode) |
| X (top) | Switch automatic / manual attack |
| A (right) | Back in menus |
| Start | Pause |
| Select + Start | Quit |
"""


def main():
    if not PKG.is_file():
        sys.exit(f"paquet absent : {PKG} (lancer make_release.py --no-build --platform portmaster)")
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir(parents=True)
    with zipfile.ZipFile(PKG) as z:
        for info in z.infolist():
            name = info.filename
            # les livrets PDF et le lisez-moi texte ne servent pas dans PortMaster (README.md les remplace)
            if info.is_dir() or name.endswith(".pdf") or name == f"{PORT_DIR}/README.txt":
                continue
            dst = OUT / name
            if name in (f"{PORT_DIR}/LICENSE.txt", f"{PORT_DIR}/CREDITS.txt"):
                dst = OUT / PORT_DIR / "licenses" / Path(name).name
            dst.parent.mkdir(parents=True, exist_ok=True)
            body = z.read(info)
            if name.endswith(".sh"):
                # rien avant l'en-tete PortMaster (regle de leur verificateur pmcheck)
                body = b"\n".join(l for l in body.split(b"\n") if not l.startswith(b"# A Survivor"))
            dst.write_bytes(body)
    (OUT / "port.json").write_text(json.dumps(PORT_JSON, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    (OUT / "gameinfo.xml").write_text(GAMEINFO, encoding="utf-8")
    (OUT / "README.md").write_text(README, encoding="utf-8")
    # captures 640x480 (format impose) recadrees en 4:3 depuis les captures 1280x720 du README
    for src, dst in (("media/horde.png", OUT / "screenshot.png"), ("media/boss.png", OUT / PORT_DIR / "cover.png")):
        im = Image.open(ROOT / src).convert("RGB")
        w, h = im.size
        cw = h * 4 // 3
        x = (w - cw) // 2
        im.crop((x, 0, x + cw, h)).resize((640, 480), Image.LANCZOS).save(dst)
    for p in (OUT / SH, OUT / PORT_DIR / "astp"):
        assert p.is_file(), p
    assert Image.open(OUT / "screenshot.png").size == (640, 480)
    size = sum(f.stat().st_size for f in OUT.rglob("*") if f.is_file())
    print(f"dossier : {OUT}")
    print(f"taille : {size / 1e6:.1f} Mo")
    return 0


if __name__ == "__main__":
    sys.exit(main())
