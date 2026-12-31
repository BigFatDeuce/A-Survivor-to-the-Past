"""README du depot en 7 langues (README.md = anglais, README.<lang>.md pour les autres).

Les noms d'armes et d'objets viennent des fichiers de langue du jeu (data/lang) : le README
reste coherent avec le jeu. Usage : python research/tools/make_readme.py
"""
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from features import DOWNLOADS, FEATS, MORE  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
REPO = "https://github.com/BigFatDeuce/A-Survivor-to-the-Past"
SITE = "https://a-survivor-to-the-past.holy-c.men/"
DISCORD = "https://discord.gg/dt4aP5VK4D"
VERSION = re.search(r'version\s*=\s*"([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8")).group(1)

# arme -> (objet requis, evolution), lu dans data/weapons.ron (ordre du fichier)
def read_evos():
    text = (ROOT / "data" / "weapons.ron").read_text(encoding="utf-8")
    out = []
    ids = list(re.finditer(r'^    "(\w+)": \(', text, re.M))
    for k, m in enumerate(ids):
        block = text[m.end(): ids[k + 1].start() if k + 1 < len(ids) else len(text)]
        e = re.search(r'evolution: Some\(\(passive: "(\w+)", into: "(\w+)"\)\)', block)
        if e:
            out.append((m.group(1), e.group(1), e.group(2)))
        u = re.search(r'ultimate: Some\(\(passive: "(\w+)", into: "(\w+)"\)\)', block)
        if u:
            out.append((m.group(1), u.group(1), u.group(2)))
    return out


EVOS = read_evos()

# proprietaires des personnages hors Zelda (origines : etiquettes de la liste officielle des sprites du Randomizer)
OWNERS = """- **Nintendo**: *Super Mario* (Mario, Paper Mario, Luigi, Princess Peach, Toad, Toadette, Captain Toadette, Yoshi, Birdo, Wario, Bowser, Bowsette, Roy Koopa, Kammy Koopa, Koopa Bros., Boo, Cat Boo, Goomba, Lakitu, Bullet Bill, Cheep Cheep, Piranha Plant, Bandit, Shy Guy, Shy Gal, Vivian, Geno, Mario and Cappy, Tanooki Mario, the mushroom), *Metroid* (Samus, Zero Suit Samus, Baby Metroid), *Kirby* (Kirby, Kirby Falcon, Kirby Game & Watch, Gooey, with HAL Laboratory), *F-Zero* (Blue Falcon), *Star Fox* (Arwing), *Advance Wars* (Orange Star, Blue Moon, Yellow Comet, Green Earth, Black Hole, with Intelligent Systems), *Game & Watch* (Mr. Game & Watch), *EarthBound* (Ness, Paula), *Animal Crossing* (Beau, Rover), *Splatoon* (Inkling), *StarTropics* (Mike Jones), *Xenoblade Chronicles* (Nia, with Monolith Soft)
- **The Pokémon Company** (Nintendo, Creatures, Game Freak): *Pokémon* (Pikachu, Charizard, Squirtle, Psyduck, Slowpoke, Lapras, Vaporeon, Dragonite, Lucario, Kecleon, Bronzor, Shuppet, Decidueye, Celebi, Gengar, Haunter, Gastly, MissingNo.)
- **Square Enix**: *Final Fantasy* (Vivi, Black Mage, White Mage, Red Mage, Boco the Chocobo, Cactuar, Celes, Locke, Figaro Merchant, Terra, Kefka, Ultros, Shadow, Freya Crescent, Kain, Rydia, Squall, Lest, Fujin, Mog), *Chrono Trigger* (Crono, Marle, Lucca, Frog, Robo, Ayla, Magus), *Secret of Mana* (Primm, Popoi), *Dragon Quest* (Slime, the heroes and heroines of Dragon Quest III in their nine vocations, Elf Queen, Elf, Dwarf, Priest, Nun, Pirates), *Terranigma* (Ark), *Illusion of Gaia* (Will), *Soul Blazer* (Blazer), *Brain Lord* (Remeer), *Kingdom Hearts* (Sora, with Disney)
- **SEGA**: *Sonic the Hedgehog* (Sonic); **Atlus**: *Shin Megami Tensei* (Jack Frost), *Odin Sphere* (Cornelius, with Vanillaware)
- **Konami**: *Castlevania* (Simon Belmont); **Riot Games**: *League of Legends* (Shaco, Ashe)
- **Capcom**: *Mega Man X* (X), *Street Fighter* (Ryu), *Ace Attorney* (Phoenix Wright, Ema Skye), *Monster Hunter Stories* (Navirou)
- **Bandai Namco**: *Pac-Man* (Clyde); **FromSoftware**: *Dark Souls* (Solaire of Astora)
- **Microsoft**: *Conker* (Rare), *Ori* (Moon Studios), *King's Quest* (King Graham, Corona), *Warcraft* (Valeera, Blizzard)
- **Nihon Falcom**: *Ys* (Adol, Yunica Tovah); **Taito**: *Lufia* (Selan, Dekar); **Marvelous**: *Harvest Moon* (Pete), *Contact* (Terry); **Sony Interactive Entertainment**: *Okage: Shadow King* (Stan); **Imagineer**: *Quest 64* (Brian); **Sunsoft**: *Blaster Master* (Jason Frudnick); **Valve**: *Team Fortress 2* (Pyro); **Kadokawa**: *Sword Art Online* (Asuna)
- **Innersloth**: *Among Us* (Crewmate); **Edmund McMillen**: *The Binding of Isaac* (Isaac); **Sandfall Interactive**: *Clair Obscur: Expedition 33* (Gustave, Maelle, Lune, Sciel, Monoco, Verso, Esquie)
- Independent games: *Celeste* (Madeline, Badeline: Maddy Makes Games), *Undertale* and *Deltarune* (Frisk, Susie: Toby Fox), *Hollow Knight* (Team Cherry), *Shovel Knight* (Plague Knight: Yacht Club Games), *Shantae* (Shantae, Rottytops: WayForward), *Super Meat Boy* (Team Meat), *Crypt of the NecroDancer* (Cadence: Brace Yourself Games), *A Hat in Time* (Hat Kid: Gears for Breakfast), *OneShot* (Niko: Future Cat), *Ty the Tasmanian Tiger* (Krome Studios), *Touhou Project* (Cirno, Marisa Kirisame, Momiji Inubashiri, Rumia: Team Shanghai Alice), *Homestar Runner* (Trogdor: The Brothers Chaps), *Blossom Tales* (Lily: Castle Pixel), *Temtem* (Kinu: Crema)
- **Disney**: *Star Wars* (Porg Knight, Stormtrooper), *Marvel* (Deadpool), *The Simpsons* (Homer Simpson, Ned Flanders, Steamed Hams), *Gravity Falls* (Dipper, Gruncle Stan), *Pixar* (Luxo Jr.)
- **Warner Bros. Discovery**: *Mortal Kombat* (Noob Saibot), *DC* (Batman), Cartoon Network (*The Powerpuff Girls*: Blossom, Bubbles, Buttercup; *Adventure Time*: Finn, Princess Bubblegum; *Steven Universe*: Garnet), Adult Swim (*Rick and Morty*: Rick; *Aqua Teen Hunger Force*: Ignignokt, Meatwad)
- **Paramount**: Nickelodeon (*SpongeBob SquarePants*, *Rocko's Modern Life*, *Teenage Mutant Ninja Turtles*), *South Park* (Kenny McCormick), *Garfield*
- **DreamWorks**: *Trolls* (Branch, Poppy); **Hasbro**: *Power Rangers*, *My Little Pony* (Pony); **Sanrio**: *Hello Kitty*, *Aggretsuko*; **Scholastic**: *Clifford*; **ABC**: *Bananas in Pyjamas*; **Bob Ross Inc.**: Bob Ross; **Cinemassacre**: *Angry Video Game Nerd*; **Brian Jacques**: *Redwall* (Matthias); **Matt Furie**: *Pepe the Frog*
- Manga and anime, owned by their authors and publishers: *Dragon Ball* (Vegeta, Future Trunks: Bird Studio, Shueisha), *One Piece* (Luffy: Eiichiro Oda, Shueisha), *One-Punch Man* (Saitama: ONE, Shueisha), *Gintama* (Katsura: Hideaki Sorachi, Shueisha), *Naruto* (Naruto, Sasuke, Sakura, Kakashi, Gaara, Rock Lee, Might Guy, Zabuza, Jiraiya, Konohamaru: Masashi Kishimoto, Shueisha), *Sailor Moon* (Naoko Takeuchi, Kodansha)"""

LANGS = [("en", "English"), ("fr", "Français"), ("de", "Deutsch"), ("es", "Español"),
         ("it", "Italiano"), ("pt", "Português"), ("ja", "日本語")]

T = {
    "en": dict(
        tagline="A survivors-like in the world of <b>A Link to the Past</b>: hold out against hordes of Hyrule's monsters.",
        what_h="What is it?",
        what="""**A Survivor to the Past** is an unofficial fan game made for fun. It mixes the formula of *survivors-like* games (your weapons attack on their own, the waves never stop, every level offers new powers) with the sprites, music and sounds of *The Legend of Zelda: A Link to the Past* (SNES, 1991).

Move Link through ever-growing hordes, pick up rupees to level up, choose one upgrade out of three, open the chests dropped by elites and evolve your weapons into their legendary forms. Each stage lasts about ten minutes: a mid-boss arrives at 4:30, a mini-boss drops in at 7:00, the final boss at 9:30, and beating it opens the way out. Between runs, spend your rupees on permanent upgrades.""",
        shots_h="Screenshots",
        caps=dict(horde='A horde at 3:00', chars='Character select', mountain='Death Mountain: the Giant Lynel',
                  stages='Stage select', shop='Kakariko shop: permanent upgrades',
                  title="Title screen", levelup="Level up: choose 1 of 3", evolution="Evolution chest", replay="Watching a replay",
                  boss="Final boss: Ganon", options="Options (language, filters, volumes)", about="About"),
        linux="On Linux, also install the ALSA and udev development packages (`libasound2-dev`, `libudev-dev`).",
        ctrl_h="Controls",
        ctrl_cols=("Action", "Keyboard / mouse", "Gamepad"),
        ctrl=[("Move", "WASD / arrows", "Left stick / D-pad"),
              ("Attack (manual mode)", "J / left click", "X / right trigger"),
              ("Dash", "Space / right click", "A / left trigger"),
              ("Auto or manual attack", "Tab / R", "Y"),
              ("Pause", "Esc / P", "Start"),
              ("Fullscreen · info · screenshot", "F11 · F3 · F12", "Select · – · –")],
        comm_h="Community",
        comm=f"""This is a project made for fun. For other projects, sharing, ideas, suggestions or bug reports, come and talk on **[Discord]({DISCORD})**.

Website: [{SITE.rstrip('/').split('//')[1]}]({SITE})""",
        legal_h="Legal",
        legal=f"""**A Survivor to the Past** is an **unofficial, free and non-commercial fan game**, made for fun. **Selling it, or any part of it, is forbidden.**

*The Legend of Zelda*, *A Link to the Past*, *The Minish Cap*, their characters, graphics, music and sound effects are trademarks and copyrighted works of **Nintendo**. All Nintendo assets used here belong to Nintendo. This project is not affiliated with, sponsored or endorsed by Nintendo.

The [GPL-3.0 license](LICENSE) only covers the source code written for this project; it grants no rights over Nintendo's assets. Sprite sheets come from the rips shared by the community of *The Spriters Resource* — thanks to their authors.

The name of every sprite ripper and artist (Barack Obama, Mister Man, Nemau, Aztec Warrior, Deathbringer, Barubary, Vaati, Mister Mike, Ragnarockerbunny and many more) is listed in **[CREDITS.md](CREDITS.md)**. The other characters belong to their owners:

{OWNERS}

The other characters of the Randomizer community (streamers' avatars, pets, original creations) belong to their creators, listed in **[CREDITS.md](CREDITS.md)**.

Rights holders: to have content removed, open an issue or contact us on [Discord]({DISCORD}).""",
    ),
    "fr": dict(
        tagline="Un survivors-like dans l'univers de <b>A Link to the Past</b> : tenez face aux hordes de monstres d'Hyrule.",
        what_h="Qu'est-ce que c'est ?",
        what="""**A Survivor to the Past** est un fan game non officiel, fait pour le plaisir. Il mélange la formule des *survivors-like* (vos armes attaquent seules, les vagues ne s'arrêtent jamais, chaque niveau apporte de nouveaux pouvoirs) avec les sprites, musiques et sons de *The Legend of Zelda: A Link to the Past* (Super Nintendo, 1991).

Guidez Link au milieu de hordes toujours plus grandes, ramassez des rubis pour monter de niveau, choisissez une amélioration parmi trois, ouvrez les coffres lâchés par les élites et faites évoluer vos armes vers leurs formes légendaires. Chaque stage dure une dizaine de minutes : un sous-boss arrive à 4:30, un mini-boss surgit à 7:00, le boss final à 9:30, et le vaincre ouvre la sortie. Entre deux parties, dépensez vos rubis en améliorations permanentes.""",
        shots_h="Captures d'écran",
        caps=dict(horde='Une horde à 3:00', chars='Choix du personnage', mountain='Montagne de la Mort : le Lynel géant',
                  stages='Choix du stage', shop='Boutique de Cocorico : améliorations permanentes',
                  title="Écran titre", levelup="Niveau supérieur : 1 choix parmi 3", evolution="Coffre d'évolution", replay="Revoir une partie",
                  boss="Boss final : Ganon", options="Options (langue, filtres, volumes)", about="À propos"),
        linux="Sous Linux, installez aussi les paquets de développement ALSA et udev (`libasound2-dev`, `libudev-dev`).",
        ctrl_h="Commandes",
        ctrl_cols=("Action", "Clavier / souris", "Manette"),
        ctrl=[("Se déplacer", "ZQSD / flèches", "Stick gauche / croix"),
              ("Attaquer (mode manuel)", "J / clic gauche", "X / gâchette droite"),
              ("Dash", "Espace / clic droit", "A / gâchette gauche"),
              ("Attaque auto ou manuelle", "Tab / R", "Y"),
              ("Pause", "Échap / P", "Start"),
              ("Plein écran · infos · capture", "F11 · F3 · F12", "Select · – · –")],
        comm_h="Communauté",
        comm=f"""C'est un projet fait pour le plaisir. Pour d'autres projets, partager, proposer des idées ou signaler des bugs, rendez-vous sur le **[Discord]({DISCORD})**.

Site : [{SITE.rstrip('/').split('//')[1]}]({SITE})""",
        legal_h="Mentions légales",
        legal=f"""**A Survivor to the Past** est un **fan game non officiel, gratuit et non commercial**, fait pour le plaisir. **Sa revente, totale ou partielle, est interdite.**

*The Legend of Zelda*, *A Link to the Past*, *The Minish Cap*, leurs personnages, graphismes, musiques et effets sonores sont des marques et des œuvres protégées de **Nintendo**. Tous les assets Nintendo utilisés ici appartiennent à Nintendo. Ce projet n'est ni affilié à Nintendo, ni sponsorisé, ni approuvé par Nintendo.

La [licence GPL-3.0](LICENSE) ne couvre que le code source écrit pour ce projet ; elle ne donne aucun droit sur les assets de Nintendo. Les planches de sprites proviennent des extractions partagées par la communauté de *The Spriters Resource* — merci à leurs auteurs.

Le nom de chaque auteur d'extraction ou de sprite (Barack Obama, Mister Man, Nemau, Aztec Warrior, Deathbringer, Barubary, Vaati, Mister Mike, Ragnarockerbunny et bien d'autres) figure dans **[CREDITS.md](CREDITS.md)**. Les autres personnages appartiennent à leurs propriétaires :

{OWNERS}

Les autres personnages de la communauté du Randomizer (avatars de streamers, animaux, créations originales) appartiennent à leurs créateurs, cités dans **[CREDITS.md](CREDITS.md)**.

Ayants droit : pour faire retirer un contenu, ouvrez une issue ou contactez-nous sur le [Discord]({DISCORD}).""",
    ),
    "de": dict(
        tagline="Ein Survivors-like in der Welt von <b>A Link to the Past</b>: Halte den Monsterhorden Hyrules stand.",
        what_h="Worum geht es?",
        what="""**A Survivor to the Past** ist ein inoffizielles Fan-Spiel, aus Spaß gemacht. Es verbindet das Prinzip der *Survivors-likes* (deine Waffen greifen von selbst an, die Wellen hören nie auf, jede Stufe bringt neue Kräfte) mit den Sprites, der Musik und den Klängen von *The Legend of Zelda: A Link to the Past* (SNES, 1991).

Steuere Link durch immer größere Horden, sammle Rubine, um aufzusteigen, wähle eine von drei Verbesserungen, öffne die Truhen der Elite-Gegner und entwickle deine Waffen zu ihren legendären Formen. Jede Stage dauert etwa zehn Minuten: Bei 4:30 kommt ein Zwischenboss, bei 7:00 ein Mini-Boss, bei 9:30 der Endboss, und sein Sieg öffnet den Ausgang. Zwischen den Runden gibst du deine Rubine für dauerhafte Verbesserungen aus.""",
        shots_h="Bilder",
        caps=dict(horde='Eine Horde bei 3:00', chars='Figurenauswahl', mountain='Todesberg: der Riesen-Lynel',
                  stages='Stage-Auswahl', shop='Laden von Kakariko: dauerhafte Verbesserungen',
                  title="Titelbildschirm", levelup="Stufenaufstieg: 1 aus 3 wählen", evolution="Entwicklungstruhe", replay="Eine Wiederholung ansehen",
                  boss="Endboss: Ganon", options="Optionen (Sprache, Filter, Lautstärke)", about="Über das Spiel"),
        linux="Unter Linux werden außerdem die Entwicklungspakete für ALSA und udev benötigt (`libasound2-dev`, `libudev-dev`).",
        ctrl_h="Steuerung",
        ctrl_cols=("Aktion", "Tastatur / Maus", "Controller"),
        ctrl=[("Bewegen", "WASD / Pfeiltasten", "Linker Stick / Steuerkreuz"),
              ("Angreifen (manuell)", "J / Linksklick", "X / rechter Trigger"),
              ("Sprint", "Leertaste / Rechtsklick", "A / linker Trigger"),
              ("Auto- oder manueller Angriff", "Tab / R", "Y"),
              ("Pause", "Esc / P", "Start"),
              ("Vollbild · Info · Bildschirmfoto", "F11 · F3 · F12", "Select · – · –")],
        comm_h="Community",
        comm=f"""Dies ist ein Projekt aus Spaß. Für andere Projekte, Austausch, Ideen, Vorschläge oder Fehlerberichte: komm auf den **[Discord]({DISCORD})**.

Webseite: [{SITE.rstrip('/').split('//')[1]}]({SITE})""",
        legal_h="Rechtliches",
        legal=f"""**A Survivor to the Past** ist ein **inoffizielles, kostenloses und nicht kommerzielles Fan-Spiel**, aus Spaß gemacht. **Der Verkauf des Spiels oder von Teilen davon ist verboten.**

*The Legend of Zelda*, *A Link to the Past*, *The Minish Cap*, ihre Figuren, Grafiken, Musik und Soundeffekte sind Marken und urheberrechtlich geschützte Werke von **Nintendo**. Alle hier verwendeten Nintendo-Assets gehören Nintendo. Dieses Projekt steht in keiner Verbindung zu Nintendo und wird von Nintendo weder gesponsert noch unterstützt.

Die [GPL-3.0-Lizenz](LICENSE) gilt nur für den für dieses Projekt geschriebenen Quellcode; sie gewährt keinerlei Rechte an Nintendos Assets. Die Sprite-Sheets stammen aus den Rips der Community von *The Spriters Resource* — danke an ihre Autoren.

Die Namen aller Sprite-Ripper und Künstler (Barack Obama, Mister Man, Nemau, Aztec Warrior, Deathbringer, Barubary, Vaati, Mister Mike, Ragnarockerbunny und viele mehr) stehen in **[CREDITS.md](CREDITS.md)**. Die übrigen Figuren gehören ihren Inhabern:

{OWNERS}

Die übrigen Figuren der Randomizer-Community (Avatare von Streamern, Haustiere, eigene Kreationen) gehören ihren Erschaffern, aufgeführt in **[CREDITS.md](CREDITS.md)**.

Rechteinhaber: Um Inhalte entfernen zu lassen, eröffne ein Issue oder kontaktiere uns auf [Discord]({DISCORD}).""",
    ),
    "es": dict(
        tagline="Un survivors-like en el mundo de <b>A Link to the Past</b>: resiste a las hordas de monstruos de Hyrule.",
        what_h="¿Qué es?",
        what="""**A Survivor to the Past** es un fangame no oficial, hecho por diversión. Mezcla la fórmula de los *survivors-like* (tus armas atacan solas, las oleadas nunca se detienen, cada nivel trae nuevos poderes) con los sprites, la música y los sonidos de *The Legend of Zelda: A Link to the Past* (Super Nintendo, 1991).

Guía a Link entre hordas cada vez más grandes, recoge rupias para subir de nivel, elige una mejora entre tres, abre los cofres que sueltan las élites y haz evolucionar tus armas a sus formas legendarias. Cada fase dura unos diez minutos: un subjefe llega a los 4:30, un minijefe aparece a los 7:00, el jefe final a los 9:30, y vencerlo abre la salida. Entre partidas, gasta tus rupias en mejoras permanentes.""",
        shots_h="Capturas",
        caps=dict(horde='Una horda a los 3:00', chars='Selección de personaje', mountain='Montaña de la Muerte: el Lynel gigante',
                  stages='Selección de fase', shop='Tienda de Kakariko: mejoras permanentes',
                  title="Pantalla de título", levelup="Subida de nivel: elige 1 de 3", evolution="Cofre de evolución", replay="Viendo una repetición",
                  boss="Jefe final: Ganon", options="Opciones (idioma, filtros, volumen)", about="Acerca de"),
        linux="En Linux, instala también los paquetes de desarrollo de ALSA y udev (`libasound2-dev`, `libudev-dev`).",
        ctrl_h="Controles",
        ctrl_cols=("Acción", "Teclado / ratón", "Mando"),
        ctrl=[("Moverse", "WASD / flechas", "Stick izquierdo / cruceta"),
              ("Atacar (modo manual)", "J / clic izquierdo", "X / gatillo derecho"),
              ("Carrera", "Espacio / clic derecho", "A / gatillo izquierdo"),
              ("Ataque automático o manual", "Tab / R", "Y"),
              ("Pausa", "Esc / P", "Start"),
              ("Pantalla completa · info · captura", "F11 · F3 · F12", "Select · – · –")],
        comm_h="Comunidad",
        comm=f"""Es un proyecto hecho por diversión. Para otros proyectos, compartir, ideas, propuestas o errores, ven al **[Discord]({DISCORD})**.

Web: [{SITE.rstrip('/').split('//')[1]}]({SITE})""",
        legal_h="Aviso legal",
        legal=f"""**A Survivor to the Past** es un **fangame no oficial, gratuito y sin ánimo de lucro**, hecho por diversión. **Está prohibido venderlo, total o parcialmente.**

*The Legend of Zelda*, *A Link to the Past*, *The Minish Cap*, sus personajes, gráficos, música y efectos de sonido son marcas y obras protegidas de **Nintendo**. Todos los recursos de Nintendo usados aquí pertenecen a Nintendo. Este proyecto no está afiliado, patrocinado ni respaldado por Nintendo.

La [licencia GPL-3.0](LICENSE) solo cubre el código fuente escrito para este proyecto; no otorga ningún derecho sobre los recursos de Nintendo. Las hojas de sprites proceden de las extracciones compartidas por la comunidad de *The Spriters Resource* — gracias a sus autores.

El nombre de cada autor de extracciones o sprites (Barack Obama, Mister Man, Nemau, Aztec Warrior, Deathbringer, Barubary, Vaati, Mister Mike, Ragnarockerbunny y muchos más) aparece en **[CREDITS.md](CREDITS.md)**. Los demás personajes pertenecen a sus propietarios:

{OWNERS}

Los demás personajes de la comunidad del Randomizer (avatares de streamers, mascotas, creaciones originales) pertenecen a sus creadores, citados en **[CREDITS.md](CREDITS.md)**.

Titulares de derechos: para retirar un contenido, abrid una issue o contactad con nosotros en [Discord]({DISCORD}).""",
    ),
    "it": dict(
        tagline="Un survivors-like nel mondo di <b>A Link to the Past</b>: resisti alle orde di mostri di Hyrule.",
        what_h="Che cos'è?",
        what="""**A Survivor to the Past** è un fan game non ufficiale, fatto per divertimento. Unisce la formula dei *survivors-like* (le tue armi attaccano da sole, le ondate non finiscono mai, ogni livello porta nuovi poteri) agli sprite, alle musiche e ai suoni di *The Legend of Zelda: A Link to the Past* (Super Nintendo, 1991).

Guida Link tra orde sempre più grandi, raccogli rupie per salire di livello, scegli un potenziamento su tre, apri i forzieri lasciati dalle élite e fai evolvere le tue armi nelle loro forme leggendarie. Ogni stage dura una decina di minuti: un boss intermedio arriva a 4:30, un mini-boss spunta a 7:00, il boss finale a 9:30, e sconfiggerlo apre l'uscita. Tra una partita e l'altra, spendi le rupie in potenziamenti permanenti.""",
        shots_h="Immagini",
        caps=dict(horde="Un'orda a 3:00", chars='Scelta del personaggio', mountain='Monte Morte: il Lynel gigante',
                  stages='Scelta dello stage', shop='Negozio di Kakariko: potenziamenti permanenti',
                  title="Schermata del titolo", levelup="Livello superiore: scegli 1 su 3", evolution="Forziere dell'evoluzione", replay="Guardare un replay",
                  boss="Boss finale: Ganon", options="Opzioni (lingua, filtri, volumi)", about="Informazioni"),
        linux="Su Linux installa anche i pacchetti di sviluppo di ALSA e udev (`libasound2-dev`, `libudev-dev`).",
        ctrl_h="Comandi",
        ctrl_cols=("Azione", "Tastiera / mouse", "Controller"),
        ctrl=[("Muoversi", "WASD / frecce", "Levetta sinistra / croce"),
              ("Attaccare (modalità manuale)", "J / clic sinistro", "X / grilletto destro"),
              ("Scatto", "Spazio / clic destro", "A / grilletto sinistro"),
              ("Attacco automatico o manuale", "Tab / R", "Y"),
              ("Pausa", "Esc / P", "Start"),
              ("Schermo intero · info · cattura", "F11 · F3 · F12", "Select · – · –")],
        comm_h="Comunità",
        comm=f"""È un progetto fatto per divertimento. Per altri progetti, condivisioni, idee, proposte o bug, vieni sul **[Discord]({DISCORD})**.

Sito: [{SITE.rstrip('/').split('//')[1]}]({SITE})""",
        legal_h="Note legali",
        legal=f"""**A Survivor to the Past** è un **fan game non ufficiale, gratuito e non commerciale**, fatto per divertimento. **È vietato venderlo, in tutto o in parte.**

*The Legend of Zelda*, *A Link to the Past*, *The Minish Cap*, i loro personaggi, la grafica, le musiche e gli effetti sonori sono marchi e opere protette di **Nintendo**. Tutte le risorse Nintendo usate qui appartengono a Nintendo. Questo progetto non è affiliato, sponsorizzato né approvato da Nintendo.

La [licenza GPL-3.0](LICENSE) copre solo il codice sorgente scritto per questo progetto; non concede alcun diritto sulle risorse di Nintendo. Gli sprite sheet provengono dai rip condivisi dalla comunità di *The Spriters Resource* — grazie ai loro autori.

Il nome di ogni autore di rip o di sprite (Barack Obama, Mister Man, Nemau, Aztec Warrior, Deathbringer, Barubary, Vaati, Mister Mike, Ragnarockerbunny e molti altri) è elencato in **[CREDITS.md](CREDITS.md)**. Gli altri personaggi appartengono ai rispettivi proprietari:

{OWNERS}

Gli altri personaggi della comunità del Randomizer (avatar di streamer, animali, creazioni originali) appartengono ai loro creatori, citati in **[CREDITS.md](CREDITS.md)**.

Titolari dei diritti: per far rimuovere un contenuto, aprite una issue o contattateci su [Discord]({DISCORD}).""",
    ),
    "pt": dict(
        tagline="Um survivors-like no mundo de <b>A Link to the Past</b>: resista às hordas de monstros de Hyrule.",
        what_h="O que é?",
        what="""**A Survivor to the Past** é um fangame não oficial, feito por diversão. Ele mistura a fórmula dos *survivors-like* (suas armas atacam sozinhas, as ondas nunca param, cada nível traz novos poderes) com os sprites, músicas e sons de *The Legend of Zelda: A Link to the Past* (Super Nintendo, 1991).

Guie Link no meio de hordas cada vez maiores, colete rupias para subir de nível, escolha uma melhoria entre três, abra os baús deixados pelas elites e evolua suas armas para as formas lendárias. Cada fase dura uns dez minutos: um subchefe chega aos 4:30, um minichefe aparece aos 7:00, o chefe final aos 9:30, e vencê-lo abre a saída. Entre as partidas, gaste suas rupias em melhorias permanentes.""",
        shots_h="Imagens",
        caps=dict(horde='Uma horda aos 3:00', chars='Seleção de personagem', mountain='Montanha da Morte: o Lynel gigante',
                  stages='Seleção de fase', shop='Loja de Kakariko: melhorias permanentes',
                  title="Tela de título", levelup="Subir de nível: escolha 1 de 3", evolution="Baú de evolução", replay="Assistindo a um replay",
                  boss="Chefe final: Ganon", options="Opções (idioma, filtros, volumes)", about="Sobre"),
        linux="No Linux, instale também os pacotes de desenvolvimento do ALSA e do udev (`libasound2-dev`, `libudev-dev`).",
        ctrl_h="Controles",
        ctrl_cols=("Ação", "Teclado / mouse", "Controle"),
        ctrl=[("Mover", "WASD / setas", "Analógico esquerdo / direcional"),
              ("Atacar (modo manual)", "J / clique esquerdo", "X / gatilho direito"),
              ("Investida", "Espaço / clique direito", "A / gatilho esquerdo"),
              ("Ataque automático ou manual", "Tab / R", "Y"),
              ("Pausa", "Esc / P", "Start"),
              ("Tela cheia · info · captura", "F11 · F3 · F12", "Select · – · –")],
        comm_h="Comunidade",
        comm=f"""É um projeto feito por diversão. Para outros projetos, compartilhar, ideias, sugestões ou bugs, venha para o **[Discord]({DISCORD})**.

Site: [{SITE.rstrip('/').split('//')[1]}]({SITE})""",
        legal_h="Aviso legal",
        legal=f"""**A Survivor to the Past** é um **fangame não oficial, gratuito e sem fins comerciais**, feito por diversão. **É proibido vendê-lo, no todo ou em parte.**

*The Legend of Zelda*, *A Link to the Past*, *The Minish Cap*, seus personagens, gráficos, músicas e efeitos sonoros são marcas e obras protegidas da **Nintendo**. Todos os recursos da Nintendo usados aqui pertencem à Nintendo. Este projeto não é afiliado, patrocinado nem endossado pela Nintendo.

A [licença GPL-3.0](LICENSE) cobre apenas o código-fonte escrito para este projeto; ela não concede nenhum direito sobre os recursos da Nintendo. As folhas de sprites vêm das extrações compartilhadas pela comunidade do *The Spriters Resource* — obrigado aos seus autores.

O nome de cada autor de extrações ou sprites (Barack Obama, Mister Man, Nemau, Aztec Warrior, Deathbringer, Barubary, Vaati, Mister Mike, Ragnarockerbunny e muitos outros) está em **[CREDITS.md](CREDITS.md)**. Os demais personagens pertencem aos seus proprietários:

{OWNERS}

Os demais personagens da comunidade do Randomizer (avatares de streamers, animais, criações originais) pertencem aos seus criadores, citados em **[CREDITS.md](CREDITS.md)**.

Detentores de direitos: para remover um conteúdo, abram uma issue ou falem conosco no [Discord]({DISCORD}).""",
    ),
    "ja": dict(
        tagline="<b>神々のトライフォース</b>の世界で生き残れ。ハイラルの魔物の大群に立ち向かうサバイバーライク。",
        what_h="どんなゲーム？",
        what="""**A Survivor to the Past** は、楽しみのために作られた非公式のファンゲームです。*サバイバーライク*のルール（武器は自動で攻撃し、敵の波は止まらず、レベルアップのたびに新しい力が手に入る）と、*ゼルダの伝説 神々のトライフォース*（スーパーファミコン、1991年）のスプライト・音楽・効果音を組み合わせています。

増え続ける大群の中でリンクを動かし、ルピーを集めてレベルアップ。3つの強化から1つを選び、エリートが落とす宝箱を開けて、武器を伝説の姿へ進化させましょう。各ステージは約10分。4:30 に中ボス、7:00 にミニボス、9:30 にラスボスが現れ、倒すと出口が開きます。プレイの合間には、ルピーで永続的な強化を買いましょう。""",
        shots_h="スクリーンショット",
        caps=dict(horde='3:00 の大群', chars='キャラクター選択', mountain='デスマウンテン：きょだいライネル',
                  stages='ステージ選択', shop='カカリコのショップ：永続強化',
                  title="タイトル画面", levelup="レベルアップ：3つから1つを選ぶ", evolution="進化の宝箱", replay="リプレイを見る",
                  boss="ラスボス：ガノン", options="オプション（言語・フィルター・音量）", about="このゲームについて"),
        linux="Linux では ALSA と udev の開発パッケージ（`libasound2-dev`、`libudev-dev`）も必要です。",
        ctrl_h="操作方法",
        ctrl_cols=("アクション", "キーボード / マウス", "ゲームパッド"),
        ctrl=[("移動", "WASD / 矢印キー", "左スティック / 十字キー"),
              ("攻撃（手動モード）", "J / 左クリック", "X / 右トリガー"),
              ("ダッシュ", "スペース / 右クリック", "A / 左トリガー"),
              ("自動・手動攻撃の切り替え", "Tab / R", "Y"),
              ("ポーズ", "Esc / P", "Start"),
              ("全画面 · 情報 · スクリーンショット", "F11 · F3 · F12", "Select · – · –")],
        comm_h="コミュニティ",
        comm=f"""楽しみのためのプロジェクトです。ほかの作品、共有、アイデア、提案、バグ報告は **[Discord]({DISCORD})** へどうぞ。

サイト：[{SITE.rstrip('/').split('//')[1]}]({SITE})""",
        legal_h="法的事項",
        legal=f"""**A Survivor to the Past** は、楽しみのために作られた**非公式・無料・非営利のファンゲーム**です。**本作の全部または一部の販売を禁止します。**

*ゼルダの伝説*、*神々のトライフォース*、*ふしぎのぼうし*、およびそのキャラクター・グラフィック・音楽・効果音は**任天堂**の商標および著作物です。本作で使用している任天堂の素材はすべて任天堂に帰属します。本プロジェクトは任天堂とは一切関係がなく、任天堂の後援・承認を受けたものではありません。

[GPL-3.0 ライセンス](LICENSE)は本プロジェクトのために書かれたソースコードのみに適用され、任天堂の素材に関する権利を与えるものではありません。スプライトシートは *The Spriters Resource* のコミュニティが共有したものです。作者の皆さんに感謝します。

スプライトを抽出・制作した方々（Barack Obama、Mister Man、Nemau、Aztec Warrior、Deathbringer、Barubary、Vaati、Mister Mike、Ragnarockerbunny ほか）の名前は **[CREDITS.md](CREDITS.md)** に掲載しています。そのほかのキャラクターは、それぞれの権利者に帰属します。

{OWNERS}

Randomizer コミュニティのそのほかのキャラクター（配信者のアバター、ペット、オリジナル作品）は、**[CREDITS.md](CREDITS.md)** に記載の作者に帰属します。

権利者の方へ：コンテンツの削除をご希望の場合は、Issue を作成するか [Discord]({DISCORD}) でご連絡ください。""",
    ),
}

WEB = {
    "en": "Play in your browser",
    "fr": "Jouer dans le navigateur",
    "de": "Im Browser spielen",
    "es": "Jugar en el navegador",
    "it": "Gioca nel browser",
    "pt": "Jogar no navegador",
    "ja": "ブラウザでプレイ",
}

TRAILER = "https://www.youtube.com/watch?v=mHGldBvO8KQ"
TRAILER_L = dict(en="Trailer", fr="Bande-annonce", de="Trailer", es="Tráiler", it="Trailer", pt="Trailer", ja="トレーラー")
SITE_L = dict(en="Website", fr="Site", de="Website", es="Web", it="Sito", pt="Site", ja="サイト")
DL = {
    "en": "Download",
    "fr": "Télécharger",
    "de": "Herunterladen",
    "es": "Descargar",
    "it": "Scarica",
    "pt": "Baixar",
    "ja": "ダウンロード",
}

PAT = re.compile(r'"([^"]+)":\s*"((?:[^"\\]|\\.)*)"')


def lang_names(code):
    d = dict(PAT.findall((ROOT / f"data/lang/{code}.ron").read_text(encoding="utf-8")))
    return lambda kind, id=None: d.get(f"{kind}.{id}.name" if id else kind, id or kind)


def icon(id):
    return f'<img src="media/icons/{id}.png" width="32" height="32" alt="">'


def readme(code):
    t, more, name = T[code], MORE[code], lang_names(code)
    files = {c: ("README.md" if c == "en" else f"README.{c}.md") for c, _ in LANGS}
    langs = " · ".join(f"<b>{n}</b>" if c == code else f'<a href="{files[c]}">{n}</a>' for c, n in LANGS)
    badges = " ".join([
        f'<a href="{DISCORD}"><img alt="Discord" src="https://img.shields.io/badge/Discord-5865F2?logo=discord&logoColor=white"></a>',
        '<img alt="Windows Linux macOS Android Web" src="https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS%20%C2%B7%20Android%20%C2%B7%20Web-e0a030">',
        '<a href="LICENSE"><img alt="GPL-3.0" src="https://img.shields.io/badge/code-GPL--3.0-3a7bd5"></a>',
        '<img alt="Rust" src="https://img.shields.io/badge/Rust-wgpu-b7410e?logo=rust&logoColor=white">',
    ])
    out = [
        f'<p align="center"><a href="{SITE}"><img src="media/banner.png" width="100%" alt="A Survivor to the Past"></a></p>',
        '<h1 align="center">A Survivor to the Past</h1>',
        f'<p align="center"><i>{t["tagline"]}</i></p>',
        f'<p align="center"><a href="{SITE}play/"><b>▶ {WEB[code]}</b></a> · '
        f'<a href="#dl"><b>⬇ {DL[code]}</b></a> · '
        f'<a href="{TRAILER}"><b>🎬 {TRAILER_L[code]}</b></a> · '
        f'<a href="{SITE}"><b>🏰 {SITE_L[code]}</b></a> · '
        f'<a href="{DISCORD}"><b>💬 Discord</b></a></p>',
        f'<p align="center">{badges}</p>',
        f'<p align="center">{langs}</p>',
        "",
        '<p align="center"><img src="media/gameplay.gif" alt="" width="100%"></p>',
        "",
        f"## {t['what_h']}",
        "",
        t["what"],
        "",
        f'<p align="center"><a href="{TRAILER}"><img src="media/trailer.png" width="70%" alt="{TRAILER_L[code]}"></a></p>',
        "",
        f"## {more['feat_h']}",
        "",
        "<table>",
    ]
    for k in range(0, len(FEATS), 2):
        out.append("<tr>")
        for _, img, texts in FEATS[k:k + 2]:
            title, text = texts[code]
            wide = ' colspan="2" align="center"' if k + 1 == len(FEATS) else ' width="50%"'  # la derniere, seule sur sa ligne
            out.append(f'<td{wide} valign="top"><img src="media/{img}.png" alt=""><h3>{title}</h3>{text}</td>')
        out.append("</tr>")
    out += ["</table>", "", f"## {more['evo_h']}", "", "<table>"]
    for k in range(0, len(EVOS), 3):
        out.append("<tr>")
        for w, p, e in EVOS[k:k + 3]:
            out.append(f'<td width="33%" align="center">{icon(w)} + {icon(p)} = {icon(e)}<br><b>{name("weapon", e)}</b><br>'
                       f'<sub>{name("weapon", w)} + {name("passive", p)}</sub></td>')
        out.append("</tr>")
    out += ["</table>", "", f"## {t['shots_h']}", "", "<table>"]
    caps = t["caps"] | {"customize": name("ui.custom")}
    for pair in (("customize", "levelup"), ("mountain", "stages"), ("shop", "title")):
        out.append("<tr>")
        for k in pair:
            out.append(f'<td width="50%" align="center"><img src="media/{k}.png" alt="{caps[k]}"><br><sub>{caps[k]}</sub></td>')
        out.append("</tr>")
    get = f"{REPO}/releases/latest/download/A-Survivor-to-the-Past-"
    out += ["</table>", "", '<a id="dl"></a>', "", f"## {more['dl_h']}", "", f"| {' | '.join(more['dl_cols'])} |", "|---|---|---|"]
    for system, names, how in DOWNLOADS:
        link = "<br>".join(f"[{n}]({get}{n})" for n in names) or f"[{WEB[code]}]({SITE}play/)"
        out.append(f"| **{'Web' if system == 'web' else system}** | {link} | {how[code]} |")
    out += [
        "",
        f"{more['updates']} {more['privacy']}",
        "",
        f"## {t['ctrl_h']}",
        "",
        f"| {' | '.join(t['ctrl_cols'])} |",
        "|---|---|---|",
        *[f"| {a} | {k} | {p} |" for a, k, p in t["ctrl"]],
        "",
        f"## {more['dev_h']}",
        "",
        *[f"- {d}" for d in more["dev"]],
        "",
        more["build"],
        "",
        "```sh",
        f"git clone {REPO}.git",
        "cd A-Survivor-to-the-Past",
        "cargo run --release -p game",
        "```",
        "",
        t["linux"],
        "",
        f"## {t['comm_h']}",
        "",
        t["comm"],
        "",
        "---",
        "",
        f"## {t['legal_h']}",
        "",
        t["legal"],
        "",
    ]
    (ROOT / files[code]).write_text("\n".join(out), encoding="utf-8", newline="\n")
    return files[code]


def split_top(text, sep):
    """Coupe `text` sur `sep` hors parentheses."""
    out, depth, cur, i = [], 0, "", 0
    while i < len(text):
        c = text[i]
        depth += (c == "(") - (c == ")")
        if depth == 0 and text.startswith(sep, i):
            out.append(cur)
            cur, i = "", i + len(sep)
            continue
        cur += c
        i += 1
    return out + [cur]


def owner_groups():
    """OWNERS en [(ayant droit, [(oeuvre, personnages)])] pour le generique du jeu."""
    groups = []
    for line in OWNERS.strip().splitlines():
        line = line.removeprefix("- ")
        for part in split_top(line, "; "):
            m = re.match(r"\*\*(.+?)\*\*( \([^)]*\))?: (.*)", part)
            if m:
                owner, works = m.group(1) + (m.group(2) or ""), m.group(3)
            elif not part.startswith("*") and ": " in part and groups:
                owner, works = part.split(": ", 1)
            else:  # suite de la ligne precedente sans ayant droit en gras
                groups[-1][1].extend(works_of(part))
                continue
            groups.append((owner.replace("*", ""), works_of(works)))
    return groups


def works_of(text):
    works = []
    for w in split_top(text, ", "):
        w = w.replace("*", "").strip()
        m = re.match(r"(.+?) \((.*)\)$", w)
        works.append((m.group(1), m.group(2)) if m else (w, ""))
    return works


# parentheses d'OWNERS qui nomment un studio ou un auteur, pas des personnages
STUDIOS = {"Rare", "Moon Studios", "Team Cherry", "Team Meat", "Krome Studios", "Naoko Takeuchi, Kodansha"}


def credits_owners():
    """Ecrit la section « credits.owners » de data/credits.ron depuis OWNERS (meme liste que le README)."""
    rows = []
    for owner, works in owner_groups():
        rows.append("# " + owner)
        for w, who in works:
            # la police n'a pas de « ; » : sous-oeuvres sur leurs lignes ; « persos: studio » -> « persos (studio) »
            for sub in who.split("; ") if who else [""]:
                name = f"{w} - {sub.split(': ')[0]}" if "; " in who else w
                sub = sub.split(": ", 1)[1] if "; " in who else sub
                if ": " in sub:
                    sub = "{} ({})".format(*sub.rsplit(": ", 1))
                elif sub in STUDIOS:  # studio seul : pas un nom de personnage
                    name, sub = f"{name} ({sub})", ""
                elif sub.endswith(", Blizzard"):
                    sub = sub.replace(", Blizzard", " (Blizzard)")
                rows.append(f"{name}: {sub}" if sub else name)
    path = ROOT / "data/credits.ron"
    text = path.read_text(encoding="utf-8")
    body = "".join(f"        {json.dumps(r, ensure_ascii=False)},\n" for r in rows)
    new, n = re.subn(r'(\("credits\.owners", \[\n).*?(    \], \d+\),)', lambda m: m.group(1) + body + "    ], 1),", text, flags=re.S)
    assert n == 1, "credits.ron : section credits.owners introuvable"
    path.write_text(new, encoding="utf-8", newline="\n")
    return len(rows)


if __name__ == "__main__":
    for c, _ in LANGS:
        print("ok :", readme(c))
    print("ok : data/credits.ron,", credits_owners(), "lignes d'ayants droit")
