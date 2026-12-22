"""README du depot en 7 langues (README.md = anglais, README.<lang>.md pour les autres).

Les noms d'armes et d'objets viennent des fichiers de langue du jeu (data/lang) : le README
reste coherent avec le jeu. Usage : python research/tools/make_readme.py
"""
import json
import re
from pathlib import Path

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
OWNERS = """- **Nintendo**: *Super Mario* (Mario, Luigi, Princess Peach, Toad, Toadette, Captain Toadette, Yoshi, Birdo, Wario, Bowser, Bowsette, Roy Koopa, Boo, Cat Boo, Goomba, Lakitu, Bullet Bill, Cheep Cheep, Piranha Plant, Bandit, Shy Guy, Shy Gal, Vivian, Geno, Mario and Cappy, Tanooki Mario, the mushroom), *Metroid* (Samus, Zero Suit Samus, Baby Metroid), *Kirby* (Kirby, Kirby Falcon, Kirby Game & Watch, Gooey, with HAL Laboratory), *F-Zero* (Blue Falcon), *Star Fox* (Arwing), *Game & Watch* (Mr. Game & Watch), *EarthBound* (Ness, Paula), *Animal Crossing* (Beau, Rover), *Splatoon* (Inkling), *StarTropics* (Mike Jones), *Xenoblade Chronicles* (Nia, with Monolith Soft)
- **The Pokémon Company** (Nintendo, Creatures, Game Freak): *Pokémon* (Pikachu, Charizard, Squirtle, Psyduck, Slowpoke, Lapras, Vaporeon, Dragonite, Lucario, Kecleon, Bronzor, Shuppet, Decidueye, MissingNo.)
- **Square Enix**: *Final Fantasy* (Vivi, Black Mage, White Mage, Red Mage, Boco the Chocobo, Cactuar, Celes, Locke, Figaro Merchant, Terra, Kefka, Ultros, Shadow, Freya Crescent, Kain, Rydia, Squall, Lest, Fujin, Mog), *Chrono Trigger* (Magus), *Secret of Mana* (Primm, Popoi), *Dragon Quest* (Slime), *Terranigma* (Ark), *Illusion of Gaia* (Will), *Soul Blazer* (Blazer), *Brain Lord* (Remeer), *Kingdom Hearts* (Sora, with Disney)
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
- **DreamWorks**: *Trolls* (Branch, Poppy); **Hasbro**: *Power Rangers*, *My Little Pony* (Pony); **Sanrio**: *Hello Kitty*, *Aggretsuko*; **Scholastic**: *Clifford*; **ABC**: *Bananas in Pyjamas*; **Bob Ross Inc.**: Bob Ross; **Cinemassacre**: *Angry Video Game Nerd*; **Brian Jacques**: *Redwall* (Matthias)
- Manga and anime, owned by their authors and publishers: *Dragon Ball* (Vegeta, Future Trunks: Bird Studio, Shueisha), *One Piece* (Luffy: Eiichiro Oda, Shueisha), *One-Punch Man* (Saitama: ONE, Shueisha), *Gintama* (Katsura: Hideaki Sorachi, Shueisha), *Naruto* (Naruto, Sasuke, Sakura, Kakashi, Gaara, Rock Lee, Might Guy, Zabuza, Jiraiya, Konohamaru: Masashi Kishimoto, Shueisha), *Sailor Moon* (Naoko Takeuchi, Kodansha)"""

LANGS = [("en", "English"), ("fr", "Français"), ("de", "Deutsch"), ("es", "Español"),
         ("it", "Italiano"), ("pt", "Português"), ("ja", "日本語")]

T = {
    "en": dict(
        high_h='Highlights',
        high=[
            '**10 stages** from Hyrule Field to the Pyramid of Power, each with its own weather, music, mid-boss and boss, up to Agahnim and Ganon. And **two hidden ones** behind their curtains',
            '**384 playable characters** across six universes, unlocked through feats or bought with red rupees',
            '**19 weapons**, the **Master Sword** and **14 passive items**, with their **fusions**',
            "**Progression between runs**: Kakariko shop, Great Fairy blessings, relics, colored auras, 4 difficulties and Ganon's seals",
            '**Online co-op for 2 to 4 players** and a **world leaderboard**, solo and co-op, with the **replay** of every run and **verified** scores',
            'A **Daily Challenge** on Hard or Hero: the same character, stage, Seals, relics and luck for everyone (no relic to win, every weapon open), with red rupee rewards for the top three',
            'Collection, Gallery and 62 trophies, 5 local profiles, online saves shared between devices',
            'Original SNES graphics, music and sounds, retro video filters, 7 languages',
            '**Windows, Linux, macOS, Android, retro handhelds (PortMaster) and the browser**',
        ],
        tagline="A survivors-like in the world of <b>A Link to the Past</b>: hold out against hordes of Hyrule's monsters.",
        status="alpha",
        what_h="What is it?",
        what="""**A Survivor to the Past** is an unofficial fan game made for fun. It mixes the formula of *survivors-like* games (your weapons attack on their own, the waves never stop, every level offers new powers) with the sprites, music and sounds of *The Legend of Zelda: A Link to the Past* (SNES, 1991).

Move Link through ever-growing hordes, pick up rupees to level up, choose one upgrade out of three, open the chests dropped by elites and evolve your weapons into their legendary forms. Each stage lasts about ten minutes: a mid-boss arrives at 4:30, the final boss at 9:30, and beating it opens the way out. Between runs, spend your rupees on permanent upgrades.""",
        feat_h="Features",
        feats=[
            "**10 stages** in the order of the original game — Hyrule Field, Desert of Mystery, Death Mountain, Hyrule Castle, Palace of Darkness, Swamp, Lost Woods, Thieves' Town, Frozen Lake and the Pyramid of Power — each with its own weather, music, mid-boss and final boss, up to Agahnim and Ganon",
            "**384 playable characters** in six universes — the hand-made cast (Link, Adult Link, Minish Link, Sonic, Zelda, Mario, Vivi, the *Clair Obscur: Expedition 33* party, Ganondorf, the very last one...) and more than 300 sprites from the *A Link to the Past Randomizer* community, each with its authors credited and up to four colors (blue mail, red mail, bunny). Some are unlocked by feats (enemies, bosses, levels, stages), others are bought with red rupees — each with a weapon and stats drawn from their own universe, and as many strengths as weaknesses so that none outclasses the others",
            'A rare **Bob-omb** that blows away every enemy on the map, and **breakable scenery** hiding rupees, hearts, fairies, the **Ice Arrow** that freezes every enemy, or a rare **Star** that makes you invincible',
            'Random **encounters**: a wandering champion waits somewhere, an arrow shows the way — beat it for a blessing, a special weapon upgrade or a relic you keep if you win',
            "A **thief Boo** that steals your rupees bit by bit — catch it to get them back",
            "The **Fortune Teller** after the final boss (chest game and double or nothing, on tarot cards) a **Witch** who sells potions for the whole run, and a **Weapon Merchant** at the start of a run (once the Lost Woods are won) who trades your starting weapon",
            "**19 weapons** (six of them won from mid-bosses) and the **Master Sword** for beating Ganon, each with its **fusion**, and **14 passive items** — 6 weapon slots and 6 item slots, so every choice matters",
            "**More than 30 enemy types** from Hyrule, **12 bosses** (a different one on every stage, with their attacks from the original game: Lanmola burrowing, Blind losing his head, Kholdstare's shell bursting...) and **elites** that drop chests",
            "**Progression between runs**: the Kakariko shop (permanent upgrades, up to the **Damaged Triforce** and its extra relic slot), the Great Fairy's blessings, a **relic** won on each stage, 4 **difficulties** and Ganon's **seals** to earn more rupees",
            "**Collection** (bestiary with animated cards, detailed cards for weapons, items and fusions) and a **Gallery** where Link walks among his trophies, weapons, figurines and the statues of unlocked characters; **Achievements** (62 bronze, silver and gold trophies, statistics); save export / import as a text code; red rupees also buy outfits, jukebox tracks and leaderboard titles",
            "**5 players** on the same computer, each with a name, an avatar and their own progress; a **score** for every run and **leaderboards**: best scores per stage, between the players at home and a **world top 100**, solo and co-op, with the build and a **replay** of every run, the podium of every stage at a glance, and scores **verified** by replaying each run",
            'A **Daily Challenge** on Hard or Hero: the same character, stage, Seals, relics and luck for everyone, only your purchases make a difference; red rupees for the top three and a Hall of Fame of medals; the **Legends of Hyrule** (solo) and **Knights of Hyrule** (co-op) for the stage record holders; five **Golden Frames** to win for your name',
            'A **score** that rewards beating the final boss quickly (up to +100 %) and winning without falling (50,000 to 250,000 points depending on the difficulty), with its breakdown for every run',
            '**Wanted** characters (more red rupees with the ones you play least, and a poster stamped **Captured** when you win with them) and the **Seal of Chance**, whose wheel draws one perk and one flaw for the run (spin it again if you like)',
            "**Replays**: watch any run on the leaderboards again, **co-op included** (following the player who created the room) — or one picked on the title screen — with speed control, pause and ±30 s jumps, and look at each player's full build",
            '**Online save**: link your devices with a code and your progress is combined on all of them (computer, Android, browser)',
            'Handy extras: search for a character or a shop item, a **performance mode** for modest machines (down to no damage numbers), controllers on Android and a **changelog** screen',
            "**Online co-op for 2 to 4 players** (computer, Android and browser): create a room and share its 4-letter code; everyone plays their own character and color, picks upgrades without pausing the others (protected for 10 seconds) and can revive fallen allies; enemies get tougher and more numerous with each player",
            "An **instruction booklet** in the style of the original one (PDF, in all 7 languages)",
            'Automatic attacks, or **manual aiming** at any time — keyboard, mouse or gamepad, and **every key can be remapped**',
            'Original SNES **graphics, music and sounds** of A Link to the Past',
            '**Retro video filters**: SNES, CRT, Scanlines, Game Boy Advance, Game Boy, plus a **4:3** mode — and matching **audio filters**',
            '**7 languages**: English, Français, Deutsch, Español, Italiano, Português, 日本語',
            'Home-made **Rust engine** (wgpu): thousands of enemies on screen, on Windows, Linux, macOS, **Android** and **in the browser**',
        ],
        evo_h="Weapons and evolutions",
        evo_cols=("Weapon", "+ Item", "Evolution (both at max level)"),
        shots_h="Screenshots",
        caps=dict(horde='A horde at 3:00', chars='Character select', mountain='Death Mountain: the Giant Lynel',
                  stages='Stage select', shop='Kakariko shop: permanent upgrades',
                  title="Title screen", levelup="Level up: choose 1 of 3", evolution="Evolution chest", replay="Watching a replay",
                  boss="Final boss: Ganon", options="Options (language, filters, volumes)", about="About"),
        filters_cap="Video filters: none · CRT / Game Boy Advance · Game Boy / Scanlines · CRT in 4:3",
        play_h="Play",
        play=f"""**Windows**: download the latest version from the [Releases page]({REPO}/releases/latest), extract the whole zip and launch `A Survivor to the Past.exe`. Windows may warn that the game is not signed: click *More info* → *Run anyway*. **Linux, macOS and handhelds** (PortMaster, experimental): same page, take the zip for your system and follow its `README.txt`. **Android** (phones and tablets, touch controls or a controller): same page, download the `.apk` and open it (allow installs from your browser); the game tells you when a new version is out: install the new `.apk` over the old one, your saves are kept. The game then **updates itself**: at launch it checks GitHub for a new version, downloads it in the background and installs it at the next launch (Options → Updates: Automatic / Ask me / Off). Your settings are kept and no personal data is sent: updates only contact GitHub, and the world leaderboard only contacts the game's website when you open it, play the Daily Challenge or publish a run (profile name and score).

**Browser**: [play directly on the website]({SITE}play/), nothing to install. It works best on a computer, in Chrome, Edge or Firefox, and your progress is saved in the browser. You can also build the game from source with [Rust](https://rustup.rs) (stable):""",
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
        high_h='Points forts',
        high=[
            "**10 stages** de la Plaine d'Hyrule à la Pyramide du Pouvoir, chacun avec sa météo, sa musique, son mini-boss et son boss, jusqu'à Agahnim et Ganon. Et **deux stages cachés** derrière leurs rideaux",
            '**384 personnages jouables** dans six univers, débloqués par des exploits ou achetés avec les rubis rouges',
            "**19 armes**, l'**Épée de légende** et **14 objets passifs**, avec leurs **fusions**",
            '**Progression entre les parties** : boutique de Cocorico, bénédictions de la Grande Fée, reliques, auras de couleur, 4 difficultés et sceaux de Ganon',
            '**Coop en ligne de 2 à 4 joueurs** et **classement mondial**, en solo et en coop, avec le **replay** de chaque partie et des scores **vérifiés**',
            "Un **Défi du jour** en Difficile ou en Héros : même personnage, même stage, mêmes Sceaux, mêmes reliques et même hasard pour tous (aucune relique à gagner, toutes les armes ouvertes), avec des rubis rouges pour les trois premiers",
            'Recueil, Galerie et 62 trophées, 5 profils locaux, sauvegarde en ligne partagée entre appareils',
            "Graphismes, musiques et sons SNES d'origine, filtres vidéo rétro, 7 langues",
            '**Windows, Linux, macOS, Android, consoles rétro portables (PortMaster) et navigateur**',
        ],
        tagline="Un survivors-like dans l'univers de <b>A Link to the Past</b> : tenez face aux hordes de monstres d'Hyrule.",
        status="alpha",
        what_h="Qu'est-ce que c'est ?",
        what="""**A Survivor to the Past** est un fan game non officiel, fait pour le plaisir. Il mélange la formule des *survivors-like* (vos armes attaquent seules, les vagues ne s'arrêtent jamais, chaque niveau apporte de nouveaux pouvoirs) avec les sprites, musiques et sons de *The Legend of Zelda: A Link to the Past* (Super Nintendo, 1991).

Guidez Link au milieu de hordes toujours plus grandes, ramassez des rubis pour monter de niveau, choisissez une amélioration parmi trois, ouvrez les coffres lâchés par les élites et faites évoluer vos armes vers leurs formes légendaires. Chaque stage dure une dizaine de minutes : un boss intermédiaire arrive à 4:30, le boss final à 9:30, et le vaincre ouvre la sortie. Entre deux parties, dépensez vos rubis en améliorations permanentes.""",
        feat_h="Contenu",
        feats=[
            "**10 stages** dans l'ordre du jeu d'origine — Plaine d'Hyrule, Désert du Mystère, Montagne de la Mort, Château d'Hyrule, Palais des Ténèbres, Grand Marais, Bois Perdus, Village des Voleurs, Lac gelé et Pyramide de la Puissance — chacun avec sa météo, sa musique, son boss intermédiaire et son boss final, jusqu'à Agahnim et Ganon",
            "**384 personnages jouables** dans six univers — la troupe faite main (Link, Link Adulte, Link Minish, Sonic, Zelda, Mario, Vivi, l'équipe de *Clair Obscur: Expedition 33*, Ganondorf, le tout dernier...) et plus de 300 sprites de la communauté du *A Link to the Past Randomizer*, chacun crédité à ses auteurs, avec jusqu'à quatre couleurs (cotte bleue, cotte rouge, lapin). Certains se débloquent par des exploits (ennemis, boss, niveaux, stages), d'autres s'achètent en rubis rouges — chacun avec une arme et des stats tirées de son univers, et autant d\'atouts que de défauts pour qu\'aucun n\'écrase les autres",
            "Une **Bob-omb** rare qui souffle tous les ennemis de la carte, et un **décor cassable** qui cache rubis, cœurs, fées, la **Flèche de glace** qui gèle tous les ennemis ou une **Étoile** rare qui rend invincible",
            "Des **rencontres** aléatoires : un champion errant attend quelque part, une flèche indique où aller — battez-le pour une bénédiction, une amélioration spéciale d'arme ou une relique gardée si vous gagnez",
            "Un **Boo voleur** qui vous vole peu à peu vos rubis — rattrapez-le pour les récupérer",
            "La **diseuse de bonne aventure** après le boss final (jeu des coffres et quitte ou double, en cartes de tarot) une **sorcière** qui vend des potions pour toute la partie et un **marchand d'armes** en début de partie (une fois les Bois Perdus gagnés) qui échange votre arme de départ",
            "**19 armes** (dont six gagnées sur les boss intermédiaires) et la **Master Sword** en battant Ganon, chacune avec sa **fusion**, et **14 objets passifs** — 6 emplacements d'armes et 6 d'objets : chaque choix compte",
            "**Plus de 30 types d'ennemis** d'Hyrule, **12 boss** (un différent à chaque stage, avec leurs attaques du jeu original : Lanmola qui s'enfouit, Blind qui perd la tête, la carapace de Kholdstare qui éclate...) et des **élites** qui lâchent des coffres",
            '**Progression entre les parties** : la boutique de Cocorico (améliorations permanentes, jusqu\'à la **Triforce endommagée** et son emplacement de relique en plus), les bénédictions de la Grande Fée, une **relique** gagnée sur chaque stage, 4 **difficultés** et les **sceaux** de Ganon pour gagner plus de rubis',
            "**Recueil** (bestiaire aux fiches animées, fiches détaillées des armes, objets et fusions) et **Galerie** où Link se promène parmi ses trophées, armes, figurines et les statues des personnages débloqués ; **Exploits** (62 trophées de bronze, d'argent et d'or, statistiques) ; export / import de la sauvegarde sous forme de code texte ; les rubis rouges achètent aussi des tenues, des musiques et des titres pour le classement",
            "**5 joueurs** sur le même ordinateur, chacun avec son nom, son avatar et sa progression ; un **score** à chaque partie et des **classements** : meilleurs scores par stage, entre les joueurs de la maison et **top 100 mondial**, en solo et en coop, avec l'équipement et le **replay** de chaque partie, le podium de chaque stage d'un coup d'œil, et des scores **vérifiés** en rejouant chaque partie",
            "Un **Défi du jour** en Difficile ou en Héros : même personnage, même stage, mêmes Sceaux, mêmes reliques et même hasard pour tous, seuls vos achats font la différence ; des rubis rouges pour les trois premiers et un Palmarès des médailles ; les **Légendes d'Hyrule** (solo) et les **Chevaliers d'Hyrule** (coop) pour les records des stages ; cinq **Cadres dorés** à gagner pour votre nom",
            "Un **score** qui récompense un boss final vaincu vite (jusqu'à +100 %) et une victoire sans chute (de 50 000 à 250 000 points selon la difficulté), avec son détail pour chaque partie",
            'Les **Avis de recherche** (plus de rubis rouges avec les personnages que vous jouez le moins, et une affiche tamponnée **Capturé** quand vous gagnez avec eux) et le **Sceau du hasard**, dont la roue tire un atout et un défaut pour la partie (relancez-la si le cœur vous en dit)',
            "Les **replays** : revoyez n'importe quelle partie des classements, **coop comprise** (en suivant le joueur qui a créé la salle) — ou choisie sur l'écran titre — avec vitesse, pause et sauts de ±30 s, et consultez l'équipement complet de chaque joueur",
            'La **sauvegarde en ligne** : liez vos appareils avec un code et votre progression est réunie sur chacun (ordinateur, Android, navigateur)',
            "Des petits plus : recherche d'un personnage ou d'un article de boutique, un **mode performances** pour les machines modestes (jusqu'à sans chiffres de dégâts), les manettes sur Android et un écran des **Nouveautés**",
            "**Coop en ligne de 2 à 4 joueurs** (ordinateur, Android et navigateur) : créez une salle et partagez son code de 4 lettres ; chacun joue son personnage et sa couleur, choisit ses améliorations sans mettre les autres en pause (protégé 10 secondes) et peut relever un allié à terre ; les ennemis sont plus coriaces et plus nombreux à chaque joueur",
            "Un **livret d'instructions** à la manière de celui d'origine (PDF, dans les 7 langues)",
            'Attaques automatiques, ou **visée manuelle** à tout moment — clavier, souris ou manette, et **toutes les touches sont reconfigurables**',
            '**Graphismes, musiques et sons** originaux de A Link to the Past sur SNES',
            '**Filtres vidéo rétro** : SNES, CRT, Scanlines, Game Boy Advance, Game Boy, plus un mode **4:3** — et des **filtres audio** assortis',
            '**7 langues** : English, Français, Deutsch, Español, Italiano, Português, 日本語',
            "**Moteur maison en Rust** (wgpu) : des milliers d'ennemis à l'écran, sur Windows, Linux, macOS, **Android** et **dans le navigateur**",
        ],
        evo_h="Armes et évolutions",
        evo_cols=("Arme", "+ Objet", "Évolution (les deux au niveau max)"),
        shots_h="Captures d'écran",
        caps=dict(horde='Une horde à 3:00', chars='Choix du personnage', mountain='Montagne de la Mort : le Lynel géant',
                  stages='Choix du stage', shop='Boutique de Cocorico : améliorations permanentes',
                  title="Écran titre", levelup="Niveau supérieur : 1 choix parmi 3", evolution="Coffre d'évolution", replay="Revoir une partie",
                  boss="Boss final : Ganon", options="Options (langue, filtres, volumes)", about="À propos"),
        filters_cap="Filtres vidéo : aucun · CRT / Game Boy Advance · Game Boy / Scanlines · CRT en 4:3",
        play_h="Jouer",
        play=f"""**Windows** : téléchargez la dernière version sur la [page des versions]({REPO}/releases/latest), extrayez tout le zip et lancez `A Survivor to the Past.exe`. Windows peut prévenir que le jeu n'est pas signé : cliquez sur *Informations complémentaires* → *Exécuter quand même*. **Linux, macOS et consoles portables** (PortMaster, expérimental) : même page, prenez le zip de votre système et suivez son `README.txt`. **Android** (téléphones et tablettes, commandes tactiles ou manette) : même page, téléchargez le fichier `.apk` et ouvrez-le (autorisez l'installation depuis votre navigateur) ; le jeu vous prévient quand une nouvelle version sort : installez le nouvel `.apk` par-dessus l'ancien, vos sauvegardes sont gardées. Ensuite, le jeu **se met à jour tout seul** : au lancement, il vérifie sur GitHub s'il existe une nouvelle version, la télécharge en arrière-plan et l'installe au lancement suivant (Options → Mises à jour : Automatiques / Me demander / Non). Vos réglages sont conservés et aucune donnée personnelle n'est envoyée : les mises à jour ne contactent que GitHub, et le classement mondial ne contacte le site du jeu que lorsque vous l'ouvrez, jouez le Défi du jour ou publiez une partie (nom du profil et score).

**Navigateur** : [jouez directement sur le site]({SITE}play/), sans rien installer. Idéal sur ordinateur, dans Chrome, Edge ou Firefox ; votre progression est enregistrée dans le navigateur. Vous pouvez aussi compiler le jeu depuis les sources avec [Rust](https://rustup.rs) (stable) :""",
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
        high_h='Highlights',
        high=[
            '**10 Stages** von der Hyrule-Ebene bis zur Pyramide der Macht, jede mit eigenem Wetter, eigener Musik, Zwischenboss und Boss, bis zu Agahnim und Ganon. Und **zwei versteckte** hinter ihren Vorhängen',
            '**384 spielbare Figuren** aus sechs Universen, freigeschaltet durch Erfolge oder mit roten Rubinen gekauft',
            '**19 Waffen**, das **Master-Schwert** und **14 passive Gegenstände**, mit ihren **Fusionen**',
            '**Fortschritt zwischen den Läufen**: Laden in Kakariko, Segen der Großen Fee, Relikte, farbige Auren, 4 Schwierigkeitsgrade und Ganons Siegel',
            '**Online-Koop für 2 bis 4 Spieler** und eine **Weltrangliste**, solo und im Koop, mit der **Wiederholung** jeder Runde und **geprüften** Punktzahlen',
            'Eine **Tagesaufgabe** auf Schwer oder Held: gleiche Figur, Stage, Siegel, Relikte und gleiches Glück für alle (kein Relikt zu gewinnen, alle Waffen offen), mit roten Rubinen für die ersten drei',
            'Sammlung, Galerie und 62 Trophäen, 5 lokale Profile, Online-Spielstand für mehrere Geräte',
            'Originale SNES-Grafik, -Musik und -Sounds, Retro-Videofilter, 7 Sprachen',
            '**Windows, Linux, macOS, Android, Retro-Handhelds (PortMaster) und Browser**',
        ],
        tagline="Ein Survivors-like in der Welt von <b>A Link to the Past</b>: Halte den Monsterhorden Hyrules stand.",
        status="alpha",
        what_h="Worum geht es?",
        what="""**A Survivor to the Past** ist ein inoffizielles Fan-Spiel, aus Spaß gemacht. Es verbindet das Prinzip der *Survivors-likes* (deine Waffen greifen von selbst an, die Wellen hören nie auf, jede Stufe bringt neue Kräfte) mit den Sprites, der Musik und den Klängen von *The Legend of Zelda: A Link to the Past* (SNES, 1991).

Steuere Link durch immer größere Horden, sammle Rubine, um aufzusteigen, wähle eine von drei Verbesserungen, öffne die Truhen der Elite-Gegner und entwickle deine Waffen zu ihren legendären Formen. Jede Stage dauert etwa zehn Minuten: Bei 4:30 kommt ein Zwischenboss, bei 9:30 der Endboss, und sein Sieg öffnet den Ausgang. Zwischen den Runden gibst du deine Rubine für dauerhafte Verbesserungen aus.""",
        feat_h="Inhalt",
        feats=[
            "**10 Stages** in der Reihenfolge des Originals — Hyrule-Ebene, Wüste der Mysterien, Todesberg, Schloss Hyrule, Palast der Finsternis, Sumpf, Verlorene Wälder, Diebesdorf, Gefrorener See und Pyramide der Macht — jede mit eigenem Wetter, eigener Musik, Zwischen- und Endboss, bis zu Agahnim und Ganon",
            "**384 spielbare Figuren** in sechs Welten — die handgemachte Truppe (Link, Erwachsener Link, Minish-Link, Sonic, Zelda, Mario, Vivi, die Truppe aus *Clair Obscur: Expedition 33*, Ganondorf als Allerletzter...) und über 300 Sprites der *A Link to the Past Randomizer*-Community, jeweils mit Nennung der Autoren und bis zu vier Farben (blaues Kettenhemd, rotes Kettenhemd, Hase). Manche werden durch Erfolge freigeschaltet (Gegner, Bosse, Level, Stages), andere mit roten Rubinen gekauft — jede mit Waffe und Werten aus ihrem eigenen Universum und gleich vielen Stärken wie Schwächen, damit keine die anderen übertrifft",
            'Ein seltener **Bob-omb**, der alle Gegner auf der Karte wegsprengt, und **zerstörbare Umgebung** mit Rubinen, Herzen, Feen, dem **Eispfeil**, der alle Gegner einfriert, oder einem seltenen **Stern**, der unbesiegbar macht',
            'Zufällige **Begegnungen**: Ein wandernder Champion wartet irgendwo, ein Pfeil zeigt den Weg — besiege ihn für einen Segen, eine Spezialverbesserung oder ein Relikt, das bleibt, wenn du gewinnst',
            "Ein **diebischer Boo**, der dir nach und nach Rubine stiehlt — fang ihn, um sie zurückzubekommen",
            "Die **Wahrsagerin** nach dem Endboss (Truhenspiel und doppelt oder nichts, auf Tarotkarten) eine **Hexe**, die Tränke für den ganzen Lauf verkauft, und ein **Waffenhändler** zu Beginn der Runde (sobald die Verlorenen Wälder gewonnen sind), der deine Startwaffe tauscht",
            "**19 Waffen** (sechs davon von Zwischenbossen erbeutet) und das **Master-Schwert** für den Sieg über Ganon, jede mit ihrer **Fusion**, und **14 passive Gegenstände** — 6 Waffen- und 6 Gegenstandsplätze, jede Wahl zählt",
            "**Über 30 Gegnertypen** aus Hyrule, **12 Bosse** (in jeder Stage ein anderer, mit ihren Angriffen aus dem Original: Lanmola gräbt sich ein, Blind verliert den Kopf, Kholdstares Panzer zerspringt...) und **Elite-Gegner**, die Truhen fallen lassen",
            '**Fortschritt zwischen den Runden**: der Laden von Kakariko (dauerhafte Verbesserungen, bis zum **beschädigten Triforce** mit einem Reliktplatz mehr), die Segen der Großen Fee, eine **Reliquie** pro Stage, 4 **Schwierigkeitsgrade** und Ganons **Siegel** für mehr Rubine',
            "**Sammlung** (Bestiarium mit animierten Karten, ausführliche Karten zu Waffen, Gegenständen und Fusionen) und eine **Galerie**, in der Link zwischen seinen Trophäen, Waffen, Figuren und den Statuen der freigeschalteten Figuren umhergeht; **Erfolge** (62 Trophäen in Bronze, Silber und Gold, Statistiken); Export / Import des Spielstands als Textcode; rote Rubine kaufen auch Outfits, Musikstücke und Titel für die Rangliste",
            "**5 Spieler** auf demselben Computer, jeder mit Namen, Avatar und eigenem Fortschritt; eine **Punktzahl** für jede Runde und **Ranglisten**: Bestwerte pro Stage, unter den Spielern zu Hause und eine **Welt-Top-100**, solo und im Koop, mit der Ausrüstung und einer **Wiederholung** jeder Runde, dem Podest jeder Stage auf einen Blick und Punktzahlen, die durch erneutes Abspielen jeder Runde **geprüft** werden",
            'Eine **Tagesaufgabe** auf Schwer oder Held: gleiche Figur, Stage, Siegel, Relikte und gleiches Glück für alle, nur deine Käufe machen den Unterschied; rote Rubine für die ersten drei und eine Ruhmeshalle der Medaillen; die **Legenden Hyrules** (Solo) und die **Ritter Hyrules** (Koop) für die Stage-Rekordhalter; fünf **Goldrahmen** für deinen Namen',
            'Ein **Punktestand**, der einen schnell besiegten Endboss (bis zu +100 %) und einen Sieg ohne Sturz (50.000 bis 250.000 Punkte je nach Schwierigkeit) belohnt, mit der Aufschlüsselung für jede Runde',
            '**Steckbriefe** (mehr rote Rubine mit den Figuren, die du am wenigsten spielst, und ein mit **Gefasst** gestempeltes Plakat, wenn du mit ihnen gewinnst) und das **Siegel des Zufalls**, dessen Glücksrad für die Runde einen Vorteil und einen Nachteil zieht (noch einmal drehen, wenn du willst)',
            '**Wiederholungen**: Sieh dir jede Runde der Ranglisten noch einmal an, **auch im Koop** (aus Sicht des Spielers, der den Raum erstellt hat) — oder eine auf dem Titelbildschirm gewählte — mit Tempo, Pause und Sprüngen von ±30 s, und sieh dir die komplette Ausrüstung jedes Spielers an',
            '**Online-Spielstand**: Verknüpfe deine Geräte mit einem Code, und dein Fortschritt wird auf allen zusammengeführt (Computer, Android, Browser)',
            'Praktische Extras: Suche nach einer Figur oder einem Ladenartikel, ein **Leistungsmodus** für schwächere Geräte (bis hin zu ohne Schadenszahlen), Controller unter Android und ein Bildschirm mit den **Änderungen**',
            "**Online-Koop für 2 bis 4 Spieler** (Computer, Android und Browser): einen Raum erstellen und seinen Code aus 4 Buchstaben teilen; jeder spielt seine eigene Figur und Farbe, wählt Verbesserungen, ohne die anderen anzuhalten (10 Sekunden geschützt), und kann gefallene Mitspieler wiederbeleben; mit jedem Spieler werden die Gegner zäher und zahlreicher",
            "Eine **Spielanleitung** im Stil des Originalhefts (PDF, in allen 7 Sprachen)",
            'Automatische Angriffe oder jederzeit **manuelles Zielen** — Tastatur, Maus oder Controller, und **alle Tasten sind frei belegbar**',
            'Originale SNES-**Grafiken, Musik und Sounds** aus A Link to the Past',
            '**Retro-Videofilter**: SNES, CRT, Scanlines, Game Boy Advance, Game Boy, dazu ein **4:3**-Modus — und passende **Audiofilter**',
            '**7 Sprachen**: English, Français, Deutsch, Español, Italiano, Português, 日本語',
            'Eigene **Rust-Engine** (wgpu): Tausende Gegner auf dem Bildschirm, unter Windows, Linux, macOS, **Android** und **im Browser**',
        ],
        evo_h="Waffen und Entwicklungen",
        evo_cols=("Waffe", "+ Gegenstand", "Entwicklung (beide auf Höchststufe)"),
        shots_h="Bilder",
        caps=dict(horde='Eine Horde bei 3:00', chars='Figurenauswahl', mountain='Todesberg: der Riesen-Lynel',
                  stages='Stage-Auswahl', shop='Laden von Kakariko: dauerhafte Verbesserungen',
                  title="Titelbildschirm", levelup="Stufenaufstieg: 1 aus 3 wählen", evolution="Entwicklungstruhe", replay="Eine Wiederholung ansehen",
                  boss="Endboss: Ganon", options="Optionen (Sprache, Filter, Lautstärke)", about="Über das Spiel"),
        filters_cap="Videofilter: keiner · CRT / Game Boy Advance · Game Boy / Scanlines · CRT in 4:3",
        play_h="Spielen",
        play=f"""**Windows**: Lade die neueste Version von der [Release-Seite]({REPO}/releases/latest) herunter, entpacke das ganze Zip und starte `A Survivor to the Past.exe`. Windows warnt eventuell, dass das Spiel nicht signiert ist: Klicke auf *Weitere Informationen* → *Trotzdem ausführen*. **Linux, macOS und Handhelds** (PortMaster, experimentell): gleiche Seite, nimm das Zip für dein System und folge seiner `README.txt`. **Android** (Smartphones und Tablets, Touch-Steuerung oder Controller): gleiche Seite, lade die `.apk` herunter und öffne sie (erlaube Installationen aus deinem Browser); das Spiel meldet neue Versionen: installiere die neue `.apk` über die alte, deine Spielstände bleiben erhalten. Danach **aktualisiert sich das Spiel selbst**: Beim Start prüft es auf GitHub, ob es eine neue Version gibt, lädt sie im Hintergrund herunter und installiert sie beim nächsten Start (Optionen → Updates: Automatisch / Nachfragen / Aus). Deine Einstellungen bleiben erhalten und es werden keine persönlichen Daten gesendet: Updates kontaktieren nur GitHub, und die Weltrangliste kontaktiert die Website des Spiels nur, wenn du sie öffnest, die Tagesaufgabe spielst oder eine Runde veröffentlichst (Profilname und Punktzahl).

**Browser**: [direkt auf der Website spielen]({SITE}play/), ohne Installation. Am besten am Computer, in Chrome, Edge oder Firefox; dein Fortschritt wird im Browser gespeichert. Du kannst das Spiel auch mit [Rust](https://rustup.rs) (stable) aus dem Quellcode bauen:""",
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
        high_h='Lo más destacado',
        high=[
            '**10 niveles**, de la Llanura de Hyrule a la Pirámide del Poder, cada uno con su clima, su música, su minijefe y su jefe, hasta Agahnim y Ganon. Y **dos ocultos** tras sus telones',
            '**384 personajes jugables** de seis universos, desbloqueados con hazañas o comprados con rupias rojas',
            '**19 armas**, la **Espada Maestra** y **14 objetos pasivos**, con sus **fusiones**',
            '**Progresión entre partidas**: tienda de Kakariko, bendiciones de la Gran Hada, reliquias, auras de colores, 4 dificultades y los sellos de Ganon',
            '**Cooperativo en línea de 2 a 4 jugadores** y **clasificación mundial**, en solitario y en cooperativo, con la **repetición** de cada partida y puntuaciones **verificadas**',
            'Un **Reto del día** en Difícil o Héroe: mismo personaje, nivel, Sellos, reliquias y suerte para todos (ninguna reliquia que ganar, todas las armas abiertas), con rupias rojas para los tres primeros',
            'Colección, Galería y 62 trofeos, 5 perfiles locales, partida en línea compartida entre dispositivos',
            'Gráficos, música y sonidos originales de SNES, filtros de vídeo retro, 7 idiomas',
            '**Windows, Linux, macOS, Android, portátiles retro (PortMaster) y navegador**',
        ],
        tagline="Un survivors-like en el mundo de <b>A Link to the Past</b>: resiste a las hordas de monstruos de Hyrule.",
        status="alpha",
        what_h="¿Qué es?",
        what="""**A Survivor to the Past** es un fangame no oficial, hecho por diversión. Mezcla la fórmula de los *survivors-like* (tus armas atacan solas, las oleadas nunca se detienen, cada nivel trae nuevos poderes) con los sprites, la música y los sonidos de *The Legend of Zelda: A Link to the Past* (Super Nintendo, 1991).

Guía a Link entre hordas cada vez más grandes, recoge rupias para subir de nivel, elige una mejora entre tres, abre los cofres que sueltan las élites y haz evolucionar tus armas a sus formas legendarias. Cada fase dura unos diez minutos: un jefe intermedio llega a los 4:30, el jefe final a los 9:30, y vencerlo abre la salida. Entre partidas, gasta tus rupias en mejoras permanentes.""",
        feat_h="Contenido",
        feats=[
            "**10 fases** en el orden del juego original — Llanura de Hyrule, Desierto del Misterio, Montaña de la Muerte, Castillo de Hyrule, Palacio de la Oscuridad, Pantano, Bosque Perdido, Aldea de los Ladrones, Lago helado y Pirámide del Poder — cada una con su clima, su música, su jefe intermedio y su jefe final, hasta Agahnim y Ganon",
            "**384 personajes jugables** en seis universos — el elenco hecho a mano (Link, Link Adulto, Link Minish, Sonic, Zelda, Mario, Vivi, el grupo de *Clair Obscur: Expedition 33*, Ganondorf, el último de todos...) y más de 300 sprites de la comunidad del *A Link to the Past Randomizer*, cada uno con sus autores en los créditos y hasta cuatro colores (malla azul, malla roja, conejo). Unos se desbloquean con hazañas (enemigos, jefes, niveles, stages), otros se compran con rupias rojas — cada uno con un arma y estadísticas sacadas de su universo, y tantas ventajas como defectos para que ninguno aplaste a los demás",
            'Una **Bob-omb** rara que barre a todos los enemigos del mapa, y **decorado destructible** que esconde rupias, corazones, hadas, la **Flecha de hielo** que congela a todos los enemigos o una rara **Estrella** que te hace invencible',
            '**Encuentros** aleatorios: un campeón errante espera en algún lugar y una flecha indica el camino — derrótalo para obtener una bendición, una mejora especial de arma o una reliquia que conservas si ganas',
            "Un **Boo ladrón** que te roba rupias poco a poco — atrápalo para recuperarlas",
            "La **adivina** tras el jefe final (juego de cofres y doble o nada, en cartas de tarot) una **bruja** que vende pociones para toda la partida y un **mercader de armas** al empezar (una vez ganado el Bosque Perdido) que cambia tu arma inicial",
            "**19 armas** (seis de ellas ganadas a los jefes intermedios) y la **Espada Maestra** al vencer a Ganon, cada una con su **fusión**, y **14 objetos pasivos** — 6 huecos de armas y 6 de objetos: cada elección cuenta",
            "**Más de 30 tipos de enemigos** de Hyrule, **12 jefes** (uno distinto en cada fase, con sus ataques del juego original: Lanmola que se entierra, Blind que pierde la cabeza, el caparazón de Kholdstare que estalla...) y **élites** que sueltan cofres",
            '**Progresión entre partidas**: la tienda de Kakariko (mejoras permanentes, hasta la **Trifuerza dañada** y su ranura de reliquia extra), las bendiciones de la Gran Hada, una **reliquia** por fase, 4 **dificultades** y los **sellos** de Ganon para ganar más rupias',
            "**Colección** (bestiario con fichas animadas, fichas detalladas de armas, objetos y fusiones) y una **Galería** donde Link pasea entre sus trofeos, armas, figuras y las estatuas de los personajes desbloqueados; **Logros** (62 trofeos de bronce, plata y oro, estadísticas); exportar / importar la partida como código de texto; las rupias rojas también compran trajes, músicas y títulos para la clasificación",
            "**5 jugadores** en el mismo ordenador, cada uno con su nombre, su avatar y su progreso; una **puntuación** en cada partida y **clasificaciones**: mejores puntuaciones por fase, entre los jugadores de casa y un **top 100 mundial**, en solitario y en cooperativo, con el equipo y la **repetición** de cada partida, el podio de cada fase de un vistazo y puntuaciones **verificadas** volviendo a jugar cada partida",
            'Un **Reto del día** en Difícil o Héroe: mismo personaje, fase, Sellos, reliquias y suerte para todos, solo tus compras marcan la diferencia; rupias rojas para los tres primeros y un Palmarés de medallas; las **Leyendas de Hyrule** (solitario) y los **Caballeros de Hyrule** (cooperativo) para los récords de las fases; cinco **Marcos dorados** que ganar para tu nombre',
            'Una **puntuación** que premia vencer rápido al jefe final (hasta +100 %) y ganar sin caer (de 50 000 a 250 000 puntos según la dificultad), con su desglose en cada partida',
            'Los personajes **Se busca** (más rupias rojas con los que menos juegas, y un cartel sellado **Capturado** cuando ganas con ellos) y el **Sello del azar**, cuya ruleta sortea una ventaja y un defecto para la partida (vuelve a girarla si quieres)',
            '**Repeticiones**: vuelve a ver cualquier partida de las clasificaciones, **cooperativo incluido** (siguiendo al jugador que creó la sala) — o una elegida en la pantalla de título — con velocidad, pausa y saltos de ±30 s, y consulta el equipo completo de cada jugador',
            '**Guardado en línea**: vincula tus dispositivos con un código y tu progreso se combina en todos (ordenador, Android, navegador)',
            'Pequeños extras: búsqueda de un personaje o de un artículo de la tienda, un **modo rendimiento** para equipos modestos (hasta sin cifras de daño), mandos en Android y una pantalla de **Novedades**',
            "**Cooperativo en línea de 2 a 4 jugadores** (ordenador, Android y navegador): crea una sala y comparte su código de 4 letras; cada uno juega con su personaje y su color, elige mejoras sin pausar a los demás (protegido 10 segundos) y puede reanimar a un aliado caído; los enemigos son más duros y numerosos con cada jugador",
            "Un **manual de instrucciones** al estilo del original (PDF, en los 7 idiomas)",
            'Ataques automáticos o **apuntado manual** en cualquier momento — teclado, ratón o mando, y **todas las teclas se pueden reasignar**',
            '**Gráficos, música y sonidos** originales de A Link to the Past en SNES',
            '**Filtros de vídeo retro**: SNES, CRT, Scanlines, Game Boy Advance, Game Boy, más un modo **4:3** — y **filtros de audio** a juego',
            '**7 idiomas**: English, Français, Deutsch, Español, Italiano, Português, 日本語',
            '**Motor propio en Rust** (wgpu): miles de enemigos en pantalla, en Windows, Linux, macOS, **Android** y **en el navegador**',
        ],
        evo_h="Armas y evoluciones",
        evo_cols=("Arma", "+ Objeto", "Evolución (ambos al nivel máximo)"),
        shots_h="Capturas",
        caps=dict(horde='Una horda a los 3:00', chars='Selección de personaje', mountain='Montaña de la Muerte: el Lynel gigante',
                  stages='Selección de fase', shop='Tienda de Kakariko: mejoras permanentes',
                  title="Pantalla de título", levelup="Subida de nivel: elige 1 de 3", evolution="Cofre de evolución", replay="Viendo una repetición",
                  boss="Jefe final: Ganon", options="Opciones (idioma, filtros, volumen)", about="Acerca de"),
        filters_cap="Filtros de vídeo: ninguno · CRT / Game Boy Advance · Game Boy / Scanlines · CRT en 4:3",
        play_h="Jugar",
        play=f"""**Windows**: descarga la última versión en la [página de versiones]({REPO}/releases/latest), extrae todo el zip y ejecuta `A Survivor to the Past.exe`. Windows puede avisar de que el juego no está firmado: haz clic en *Más información* → *Ejecutar de todas formas*. **Linux, macOS y portátiles** (PortMaster, experimental): misma página, elige el zip de tu sistema y sigue su `README.txt`. **Android** (móviles y tabletas, controles táctiles o mando): misma página, descarga el `.apk` y ábrelo (permite instalar desde tu navegador); el juego te avisa cuando sale una nueva versión: instala el nuevo `.apk` encima del anterior, tus partidas se conservan. Después, el juego **se actualiza solo**: al iniciarse comprueba en GitHub si hay una versión nueva, la descarga en segundo plano y la instala en el siguiente inicio (Opciones → Actualizaciones: Automáticas / Preguntar / No). Tus ajustes se conservan y no se envía ningún dato personal: las actualizaciones solo contactan con GitHub, y la clasificación mundial solo contacta con la web del juego cuando la abres, juegas el Reto del día o publicas una partida (nombre del perfil y puntuación).

**Navegador**: [juega directamente en la web]({SITE}play/), sin instalar nada. Funciona mejor en ordenador, en Chrome, Edge o Firefox, y tu progreso se guarda en el navegador. También puedes compilar el juego desde el código fuente con [Rust](https://rustup.rs) (stable):""",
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
        high_h='In breve',
        high=[
            '**10 stage** dalla Piana di Hyrule alla Piramide del Potere, ognuno con il suo meteo, la sua musica, il suo miniboss e il suo boss, fino ad Agahnim e Ganon. E **due nascosti** dietro i loro sipari',
            '**384 personaggi giocabili** da sei universi, sbloccati con le imprese o comprati con le rupie rosse',
            '**19 armi**, la **Spada Suprema** e **14 oggetti passivi**, con le loro **fusioni**',
            '**Progressione tra le partite**: negozio di Calbarico, benedizioni della Grande Fata, reliquie, aure colorate, 4 difficoltà e i sigilli di Ganon',
            '**Cooperativa online da 2 a 4 giocatori** e **classifica mondiale**, in singolo e in cooperativa, con il **replay** di ogni partita e punteggi **verificati**',
            'Una **Sfida del giorno** a Difficile o Eroe: stesso personaggio, stage, Sigilli, reliquie e fortuna per tutti (nessuna reliquia da vincere, tutte le armi aperte), con rupie rosse per i primi tre',
            'Collezione, Galleria e 62 trofei, 5 profili locali, salvataggio online condiviso tra dispositivi',
            'Grafica, musica e suoni originali SNES, filtri video retrò, 7 lingue',
            '**Windows, Linux, macOS, Android, console portatili retrò (PortMaster) e browser**',
        ],
        tagline="Un survivors-like nel mondo di <b>A Link to the Past</b>: resisti alle orde di mostri di Hyrule.",
        status="alpha",
        what_h="Che cos'è?",
        what="""**A Survivor to the Past** è un fan game non ufficiale, fatto per divertimento. Unisce la formula dei *survivors-like* (le tue armi attaccano da sole, le ondate non finiscono mai, ogni livello porta nuovi poteri) agli sprite, alle musiche e ai suoni di *The Legend of Zelda: A Link to the Past* (Super Nintendo, 1991).

Guida Link tra orde sempre più grandi, raccogli rupie per salire di livello, scegli un potenziamento su tre, apri i forzieri lasciati dalle élite e fai evolvere le tue armi nelle loro forme leggendarie. Ogni stage dura una decina di minuti: un boss intermedio arriva a 4:30, il boss finale a 9:30, e sconfiggerlo apre l'uscita. Tra una partita e l'altra, spendi le rupie in potenziamenti permanenti.""",
        feat_h="Contenuti",
        feats=[
            "**10 stage** nell'ordine del gioco originale — Piana di Hyrule, Deserto del Mistero, Montagna della Morte, Castello di Hyrule, Palazzo delle Tenebre, Palude, Boschi Perduti, Villaggio dei Ladri, Lago ghiacciato e Piramide del Potere — ognuno con il suo meteo, la sua musica, il suo boss intermedio e il suo boss finale, fino ad Agahnim e Ganon",
            "**384 personaggi giocabili** in sei universi — il cast fatto a mano (Link, Link Adulto, Link Minish, Sonic, Zelda, Mario, Vivi, la squadra di *Clair Obscur: Expedition 33*, Ganondorf, l'ultimo di tutti...) e più di 300 sprite della comunità del *A Link to the Past Randomizer*, ognuno con i suoi autori nei crediti e fino a quattro colori (maglia blu, maglia rossa, coniglio). Alcuni si sbloccano con le imprese (nemici, boss, livelli, stage), altri si comprano con le rupie rosse — ognuno con un'arma e statistiche prese dal suo universo, e tanti pregi quanti difetti perché nessuno schiacci gli altri",
            "Una **Bob-omb** rara che spazza via tutti i nemici della mappa, e **scenari distruttibili** che nascondono rupie, cuori, fate, la **Freccia di ghiaccio** che congela tutti i nemici o una rara **Stella** che rende invincibili",
            '**Incontri** casuali: un campione errante aspetta da qualche parte, una freccia indica la strada — sconfiggilo per una benedizione, un potenziamento speciale o una reliquia che resta se vinci',
            "Un **Boo ladro** che ti ruba le rupie un po' alla volta — prendilo per riaverle",
            "La **chiromante** dopo il boss finale (gioco dei forzieri e lascia o raddoppia, su carte dei tarocchi) una **strega** che vende pozioni per tutta la partita e un **mercante d'armi** all'inizio (una volta vinti i Boschi Perduti) che scambia la tua arma iniziale",
            "**19 armi** (sei vinte contro i boss intermedi) e la **Master Sword** sconfiggendo Ganon, ognuna con la sua **fusione**, e **14 oggetti passivi** — 6 slot per le armi e 6 per gli oggetti: ogni scelta conta",
            "**Più di 30 tipi di nemici** di Hyrule, **12 boss** (uno diverso in ogni livello, con i loro attacchi del gioco originale: Lanmola che si interra, Blind che perde la testa, il guscio di Kholdstare che si spezza...) ed **élite** che lasciano forzieri",
            '**Progressi tra le partite**: il negozio di Kakariko (potenziamenti permanenti, fino alla **Triforza danneggiata** e al suo slot reliquia in più), le benedizioni della Grande Fata, una **reliquia** per ogni stage, 4 **difficoltà** e i **sigilli** di Ganon per guadagnare più rupie',
            "**Raccolta** (bestiario con schede animate, schede dettagliate di armi, oggetti e fusioni) e una **Galleria** dove Link passeggia tra i suoi trofei, armi, statuette e le statue dei personaggi sbloccati; **Imprese** (62 trofei di bronzo, argento e oro, statistiche); esportazione / importazione del salvataggio come codice di testo; le rupie rosse comprano anche costumi, musiche e titoli per la classifica",
            "**5 giocatori** sullo stesso computer, ognuno con nome, avatar e progressi propri; un **punteggio** per ogni partita e **classifiche**: migliori punteggi per livello, tra i giocatori di casa e una **top 100 mondiale**, in singolo e in cooperativa, con l'equipaggiamento e il **replay** di ogni partita, il podio di ogni livello a colpo d'occhio e punteggi **verificati** rigiocando ogni partita",
            "Una **Sfida del giorno** a Difficile o Eroe: stesso personaggio, stage, Sigilli, reliquie e fortuna per tutti, solo i tuoi acquisti fanno la differenza; rupie rosse per i primi tre e un Albo d'oro delle medaglie; le **Leggende di Hyrule** (singolo) e i **Cavalieri di Hyrule** (cooperativa) per i record degli stage; cinque **Cornici dorate** da vincere per il tuo nome",
            'Un **punteggio** che premia il boss finale sconfitto in fretta (fino a +100 %) e la vittoria senza cadute (da 50.000 a 250.000 punti secondo la difficoltà), con il dettaglio di ogni partita',
            'I personaggi **Ricercati** (più rupie rosse con quelli che usi di meno, e un manifesto timbrato **Catturato** quando vinci con loro) e il **Sigillo del caso**, la cui ruota estrae un vantaggio e un difetto per la partita (rigirala se vuoi)',
            "**Replay**: rivedi qualsiasi partita delle classifiche, **cooperativa compresa** (seguendo il giocatore che ha creato la stanza) — o una scelta nella schermata del titolo — con velocità, pausa e salti di ±30 s, e guarda l'equipaggiamento completo di ogni giocatore",
            '**Salvataggio online**: collega i tuoi dispositivi con un codice e i tuoi progressi vengono uniti su ognuno (computer, Android, browser)',
            'Piccoli extra: ricerca di un personaggio o di un articolo del negozio, una **modalità prestazioni** per le macchine modeste (fino a senza numeri di danno), i controller su Android e una schermata delle **Novità**',
            "**Cooperativa online da 2 a 4 giocatori** (computer, Android e browser): crea una stanza e condividi il suo codice di 4 lettere; ognuno gioca con il suo personaggio e il suo colore, sceglie i potenziamenti senza mettere in pausa gli altri (protetto per 10 secondi) e può rianimare un alleato a terra; i nemici sono più resistenti e numerosi a ogni giocatore",
            "Un **libretto di istruzioni** nello stile dell'originale (PDF, in tutte le 7 lingue)",
            'Attacchi automatici o **mira manuale** in qualsiasi momento — tastiera, mouse o controller, e **tutti i tasti sono riassegnabili**',
            '**Grafica, musica e suoni** originali di A Link to the Past per SNES',
            '**Filtri video retrò**: SNES, CRT, Scanlines, Game Boy Advance, Game Boy, più una modalità **4:3** — e **filtri audio** abbinati',
            '**7 lingue**: English, Français, Deutsch, Español, Italiano, Português, 日本語',
            '**Motore fatto in casa in Rust** (wgpu): migliaia di nemici sullo schermo, su Windows, Linux, macOS, **Android** e **nel browser**',
        ],
        evo_h="Armi ed evoluzioni",
        evo_cols=("Arma", "+ Oggetto", "Evoluzione (entrambi al livello massimo)"),
        shots_h="Immagini",
        caps=dict(horde="Un'orda a 3:00", chars='Scelta del personaggio', mountain='Monte Morte: il Lynel gigante',
                  stages='Scelta dello stage', shop='Negozio di Kakariko: potenziamenti permanenti',
                  title="Schermata del titolo", levelup="Livello superiore: scegli 1 su 3", evolution="Forziere dell'evoluzione", replay="Guardare un replay",
                  boss="Boss finale: Ganon", options="Opzioni (lingua, filtri, volumi)", about="Informazioni"),
        filters_cap="Filtri video: nessuno · CRT / Game Boy Advance · Game Boy / Scanlines · CRT in 4:3",
        play_h="Giocare",
        play=f"""**Windows**: scarica l'ultima versione dalla [pagina delle release]({REPO}/releases/latest), estrai tutto lo zip e avvia `A Survivor to the Past.exe`. Windows potrebbe avvisare che il gioco non è firmato: fai clic su *Ulteriori informazioni* → *Esegui comunque*. **Linux, macOS e console portatili** (PortMaster, sperimentale): stessa pagina, prendi lo zip del tuo sistema e segui il suo `README.txt`. **Android** (telefoni e tablet, comandi touch o controller): stessa pagina, scarica l'`.apk` e aprilo (consenti l'installazione dal browser); il gioco ti avvisa quando esce una nuova versione: installa il nuovo `.apk` sopra il vecchio, i salvataggi restano. Poi il gioco **si aggiorna da solo**: all'avvio controlla su GitHub se c'è una nuova versione, la scarica in background e la installa all'avvio successivo (Opzioni → Aggiornamenti: Automatici / Chiedi / No). Le tue impostazioni restano e non viene inviato alcun dato personale: gli aggiornamenti contattano solo GitHub, e la classifica mondiale contatta il sito del gioco solo quando la apri, giochi la Sfida del giorno o pubblichi una partita (nome del profilo e punteggio).

**Browser**: [gioca direttamente sul sito]({SITE}play/), senza installare nulla. Meglio su computer, con Chrome, Edge o Firefox; i progressi sono salvati nel browser. Puoi anche compilare il gioco dai sorgenti con [Rust](https://rustup.rs) (stable):""",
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
        high_h='Destaques',
        high=[
            '**10 fases**, da Planície de Hyrule à Pirâmide do Poder, cada uma com seu clima, sua música, seu mini-chefe e seu chefe, até Agahnim e Ganon. E **duas escondidas** atrás das cortinas',
            '**384 personagens jogáveis** de seis universos, desbloqueados por façanhas ou comprados com rupias vermelhas',
            '**19 armas**, a **Espada Mestra** e **14 itens passivos**, com suas **fusões**',
            '**Progressão entre partidas**: loja de Kakariko, bênçãos da Grande Fada, relíquias, auras coloridas, 4 dificuldades e os selos de Ganon',
            '**Cooperativo online de 2 a 4 jogadores** e **ranking mundial**, solo e em cooperativo, com o **replay** de cada partida e pontuações **verificadas**',
            'Um **Desafio do dia** no Difícil ou Herói: mesmo personagem, fase, Selos, relíquias e sorte para todos (nenhuma relíquia a ganhar, todas as armas abertas), com rupias vermelhas para os três primeiros',
            'Coleção, Galeria e 62 troféus, 5 perfis locais, progresso online compartilhado entre aparelhos',
            'Gráficos, músicas e sons originais do SNES, filtros de vídeo retrô, 7 idiomas',
            '**Windows, Linux, macOS, Android, portáteis retrô (PortMaster) e navegador**',
        ],
        tagline="Um survivors-like no mundo de <b>A Link to the Past</b>: resista às hordas de monstros de Hyrule.",
        status="alpha",
        what_h="O que é?",
        what="""**A Survivor to the Past** é um fangame não oficial, feito por diversão. Ele mistura a fórmula dos *survivors-like* (suas armas atacam sozinhas, as ondas nunca param, cada nível traz novos poderes) com os sprites, músicas e sons de *The Legend of Zelda: A Link to the Past* (Super Nintendo, 1991).

Guie Link no meio de hordas cada vez maiores, colete rupias para subir de nível, escolha uma melhoria entre três, abra os baús deixados pelas elites e evolua suas armas para as formas lendárias. Cada fase dura uns dez minutos: um chefe intermediário chega aos 4:30, o chefe final aos 9:30, e vencê-lo abre a saída. Entre as partidas, gaste suas rupias em melhorias permanentes.""",
        feat_h="Conteúdo",
        feats=[
            "**10 fases** na ordem do jogo original — Campo de Hyrule, Deserto do Mistério, Montanha da Morte, Castelo de Hyrule, Palácio das Trevas, Pântano, Bosque Perdido, Vila dos Ladrões, Lago congelado e Pirâmide do Poder — cada uma com seu clima, sua música, seu chefe intermediário e seu chefe final, até Agahnim e Ganon",
            "**384 personagens jogáveis** em seis universos — o elenco feito à mão (Link, Link Adulto, Link Minish, Sonic, Zelda, Mario, Vivi, o grupo de *Clair Obscur: Expedition 33*, Ganondorf, o último de todos...) e mais de 300 sprites da comunidade do *A Link to the Past Randomizer*, cada um com seus autores nos créditos e até quatro cores (malha azul, malha vermelha, coelho). Alguns são desbloqueados por façanhas (inimigos, chefes, níveis, stages), outros comprados com rupias vermelhas — cada um com uma arma e atributos tirados do seu universo, e tantas vantagens quanto defeitos para que nenhum supere os outros",
            'Uma **Bob-omb** rara que varre todos os inimigos do mapa, e **cenário destrutível** que esconde rupias, corações, fadas, a **Flecha de gelo** que congela todos os inimigos ou uma rara **Estrela** que deixa invencível',
            '**Encontros** aleatórios: um campeão errante espera em algum lugar e uma seta mostra o caminho — derrote-o para ganhar uma bênção, uma melhoria especial de arma ou uma relíquia mantida se você vencer',
            "Um **Boo ladrão** que rouba suas rupias aos poucos — pegue-o para recuperá-las",
            "A **cartomante** depois do chefe final (jogo dos baús e dobro ou nada, em cartas de tarô) uma **bruxa** que vende poções para a partida inteira e um **mercador de armas** no início (depois de vencer o Bosque Perdido) que troca sua arma inicial",
            "**19 armas** (seis delas ganhas dos chefes intermediários) e a **Master Sword** ao derrotar Ganon, cada uma com sua **fusão**, e **14 itens passivos** — 6 espaços de armas e 6 de itens: cada escolha conta",
            "**Mais de 30 tipos de inimigos** de Hyrule, **12 chefes** (um diferente em cada fase, com seus ataques do jogo original: Lanmola que se enterra, Blind que perde a cabeça, a carapaça de Kholdstare que se parte...) e **elites** que deixam baús",
            '**Progressão entre partidas**: a loja de Kakariko (melhorias permanentes, até a **Triforce danificada** e seu espaço de relíquia a mais), as bênçãos da Grande Fada, uma **relíquia** por fase, 4 **dificuldades** e os **selos** de Ganon para ganhar mais rupias',
            "**Coleção** (bestiário com fichas animadas, fichas detalhadas de armas, itens e fusões) e uma **Galeria** onde Link passeia entre seus troféus, armas, estatuetas e as estátuas dos personagens desbloqueados; **Conquistas** (62 troféus de bronze, prata e ouro, estatísticas); exportar / importar o progresso como código de texto; as rupias vermelhas também compram trajes, músicas e títulos para o ranking",
            "**5 jogadores** no mesmo computador, cada um com nome, avatar e progresso próprios; uma **pontuação** em cada partida e **rankings**: melhores pontuações por fase, entre os jogadores da casa e um **top 100 mundial**, solo e em cooperativo, com o equipamento e o **replay** de cada partida, o pódio de cada fase num relance e pontuações **verificadas** jogando cada partida de novo",
            'Um **Desafio do dia** no Difícil ou Herói: mesmo personagem, fase, Selos, relíquias e sorte para todos, só as suas compras fazem diferença; rupias vermelhas para os três primeiros e uma Galeria de honra de medalhas; as **Lendas de Hyrule** (solo) e os **Cavaleiros de Hyrule** (cooperativo) para os recordes das fases; cinco **Molduras douradas** para ganhar para o seu nome',
            'Uma **pontuação** que premia vencer o chefe final rápido (até +100 %) e vencer sem cair (de 50.000 a 250.000 pontos conforme a dificuldade), com o detalhe de cada partida',
            'Os personagens **Procurados** (mais rupias vermelhas com os que você menos joga, e um cartaz carimbado **Capturado** quando você vence com eles) e o **Selo do acaso**, cuja roleta sorteia uma vantagem e um defeito para a partida (gire de novo se quiser)',
            '**Replays**: reveja qualquer partida dos rankings, **cooperativo incluído** (seguindo o jogador que criou a sala) — ou uma escolhida na tela título — com velocidade, pausa e saltos de ±30 s, e veja o equipamento completo de cada jogador',
            '**Salvamento online**: vincule seus aparelhos com um código e seu progresso é combinado em todos (computador, Android, navegador)',
            'Pequenos extras: busca de um personagem ou de um item da loja, um **modo desempenho** para máquinas modestas (até sem números de dano), controles no Android e uma tela de **Novidades**',
            "**Cooperativo online de 2 a 4 jogadores** (computador, Android e navegador): crie uma sala e compartilhe seu código de 4 letras; cada um joga com seu personagem e sua cor, escolhe melhorias sem pausar os outros (protegido por 10 segundos) e pode reanimar um aliado caído; os inimigos ficam mais resistentes e numerosos a cada jogador",
            "Um **manual de instruções** no estilo do original (PDF, nos 7 idiomas)",
            'Ataques automáticos ou **mira manual** a qualquer momento — teclado, mouse ou controle, e **todas as teclas podem ser reconfiguradas**',
            '**Gráficos, músicas e sons** originais de A Link to the Past no SNES',
            '**Filtros de vídeo retrô**: SNES, CRT, Scanlines, Game Boy Advance, Game Boy, mais um modo **4:3** — e **filtros de áudio** combinando',
            '**7 idiomas**: English, Français, Deutsch, Español, Italiano, Português, 日本語',
            '**Motor próprio em Rust** (wgpu): milhares de inimigos na tela, no Windows, Linux, macOS, **Android** e **no navegador**',
        ],
        evo_h="Armas e evoluções",
        evo_cols=("Arma", "+ Item", "Evolução (ambos no nível máximo)"),
        shots_h="Imagens",
        caps=dict(horde='Uma horda aos 3:00', chars='Seleção de personagem', mountain='Montanha da Morte: o Lynel gigante',
                  stages='Seleção de fase', shop='Loja de Kakariko: melhorias permanentes',
                  title="Tela de título", levelup="Subir de nível: escolha 1 de 3", evolution="Baú de evolução", replay="Assistindo a um replay",
                  boss="Chefe final: Ganon", options="Opções (idioma, filtros, volumes)", about="Sobre"),
        filters_cap="Filtros de vídeo: nenhum · CRT / Game Boy Advance · Game Boy / Scanlines · CRT em 4:3",
        play_h="Jogar",
        play=f"""**Windows**: baixe a versão mais recente na [página de versões]({REPO}/releases/latest), extraia o zip inteiro e abra `A Survivor to the Past.exe`. O Windows pode avisar que o jogo não é assinado: clique em *Mais informações* → *Executar assim mesmo*. **Linux, macOS e portáteis** (PortMaster, experimental): mesma página, pegue o zip do seu sistema e siga o `README.txt` dele. **Android** (celulares e tablets, controles por toque ou controle): mesma página, baixe o `.apk` e abra-o (permita instalar pelo navegador); o jogo avisa quando sai uma nova versão: instale o novo `.apk` por cima do antigo, seus saves são mantidos. Depois, o jogo **se atualiza sozinho**: ao iniciar, ele verifica no GitHub se há uma nova versão, baixa em segundo plano e instala no próximo início (Opções → Atualizações: Automáticas / Perguntar / Não). Suas configurações são mantidas e nenhum dado pessoal é enviado: as atualizações só contatam o GitHub, e o ranking mundial só contata o site do jogo quando você o abre, joga o Desafio do dia ou publica uma partida (nome do perfil e pontuação).

**Navegador**: [jogue direto no site]({SITE}play/), sem instalar nada. Funciona melhor no computador, no Chrome, Edge ou Firefox, e seu progresso fica salvo no navegador. Você também pode compilar o jogo a partir do código-fonte com [Rust](https://rustup.rs) (stable):""",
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
        high_h='みどころ',
        high=[
            'ハイラル平原から力のピラミッドまで **10 ステージ**。それぞれに天候、音楽、中ボス、ボスがいて、アグニム、そしてガノンまで。カーテンの向こうには **2 つの隠しステージ**',
            '6 つの世界から **384 人のプレイアブルキャラクター**。実績で解放、または赤ルピーで購入',
            '**19 種類の武器**、**マスターソード**、**14 種類のパッシブアイテム**、そして**合体**',
            '**プレイをまたぐ成長**：カカリコのショップ、大妖精の祝福、レリック、色とりどりのオーラ、4 段階の難易度、ガノンの封印',
            '**2〜4 人のオンライン協力プレイ**と**世界ランキング**（ソロと協力）、どのプレイも**リプレイ**で見られ、スコアは**チェック**されます',
            '**きょうの チャレンジ**（むずかしい か ゆうしゃ）：全員が同じキャラクター、ステージ、封印、レリック、運で挑み（レリックは手に入らず、武器はすべて解放）、上位 3 人に赤ルピー',
            'コレクション、ギャラリー、62 個のトロフィー、ローカルプロフィール 5 つ、端末間で共有できるオンラインセーブ',
            'SNES オリジナルのグラフィック・音楽・効果音、レトロ映像フィルター、7 か国語',
            '**Windows・Linux・macOS・Android・レトロ携帯機（PortMaster）・ブラウザ**',
        ],
        tagline="<b>神々のトライフォース</b>の世界で生き残れ。ハイラルの魔物の大群に立ち向かうサバイバーライク。",
        status="alpha",
        what_h="どんなゲーム？",
        what="""**A Survivor to the Past** は、楽しみのために作られた非公式のファンゲームです。*サバイバーライク*のルール（武器は自動で攻撃し、敵の波は止まらず、レベルアップのたびに新しい力が手に入る）と、*ゼルダの伝説 神々のトライフォース*（スーパーファミコン、1991年）のスプライト・音楽・効果音を組み合わせています。

増え続ける大群の中でリンクを動かし、ルピーを集めてレベルアップ。3つの強化から1つを選び、エリートが落とす宝箱を開けて、武器を伝説の姿へ進化させましょう。各ステージは約10分。4:30 に中ボス、9:30 にラスボスが現れ、倒すと出口が開きます。プレイの合間には、ルピーで永続的な強化を買いましょう。""",
        feat_h="特徴",
        feats=[
            "原作と同じ順番の**10のステージ** — ハイラル平原、幻の砂漠、デスマウンテン、ハイラル城、闇の神殿、沼地、迷いの森、盗賊の村、凍った湖、力のピラミッド。それぞれ天候・音楽・中ボス・最終ボスが異なり、アグニムとガノンまで",
            "**384人のキャラクター**（6つのせかい）— てづくりのメンバー（リンク、おとなのリンク、ミニッシュリンク、ソニック、ゼルダ、マリオ、ビビ、『Clair Obscur: Expedition 33』のなかま、さいごのガノンドロフ…）と、*A Link to the Past Randomizer* コミュニティの300いじょうのスプライト。さくしゃをクレジットし、いろは4つまで（あおいふく、あかいふく、うさぎ）。じっせきでかいほうするキャラと、あかいルピーでかうキャラ — それぞれの せかいに あった ぶきと のうりょくで、ちょうしょと たんしょは おなじだけ",
            'マップの敵をすべて吹き飛ばすレアな**ボム兵**と、ルピー・ハート・妖精・敵をすべて凍らせる**こおりのや**・無敵になるレアな**スター**が隠れた**壊せる背景**',
            'ランダムな**遭遇戦**：どこかで待つ放浪のチャンピオンを矢印が示します。倒すと祝福、武器の特別強化、勝利すれば持ち帰れるレリックが手に入ります',
            "ルピーを少しずつ盗んでいく**泥棒テレサ** — 捕まえれば取り戻せます",
            "最終ボスのあとの**占い師**（タロットカードの宝箱ゲームとダブルアップ）、プレイ中ずっと効く薬を売る**魔女**、プレイのはじめに最初の武器を交換してくれる**ぶきや**（まよいの森で勝ったあと）",
            "**19種類の武器**（うち6つは中ボスを倒して入手）とガノンを倒すと手に入る**マスターソード**、それぞれに**合体**あり、さらに**14種類のパッシブアイテム** — 武器6枠・アイテム6枠で、どの選択も重要",
            "ハイラルの**30種類以上の敵**、**12体のボス**（ステージごとに異なる）、宝箱を落とす**エリート**",
            '**プレイをまたぐ成長**：カカリコのショップ（永続強化、レリックの枠が1つ増える**こわれたトライフォース**まで）、大妖精の祝福、ステージごとの**レリック**、4段階の**難易度**、ルピーが増えるガノンの**封印**',
            "**図鑑**（動くカードのモンスター図鑑、武器・アイテム・合体の詳しいカード）と、トロフィー・武器・フィギュア・解放したキャラクターの像の間をリンクが歩く**ギャラリー**、**実績**（銅・銀・金のトロフィー62個、統計）、テキストコードによるセーブのエクスポート／インポート。赤いルピーで衣装・音楽・ランキング用の称号も買えます",
            "同じパソコンで**5人のプレイヤー**（名前・アバター・進行状況）。毎回の**スコア**と**ランキング**：ステージごとの自己ベスト、家族のプレイヤー同士、**世界トップ100**（ソロと協力プレイ）。どのプレイも装備と**リプレイ**が見られます。各ステージの表彰台もひと目でわかり、スコアはリプレイを再生して**チェック**されます",
            '**きょうのチャレンジ**（むずかしい か ゆうしゃ）: みんな同じキャラ・ステージ・封印・レリック・運、差がつくのは買い物だけ。上位3人に赤ルピー、メダルのでんどういり、ステージ記録の**ハイラルのでんせつ**（ソロ）と**ハイラルのきしだん**（きょうりょく）。名前を飾る**きんのがくぶち**が5つ',
            '**スコア**: ラスボスを早く倒すと最大+100%、一度も落ちずに勝つと難易度に応じて50,000〜250,000点、毎回のプレイの内訳つき',
            '**おたずねもの**（あまり使わないキャラで赤ルピーが増え、勝つと**つかまえた**のはんこが押されるはりがみ）と、プレイごとに長所と短所を1つずつルーレットで引く**うんめいのふういん**（引きなおしも可）',
            '**リプレイ**: ランキングのプレイ（**協力プレイも**、部屋を作ったプレイヤーの視点で）やタイトル画面で選んだプレイを見直せる。速度・一時停止・±30秒ジャンプつき、各プレイヤーの装備もすべて見られる',
            '**オンラインセーブ**: コードで端末をつなぐと、進行がすべての端末でひとつになる（パソコン・Android・ブラウザ）',
            '便利な機能: キャラやショップの品物の検索、性能の低いマシン向けの**けいりょうモード**（ダメージ表示なしまで）、Androidのコントローラー対応、**こうしんりれき**画面',
            "**2〜4人のオンライン協力プレイ**（パソコン・Android・ブラウザ）：部屋を作って4文字のコードを共有。それぞれが自分のキャラクターと色で遊び、ほかの人を止めずに強化を選べ（10秒間は守られます）、倒れた仲間を助け起こせます。人数が増えるほど敵は強く、多くなります",
            "オリジナルの説明書を模した**取扱説明書**（PDF、7か国語）",
            '自動攻撃、またはいつでも**手動照準** — キーボード、マウス、コントローラーに対応し、**すべてのキーを変更可能**',
            'SNES 版『神々のトライフォース』のオリジナル**グラフィック・音楽・効果音**',
            '**レトロ映像フィルター**：SNES、CRT、スキャンライン、ゲームボーイアドバンス、ゲームボーイ、**4:3** モード — 対応する**音声フィルター**付き',
            '**7言語**：English、Français、Deutsch、Español、Italiano、Português、日本語',
            '自作の **Rust エンジン**（wgpu）：画面上に数千体の敵、Windows・Linux・macOS・**Android** でも**ブラウザ**でも',
        ],
        evo_h="武器と進化",
        evo_cols=("武器", "＋ アイテム", "進化（両方が最大レベル）"),
        shots_h="スクリーンショット",
        caps=dict(horde='3:00 の大群', chars='キャラクター選択', mountain='デスマウンテン：きょだいライネル',
                  stages='ステージ選択', shop='カカリコのショップ：永続強化',
                  title="タイトル画面", levelup="レベルアップ：3つから1つを選ぶ", evolution="進化の宝箱", replay="リプレイを見る",
                  boss="ラスボス：ガノン", options="オプション（言語・フィルター・音量）", about="このゲームについて"),
        filters_cap="映像フィルター：なし · CRT / ゲームボーイアドバンス · ゲームボーイ / スキャンライン · CRT（4:3）",
        play_h="遊ぶ",
        play=f"""**Windows**：[リリースページ]({REPO}/releases/latest)から最新版をダウンロードし、zip をすべて展開して `A Survivor to the Past.exe` を起動してください。署名がないため Windows に警告された場合は、*詳細情報* → *実行* をクリックします。**Linux・macOS・携帯機**（PortMaster、試験版）：同じページで自分のシステム用の zip を選び、中の `README.txt` に従ってください。**Android**（スマートフォン・タブレット、タッチ操作またはコントローラー）：同じページで `.apk` をダウンロードして開いてください（ブラウザからのインストールを許可）。新しいバージョンが出るとゲームが知らせます。新しい `.apk` を上書きインストールしてください（セーブデータはそのまま残ります）。その後は**自動でアップデート**されます。起動時に GitHub で新しいバージョンを確認し、バックグラウンドでダウンロードして次回起動時にインストールします（オプション → アップデート：じどう / かくにん する / オフ）。設定はそのまま残り、個人情報は送信されません。アップデートの通信先は GitHub だけで、世界ランキングは開いたとき、きょうの チャレンジを遊ぶとき、プレイを公開したときだけゲームのサイトに接続します（プロフィールの名前とスコア）。

**ブラウザ**：[サイト上で直接プレイ]({SITE}play/)でき、インストールは不要です。パソコンの Chrome、Edge、Firefox がおすすめで、進行状況はブラウザに保存されます。[Rust](https://rustup.rs)（stable）でソースからビルドすることもできます：""",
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

TRAILER = "https://www.youtube.com/watch?v=BZv89aNEAwU"
TRAILER_L = dict(en="Trailer", fr="Bande-annonce", de="Trailer", es="Tráiler", it="Trailer", pt="Trailer", ja="トレーラー")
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
    return lambda kind, id: d.get(f"{kind}.{id}.name", id)


def readme(code):
    t = T[code]
    name = lang_names(code)
    files = {c: ("README.md" if c == "en" else f"README.{c}.md") for c, _ in LANGS}
    langs = " · ".join(f"<b>{n}</b>" if c == code else f'<a href="{files[c]}">{n}</a>' for c, n in LANGS)
    badges = " ".join([
        f'<a href="{DISCORD}"><img alt="Discord" src="https://img.shields.io/badge/Discord-5865F2?logo=discord&logoColor=white"></a>',
        '<img alt="Windows Linux macOS Android Web" src="https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS%20%C2%B7%20Android%20%C2%B7%20Web-e0a030">',
        '<a href="LICENSE"><img alt="GPL-3.0" src="https://img.shields.io/badge/code-GPL--3.0-3a7bd5"></a>',
        '<img alt="Rust" src="https://img.shields.io/badge/Rust-wgpu-b7410e?logo=rust&logoColor=white">',
    ])
    out = [
        '<p align="center"><img src="media/icon.png" width="128" height="128" alt="A Survivor to the Past"></p>',
        '<h1 align="center">A Survivor to the Past</h1>',
        f'<p align="center"><i>{t["tagline"]}</i></p>',
        f'<p align="center">{badges}</p>',
        f'<p align="center"><a href="{REPO}/releases/latest"><b>⬇ {DL[code]}</b></a> · '
        f'<a href="{SITE}play/"><b>▶ {WEB[code]}</b></a> · '
        f'<a href="{TRAILER}"><b>🎬 {TRAILER_L[code]}</b></a></p>',
        f'<p align="center">{langs}</p>',
        "",
        '<p align="center"><img src="media/gameplay.gif" alt="" width="100%"></p>',
        "",
        f"## {t['what_h']}",
        "",
        t["what"],
        "",
        f"## {t['high_h']}",
        "",
        *[f"- {f}" for f in t["high"]],
        "",
        f"## {t['shots_h']}",
        "",
        "<table>",
    ]
    caps = t["caps"]
    for a, b in (("horde", "boss"), ("chars", "mountain"), ("levelup", "shop"), ("replay", "evolution")):
        out.append("<tr>")
        for k in (a, b):
            out.append(f'<td width="50%" align="center"><img src="media/{k}.png" alt="{caps[k]}"><br><sub>{caps[k]}</sub></td>')
        out.append("</tr>")
    out += [
        "</table>",
        "",
        f"## {t['play_h']}",
        "",
        t["play"],
        "",
        "```sh",
        f"git clone {REPO}.git",
        "cd A-Survivor-to-the-Past",
        "cargo run --release -p game",
        "```",
        "",
        t["linux"],
        "",
        f"## {t['ctrl_h']}",
        "",
        f"| {' | '.join(t['ctrl_cols'])} |",
        "|---|---|---|",
        *[f"| {a} | {k} | {p} |" for a, k, p in t["ctrl"]],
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
