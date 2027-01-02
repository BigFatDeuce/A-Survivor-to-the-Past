"""Lecture des donnees du jeu (RON) : (a: 1) -> dict, (1, 2) et [1, 2] -> list, {k: v} -> dict, Some(x) -> x, None -> None,
Nom -> 'Nom', Nom(x) -> ('Nom', x)."""
import json
import re
from pathlib import Path

TOKEN = re.compile(r'(?:\s+|//[^\n]*|/\*.*?\*/|#!\[.*?\])*(?:("(?:[^"\\]|\\.)*")|([-+]?\.?\d[\w.]*(?:(?<=[eE])[-+]\d+)?)|([A-Za-z_]\w*)|([()\[\]{}:,]))', re.S)
WORDS = {'true': True, 'false': False, 'None': None}


def loads(text):
    toks = [m.groups() for m in TOKEN.finditer(text)]
    at = 0

    def many(end):
        """Contenu d'une paire de crochets : une liste, ou un dict des qu'une cle suit d'un deux-points."""
        nonlocal at
        out, keys = [], {}
        while toks[at][3] != end:
            v = value()
            if toks[at][3] == ':':
                at += 1
                keys[v] = value()
            else:
                out.append(v)
            if toks[at][3] == ',':
                at += 1
        at += 1
        return keys if keys or end == '}' else out

    def value():
        nonlocal at
        text, number, word, sign = toks[at]
        at += 1
        if text:
            return json.loads(text)
        if number:
            return float(number) if re.search(r'[.eE]', number) else int(number)
        if sign:
            return many({'(': ')', '[': ']', '{': '}'}[sign])
        if at < len(toks) and toks[at][3] == '(':
            at += 1
            v = many(')')
            v = v[0] if isinstance(v, list) and len(v) == 1 else v
            return v if word == 'Some' else (word, v)
        return WORDS.get(word, word)

    return value()


def load(path):
    return loads(Path(path).read_text(encoding='utf8'))


if __name__ == '__main__':
    assert loads('(a: 1, b: [(Might, 0.1), (Area, -2.)], c: Some("x"), d: None, e: Slain("z"), /* n */ f: true)') == {'a': 1, 'b': [['Might', 0.1], ['Area', -2.0]], 'c': 'x', 'd': None, 'e': ('Slain', 'z'), 'f': True}
    data = Path(__file__).resolve().parents[2] / 'data'
    print(sum(bool(load(p)) for p in data.rglob('*.ron') if 'sprites' not in p.parts), 'fichiers lus')
