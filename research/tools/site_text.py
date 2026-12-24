"""Textes propres au site (1.5.1), dans les 7 langues. Le reste vient du jeu (data/lang) et du README.

{n} : nombre de personnages. {t} : temps restant. {x} : nombre de lignes.
"""

TEXT = {
    "en": dict(
        skip="Skip to the page", n_stages_t="stages", n_bosses_t="bosses", trailer="Watch the trailer",
        weapons_p="Every weapon of the game, filmed in the middle of a horde. Pick one to see how it strikes and which areas it hits.",
        fusions_p="Bring a weapon and the matching item to their highest level: a chest turns them into a legendary weapon.",
        chars_p="{n} heroes from Zelda and elsewhere, each with a starting weapon, strengths and weaknesses. Pick one to see their card.",
        zones="Areas hit", ends="Next challenge in {t}", yours="Your device", music_on="Music: on", music_off="Music: off",
        all="Show all ({x})", close="Close", gear="Equipment", none_yet="Nobody yet: the first place is free!"),
    "fr": dict(
        skip="Aller au contenu", n_stages_t="stages", n_bosses_t="boss", trailer="Voir la bande-annonce",
        weapons_p="Toutes les armes du jeu, filmées au milieu d'une horde. Choisissez-en une pour voir comment elle frappe et les zones qu'elle touche.",
        fusions_p="Menez une arme et l'objet qui lui répond à leur dernier niveau : un coffre en fait une arme légendaire.",
        chars_p="{n} héros venus de Zelda et d'ailleurs, chacun avec son arme de départ, ses atouts et ses défauts. Choisissez-en un pour voir sa fiche.",
        zones="Zones touchées", ends="Prochain défi dans {t}", yours="Votre appareil", music_on="Musique : activée", music_off="Musique : coupée",
        all="Tout afficher ({x})", close="Fermer", gear="Équipement", none_yet="Personne pour l'instant : la première place est libre !"),
    "de": dict(
        skip="Zum Inhalt", n_stages_t="Stages", n_bosses_t="Bosse", trailer="Trailer ansehen",
        weapons_p="Alle Waffen des Spiels, mitten in einer Horde gefilmt. Wähle eine aus und sieh, wie sie zuschlägt und welche Bereiche sie trifft.",
        fusions_p="Bring eine Waffe und den passenden Gegenstand auf die höchste Stufe: Eine Truhe macht daraus eine legendäre Waffe.",
        chars_p="{n} Helden aus Zelda und anderswo, jeder mit eigener Startwaffe, Stärken und Schwächen. Wähle einen aus, um seine Karte zu sehen.",
        zones="Trefferbereich", ends="Nächste Aufgabe in {t}", yours="Dein Gerät", music_on="Musik: an", music_off="Musik: aus",
        all="Alle anzeigen ({x})", close="Schließen", gear="Ausrüstung", none_yet="Noch niemand: Der erste Platz ist frei!"),
    "es": dict(
        skip="Ir al contenido", n_stages_t="fases", n_bosses_t="jefes", trailer="Ver el tráiler",
        weapons_p="Todas las armas del juego, grabadas en medio de una horda. Elige una para ver cómo golpea y qué zonas alcanza.",
        fusions_p="Lleva un arma y el objeto que le corresponde a su nivel máximo: un cofre los convierte en un arma legendaria.",
        chars_p="{n} héroes de Zelda y de otros mundos, cada uno con su arma inicial, sus virtudes y sus defectos. Elige uno para ver su ficha.",
        zones="Zonas alcanzadas", ends="Próximo reto en {t}", yours="Tu dispositivo", music_on="Música: activada", music_off="Música: desactivada",
        all="Mostrar todo ({x})", close="Cerrar", gear="Equipo", none_yet="Nadie todavía: ¡el primer puesto está libre!"),
    "it": dict(
        skip="Vai al contenuto", n_stages_t="livelli", n_bosses_t="boss", trailer="Guarda il trailer",
        weapons_p="Tutte le armi del gioco, filmate in mezzo a un'orda. Scegline una per vedere come colpisce e quali zone raggiunge.",
        fusions_p="Porta un'arma e l'oggetto che le corrisponde al livello massimo: un forziere ne fa un'arma leggendaria.",
        chars_p="{n} eroi da Zelda e da altri mondi, ognuno con la sua arma iniziale, i suoi pregi e i suoi difetti. Scegline uno per vederne la scheda.",
        zones="Zone colpite", ends="Prossima sfida tra {t}", yours="Il tuo dispositivo", music_on="Musica: attiva", music_off="Musica: spenta",
        all="Mostra tutto ({x})", close="Chiudi", gear="Equipaggiamento", none_yet="Ancora nessuno: il primo posto è libero!"),
    "pt": dict(
        skip="Ir para o conteúdo", n_stages_t="fases", n_bosses_t="chefes", trailer="Ver o trailer",
        weapons_p="Todas as armas do jogo, filmadas no meio de uma horda. Escolha uma para ver como ela ataca e quais áreas atinge.",
        fusions_p="Leve uma arma e o item que combina com ela ao nível máximo: um baú os transforma em uma arma lendária.",
        chars_p="{n} heróis de Zelda e de outros mundos, cada um com sua arma inicial, seus pontos fortes e fracos. Escolha um para ver a ficha.",
        zones="Áreas atingidas", ends="Próximo desafio em {t}", yours="Seu aparelho", music_on="Música: ligada", music_off="Música: desligada",
        all="Mostrar tudo ({x})", close="Fechar", gear="Equipamento", none_yet="Ninguém ainda: o primeiro lugar está livre!"),
    "ja": dict(
        skip="本文へ", n_stages_t="ステージ", n_bosses_t="ボス", trailer="トレーラーを見る",
        weapons_p="ゲームのすべての武器を、敵の大群のまん中で撮影しました。ひとつ選ぶと、攻撃のようすと当たる範囲が見られます。",
        fusions_p="武器と、対になる道具を最高レベルまで上げると、宝箱がふたつを伝説の武器に変えます。",
        chars_p="ゼルダやほかの世界から来た {n} 人の英雄。それぞれ最初の武器、長所、短所がちがいます。選ぶとカードが見られます。",
        zones="当たる範囲", ends="次のチャレンジまで {t}", yours="お使いの機種", music_on="音楽：オン", music_off="音楽：オフ",
        all="すべて表示（{x}）", close="とじる", gear="そうび", none_yet="まだ誰もいません。1位が空いています！"),
}
