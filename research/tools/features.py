"""Points forts, telechargements et textes courts, en 7 langues : partages par le README (make_readme.py) et le site
(make_site.py). Les noms d'armes, de menus et de lieux sont ceux du jeu (data/lang)."""
import re
from pathlib import Path

# (id, image de media/, {langue: (titre, texte)}) ; {chars}, {weapons}... : nombres comptes dans data/ (`counts`)
FEATS = [
    ("hordes", "horde", dict(
        en=("Hordes in 16 bits", "Your weapons attack on their own and the waves never stop. Dodge, pick up rupees, choose one upgrade out of three at every level and hold out ten minutes against hundreds of Hyrule's monsters."),
        fr=("Des hordes en 16 bits", "Vos armes attaquent seules et les vagues ne s'arrêtent jamais. Esquivez, ramassez des rubis, choisissez une amélioration parmi trois à chaque niveau et tenez dix minutes face à des centaines de monstres d'Hyrule."),
        de=("Horden in 16 Bit", "Deine Waffen greifen von selbst an, und die Wellen hören nie auf. Weich aus, sammle Rubine, wähle bei jedem Stufenaufstieg eine von drei Verbesserungen und halte zehn Minuten gegen Hunderte Monster aus Hyrule stand."),
        es=("Hordas en 16 bits", "Tus armas atacan solas y las oleadas nunca se detienen. Esquiva, recoge rupias, elige una mejora entre tres en cada nivel y aguanta diez minutos frente a cientos de monstruos de Hyrule."),
        it=("Orde a 16 bit", "Le tue armi attaccano da sole e le ondate non finiscono mai. Schiva, raccogli rupie, scegli un potenziamento su tre a ogni livello e resisti dieci minuti contro centinaia di mostri di Hyrule."),
        pt=("Hordas em 16 bits", "Suas armas atacam sozinhas e as ondas nunca param. Desvie, colete rupias, escolha uma melhoria entre três a cada nível e aguente dez minutos contra centenas de monstros de Hyrule."),
        ja=("16ビットの大群", "武器は自動で攻撃し、敵の波は止まりません。よけて、ルピーを集め、レベルアップのたびに3つの強化から1つを選び、ハイラルの何百もの魔物を相手に10分間生きのびましょう。"))),
    ("fusions", "evolution", dict(
        en=("{weapons} weapons, {fusions} fusions", "Six weapon slots, six item slots. Take a weapon and its matching item to their last level, and a chest turns them into a legendary form, from the Silver Arrows to the Master Sword."),
        fr=("{weapons} armes, {fusions} fusions", "Six emplacements d'armes, six d'objets. Menez une arme et l'objet qui lui répond à leur dernier niveau : un coffre en fait une forme légendaire, des Flèches d'argent à l'Épée de légende."),
        de=("{weapons} Waffen, {fusions} Fusionen", "Sechs Plätze für Waffen, sechs für Gegenstände. Bring eine Waffe und den passenden Gegenstand auf die letzte Stufe, und eine Truhe macht daraus eine legendäre Form, von den Silberpfeilen bis zum Master-Schwert."),
        es=("{weapons} armas, {fusions} fusiones", "Seis huecos para armas y seis para objetos. Lleva un arma y el objeto que le corresponde a su último nivel, y un cofre los convierte en una forma legendaria, de las Flechas de plata a la Espada Maestra."),
        it=("{weapons} armi, {fusions} fusioni", "Sei posti per le armi, sei per gli oggetti. Porta un'arma e l'oggetto giusto all'ultimo livello, e un forziere li trasforma in una forma leggendaria, dalle Frecce d'argento alla Spada Suprema."),
        pt=("{weapons} armas, {fusions} fusões", "Seis espaços para armas, seis para itens. Leve uma arma e o item que combina com ela ao último nível, e um baú os transforma em uma forma lendária, das Flechas de prata à Espada Mestra."),
        ja=("{weapons}の武器、{fusions}の合体", "武器の枠は6つ、アイテムの枠も6つ。武器と相性のよいアイテムを最大レベルにすると、宝箱が伝説の姿に変えてくれます。ぎんのやから、マスターソードまで。"))),
    ("stages", "boss", dict(
        en=("{stages} stages, {bosses} bosses", "From Hyrule Field to the Pyramid of Power, each stage has its weather, its music, its mid-boss and its boss, with their attacks from the original game, up to Agahnim and Ganon. Two of them hide behind red curtains. At 7:00, a mini-boss comes to test you: beat it before it leaves."),
        fr=("{stages} stages, {bosses} boss", "De la Plaine d'Hyrule à la Pyramide de la Puissance, chaque stage a sa météo, sa musique, son sous-boss et son boss, avec leurs attaques du jeu d'origine, jusqu'à Agahnim et Ganon. Deux d'entre eux se cachent derrière des rideaux rouges. À 7:00, un mini-boss vient vous défier : battez-le avant qu'il ne reparte."),
        de=("{stages} Stages, {bosses} Bosse", "Von der Hyrule-Ebene bis zur Pyramide der Macht hat jede Stage ihr Wetter, ihre Musik, ihren Zwischenboss und ihren Boss, mit den Angriffen aus dem Original, bis zu Agahnim und Ganon. Zwei davon verstecken sich hinter roten Vorhängen. Um 7:00 fordert dich ein Mini-Boss heraus: Besiege ihn, bevor er verschwindet."),
        es=("{stages} fases, {bosses} jefes", "De la Llanura de Hyrule a la Pirámide del Poder, cada fase tiene su clima, su música, su subjefe y su jefe, con sus ataques del juego original, hasta Agahnim y Ganon. Dos de ellas se esconden tras telones rojos. A las 7:00, un minijefe viene a retarte: véncelo antes de que se vaya."),
        it=("{stages} stage, {bosses} boss", "Dalla Piana di Hyrule alla Piramide del Potere, ogni stage ha il suo meteo, la sua musica, il suo boss di metà percorso e il suo boss, con gli attacchi del gioco originale, fino ad Agahnim e Ganon. Due si nascondono dietro sipari rossi. Alle 7:00 un mini-boss viene a sfidarti: battilo prima che se ne vada."),
        pt=("{stages} fases, {bosses} chefes", "Da Planície de Hyrule à Pirâmide do Poder, cada fase tem seu clima, sua música, seu subchefe e seu chefe, com os ataques do jogo original, até Agahnim e Ganon. Duas delas se escondem atrás de cortinas vermelhas. Às 7:00, um minichefe vem desafiar você: vença-o antes que ele vá embora."),
        ja=("{stages}のステージ、{bosses}体のボス", "ハイラル平原から力のピラミッドまで、ステージごとに天候、音楽、中ボス、ボスが変わります。ボスの攻撃は原作のまま、アグニム、そしてガノンへ。赤いカーテンの向こうには、隠しステージが2つ。7:00にはミニボスが挑んできます。去る前に倒しましょう。"))),
    ("dlc", "dlc", dict(
        en=('The "DLC": seven Minish Cap stages', 'It started as a joke, and it is free like the rest. Win the first three stages, choose The Minish Cap in the Play menu, and leave for the world of The Minish Cap: its monsters, its bosses, its music, its own leaderboards, and Vaati waiting at the end.'),
        fr=('Le « DLC » : sept stages Minish Cap', "C'était une blague, et c'est gratuit comme le reste. Gagnez les trois premiers stages, choisissez The Minish Cap dans le menu Jouer, et partez dans l'univers de The Minish Cap : ses monstres, ses boss, ses musiques, ses propres classements, et Vaati qui vous attend au bout."),
        de=('Der „DLC“: sieben Minish-Cap-Stages', 'Es war ein Scherz, und er ist kostenlos wie der Rest. Gewinne die ersten drei Stages, wähle The Minish Cap im Menü Spielen und reise in die Welt von The Minish Cap: ihre Monster, ihre Bosse, ihre Musik, eigene Ranglisten, und am Ende wartet Vaati.'),
        es=('El «DLC»: siete fases de Minish Cap', 'Era una broma, y es gratis como lo demás. Gana las tres primeras fases, elige The Minish Cap en el menú Jugar y viaja al mundo de The Minish Cap: sus monstruos, sus jefes, su música, sus propias clasificaciones y Vaati, que te espera al final.'),
        it=('Il «DLC»: sette stage di Minish Cap', 'Era uno scherzo, ed è gratis come il resto. Vinci i primi tre stage, scegli The Minish Cap nel menu Gioca e parti per il mondo di The Minish Cap: i suoi mostri, i suoi boss, le sue musiche, le sue classifiche, e Vaati che ti aspetta alla fine.'),
        pt=('O "DLC": sete fases de Minish Cap', 'Era uma piada, e é grátis como o resto. Vença as três primeiras fases, escolha The Minish Cap no menu Jogar e viaje ao mundo de The Minish Cap: seus monstros, seus chefes, suas músicas, seus próprios rankings, e Vaati à sua espera no final.'),
        ja=('「DLC」：『ふしぎのぼうし』の7ステージ', '冗談から始まった、もちろん無料の追加ステージ。最初の3つのステージをクリアして、「あそぶ」メニューで『ふしぎのぼうし』を選んで、その世界へ。モンスターもボスも音楽も、専用のランキングも。最後に待つのはグフー。'))),
    ("quest", "quest", dict(
        en=('Master Quest: how far will you go?', 'Beat Ganon and Vaati, and the Great Deku Tree opens the Master Quest. One hero, one life, and stages drawn from both games, each harder than the last. Your weapons stay with you, the Tree lends his relics and offers a fusion after each win, and a leaderboard counts the stages won. It all starts inside the Deku Tree, with Gohma at the end.'),
        fr=("Master Quest : jusqu'où irez-vous ?", "Battez Ganon et Vaati, et le vénérable arbre Mojo ouvre la Master Quest. Un héros, une vie, et des stages tirés des deux jeux, chacun plus dur que le précédent. Vos armes restent avec vous, l'arbre prête ses reliques et offre une fusion après chaque victoire, et un classement compte les stages gagnés. Tout commence à l'intérieur de l'arbre Mojo, avec Gohma au bout."),
        de=('Master Quest: Wie weit kommst du?', 'Besiege Ganon und Vaati, und der Dekubaum öffnet die Master Quest. Ein Held, ein Leben und Stages aus beiden Spielen, jede schwerer als die vorige. Deine Waffen bleiben bei dir, der Baum leiht seine Relikte und bietet nach jedem Sieg eine Fusion an, und eine Rangliste zählt die gewonnenen Stages. Alles beginnt im Inneren des Dekubaums, mit Gohma am Ende.'),
        es=('Master Quest: ¿hasta dónde llegarás?', 'Vence a Ganon y a Vaati, y el Gran Árbol Deku abre la Master Quest. Un héroe, una vida y fases de los dos juegos, cada una más dura que la anterior. Conservas tus armas, el árbol presta sus reliquias y ofrece una fusión tras cada victoria, y una clasificación cuenta las fases ganadas. Todo empieza dentro del Árbol Deku, con Gohma al final.'),
        it=('Master Quest: fin dove arriverai?', "Batti Ganon e Vaati, e il Grande Albero Deku apre la Master Quest. Un eroe, una vita e stage presi dai due giochi, ognuno più duro del precedente. Le tue armi restano con te, l'albero presta le sue reliquie e offre una fusione dopo ogni vittoria, e una classifica conta gli stage vinti. Tutto comincia dentro l'Albero Deku, con Gohma alla fine."),
        pt=('Master Quest: até onde você vai?', 'Vença Ganon e Vaati, e a Grande Árvore Deku abre a Master Quest. Um herói, uma vida e fases dos dois jogos, cada uma mais difícil que a anterior. Suas armas ficam com você, a árvore empresta suas relíquias e oferece uma fusão após cada vitória, e uma classificação conta as fases vencidas. Tudo começa dentro da Árvore Deku, com Gohma no fim.'),
        ja=('Master Quest：どこまで行ける？', 'ガノンとグフーを倒すと、デクの樹サマがMaster Questを開いてくれます。勇者はひとり、命はひとつ。2つのゲームのステージが次々と続き、進むほど手ごわくなります。武器はそのまま、デクの樹がレリックを貸し、勝つたびに合体をひとつ授けてくれます。勝ったステージの数を競うランキングも。始まりはデクの樹の中、奥で待つのはゴーマ。'))),
    ("chars", "chars", dict(
        en=("{chars} characters", "Link and Zelda, but also Mario, Samus, Vivi, Luffy or the heroes of Dragon Quest III, and more than 300 sprites from the Randomizer community. Each has its own weapon, strengths and flaws, and the Customize menu gives them other stats, another starting weapon or an aura."),
        fr=("{chars} personnages", "Link et Zelda, mais aussi Mario, Samus, Vivi, Luffy ou les héros de Dragon Quest III, et plus de 300 sprites de la communauté du Randomizer. Chacun a son arme, ses atouts et ses défauts, et le menu Personnalisation leur donne d'autres statistiques, une autre arme de départ ou une aura."),
        de=("{chars} Figuren", "Link und Zelda, aber auch Mario, Samus, Vivi, Luffy oder die Helden aus Dragon Quest III und über 300 Sprites der Randomizer-Community. Jede hat ihre Waffe, ihre Stärken und Schwächen, und das Menü Anpassen gibt ihnen andere Werte, eine andere Startwaffe oder eine Aura."),
        es=("{chars} personajes", "Link y Zelda, pero también Mario, Samus, Vivi, Luffy o los héroes de Dragon Quest III, y más de 300 sprites de la comunidad del Randomizer. Cada uno tiene su arma, sus virtudes y sus defectos, y el menú Personalizar les da otras estadísticas, otra arma inicial o un aura."),
        it=("{chars} personaggi", "Link e Zelda, ma anche Mario, Samus, Vivi, Luffy o gli eroi di Dragon Quest III, e più di 300 sprite della comunità del Randomizer. Ognuno ha la sua arma, i suoi pregi e i suoi difetti, e il menu Personalizza gli dà altre statistiche, un'altra arma iniziale o un'aura."),
        pt=("{chars} personagens", "Link e Zelda, mas também Mario, Samus, Vivi, Luffy ou os heróis de Dragon Quest III, e mais de 300 sprites da comunidade do Randomizer. Cada um tem sua arma, suas forças e seus defeitos, e o menu Personalizar dá a eles outros atributos, outra arma inicial ou uma aura."),
        ja=("{chars}人のキャラクター", "リンクやゼルダはもちろん、マリオ、サムス、ビビ、ルフィ、ドラゴンクエストIIIの勇者たち、そしてRandomizerコミュニティの300以上のスプライト。それぞれに武器と長所と短所があり、カスタマイズメニューで別のステータス、最初の武器、オーラを付けられます。"))),
    ("progress", "gallery", dict(
        en=("Always something to win", "Kakariko shop, Great Fairy blessings, the Fortune Teller's chests, a relic on every stage, 4 difficulties, Ganon's Seals, colored auras, {trophies} trophies, and a Gallery where your hero walks among everything you have won."),
        fr=("Toujours quelque chose à gagner", "Boutique de Cocorico, bénédictions de la Grande Fée, coffres de la Diseuse, une relique par stage, 4 difficultés, les Sceaux de Ganon, des auras de couleur, {trophies} trophées, et une Galerie où votre héros se promène parmi tout ce que vous avez gagné."),
        de=("Immer etwas zu gewinnen", "Laden von Kakariko, Segen der Großen Fee, Truhen der Wahrsagerin, ein Relikt pro Stage, 4 Schwierigkeitsgrade, Ganons Siegel, farbige Auren, {trophies} Trophäen und eine Galerie, in der dein Held zwischen allem umhergeht, was du gewonnen hast."),
        es=("Siempre hay algo que ganar", "Tienda de Kakariko, bendiciones de la Gran Hada, cofres de la Adivina, una reliquia por fase, 4 dificultades, los Sellos de Ganon, auras de colores, {trophies} trofeos y una Galería donde tu héroe pasea entre todo lo que has ganado."),
        it=("Sempre qualcosa da vincere", "Negozio di Calbarico, benedizioni della Grande Fata, scrigni dell'Indovina, una reliquia per stage, 4 difficoltà, i Sigilli di Ganon, aure colorate, {trophies} trofei e una Galleria dove il tuo eroe passeggia tra tutto ciò che hai vinto."),
        pt=("Sempre algo para ganhar", "Loja de Kakariko, bênçãos da Grande Fada, baús da Vidente, uma relíquia por fase, 4 dificuldades, os Selos de Ganon, auras coloridas, {trophies} troféus e uma Galeria onde seu herói passeia entre tudo o que você ganhou."),
        ja=("いつも何かが手に入る", "カカリコのショップ、大妖精の祝福、うらないしの宝箱、ステージごとのレリック、4段階の難易度、ガノンの封印、色とりどりのオーラ、{trophies}個のトロフィー。手に入れたものの間を自分のキャラクターが歩くギャラリーも。"))),
    ("combo", "combo", dict(
        en=("Keep the combo going", "Chain enemies to fill the gauge. From halfway on they are worth 1.25 times their points, and 1.5 times once it is full and in flames. A single hit taken empties it."),
        fr=("Ne cassez pas le combo", "Enchaînez les ennemis pour remplir la jauge. À partir de la moitié, ils rapportent 1,25 fois leurs points, puis 1,5 fois quand elle est pleine et en flammes. Un seul coup reçu la vide."),
        de=("Halte die Combo", "Besiege Gegner in Serie, um die Leiste zu füllen. Ab der Hälfte bringen sie 1,25-mal so viele Punkte, voll und in Flammen 1,5-mal. Ein einziger Treffer leert sie."),
        es=("No rompas el combo", "Encadena enemigos para llenar la barra. A partir de la mitad valen 1,25 veces sus puntos, y 1,5 veces cuando está llena y en llamas. Un solo golpe recibido la vacía."),
        it=("Non spezzare la combo", "Sconfiggi nemici in serie per riempire la barra. Da metà in poi valgono 1,25 volte i loro punti, e 1,5 volte quando è piena e in fiamme. Basta un colpo subito per svuotarla."),
        pt=("Não quebre o combo", "Derrote inimigos em sequência para encher a barra. A partir da metade, eles valem 1,25 vez os pontos, e 1,5 vez com ela cheia e em chamas. Um único golpe recebido a esvazia."),
        ja=("コンボをつなげ", "敵を続けて倒すとゲージがたまります。半分でスコアが1.25倍、満タンで燃え上がると1.5倍。一度でもダメージを受けると空になります。"))),
    ("daily", "daily", dict(
        en=("A challenge every day", "Same character, same stage, same Seals, same luck and every upgrade for everyone, on Hard or Hero. Red rupees for everyone ranked, up to a million and a medal for the top three. You pick your hero's outfit first, and the Minish Cap stages are in the draw too."),
        fr=("Un défi chaque jour", "Même personnage, même stage, mêmes Sceaux, même hasard et toutes les améliorations pour tous, en Difficile ou en Héros. Des rubis rouges pour tous les classés, jusqu'à un million et une médaille pour les trois premiers. Vous choisissez d'abord la tenue du héros, et les stages de The Minish Cap peuvent aussi être tirés au sort."),
        de=("Jeden Tag eine Aufgabe", "Gleiche Figur, gleiche Stage, gleiche Siegel, gleiches Glück und alle Verbesserungen für alle, auf Schwer oder Held. Rote Rubine für alle in der Rangliste, bis zu eine Million und eine Medaille für die ersten drei. Vorher wählst du das Outfit deines Helden, und auch die Stages von The Minish Cap werden ausgelost."),
        es=("Un reto cada día", "Mismo personaje, misma fase, mismos Sellos, misma suerte y todas las mejoras para todos, en Difícil o Héroe. Rupias rojas para todos los clasificados, hasta un millón y una medalla para los tres primeros. Antes eliges el atuendo del héroe, y las fases de The Minish Cap también entran en el sorteo."),
        it=("Una sfida al giorno", "Stesso personaggio, stesso stage, stessi Sigilli, stessa fortuna e tutti i potenziamenti per tutti, a Difficile o Eroe. Rupie rosse per tutti i classificati, fino a un milione e una medaglia per i primi tre. Prima scegli il costume dell'eroe, e anche i livelli di The Minish Cap possono essere estratti."),
        pt=("Um desafio por dia", "Mesmo personagem, mesma fase, mesmos Selos, mesma sorte e todas as melhorias para todos, no Difícil ou no Herói. Rupias vermelhas para todos os classificados, até um milhão e uma medalha para os três primeiros. Antes você escolhe o traje do herói, e as fases de The Minish Cap também entram no sorteio."),
        ja=("毎日のチャレンジ", "キャラクターもステージも封印も運も、全員が同じ条件で、強化も全員にすべて付きます。難易度は「むずかしい」か「ゆうしゃ」。ランキングに入れば全員が赤ルピー（最高100万）をもらえ、上位3人にはメダルが贈られます。始める前に勇者の服を選べて、The Minish Capのステージも登場します。"))),
    ("ranking", "replay", dict(
        en=("Verified leaderboards", "A world top 100 per stage, solo and co-op. Every run is played again from its recording to confirm it, and you can watch them all, at the speed you like, jumping to any moment, after an introduction of the hero with outfit, weapon, relics and stats. Beating a world record pays 5 million red rupees, the first one of a leaderboard 1 million."),
        fr=("Des classements vérifiés", "Un top 100 mondial par stage, en solo et en coop. Chaque partie est rejouée depuis son enregistrement pour être confirmée, et toutes se regardent, à la vitesse de votre choix, en sautant au moment voulu, après une présentation du héros avec sa tenue, son arme, ses reliques et ses stats. Battre un record du monde rapporte 5 millions de rubis rouges, et 1 million pour le premier d'un classement."),
        de=("Geprüfte Ranglisten", "Eine Welt-Top-100 pro Stage, solo und im Koop. Jeder Lauf wird aus seiner Aufzeichnung nachgespielt und so bestätigt, und du kannst alle ansehen, im Tempo deiner Wahl, mit Sprung zu jedem Moment nach einer Vorstellung des Helden mit Outfit, Waffe, Relikten und Werten. Ein gebrochener Weltrekord bringt 5 Millionen rote Rubine, der erste einer Rangliste 1 Million."),
        es=("Clasificaciones verificadas", "Un top 100 mundial por fase, en solitario y en cooperativo. Cada partida se vuelve a jugar desde su grabación para confirmarla, y puedes verlas todas, a la velocidad que quieras, saltando al momento que elijas, tras una presentación del héroe con su atuendo, su arma, sus reliquias y sus estadísticas. Batir un récord mundial da 5 millones de rupias rojas, y 1 millón por el primero de una clasificación."),
        it=("Classifiche verificate", "Una top 100 mondiale per stage, in singolo e in cooperativa. Ogni partita viene rigiocata dalla sua registrazione per confermarla, e puoi guardarle tutte, alla velocità che vuoi, saltando al momento che preferisci, dopo una presentazione dell'eroe con costume, arma, reliquie e statistiche. Battere un record mondiale dà 5 milioni di rupie rosse, e 1 milione per il primo di una classifica."),
        pt=("Rankings verificados", "Um top 100 mundial por fase, solo e em cooperativo. Cada partida é rejogada a partir da gravação para ser confirmada, e você pode assistir a todas, na velocidade que quiser, pulando para qualquer momento, depois de uma apresentação do herói com traje, arma, relíquias e atributos. Bater um recorde mundial dá 5 milhões de rupias vermelhas, e 1 milhão pelo primeiro de um ranking."),
        ja=("チェックされるランキング", "ステージごとの世界トップ100、ソロと協力プレイ。どのプレイも記録から再現して確認され、好きな速さで、好きな場面から見られます。最初に主人公の服、武器、レリック、ステータスが紹介されます。世界記録を破ると赤ルピー500万、ランキング最初の記録には100万。"))),
    ("coop", "coop", dict(
        en=("Online co-op, 2 to 4 players", "A 4-letter code opens the room, on a computer, a phone or in the browser. Everyone plays their own character, chooses upgrades without stopping the others, and can revive fallen friends."),
        fr=("Coop en ligne, de 2 à 4 joueurs", "Un code de 4 lettres ouvre la salle, sur ordinateur, sur téléphone ou dans le navigateur. Chacun joue son personnage, choisit ses améliorations sans arrêter les autres et peut relever un allié à terre."),
        de=("Online-Koop für 2 bis 4 Spieler", "Ein Code aus 4 Buchstaben öffnet den Raum, am Computer, auf dem Handy oder im Browser. Jeder spielt seine eigene Figur, wählt Verbesserungen, ohne die anderen anzuhalten, und kann gefallene Mitspieler wiederbeleben."),
        es=("Cooperativo en línea, de 2 a 4 jugadores", "Un código de 4 letras abre la sala, en ordenador, en móvil o en el navegador. Cada uno juega con su personaje, elige mejoras sin detener a los demás y puede levantar a un aliado caído."),
        it=("Cooperativa online, da 2 a 4 giocatori", "Un codice di 4 lettere apre la stanza, su computer, telefono o browser. Ognuno gioca il suo personaggio, sceglie i potenziamenti senza fermare gli altri e può rialzare un alleato a terra."),
        pt=("Cooperativo online, de 2 a 4 jogadores", "Um código de 4 letras abre a sala, no computador, no celular ou no navegador. Cada um joga com seu personagem, escolhe melhorias sem parar os outros e pode levantar um aliado caído."),
        ja=("2〜4人のオンライン協力プレイ", "4文字のコードで部屋を作成。パソコンでもスマートフォンでもブラウザでも。それぞれが自分のキャラクターで遊び、ほかの人を止めずに強化を選び、倒れた仲間を助け起こせます。"))),
    ("save", "words", dict(
        en=("Your progress in five words", "The game saves online by itself. Five words, given by a fairy, bring everything back on any device: computer, phone or browser."),
        fr=("Votre progression en cinq mots", "Le jeu sauvegarde en ligne tout seul. Cinq mots, donnés par une fée, rendent tout sur n'importe quel appareil : ordinateur, téléphone ou navigateur."),
        de=("Dein Fortschritt in fünf Wörtern", "Das Spiel speichert von selbst online. Fünf Wörter, die dir eine Fee gibt, bringen alles auf jedem Gerät zurück: Computer, Handy oder Browser."),
        es=("Tu progreso en cinco palabras", "El juego guarda en línea por sí solo. Cinco palabras, que te da un hada, lo devuelven todo en cualquier dispositivo: ordenador, móvil o navegador."),
        it=("I tuoi progressi in cinque parole", "Il gioco salva online da solo. Cinque parole, date da una fata, ridanno tutto su qualsiasi dispositivo: computer, telefono o browser."),
        pt=("Seu progresso em cinco palavras", "O jogo salva online sozinho. Cinco palavras, dadas por uma fada, devolvem tudo em qualquer aparelho: computador, celular ou navegador."),
        ja=("5つの言葉で、どこでも続きから", "ゲームは自動でオンラインに保存されます。妖精がくれる5つの言葉があれば、パソコン、スマートフォン、ブラウザ、どの端末でもすべてが戻ります。"))),
    ("retro", "filters", dict(
        en=("True to the Super Nintendo", "Graphics, music and sounds of A Link to the Past, ten screen filters (SNES, CRT TV, Trinitron, arcade, GBA SP, Game Boy...), and a jukebox. Keyboard, mouse, controller or touch screen, in 8 languages (including Simplified Chinese)."),
        fr=("Fidèle à la Super Nintendo", "Graphismes, musiques et sons de A Link to the Past, dix filtres d'écran (SNES, TV cathodique, Trinitron, borne d'arcade, GBA SP, Game Boy...) et un juke-box. Au clavier, à la souris, à la manette ou au doigt, en 7 langues."),
        de=("Ganz im Stil des Super Nintendo", "Grafik, Musik und Sounds aus A Link to the Past, zehn Bildfilter (SNES, Röhrenfernseher, Trinitron, Arcade, GBA SP, Game Boy...) sowie eine Jukebox. Mit Tastatur, Maus, Controller oder Touchscreen, in 7 Sprachen."),
        es=("Fiel a la Super Nintendo", "Gráficos, música y sonidos de A Link to the Past, diez filtros de pantalla (SNES, TV de tubo, Trinitron, recreativa, GBA SP, Game Boy...) y una gramola. Con teclado, ratón, mando o pantalla táctil, en 7 idiomas."),
        it=("Fedele al Super Nintendo", "Grafica, musica e suoni di A Link to the Past, dieci filtri video (SNES, TV a tubo, Trinitron, arcade, GBA SP, Game Boy...) e un jukebox. Con tastiera, mouse, controller o touch, in 7 lingue."),
        pt=("Fiel ao Super Nintendo", "Gráficos, músicas e sons de A Link to the Past, dez filtros de tela (SNES, TV de tubo, Trinitron, fliperama, GBA SP, Game Boy...) e um jukebox. No teclado, mouse, controle ou tela de toque, em 7 idiomas."),
        ja=("スーパーファミコンそのまま", "『神々のトライフォース』のグラフィック・音楽・効果音。SNES、ブラウン管、トリニトロン、アーケード、GBA SP、ゲームボーイなど10種類の画面フィルターに、ジュークボックス。キーボード、マウス、コントローラー、タッチ操作に対応、7か国語。"))),
    ("screen", "screen", dict(
        en=("Hyrule all around the screen", "4:3 like on the televisions of the time, 16:9 or 21:9: choose the shape of the picture. An animated landscape of Hyrule fills the empty sides, from morning to night. Prefer a forest, the Master Sword, a tunnel, the Triforce or black bars? It's up to you."),
        fr=("Hyrule tout autour de l'écran", "4:3 comme sur les télévisions d'époque, 16:9 ou 21:9 : choisissez la forme de l'image. Un paysage animé d'Hyrule remplit les côtés vides, du matin à la nuit. Vous préférez une forêt, la Master Sword, un souterrain, la Triforce ou des bandes noires ? À vous de choisir."),
        de=("Hyrule rund um den Bildschirm", "4:3 wie auf den Fernsehern von damals, 16:9 oder 21:9: Wähle die Form des Bildes. Eine animierte Landschaft aus Hyrule füllt die leeren Seiten, vom Morgen bis in die Nacht. Lieber ein Wald, das Master-Schwert, ein Tunnel, das Triforce oder schwarze Balken? Du hast die Wahl."),
        es=("Hyrule alrededor de la pantalla", "4:3 como en los televisores de la época, 16:9 o 21:9: elige la forma de la imagen. Un paisaje animado de Hyrule llena los lados vacíos, de la mañana a la noche. ¿Prefieres un bosque, la Espada Maestra, un túnel, la Trifuerza o bandas negras? Tú eliges."),
        it=("Hyrule tutto intorno allo schermo", "4:3 come sui televisori dell'epoca, 16:9 o 21:9: scegli la forma dell'immagine. Un paesaggio animato di Hyrule riempie i lati vuoti, dal mattino alla notte. Preferisci una foresta, la Spada Suprema, un tunnel, la Triforza o le bande nere? Scegli tu."),
        pt=("Hyrule em volta da tela", "4:3 como nas televisões da época, 16:9 ou 21:9: escolha o formato da imagem. Uma paisagem animada de Hyrule preenche os lados vazios, da manhã à noite. Prefere uma floresta, a Master Sword, um túnel, a Triforce ou barras pretas? Você escolhe."),
        ja=("画面のまわりにもハイラル", "当時のテレビのような4:3、16:9、21:9から画面の形を選べます。横の空いた部分には、朝から夜へと移り変わるハイラルの動く景色。森、マスターソード、地下道、トライフォース、黒い帯にも変えられます。"))),
]


def counts():
    """Nombres annonces, comptes dans les donnees du jeu : rien a retoucher quand on y ajoute quelque chose."""
    root = Path(__file__).resolve().parents[2]
    read = lambda p: (root / p).read_text(encoding="utf-8")  # noqa: E731
    entries = lambda t: re.split(r'^    "\w+": \(', t, flags=re.M)[1:]  # noqa: E731
    arms = ["evolved: true" in t for t in entries(read("data/weapons.ron"))]
    goals = re.findall(r'Family::new\("\w+", "\w+", \[(.+?)\], ', read("crates/game/src/trophies.rs"))
    return dict(
        # le personnage secret (AllTrophies) n'est jamais annonce
        chars=sum("AllTrophies" not in f.read_text(encoding="utf-8") for f in (root / "data/characters").glob("*.ron")) + len(entries(read("data/zspr_characters.ron"))),
        weapons=arms.count(False), fusions=arms.count(True),
        # les boss des douze stages : ni ceux de The Minish Cap, ni ceux de l'arbre Mojo
        bosses=sum("boss: true" in t for t in entries(re.sub(r'(?ms)^    "(?:mc_\w+|%s)": \(.*?(?=^    "\w+": \(|\Z)' % "|".join(re.findall(r'oss: Some\(\(at: [\d.]+, enemy: "(\w+)"', read("data/maps/inside_deku.ron"))), "", read("data/enemies.ron")))),
        stages=sum(bool(re.search(r"\border: [1-9]", f.read_text(encoding="utf-8"))) for f in (root / "data/maps").glob("*.ron")),
        trophies=sum(g != "0" for row in goals for g in row.split(", ")))


_N = counts()
FEATS = [(i, shot, {c: tuple(t.format(**_N) for t in by) for c, by in texts.items()}) for i, shot, texts in FEATS]

# (systeme, fichiers de la page des versions, {langue: comment faire}) ; « web » : la version navigateur
DOWNLOADS = [
    ("web", (), dict(
        en="Nothing to install. Best on a computer, in Chrome, Edge or Firefox.",
        fr="Rien à installer. Idéal sur ordinateur, dans Chrome, Edge ou Firefox.",
        de="Nichts zu installieren. Am besten am Computer, in Chrome, Edge oder Firefox.",
        es="Nada que instalar. Mejor en ordenador, con Chrome, Edge o Firefox.",
        it="Niente da installare. Ideale su computer, con Chrome, Edge o Firefox.",
        pt="Nada para instalar. Melhor no computador, com Chrome, Edge ou Firefox.",
        ja="インストール不要。パソコンの Chrome、Edge、Firefox がおすすめです。")),
    ("Windows", ("windows-x64.zip",), dict(
        en="Extract the whole zip, run `A Survivor to the Past.exe`. Windows may warn that the game is not signed: *More info*, then *Run anyway*.",
        fr="Extrayez tout le zip, lancez `A Survivor to the Past.exe`. Windows peut prévenir que le jeu n'est pas signé : *Informations complémentaires*, puis *Exécuter quand même*.",
        de="Das ganze Zip entpacken, `A Survivor to the Past.exe` starten. Windows warnt eventuell, dass das Spiel nicht signiert ist: *Weitere Informationen*, dann *Trotzdem ausführen*.",
        es="Extrae todo el zip y ejecuta `A Survivor to the Past.exe`. Windows puede avisar de que el juego no está firmado: *Más información* y luego *Ejecutar de todas formas*.",
        it="Estrai tutto lo zip e avvia `A Survivor to the Past.exe`. Windows potrebbe avvisare che il gioco non è firmato: *Ulteriori informazioni*, poi *Esegui comunque*.",
        pt="Extraia o zip inteiro e abra `A Survivor to the Past.exe`. O Windows pode avisar que o jogo não é assinado: *Mais informações*, depois *Executar assim mesmo*.",
        ja="zip をすべて展開して `A Survivor to the Past.exe` を起動。署名がないため Windows に警告されたら、*詳細情報* → *実行* を選びます。")),
    ("Linux", ("linux-x64.zip", "linux-arm64.zip"), dict(
        en="Extract, run `a-survivor-to-the-past`. The ARM64 version suits a Raspberry Pi 5.",
        fr="Extrayez, lancez `a-survivor-to-the-past`. La version ARM64 convient au Raspberry Pi 5.",
        de="Entpacken, `a-survivor-to-the-past` starten. Die ARM64-Version läuft auf dem Raspberry Pi 5.",
        es="Extrae y ejecuta `a-survivor-to-the-past`. La versión ARM64 sirve para la Raspberry Pi 5.",
        it="Estrai e avvia `a-survivor-to-the-past`. La versione ARM64 va bene per il Raspberry Pi 5.",
        pt="Extraia e execute `a-survivor-to-the-past`. A versão ARM64 serve para o Raspberry Pi 5.",
        ja="展開して `a-survivor-to-the-past` を起動。ARM64 版は Raspberry Pi 5 に対応します。")),
    ("macOS", ("macos.zip",), dict(
        en="Move the app into Applications, then once in the Terminal: `xattr -cr \"/Applications/A Survivor to the Past.app\"` (the game is not signed by Apple).",
        fr="Glissez l'app dans Applications, puis une seule fois dans le Terminal : `xattr -cr \"/Applications/A Survivor to the Past.app\"` (le jeu n'est pas signé par Apple).",
        de="Die App in Programme verschieben, dann einmal im Terminal: `xattr -cr \"/Applications/A Survivor to the Past.app\"` (das Spiel ist nicht von Apple signiert).",
        es="Mueve la app a Aplicaciones y, una sola vez en el Terminal: `xattr -cr \"/Applications/A Survivor to the Past.app\"` (el juego no está firmado por Apple).",
        it="Sposta l'app in Applicazioni, poi una sola volta nel Terminale: `xattr -cr \"/Applications/A Survivor to the Past.app\"` (il gioco non è firmato da Apple).",
        pt="Mova o app para Aplicativos e, uma única vez no Terminal: `xattr -cr \"/Applications/A Survivor to the Past.app\"` (o jogo não é assinado pela Apple).",
        ja="アプリを「アプリケーション」に移し、ターミナルで一度だけ `xattr -cr \"/Applications/A Survivor to the Past.app\"` を実行します（Apple の署名はありません）。")),
    ("Android", ("android.apk",), dict(
        en="Phones and tablets, Android 8 or later: open the file and allow the install. Each new version goes over the old one, your saves are kept.",
        fr="Téléphones et tablettes, Android 8 ou plus récent : ouvrez le fichier et autorisez l'installation. Chaque nouvelle version s'installe par-dessus l'ancienne, vos sauvegardes sont gardées.",
        de="Smartphones und Tablets, ab Android 8: Datei öffnen und die Installation erlauben. Neue Versionen kommen über die alte, die Spielstände bleiben.",
        es="Móviles y tabletas, Android 8 o posterior: abre el archivo y permite la instalación. Cada versión nueva se instala encima de la anterior y tus partidas se conservan.",
        it="Telefoni e tablet, Android 8 o successivo: apri il file e consenti l'installazione. Ogni nuova versione va sopra la vecchia, i salvataggi restano.",
        pt="Celulares e tablets, Android 8 ou mais novo: abra o arquivo e permita a instalação. Cada nova versão vai por cima da antiga, seus saves são mantidos.",
        ja="Android 8 以降のスマートフォンとタブレット。ファイルを開いてインストールを許可します。新しいバージョンは上書きでき、セーブデータは残ります。")),
    ("PortMaster", ("portmaster.zip",), dict(
        en="Anbernic RG40XX H and other Linux ARM64 handhelds: copy the content into the `ports` folder of the SD card. Select + Start quits.",
        fr="Anbernic RG40XX H et autres consoles portables Linux ARM64 : copiez le contenu dans le dossier `ports` de la carte SD. Select + Start pour quitter.",
        de="Anbernic RG40XX H und andere Linux-ARM64-Handhelds: den Inhalt in den Ordner `ports` der SD-Karte kopieren. Select + Start beendet das Spiel.",
        es="Anbernic RG40XX H y otras portátiles Linux ARM64: copia el contenido en la carpeta `ports` de la tarjeta SD. Select + Start para salir.",
        it="Anbernic RG40XX H e altre console portatili Linux ARM64: copia il contenuto nella cartella `ports` della scheda SD. Select + Start per uscire.",
        pt="Anbernic RG40XX H e outros portáteis Linux ARM64: copie o conteúdo para a pasta `ports` do cartão SD. Select + Start para sair.",
        ja="Anbernic RG40XX H などの Linux ARM64 携帯機。中身を SD カードの `ports` フォルダーにコピーします。Select + Start で終了。")),
]

MORE = {
    "en": dict(feat_h="What you will find in it", evo_h="Weapons and fusions", dl_h="Download and play", dl_cols=("System", "File", "How"), dev_h="Under the hood",
               updates="On Windows, Linux and macOS, the game **updates itself** (Options → Updates: Automatic / Ask me / Off).",
               privacy="It only talks to GitHub, for updates, and to its own server, for leaderboards, co-op and the online save: player name, scores and progress. The online save can be turned off in Options, *Save* tab.",
               dev=["**Home-made engine in Rust** (wgpu): one code base for Windows, Linux, macOS, Android and the browser, with thousands of enemies on screen.",
                    "**The same run everywhere**: the simulation advances 60 steps per second and gives the same result, to the bit, on every system. A replay only holds what the player did, and that is how scores are verified.",
                    "**Data in plain text**: weapons, enemies, stages and characters are in `data/`, the rules in `crates/sim`, the menus in `crates/game`, the engine in `crates/engine`, the server in `worker/`.",
                    "**Tested**: nearly 200 automatic tests, every screen checked in all supported languages, and a lab with simulated players to weigh each weapon."],
               build="To build the game from source, with [Rust](https://rustup.rs) (stable):"),
    "fr": dict(feat_h="Ce qui vous attend", evo_h="Armes et fusions", dl_h="Télécharger et jouer", dl_cols=("Système", "Fichier", "Comment faire"), dev_h="Sous le capot",
               updates="Sous Windows, Linux et macOS, le jeu **se met à jour tout seul** (Options → Mises à jour : Automatiques / Me demander / Non).",
               privacy="Il ne parle qu'à GitHub, pour les mises à jour, et à son propre serveur, pour les classements, la coop et la sauvegarde en ligne : nom du joueur, scores et progression. La sauvegarde en ligne se coupe dans Options, onglet *Sauvegarde*.",
               dev=["**Moteur maison en Rust** (wgpu) : un seul code pour Windows, Linux, macOS, Android et le navigateur, avec des milliers d'ennemis à l'écran.",
                    "**La même partie partout** : la simulation avance de 60 pas par seconde et donne le même résultat, au bit près, sur chaque système. Un replay ne contient que ce que le joueur a fait, et c'est ainsi que les scores sont vérifiés.",
                    "**Des données en texte clair** : armes, ennemis, stages et personnages sont dans `data/`, les règles dans `crates/sim`, les menus dans `crates/game`, le moteur dans `crates/engine`, le serveur dans `worker/`.",
                    "**Testé** : près de 200 tests automatiques, chaque écran contrôlé dans les 7 langues, et un labo de joueurs simulés pour peser chaque arme."],
               build="Pour compiler le jeu depuis les sources, avec [Rust](https://rustup.rs) (stable) :"),
    "de": dict(feat_h="Was dich erwartet", evo_h="Waffen und Fusionen", dl_h="Herunterladen und spielen", dl_cols=("System", "Datei", "So geht's"), dev_h="Unter der Haube",
               updates="Unter Windows, Linux und macOS **aktualisiert sich das Spiel selbst** (Optionen → Updates: Automatisch / Nachfragen / Aus).",
               privacy="Es spricht nur mit GitHub, für Updates, und mit seinem eigenen Server, für Ranglisten, Koop und den Online-Speicherstand: Spielername, Punktzahlen und Fortschritt. Der Online-Speicherstand lässt sich in den Optionen, Reiter *Speichern*, abschalten.",
               dev=["**Eigene Engine in Rust** (wgpu): ein Code für Windows, Linux, macOS, Android und den Browser, mit Tausenden Gegnern auf dem Bildschirm.",
                    "**Überall derselbe Lauf**: Die Simulation rechnet 60 Schritte pro Sekunde und liefert auf jedem System bis aufs Bit dasselbe Ergebnis. Eine Wiederholung enthält nur, was der Spieler getan hat, und genau so werden Punktzahlen geprüft.",
                    "**Daten als Klartext**: Waffen, Gegner, Stages und Figuren liegen in `data/`, die Regeln in `crates/sim`, die Menüs in `crates/game`, die Engine in `crates/engine`, der Server in `worker/`.",
                    "**Getestet**: fast 200 automatische Tests, jeder Bildschirm in den 7 Sprachen geprüft, dazu ein Labor mit simulierten Spielern, das jede Waffe abwägt."],
               build="So baust du das Spiel mit [Rust](https://rustup.rs) (stable) aus dem Quellcode:"),
    "es": dict(feat_h="Lo que te espera", evo_h="Armas y fusiones", dl_h="Descargar y jugar", dl_cols=("Sistema", "Archivo", "Cómo se hace"), dev_h="Bajo el capó",
               updates="En Windows, Linux y macOS, el juego **se actualiza solo** (Opciones → Actualizaciones: Automáticas / Preguntar / No).",
               privacy="Solo habla con GitHub, para las actualizaciones, y con su propio servidor, para las clasificaciones, el cooperativo y el guardado en línea: nombre del jugador, puntuaciones y progreso. El guardado en línea se desactiva en Opciones, pestaña *Guardado*.",
               dev=["**Motor propio en Rust** (wgpu): un solo código para Windows, Linux, macOS, Android y el navegador, con miles de enemigos en pantalla.",
                    "**La misma partida en todas partes**: la simulación avanza 60 pasos por segundo y da el mismo resultado, bit a bit, en cada sistema. Una repetición solo contiene lo que hizo el jugador, y así se verifican las puntuaciones.",
                    "**Datos en texto claro**: armas, enemigos, fases y personajes están en `data/`, las reglas en `crates/sim`, los menús en `crates/game`, el motor en `crates/engine`, el servidor en `worker/`.",
                    "**Probado**: casi 200 pruebas automáticas, cada pantalla revisada en los 7 idiomas y un laboratorio de jugadores simulados para medir cada arma."],
               build="Para compilar el juego desde el código fuente, con [Rust](https://rustup.rs) (stable):"),
    "it": dict(feat_h="Che cosa ti aspetta", evo_h="Armi e fusioni", dl_h="Scaricare e giocare", dl_cols=("Sistema", "File", "Come fare"), dev_h="Sotto il cofano",
               updates="Su Windows, Linux e macOS il gioco **si aggiorna da solo** (Opzioni → Aggiornamenti: Automatici / Chiedi / No).",
               privacy="Parla solo con GitHub, per gli aggiornamenti, e con il proprio server, per le classifiche, la cooperativa e il salvataggio online: nome del giocatore, punteggi e progressi. Il salvataggio online si disattiva in Opzioni, scheda *Salvataggio*.",
               dev=["**Motore fatto in casa in Rust** (wgpu): un solo codice per Windows, Linux, macOS, Android e il browser, con migliaia di nemici sullo schermo.",
                    "**La stessa partita ovunque**: la simulazione avanza di 60 passi al secondo e dà lo stesso risultato, bit per bit, su ogni sistema. Un replay contiene solo ciò che ha fatto il giocatore, ed è così che i punteggi vengono verificati.",
                    "**Dati in testo semplice**: armi, nemici, stage e personaggi sono in `data/`, le regole in `crates/sim`, i menu in `crates/game`, il motore in `crates/engine`, il server in `worker/`.",
                    "**Testato**: quasi 200 test automatici, ogni schermata controllata nelle 7 lingue e un laboratorio di giocatori simulati per pesare ogni arma."],
               build="Per compilare il gioco dai sorgenti, con [Rust](https://rustup.rs) (stable):"),
    "pt": dict(feat_h="O que espera por você", evo_h="Armas e fusões", dl_h="Baixar e jogar", dl_cols=("Sistema", "Arquivo", "Como fazer"), dev_h="Por baixo do capô",
               updates="No Windows, Linux e macOS, o jogo **se atualiza sozinho** (Opções → Atualizações: Automáticas / Perguntar / Não).",
               privacy="Ele só fala com o GitHub, para as atualizações, e com seu próprio servidor, para os rankings, o cooperativo e o salvamento online: nome do jogador, pontuações e progresso. O salvamento online pode ser desligado em Opções, aba *Salvar*.",
               dev=["**Motor próprio em Rust** (wgpu): um só código para Windows, Linux, macOS, Android e o navegador, com milhares de inimigos na tela.",
                    "**A mesma partida em todo lugar**: a simulação avança 60 passos por segundo e dá o mesmo resultado, bit a bit, em cada sistema. Um replay só guarda o que o jogador fez, e é assim que as pontuações são verificadas.",
                    "**Dados em texto simples**: armas, inimigos, fases e personagens ficam em `data/`, as regras em `crates/sim`, os menus em `crates/game`, o motor em `crates/engine`, o servidor em `worker/`.",
                    "**Testado**: quase 200 testes automáticos, cada tela conferida nos 7 idiomas e um laboratório de jogadores simulados para pesar cada arma."],
               build="Para compilar o jogo a partir do código-fonte, com [Rust](https://rustup.rs) (stable):"),
    "ja": dict(feat_h="このゲームの魅力", evo_h="武器と合体", dl_h="ダウンロードして遊ぶ", dl_cols=("システム", "ファイル", "遊び方"), dev_h="しくみ",
               updates="Windows・Linux・macOS 版は**自動でアップデート**されます（オプション → アップデート：じどう / かくにん する / オフ）。",
               privacy="通信先は、アップデートのための GitHub と、ランキング・協力プレイ・オンラインセーブのためのゲームのサーバーだけです（プレイヤーの名前、スコア、進行状況）。オンラインセーブはオプションの「セーブ」タブでオフにできます。",
               dev=["**自作の Rust エンジン**（wgpu）：Windows・Linux・macOS・Android・ブラウザをひとつのコードで。画面上には数千体の敵。",
                    "**どこでも同じ結果**：シミュレーションは毎秒60ステップで進み、どのシステムでもビット単位で同じ結果になります。リプレイに入っているのはプレイヤーの操作だけ。スコアの確認もこの仕組みです。",
                    "**データはテキスト**：武器、敵、ステージ、キャラクターは `data/`、ルールは `crates/sim`、メニューは `crates/game`、エンジンは `crates/engine`、サーバーは `worker/` にあります。",
                    "**テスト済み**：約200の自動テスト、7か国語すべての画面の確認、そして武器の強さを測るシミュレーションのプレイヤーたち。"],
               build="[Rust](https://rustup.rs)（stable）でソースからビルドするには："),
}
