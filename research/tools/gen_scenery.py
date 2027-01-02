"""1.5.3 : couches du paysage anime des contours de l'ecran -> assets/gen/scenery.png et scenery.ron.
Le decor du site est peint par un navigateur : ouvrir la page indiquee, elle enregistre les deux fichiers et l'outil s'arrete."""
import http.server
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SAVED = set()


class Page(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *a):
        super().__init__(*a, directory=str(ROOT))

    def do_POST(self):
        name, data = self.path.partition("?")[2], self.rfile.read(int(self.headers["Content-Length"]))
        if name not in ("scenery.ron", "scenery.png"):
            return self.send_error(404)
        (ROOT / "assets/gen" / name).write_bytes(data)
        SAVED.add(name)
        self.send_response(204)
        self.end_headers()

    def log_message(self, *a):
        pass


if __name__ == "__main__":
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 8792), Page)
    print("ouvrir http://127.0.0.1:8792/research/tools/gen_scenery.html", flush=True)
    while len(SAVED) < 2:
        s.handle_request()
    import time
    time.sleep(1)
    print("scenery.png", (ROOT / "assets/gen/scenery.png").stat().st_size // 1024, "Ko")
