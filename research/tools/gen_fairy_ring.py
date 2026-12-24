"""Version 1.5.1 : etincelles de la Ronde des fees (celles de la Canne de Byrna, en rose-violet ; les fees cachaient l'ecran).

    python research/tools/gen_fairy_ring.py <racine du depot>
Puis : cargo run --release -p forge -- sprites"""
from gen_blue_flame import repaint

FRAMES = [(808, 392), (832, 392), (856, 392), (880, 392)]  # fx_byrna (data/sprites/j2_content.ron)
PINK = {(168, 168, 248): (248, 120, 232), (120, 112, 232): (168, 48, 216)}

if __name__ == '__main__':
    repaint(FRAMES, PINK, 'fairy_ring', 'v151_fairy_ring', 'Version 1.5.1 : etincelles de la Ronde des fees. Genere par research/tools/gen_fairy_ring.py.',
            'fx_byrna_pink', 'fps: 12, pivot: (0, 0), align: Center')
