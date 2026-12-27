"""Version 1.5.3 : petite fee du Grand Envol (un coeur) : la fee du jeu, cheveux bleus et robe doree, pour la distinguer de
celle qui rend toute la vie (cheveux rouges, robe violette).

    python research/tools/gen_small_fairy.py <racine du depot>
Puis : cargo run --release -p forge -- sprites"""
import gen_blue_flame

FRAMES = [(152, 272), (176, 272)]  # fairy (data/sprites/j1_base.ron)
COLORS = {(216, 96, 96): (72, 152, 248), (176, 144, 248): (248, 216, 88), (80, 112, 200): (216, 136, 32)}

if __name__ == '__main__':
    gen_blue_flame.CLEAR = {(128, 0, 128)}  # fond de cette planche
    gen_blue_flame.SHEET = 'SNES - The Legend of Zelda_ A Link to the Past - Miscellaneous - Items (Overworld).png'
    gen_blue_flame.repaint(FRAMES, COLORS, 'small_fairy', 'v153_small_fairy', 'Version 1.5.3 : petite fee du Grand Envol. Genere par research/tools/gen_small_fairy.py.',
                           'fairy_small', 'fps: 10, pivot: (0, 0), align: Center')
