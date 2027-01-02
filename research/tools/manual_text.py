"""Textes du manuel (livret facon notice d'A Link to the Past), en francais et en anglais.
Importe par make_manual.py. Les noms d'armes, d'objets, de personnages, de stages et d'ennemis ne sont
pas ici : ils viennent des traductions du jeu (data/lang), comme les listes du manuel.
A relire a chaque version : ce qui change dans le jeu doit changer ici (voir la feuille de route).
Marques : **gras**, *italique*."""

T = {
    "fr": dict(
        file="Manuel",
        booklet="LIVRET D'INSTRUCTIONS",
        cover_note="Fan game non officiel, gratuit et non commercial",
        notice_h="Avant de jouer",
        notice=[
            "Merci d'avoir choisi **A Survivor to the Past**. Ce livret vous explique tout ce qu'il faut savoir pour "
            "survivre aux hordes d'Hyrule. Lisez-le avant de jouer, et gardez-le sous la main : les monstres, eux, "
            "n'attendront pas.",
            "**A Survivor to the Past** est un fan game **non officiel**, gratuit et non commercial, fait par des fans "
            "pour le plaisir. Il n'est ni produit, ni approuvé, ni soutenu par Nintendo. *The Legend of Zelda* et "
            "*A Link to the Past* sont des marques de Nintendo ; les sprites, musiques et sons d'origine leur "
            "appartiennent. Les auteurs des planches de sprites sont crédités dans le fichier CREDITS.md.",
        ],
        needs_h="Ce qu'il vous faut",
        needs=[
            "**Windows 10 ou 11** (64 bits), **Linux**, **macOS**, une console portable sous Linux (PortMaster), "
            "un téléphone ou une tablette **Android 8** ou plus récent, ou un **navigateur** récent pour la version web.",
            "Un clavier (et une souris), une **manette** (Xbox, PlayStation, Switch Pro et la plupart des manettes USB), "
            "ou un **écran tactile**.",
        ],
        toc_h="Sommaire",
        legend_h="La légende d'Hyrule",
        legend=[
            "Il y a fort longtemps, le royaume d'Hyrule fut sauvé par un jeune héros vêtu de vert. Le sorcier Agahnim "
            "fut vaincu, Ganon scellé dans le Monde des Ténèbres, et la paix revint sur la Triforce.",
            "Mais un sceau n'est jamais éternel. Une nuit d'orage, les portes du Monde des Ténèbres se sont "
            "entrouvertes, et une marée de monstres s'est déversée sur Hyrule : soldats maudits, Moblins, Lynels, "
            "et des créatures que personne n'avait vues depuis des siècles.",
            "Il n'y a plus de donjon à explorer, plus d'énigme à résoudre : seulement des vagues, toujours plus "
            "nombreuses. Pour refermer chaque porte, il faut tenir bon jusqu'à ce que le maître des lieux se montre, "
            "le vaincre, puis franchir la sortie qu'il gardait.",
            "Vous êtes ce survivant. Chaque rubis ramassé vous rend plus fort, chaque coffre peut changer une arme "
            "en légende. Et si vous tombez, ce que vous aurez gagné servira à celui qui reprendra l'épée.",
        ],
        legend_quote="Survivre, encore et encore... jusqu'à ce que l'aube revienne sur Hyrule.",
        # 1. Avant de commencer
        ch_start="1. Avant de commencer",
        install_h="Installer et lancer le jeu",
        install=[
            "**Windows** : extrayez **toute** l'archive dans un dossier (Documents, Bureau...), puis lancez "
            "« A Survivor to the Past.exe ». Le jeu n'étant pas signé, Windows peut afficher « Windows a protégé "
            "votre ordinateur » : cliquez sur « Informations complémentaires », puis « Exécuter quand même ».",
            "**Linux, macOS, consoles portables (PortMaster) et Android** : sur la même page de téléchargement, prenez "
            "l'archive de votre système (ou le fichier .apk pour Android) et suivez son README.txt. Sur console, "
            "copiez le dossier du jeu dans le dossier ports de PortMaster : il se lance depuis la liste des jeux.",
            "**Navigateur** : ouvrez le site du jeu et choisissez « Jouer dans le navigateur ». Vos réglages et vos "
            "joueurs sont gardés dans ce navigateur.",
            "**Mises à jour** : au lancement, le jeu regarde s'il existe une nouvelle version. En mode "
            "« Automatiques », il la télécharge et l'installe au lancement suivant. Vos joueurs et vos réglages sont "
            "toujours gardés.",
        ],
        title_h="L'écran titre",
        title_txt="Sous l'orage, au bord du lac d'Hyrule, après une introduction que toute touche passe, l'écran titre propose :",
        menu=[
            ("ui.play", "Choisir un mode (A Link to the Past, The Minish Cap ou Master Quest), un personnage puis un stage, et partir à l'aventure."),
            ("ui.coop", "Jouer en ligne à plusieurs (2 à 4) : créer une salle ou en rejoindre une avec son code."),
            ("ui.player_item", "Le joueur actif (nom et avatar). Ouvre l'écran des joueurs."),
            ("ui.shop", "Dépenser les rubis rouges : améliorations de Cocorico, bénédictions de la Grande Fée, personnages, tenues, musiques."),
            ("ui.custom", "Donner aux personnages de votre choix d'autres statistiques, une autre arme de départ ou une aura."),
            ("ui.collection", "Bestiaire, armes, objets et fusions découverts par le joueur actif, et la **Galerie**, où Link se promène parmi trophées, armes, objets, figurines et statues."),
            ("ui.exploits", "Trophées (bronze, argent, or) et statistiques du joueur actif."),
            ("ui.scores", "Les meilleurs scores de chaque stage : les vôtres, ceux des autres joueurs, le monde."),
            ("ui.options", "Son, image, filtres rétro (écran titre compris), mode performances (cinq réglages, dont un qui retire seulement les chiffres de dégâts), contour des tirs ennemis (3 styles), langue, commandes, mises à jour et sauvegarde."),
            ("ui.about", "Crédits et liens (site, Discord, code source), et le générique de fin à revoir."),
        ],
        players_h="L'écran des joueurs",
        players=[
            "Jusqu'à **cinq joueurs** peuvent partager le jeu sur un même ordinateur. Chacun a son nom, son avatar "
            "(trente personnages et monstres d'A Link to the Past) et toute sa progression : stages gagnés, rubis en "
            "banque, achats, reliques, bestiaire et meilleurs scores.",
            "Au tout premier lancement, le jeu demande d'abord un **nom**, puis un **portrait** : le joueur n'est "
            "enregistré qu'une fois les deux choisis.",
            "Choisissez un emplacement libre pour **créer** un joueur, ou un autre joueur pour **jouer avec lui**. "
            "Sur le joueur actif, validez pour le **renommer** et utilisez Gauche/Droite pour changer d'**avatar**.",
            "**Supprimer** efface le joueur actif et toute sa progression, après trois confirmations. "
            "Attention : c'est définitif.",
        ],
        name_h="Saisir un nom",
        name=[
            "Au clavier, tapez simplement le nom (12 caractères au plus), Retour arrière pour effacer, Entrée pour "
            "valider, Échap pour annuler. À la manette ou à la souris, choisissez les lettres dans la grille, "
            "puis « Valider ».",
        ],
        # 2. Commandes
        ch_controls="2. Les commandes",
        controls_intro="Le jeu se joue au clavier, au clavier et à la souris, ou à la manette. Toutes les touches de jeu "
                       "peuvent être changées dans Options > Commandes.",
        controls_cols=("Action", "Clavier", "Souris", "Manette"),
        controls=[
            ("Se déplacer", "Z Q S D / flèches", "", "Stick gauche / croix"),
            ("Viser et attaquer", "J", "Clic gauche (vise le curseur)", "X / gâchette droite"),
            ("Dash (esquive rapide)", "Espace / K", "Clic droit", "A / gâchette gauche"),
            ("Attaque automatique ou manuelle", "Tab / R", "", "Y"),
            ("Pause", "Échap / P", "", "Start"),
            ("Rapprocher / éloigner (4 niveaux)", "E / A", "Molette", "R / L"),
            ("Menus : valider", "Entrée / Espace / J", "Clic gauche", "A"),
            ("Menus : retour", "Échap / Retour arrière", "Clic droit", "B"),
            ("Menus : onglet précédent / suivant", "A / E", "Clic sur l'onglet", "L / R"),
            ("Personnages : couleur", "R", "Clic sur les flèches", "Y"),
            ("Personnages : favori", "N", "Clic sur l'étoile", "Gâchette gauche"),
            ("Personnages, boutique : rechercher", "F", "Clic sur le bouton", "X"),
            ("Juke-box : musique suivante", "M", "", "Gâchette droite"),
            ("Menus : faire défiler une liste", "Flèches", "Molette", "Stick gauche / croix"),
            ("Plein écran", "F11 / Alt + Entrée", "", "Select"),
        ],
        vibration="Sous Windows, sous Linux et dans le navigateur, la manette vibre aux grands moments ; un réglage des Options coupe les vibrations.",
        controls_note="Les lettres sont celles d'un clavier AZERTY (WASD sur un clavier QWERTY). Par défaut, vos armes "
                      "attaquent seules la cible la plus proche ; en mode manuel, elles visent là où vous visez. "
                      "Les armes à cible unique visent d'abord un boss à portée. Le boomerang, lui, part toujours là où "
                      "vous marchez : un petit arc de points autour du personnage montre sa direction et s'allume pendant "
                      "sa recharge.",
        touch_note="**Écran tactile** : posez le pouce sur la moitié gauche de l'écran, un joystick apparaît dessous "
                   "pour vous déplacer. Sur la moitié droite, un second joystick vise (en mode manuel, vos armes "
                   "frappent dans sa direction). Les boutons en bas à droite déclenchent le dash et changent le mode "
                   "d'attaque (A / M) ; en haut à droite, Pause et la loupe du zoom. Dans les menus, touchez pour choisir et "
                   "glissez pour faire défiler.",
        # 3. Ecran de jeu
        ch_screen="3. L'écran de jeu",
        screen_intro="Tout ce qu'il faut surveiller pendant une partie :",
        hud=[
            ("Cœurs", "Votre vie. À zéro, la partie est perdue (sauf si une fée vous ranime)."),
            ("Barre d'expérience", "Se remplit avec les rubis ramassés. Pleine : niveau supérieur et un choix d'amélioration."),
            ("Temps", "Le temps de la partie. Le sous-boss arrive vers 4:30, le boss final à 9:30."),
            ("Rubis", "En vert : les rubis ramassés pendant la partie. En rouge : les rubis rouges, la monnaie de la "
                      "boutique, que vous gardez à la fin de la partie."),
            ("Armes et objets", "Vos 6 emplacements d'armes et vos 6 emplacements d'objets, avec leur niveau."),
            ("Reliques", "Juste en dessous, dans des cases dorées : les reliques équipées pour cette partie."),
            ("Vies en réserve", "En haut à droite, sous les ennemis vaincus : le nombre de fées qui peuvent encore vous relever."),
            ("Barres de vie", "En haut de l'écran pour les boss (deux boucliers au-dessus : le boss est immunisé) ; sous les mini-boss, les champions et le Boo voleur."),
            ("Flèches au bord", "Elles montrent la direction des coffres (or), des champions errants (violet), du Boo (vert) et de la Bob-omb."),
        ],
        # 4. Deroulement
        ch_run="4. Déroulement d'une partie",
        run=[
            "Une partie dure une dizaine de minutes. Les vagues de monstres grossissent sans cesse ; vos armes "
            "frappent toutes seules, à vous de bouger, d'esquiver et de bien choisir vos améliorations.",
            "Vers **4:30**, un sous-boss se montre. À **9:30**, le **boss final** s'éveille : vainquez-le et le "
            "**portail de sortie** s'ouvre. Franchissez-le pour gagner le stage.",
        ],
        levelup_h="Monter de niveau",
        levelup=[
            "Chaque niveau propose **trois choix** : une nouvelle arme, un nouvel objet, ou l'amélioration de ce que "
            "vous avez déjà (jusqu'au niveau 4 pour les armes, 3 pour les objets).",
            "Les choix **en rose** peuvent **fusionner** avec une arme ou un objet que vous possédez déjà : c'est le "
            "chemin vers une évolution. L'objet partenaire que vous avez déjà sautille sur la carte.",
            "Sous les cartes, **Relancer** propose trois nouveaux choix et **Passer** termine le niveau sans rien "
            "prendre. Vous en avez **2 de chaque par partie** ; la boutique et deux reliques des champions errants "
            "en ajoutent.",
            "Six armes se **méritent** : le lance-pierre, la plume de Roc, le fanal, la jarre magique, l'ocarina et "
            "le Feu de Din n'apparaissent qu'après avoir vaincu une première fois le **boss** précis (Hinox, Lanmola, Roi Helmasaur, Arrghus, Moldorm, Agahnim). L'arme est proposée dès la même partie, "
            "puis dans toutes les suivantes ; le recueil indique quel boss vaincre.",
            "Chaque bonus (puissance, chance, zone...) a un **maximum**, affiché sur les cartes, dans la pause et dans la page **Stats** des Préparatifs. Au-delà, il ne compte pas.",
        ],
        chest_h="Coffres et évolutions",
        chest=[
            "Les ennemis **élites** (contour doré) laissent un coffre. Il contient des améliorations, ou une "
            "**évolution** : une arme au niveau maximum, accompagnée de son objet partenaire lui aussi au niveau "
            "maximum, se transforme en sa "
            "forme légendaire. Les boss laissent un grand coffre.",
            "Certains objets sont partenaires de **deux armes**, mais un objet ne sert qu'à **une seule fusion par "
            "partie** : si deux armes sont prêtes en même temps, le coffre vous laisse choisir celle qui évolue. "
            "Aux choix de niveau, les objets de fusion possibles sont séparés par « ou » : une arme ne fusionne qu'avec l'un d'eux. Un objet visé par deux de vos armes est encadré en orange (pastille « Une seule fusion »), un objet déjà pris est grisé (« Déjà pris »). Quand vous avez une arme et l'objet de sa **fusion ultime**, celle-ci passe toujours en premier : l'arme attend cet objet, et aucune autre arme ne le prend (« Ultime d'abord »).",
        ],
        drops_h="Ce que l'on trouve au sol",
        drops=[
            ("rupee", "**Rubis** vert, bleu ou rouge : expérience, et rubis pour la banque."),
            ("heart", "**Cœur** : rend un peu de vie."),
            ("fairy", "**Fée** : rend toute la vie."),
            ("magnet", "**Filet à papillons** : attire tous les rubis tombés, où qu'ils soient."),
            ("medallion", "**Flèche de glace** : gèle tous les ennemis (les boss un instant)."),
            ("star", "**Étoile** : 5 secondes d'invincibilité et de vitesse (+25 %), et chaque ennemi touché prend 100 dégâts."),
            ("hammer", "**Marteau** : retire la moitié de leur vie aux ennemis à l'écran (sauf les boss) et les étourdit."),
            ("arrows", "**Flèches doubles** : pendant 5 secondes, deux fois plus de tirs, deux fois plus vite."),
            ("shield", "**Bouclier** : aucun dégât pendant 5 secondes."),
            ("mushroom", "**Puffshroom** : pendant 5 secondes, ses spores ralentissent et rongent les ennemis autour de vous, et la moitié de leurs coups vous rate."),
            ("bomb", "**Bob-omb** (rare) : souffle tous les ennemis, où qu'ils soient (sauf les boss et les champions)."),
        ],
        drops_note="Les buissons, pots et autres décors se cassent et cachent parfois rubis, cœurs, fées, flèches de glace ou étoiles. Ces objets sont rares : la **Chance** en donne plus, jusqu'à deux fois plus à +100 %.",
        shots_h="Les tirs ennemis",
        shots="Les archers, Lynels, sorciers et boss tirent. Leurs projectiles ont un contour bien net (trois styles dans les Options), et leur "
              "zone de contact est un peu plus petite que leur dessin : un frôlement ne compte pas. Comme dans les jeux "
              "d'autrefois, un projectile qui va disparaître clignote. "
              "Les flèches et les graines du lance-pierre détruisent les tirs ennemis qu'elles croisent, sauf ceux "
              "lancés en cloche et ceux des boss.",
        encounters_h="Rencontres",
        champion="**Champions errants** : un ennemi plus fort que les autres attend quelque part ; une flèche montre "
                 "le chemin. Vaincu, il vous offre une récompense au choix : bénédiction, amélioration spéciale "
                 "d'une arme, ou relique gardée si vous gagnez le stage.",
        thief="**Boo voleur** : deux à trois fois par partie, un Boo surgit et vous vole peu à peu vos rubis (jusqu'à 30 %). "
              "Il s'enfuit par bonds quand vous approchez et repart avec son butin au bout de 45 secondes. Rattrapez-le et vainquez-le : "
              "il **rend ce qu'il a volé** et vous attire tous les rubis encore au sol !",
        merchant="**Marchand d'armes** : en début de partie, il propose une seule fois d'échanger votre arme de départ contre l'une de six autres, contre des rubis rouges. Il ne reste pas longtemps !",
        hyu="**Hyu** : il passe à **8:30** et repart à **9:00**. Battez-le à temps : il laisse un Puffshroom et des rubis rouges, juste avant le boss final.",
        guest=("Mini-boss", "Chaque stage a le sien : il arrive à **7:00**, avec sa musique et ses attaques, qui changent à la moitié de sa vie. Battez-le avant **8:30** : il laisse une étoile, un gros bonus de score, et le prix de la potion de la Sorcière vous est rendu."),
        cave=("Caverne du Mad Batter", "Une bénédiction de la Grande Fée la révèle : une fois par partie, à **3:30**, elle s'ouvre pendant 15 secondes. Entrez-y pour recevoir l'un de ses neuf cadeaux, qui dure toute la partie. Si vous l'ignorez, un Chain Chomp en sort... et il n'est pas content ! Le vaincre donne aussi le cadeau."),
        coop_h="Jouer à plusieurs : la coop en ligne",
        coop=[
            "De **2 à 4 joueurs**, chacun sur son ordinateur, son téléphone ou son navigateur, avec la même version du "
            "jeu. Dans **Coop en ligne**, un joueur crée une salle et donne son **code de 4 lettres** ; les autres le "
            "saisissent pour la rejoindre. Chacun choisit son personnage, sa couleur et ses reliques ; seul l'hôte "
            "choisit le stage, la difficulté et les Sceaux, puis lance la partie.",
            "Les ennemis ont plus de vie et arrivent plus nombreux à chaque joueur. Un joueur à terre peut être "
            "**relevé** : restez trois secondes à côté de lui.",
            "Quand vous montez de niveau ou ouvrez un coffre, **la partie continue** pour les autres. Pendant votre "
            "choix, votre personnage n'attaque pas, mais les ennemis vous ignorent pendant **10 secondes** (compte à "
            "rebours en haut de l'écran) ; ensuite, choisissez vite !",
            "En coop, pas de Boo voleur, de champion errant ni de personnage à rencontrer ; la Bob-omb, elle, est "
            "bien là. Le score de l'équipe compte les ennemis vaincus par tous.",
        ],
        # 5. Equipement
        ch_gear="5. Armes et objets",
        gear_intro="Vous partez avec l'arme de votre personnage. Les autres arrivent en montant de niveau. Six armes et six "
                   "objets au plus : chaque choix compte.",
        weapons_h="Les armes",
        passives_h="Les objets",
        evos_h="Évolutions",
        evos_intro="Une arme au **niveau 4** et son objet partenaire au **niveau maximum** : le prochain coffre la fait évoluer. Sur les cartes de niveau, le partenaire possédé affiche ses points de niveau à côté de son icône.",
        evos_cols=("Arme", "Objet", "Évolution"),
        # 6. Personnages
        ch_chars="6. Les personnages",
        chars_intro="Chaque personnage a une arme de départ et des stats tirées de son univers, avec autant d'atouts que de défauts. Les autres se débloquent en jouant. "
                    "Voici 20 des 431 personnages, choisis pour leurs différences de taille, de capacités et d'univers ; les autres, dont plus de 300 venus des sprites du A Link to the Past Randomizer, "
                    "se rangent par univers (gauche / droite sur le nom de l'univers, en haut de la grille) : certains se "
                    "débloquent par des exploits, les autres s'achètent à la boutique (onglet Personnages), comme "
                    "l'équipe de *Clair Obscur: Expedition 33*. "
                    "Chaque jour, l'**Avis de recherche** (en tête de l'onglet Sélection) désigne les 8 personnages débloqués "
                    "que vous jouez le moins : une partie avec l'un d'eux rapporte x1,5 rubis rouges en banque. "
                    "Gagnez avec lui : son affiche est tamponnée **Capturé** et un autre prend sa place. Chaque stage gagné offre aussi une **aura**, un halo de couleur à porter autour de n'importe quel personnage. Le menu **Personnalisation** lui donne cette aura, d'autres statistiques ou une autre arme de départ. **Rechercher** retrouve un personnage par nom, bonus, arme de départ ou favoris, et garde vos 5 recherches préférées.",
        unlocked="Disponible dès le début.",
        # 7. Stages
        ch_stages="7. Les stages",
        dlc=("Le « DLC »", "Une blague devenue vraie : **sept stages gratuits** dans l'univers de *The Minish Cap*, avec ses monstres, ses boss, ses musiques et sa fin. Gagnez les **3 premiers stages**, puis choisissez **The Minish Cap** dans le menu Jouer. Ses stages sont dans l'onglet Histoire des Classements, et ses créatures leur place dans le Bestiaire du jeu."),
        master=('Master Quest', "S'ouvre après avoir battu **Ganon** et **Vaati**. Une seule vie, un seul héros, et des stages tirés des deux jeux, de plus en plus durs. Le premier est toujours **l'intérieur de l'arbre Mojo**. Avant de partir, le vénérable arbre Mojo prête ses **reliques**, à choisir une seule fois ; les six Sceaux sont actifs et toutes les améliorations sont offertes. Vos armes et leurs niveaux vous suivent. Il n'y a pas de fusion en partie : l'arbre en offre une **après chaque victoire**. À 7:00, **Morshu** vient vendre ses objets ; à partir du sixième stage, un mini-boss prend sa place. À l'arbre, Pause permet de sauvegarder et de quitter. Fermer le jeu en plein stage le fait recommencer, une seule fois. Le classement compte les stages gagnés."),
        stages_intro="Les stages s'ouvrent l'un après l'autre : gagnez-en un pour ouvrir le suivant. Chacun a son climat, "
                     "sa musique, son sous-boss et son boss final. Deux stages de plus se cachent derrière des rideaux rouges : à vous de trouver comment les lever.",
        mid_boss="Sous-boss",
        final_boss="Boss final",
        relic="Relique",
        # 8. Entre les parties
        ch_meta="8. Entre les parties",
        meta_intro="À la fin d'une partie, une partie des rubis verts ramassés devient des **rubis rouges**, mis en banque "
                   "(plus si vous gagnez). Ils se dépensent depuis l'écran titre, dans la Boutique.",
        shop_h="Boutique de Kakariko",
        shop_intro="Des améliorations permanentes, achetées niveau par niveau. Les musiques achetées se jouent dans le **Juke-box**, une par une ou au hasard.",
        fairy_h="La Grande Fée",
        fairy_intro="Des bénédictions achetées une fois pour toutes. Les **offrandes** changent l'allure de votre nom dans les classements en ligne : trois couleurs, puis cinq **cadres dorés** de plus en plus chers (jusqu'à 10 milliards de rubis), chacun offert à la fontaine dans une petite scène. Validez une offrande déjà achetée pour choisir l'effet de votre nom, ou le nom simple.",
        relics_h="Reliques",
        relics_intro="La première victoire de chaque stage donne sa relique ; les champions en proposent d'autres. "
                     "Cinq reliques peuvent être équipées à la fois, dont **une légendaire et deux rares au plus**, dans les "
                     "**Préparatifs** (juste après le choix du stage), rangées par rang : légendaires (or), rares (violet), communes (bleu). "
                     "Toutes les légendaires donnent un projectile de plus.",
        seals_h="Défis : les Sceaux de Ganon",
        seals_intro="Des défis optionnels, réglés dans les **Préparatifs** : chaque sceau rend les parties plus dures, mais "
                    "rapporte plus de rubis et de points. À côté, la case **Tentez votre chance** tire au sort un bonus et un malus, sans changer le score ni les rubis ; nouveau tirage après une partie de 1 min 30 avec elle. Pas convaincu par le tirage ? La roue en tire un nouveau contre des rubis rouges, deux fois plus cher à chaque fois.",
        diff_h="Difficultés",
        diff_intro="Quatre difficultés, choisies dans les Préparatifs. Plus c'est dur, plus la banque et le score grimpent.",
        profile_h="Recueil, exploits et sauvegarde",
        profile="Le Recueil montre le bestiaire, les armes, les objets et les fusions du joueur actif. Dans le bestiaire, "
                "validez (ou cliquez) un ennemi déjà vaincu pour ouvrir sa fiche : son sprite animé à sa vraie taille "
                "et ses statistiques ; Gauche/Droite passe au suivant. Les armes, fusions et objets ont aussi leur fiche "
                "(niveau 1 et niveau maximal, effets, fusions). Dans la **Galerie**, Link se promène parmi les trophées, "
                "les armes, les objets, les figurines (à acheter en rubis rouges) et les statues des personnages "
                "débloqués (le dash permet d'y courir plus vite) : validez devant un socle pour ouvrir sa fiche ; la Grande Fée, au fond, donne l'avancement. Les Exploits rassemblent les trophées (bronze, "
                "argent, or : victoires, boss, collections...) et les statistiques. **La sauvegarde en ligne** se fait "
                "toute seule, après chaque partie et chaque achat. Son **code permanent**, cinq mots donnés par la fée, rend toute "
                "votre progression sur n'importe quel appareil : notez-le dans un carnet et ne le montrez à personne. Vous le "
                "retrouverez dans Options, onglet Sauvegarde, avec un code de 6 lettres qui **lie vos appareils**, et l'export de la "
                "progression sous forme de texte. Avant de désactiver la sauvegarde en ligne, l'onglet Sauvegarde explique ce qui se passe : la copie en ligne est effacée, les appareils liés ne se synchronisent plus, et chacun garde sa progression.",
        # 9. Score et classements
        ch_scores="9. Score et classements",
        score_h="Le score",
        score=[
            "Chaque partie, gagnée ou perdue, reçoit un score :",
            "**20 points** par ennemi vaincu, **10 points** par seconde de survie (une partie gagnée vaut toujours **10 000** points de temps), et pour chaque boss et la victoire des points qui suivent la difficulté : **2 500** et **15 000** en Facile, **5 000** et **15 000** en Normal, **10 000** et **30 000** en Difficile, **20 000** et **50 000** en Héros (chaque Sceau de Ganon y ajoute **5 000** par boss et environ **8 000** pour la victoire). Le tout est multiplié par la **difficulté** et les **Sceaux de Ganon** actifs. Enfin, chaque **rubis** ramassé ajoute **10 points**.",
            "**Combo** : enchaîner les ennemis remplit une jauge. À mi-jauge, chacun vaut **1,25 fois** ses points, puis **1,5 fois** quand elle est pleine et en flammes ; un coup reçu la vide. Chaque **fusion** donne **500 rubis verts**, et vaincre vite le **sous-boss de 4:30** rapporte aussi des points. Battre un **record du monde** rapporte **5 000 000 rubis rouges** (**1 000 000** pour le premier record d'un classement).",
            "Quand le **boss final** apparaît, les ennemis vaincus et le temps ne comptent plus : le vaincre vite ajoute un **bonus** aux points du temps, des boss et de la victoire : +100 % en moins de 5 secondes, 8 % de moins par tranche de 5 secondes, plus rien après 1 minute.",
            "Une **victoire sans mort** ajoute à la fin **50 000** points en Facile, **100 000** en Normal, **150 000** en Difficile et **250 000** en Héros ; avec une seule mort (ranimé par une fée) : **20 000**, **40 000**, **60 000** et **100 000**. Les Sceaux ne changent pas ce bonus. Le bilan de fin de partie et la fenêtre de chaque partie des classements détaillent le score, et les classements montrent les morts.",
            "Multiplicateur : x0,5 en Facile, x1 en Normal, x2 en Difficile, x4 en Héros ; chaque Sceau ajoute 25 % (jusqu'à x10 en Héros avec les six Sceaux). Les rubis gagnés suivent la même idée : "
            "jouer en Facile ne rapporte jamais plus qu'en Normal, et chaque Sceau rapporte plus.",
            "Les dix meilleures parties de chaque stage sont gardées pour chaque joueur. Les parties quittées et "
            "celles de moins de 30 secondes ne comptent pas.",
        ],
        boards_h="L'écran Classements",
        boards=[
            ("ui.scores_mine", "Vos dix meilleures parties sur le stage choisi. Validez une partie pour ouvrir sa fenêtre : son équipement, Revoir (le replay) et Publier. Après les stages, l'entrée Défi du jour garde votre meilleure partie de chaque jour, avec sa date. Le choix Tous réunit toutes vos parties finies, gagnées ou non. Dans un replay, un clic sur la barre du temps saute au bon moment."),
            ("ui.score_mode", "Solo, ou coop à 2, 3 ou 4 joueurs : chaque nombre de joueurs a ses propres classements."),
            ("ui.scores_story", "Choisissez d'abord A Link to the Past ou The Minish Cap. Tous les stages d'un coup d'œil, avec leurs 3 premiers et votre place. Validez un stage pour ouvrir son top 100 mondial, en solo ou en coop : le podium, puis tous les autres. Validez une partie pour voir son équipement et revoir son replay (le replay d'une coop suit le joueur qui a créé la salle)."),
            ("ui.daily", "S'ouvre une fois le Palais des Ténèbres gagné. Même personnage, même stage, mêmes Sceaux, mêmes reliques et même hasard pour tous, en Difficile ou en Héros selon le jour, "
                         "avec toutes les améliorations de Cocorico et toutes les faveurs de la Grande Fée, même sans les avoir achetées. Toutes les armes à débloquer y sont ouvertes et aucune relique ne s'y gagne. Essais illimités (parties d'au moins 3 minutes) : la "
                         "meilleure du jour compte et part toute seule. Les trois premiers gagnent 1 000 000, 500 000 et "
                         "250 000 rubis rouges, les autres participants 100 000. Un nouveau défi chaque jour."),
            ("ui.medals", "Trois colonnes : à gauche, vos médailles d'or, d'argent et de bronze gagnées au Défi du jour ; au milieu, les **Légendes d'Hyrule**, celles des classements des stages en solo : 1er or, 2e argent, 3e bronze ; à droite, les **Chevaliers d'Hyrule**, les mêmes en coop."),
            ("ui.scores_history", "Dans l'onglet Défi du jour : le podium des 7 derniers Défis du jour, une fois chaque journée terminée. Validez une partie pour voir son équipement et revoir son replay. L'historique complet est sur le site du jeu."),
        ],
        publish_h="Publier un score",
        publish=[
            "Validez une partie dans Mes parties : elle part dans le classement mondial sous le **nom de votre profil**. Avec l'option **Publier mes victoires**, les parties gagnées y vont d'office. Le serveur vérifie que la partie est vraisemblable, puis la rejoue depuis son replay : un score qui ne se retrouve pas est retiré ; si le nom est refusé, renommez le profil dans l'écran Joueurs.",
            "Seuls le nom et la partie sont envoyés (stage, version, score, temps, ennemis, niveau, personnage, "
            "difficulté). Aucune donnée personnelle n'est demandée. Le classement n'est contacté que quand vous "
            "ouvrez les onglets Monde ou Défi du jour, ou publiez une partie.",
            "Une partie en coop se publie sous les noms de toute l'équipe ; n'importe quel joueur de l'équipe peut "
            "l'envoyer, une seule fois.",
        ],
        # 10. Bestiaire
        ch_bestiary="10. Bestiaire d'Hyrule",
        bestiary_intro="Les créatures que vous croiserez. Méfiez-vous des chiffres : la difficulté et les Sceaux les rendent plus "
                       "robustes et plus dangereux.",
        stat_hp="PV",
        stat_dmg="Dégâts",
        stat_speed="Vitesse",
        boss_tag="Boss",
        # 11. Conseils
        ch_tips="11. Conseils de survivant",
        tips=[
            "La **Flûte** peut être proposée dès la première partie : son oiseau balaie toute une ligne d'ennemis. Fusionnée avec la **Cocotte**, elle devient le **Grand Envol** : trois oiseaux, et de temps en temps une petite fée qui rend un cœur si vous êtes blessé.",
            "Première partie ? Sur le premier stage, une fée relève une fois par partie un nouveau joueur, et la Grande Fée lui offre de quoi faire ses premiers achats.",
            "Ne restez jamais immobile : tournez autour de la horde plutôt que de la traverser.",
            "Le dash rend invulnérable un court instant : gardez-le pour sortir d'un encerclement.",
            "Cherchez les fusions en rose : une arme évoluée change une partie.",
            "Les élites lâchent des coffres : ne les laissez pas filer.",
            "Quand le Boo voleur apparaît, suivez la flèche : chaque seconde il vous vole des rubis.",
            "Un mauvais départ ? Les rubis mis en banque ne sont jamais perdus : chaque partie vous rend plus fort.",
            "Les Sceaux de Ganon multiplient le score : idéal pour grimper au classement mondial.",
        ],
        back_h="A Survivor to the Past",
        back=[
            "Fan game non officiel, gratuit et non commercial.",
            "Site : {site}",
            "Discord : {discord}",
            "Code source : {repo}",
        ],
        back_credits="Sprites, musiques et sons : *The Legend of Zelda: A Link to the Past* (Nintendo, 1991). "
                     "Planches de sprites : voir CREDITS.md. Moteur et jeu : projet libre A Survivor to the Past.",
        page="Page",
    ),
    "en": dict(
        file="Manual",
        booklet="INSTRUCTION BOOKLET",
        cover_note="Unofficial, free and non-commercial fan game",
        notice_h="Before you play",
        notice=[
            "Thank you for choosing **A Survivor to the Past**. This booklet explains everything you need to know to "
            "survive the hordes of Hyrule. Read it before playing and keep it close by: the monsters won't wait.",
            "**A Survivor to the Past** is an **unofficial**, free and non-commercial fan game, made by fans for fun. "
            "It is not produced, approved or endorsed by Nintendo. *The Legend of Zelda* and *A Link to the Past* "
            "are trademarks of Nintendo; the original sprites, music and sounds belong to them. The authors of the "
            "sprite sheets are credited in the CREDITS.md file.",
        ],
        needs_h="What you need",
        needs=[
            "**Windows 10 or 11** (64-bit), **Linux**, **macOS**, a Linux handheld (PortMaster), an **Android 8** "
            "or newer phone or tablet, or a recent **web browser** for the browser version.",
            "A keyboard (and mouse), a **gamepad** (Xbox, PlayStation, Switch Pro and most USB controllers), "
            "or a **touch screen**.",
        ],
        toc_h="Contents",
        legend_h="The Legend of Hyrule",
        legend=[
            "Long ago, the kingdom of Hyrule was saved by a young hero dressed in green. The wizard Agahnim was "
            "defeated, Ganon was sealed away in the Dark World, and peace returned to the Triforce.",
            "But no seal lasts forever. One stormy night, the gates of the Dark World cracked open, and a tide of "
            "monsters poured into Hyrule: cursed soldiers, Moblins, Lynels, and creatures no one had seen for "
            "centuries.",
            "There are no dungeons left to explore, no puzzles left to solve: only waves, ever larger. To close each "
            "gate, you must hold out until its master shows itself, defeat it, then walk through the exit it guarded.",
            "You are that survivor. Every rupee you pick up makes you stronger, every chest may turn a weapon into "
            "a legend. And if you fall, what you earned will help whoever takes up the sword next.",
        ],
        legend_quote="Survive, again and again... until dawn returns to Hyrule.",
        ch_start="1. Before You Start",
        install_h="Installing and launching",
        install=[
            "**Windows**: extract the **whole** archive into a folder (Documents, Desktop...), then launch "
            "“A Survivor to the Past.exe”. The game is not signed, so Windows may say “Windows protected "
            "your PC”: click “More info”, then “Run anyway”.",
            "**Linux, macOS, handhelds (PortMaster) and Android**: on the same download page, take the archive for "
            "your system (or the .apk file for Android) and follow its README.txt. On a handheld, copy the game "
            "folder into PortMaster's ports folder: it then shows up in the games list.",
            "**Browser**: open the game's website and choose “Play in your browser”. Your settings and players "
            "are kept in that browser.",
            "**Updates**: at launch the game checks for a new version. In “Automatic” mode it downloads it and "
            "installs it at the next launch. Your players and settings are always kept.",
        ],
        title_h="The title screen",
        title_txt="Under the storm, by the lake of Hyrule, after an introduction that any button skips, the title screen offers:",
        menu=[
            ("ui.play", "Choose a mode (A Link to the Past, The Minish Cap or Master Quest), a character, then a stage, and set off."),
            ("ui.coop", "Play online together (2 to 4): create a room or join one with its code."),
            ("ui.player_item", "The active player (name and avatar). Opens the players screen."),
            ("ui.shop", "Spend your red rupees: Kakariko upgrades, Great Fairy blessings, characters, outfits, music."),
            ("ui.custom", "Give the characters of your choice other stats, another starting weapon or an aura."),
            ("ui.collection", "Bestiary, weapons, items and fusions found by the active player, and the **Gallery**, where Link walks among trophies, weapons, items, figurines and statues."),
            ("ui.exploits", "Trophies (bronze, silver, gold) and statistics of the active player."),
            ("ui.scores", "The best scores of every stage: yours, the other players', the world's."),
            ("ui.options", "Sound, video, retro filters (title screen included), performance mode (five settings, one of which only hides damage numbers), enemy shot outline (3 styles), language, controls, updates and save."),
            ("ui.about", "Credits and links (website, Discord, source code), and the end credits to watch again."),
        ],
        players_h="The players screen",
        players=[
            "Up to **five players** can share the game on the same computer. Each one has a name, an avatar "
            "(thirty characters and monsters from A Link to the Past) and their own progress: stages won, banked "
            "rupees, purchases, relics, bestiary and best scores.",
            "On the very first launch, the game asks for a **name**, then a **portrait**: the player is only saved "
            "once both are chosen.",
            "Pick an empty slot to **create** a player, or another player to **play as them**. On the active player, "
            "confirm to **rename** and use Left/Right to change the **avatar**.",
            "**Delete** erases the active player and all their progress, after three confirmations. Careful: "
            "there is no way back.",
        ],
        name_h="Entering a name",
        name=[
            "With a keyboard, just type the name (12 characters at most), Backspace to erase, Enter to confirm, "
            "Esc to cancel. With a gamepad or mouse, pick letters in the grid, then “Confirm”.",
        ],
        ch_controls="2. Controls",
        controls_intro="Play with a keyboard, keyboard and mouse, or a gamepad. Every gameplay key can be changed in "
                       "Options > Controls.",
        controls_cols=("Action", "Keyboard", "Mouse", "Gamepad"),
        controls=[
            ("Move", "W A S D / arrows", "", "Left stick / D-pad"),
            ("Aim and attack", "J", "Left click (aims at the cursor)", "X / right trigger"),
            ("Dash (quick dodge)", "Space / K", "Right click", "A / left trigger"),
            ("Automatic or manual attacks", "Tab / R", "", "Y"),
            ("Pause", "Esc / P", "", "Start"),
            ("Zoom in / out (4 levels)", "E / Q", "Wheel", "R / L"),
            ("Menus: confirm", "Enter / Space / J", "Left click", "A"),
            ("Menus: back", "Esc / Backspace", "Right click", "B"),
            ("Menus: previous / next tab", "Q / E", "Click the tab", "L / R"),
            ("Characters: color", "R", "Click the arrows", "Y"),
            ("Characters: favorite", "N", "Click the star", "Left trigger"),
            ("Characters, shop: search", "F", "Click the button", "X"),
            ("Jukebox: next track", "M", "", "Right trigger"),
            ("Menus: scroll a list", "Arrows", "Mouse wheel", "Left stick / D-pad"),
            ("Fullscreen", "F11 / Alt + Enter", "", "Select"),
        ],
        vibration="On Windows, on Linux and in the browser, the controller vibrates at the big moments; a setting in the Options turns it off.",
        controls_note="Letters are those of a QWERTY keyboard (ZQSD on an AZERTY keyboard). By default your weapons attack "
                      "the nearest enemy on their own; in manual mode they aim where you aim. "
                      "Single-target weapons go for a boss in range first. The boomerang always flies where you walk: a "
                      "small arc of dots around your character shows its direction and lights up as it recharges.",
        touch_note="**Touch screen**: put your thumb on the left half of the screen and a joystick appears under it "
                   "to move. On the right half, a second joystick aims (in manual mode your weapons strike in its "
                   "direction). The buttons at the bottom right dash and switch the attack mode (A / M); at the top "
                   "right, Pause and the zoom magnifier. In menus, tap to choose and drag to scroll.",
        ch_screen="3. The Game Screen",
        screen_intro="Everything to keep an eye on during a run:",
        hud=[
            ("Hearts", "Your life. At zero the run is lost (unless a fairy revives you)."),
            ("Experience bar", "Fills up with the rupees you collect. When full: level up and a choice of upgrade."),
            ("Time", "The run's clock. The mid-boss arrives around 4:30, the final boss at 9:30."),
            ("Rupees", "Green: the rupees collected during the run. Red: red rupees, the shop's currency, "
                        "which you keep at the end of the run."),
            ("Weapons and items", "Your 6 weapon slots and 6 item slots, with their levels."),
            ("Relics", "Just below, in golden slots: the relics equipped for this run."),
            ("Spare lives", "At the top right, under the enemies defeated: how many fairies can still bring you back."),
            ("Health bars", "At the top of the screen for bosses (two shields above it: the boss is immune); under mini-bosses, champions and the thief Boo."),
            ("Edge arrows", "They point toward chests (gold), wandering champions (purple), the Boo (green) and the Bob-omb."),
        ],
        ch_run="4. How a Run Goes",
        run=[
            "A run lasts about ten minutes. The waves of monsters keep growing; your weapons strike on their own, "
            "it's up to you to move, dodge and choose your upgrades well.",
            "Around **4:30** a mid-boss shows up. At **9:30** the **final boss** awakens: defeat it and the **exit portal** "
            "opens. Step into it to win the stage.",
        ],
        levelup_h="Leveling up",
        levelup=[
            "Each level offers **three choices**: a new weapon, a new item, or an upgrade of what you already have "
            "(up to level 4 for weapons, 3 for items).",
            "Choices shown **in pink** can **fuse** with a weapon or item you already own: that's the road to an "
            "evolution. The partner you already have hops on the card.",
            "Below the cards, **Reroll** offers three new choices and **Skip** ends the level without taking anything. "
            "You get **2 of each per run**; the shop and two relics from wandering champions add more.",
            "Six weapons must be **earned**: the slingshot, Roc's feather, lantern, gust jar, ocarina and Din's fire "
            "only appear after you defeat a given **boss** once (Hinox, Lanmola, Helmasaur King, Arrghus, Moldorm, Agahnim). The weapon can be offered in that same run, then in every run after; the records "
            "tell you which boss to defeat.",
            "Every bonus (might, luck, area...) has a **maximum**, shown on the cards, in the pause menu and on the **Stats** page of the Preparations. Anything beyond it doesn't count.",
        ],
        chest_h="Chests and evolutions",
        chest=[
            "**Elite** enemies (golden outline) drop a chest. It holds upgrades, or an **evolution**: a weapon at its "
            "maximum level, together with its partner item also at maximum level, turns into its legendary form. "
            "Bosses drop a big chest.",
            "Some items partner with **two weapons**, but an item serves **only one fusion per run**: the first "
            "weapon to be ready wins it; if both are ready at once, the chest lets you pick which one evolves. "
            "At level-up, possible fusion items are separated by \"or\": a weapon fuses with only one of them. An item wanted by two of your weapons gets an orange frame (\"Only one fusion\" tag), an item already used is greyed out (\"Already used\"). When you hold a weapon and the item for its **ultimate fusion**, that fusion always comes first: the weapon waits for that item, and no other weapon takes it (\"Ultimate first\").",
        ],
        drops_h="What lies on the ground",
        drops=[
            ("rupee", "**Rupee** (green, blue or red): experience, and rupees for the bank."),
            ("heart", "**Heart**: restores a little life."),
            ("fairy", "**Fairy**: restores all your life."),
            ("magnet", "**Bug-Catching Net**: pulls every dropped rupee, wherever it is."),
            ("medallion", "**Ice Arrow**: freezes every enemy (bosses only for a moment)."),
            ("star", "**Star**: 5 seconds of invincibility and speed (+25%), and every enemy you touch takes 100 damage."),
            ("hammer", "**Hammer**: takes away half the health of the enemies on screen (except bosses) and stuns them."),
            ("arrows", "**Twin arrows**: for 5 seconds, twice as many shots, twice as fast."),
            ("shield", "**Shield**: no damage for 5 seconds."),
            ("mushroom", "**Puffshroom**: for 5 seconds, its spores slow and wear down the enemies around you, and half of their hits miss you."),
            ("bomb", "**Bob-omb** (rare): blows away every enemy, wherever it is (except bosses and champions)."),
        ],
        drops_note="Bushes, pots and other scenery break, and sometimes hide rupees, hearts, fairies, ice arrows or stars. These items are rare: **Luck** gives more of them, up to twice as many at +100%.",
        shots_h="Enemy shots",
        shots="Archers, Lynels, wizards and bosses shoot. Their projectiles have a clear outline (three styles in the Options), and their hitbox is a "
              "little smaller than their drawing: a graze doesn't count. As in the games of old, a projectile about to "
              "vanish blinks. "
              "Arrows and slingshot seeds destroy the enemy shots they cross, except lobbed ones and bosses' shots.",
        encounters_h="Encounters",
        champion="**Wandering champions**: a stronger enemy waits somewhere; an arrow shows the way. Beat it for a reward "
                 "of your choice: a blessing, a special weapon upgrade, or a relic you keep if you win the stage.",
        thief="**Thief Boo**: two or three times per run, a Boo shows up and steals your rupees bit by bit (up to 30%). "
              "It darts away when you get close and leaves with its loot after 45 seconds. Catch it and defeat it: it "
              "**gives back what it stole** and pulls in every rupee still on the ground!",
        merchant="**Weapon Merchant**: at the start of a run he offers, once, to trade your starting weapon for one of six others, for red rupees. He doesn't stay long!",
        hyu="**Hyu**: it shows up at **8:30** and leaves at **9:00**. Beat it in time and it leaves a Puffshroom and red rupees, right before the final boss.",
        guest=("Mini-boss", "Every stage has its own: it arrives at **7:00**, with its own music and attacks, which change at half life. Beat it before **8:30**: it leaves a star and a big score bonus, and the price of your Witch's potion is refunded."),
        cave=("Mad Batter's Cave", "Revealed by a Great Fairy blessing: once per run, at **3:30**, it opens for 15 seconds. Step inside for one of its nine gifts, which lasts the whole run. Ignore it, and a Chain Chomp comes out... and it isn't happy! Beating it gives you the gift too."),
        coop_h="Playing together: online co-op",
        coop=[
            "From **2 to 4 players**, each on their own computer, phone or browser, with the same game version. In "
            "**Online co-op**, one player creates a room and shares its **4-letter code**; the others type it to join. "
            "Everyone picks a character, a color and relics; only the host chooses the stage, the difficulty and "
            "the Seals, then starts the run.",
            "Enemies get more health and come in larger numbers with each player. A fallen player can be "
            "**revived**: stay next to them for three seconds.",
            "When you level up or open a chest, **the run goes on** for the others. While you choose, your character "
            "doesn't attack, but enemies ignore you for **10 seconds** (countdown at the top of the screen); after "
            "that, choose fast!",
            "In co-op there is no thief Boo, no wandering champion and no one to meet; the Bob-omb is still there. "
            "The team score counts the enemies defeated by everyone.",
        ],
        ch_gear="5. Weapons and Items",
        gear_intro="You start with your character's weapon. The others come as you level up. Six weapons and six items at "
                   "most: every choice matters.",
        weapons_h="Weapons",
        passives_h="Items",
        evos_h="Evolutions",
        evos_intro="A weapon at **level 4** plus its partner item at **max level**: the next chest evolves it. On level-up cards, an owned partner shows its level dots next to its icon.",
        evos_cols=("Weapon", "Item", "Evolution"),
        ch_chars="6. Characters",
        chars_intro="Each character has a starting weapon and stats drawn from their own universe, with as many strengths as weaknesses. The others unlock as you play. "
                    "Here are 20 of the 431 characters, picked because they differ in size, abilities and universe; the others, including more than 300 from the A Link to the Past Randomizer sprites, "
                    "are sorted by universe (left / right on the universe name, above the grid): some unlock through "
                    "feats, the rest are bought in the shop (Characters tab), like the *Clair Obscur: Expedition 33* "
                    "party. Every day, the **Wanted** list (top of the My picks tab) names the 8 unlocked characters you play the "
                    "least: a run with one of them banks x1.5 red rupees. "
                    "Win with one: their poster is stamped **Captured** and another takes their place. Each stage won also gives an **aura**, a colored glow to wear around any character. The **Customize** menu gives them that aura, other stats or another starting weapon. **Search** finds a character by name, bonus, starting weapon or favorites, and keeps your 5 favorite searches.",
        unlocked="Available from the start.",
        ch_stages="7. Stages",
        dlc=("The \"DLC\"", "A joke that came true: **seven free stages** in the world of *The Minish Cap*, with its monsters, bosses, music and ending. Win the **first 3 stages**, then choose **The Minish Cap** in the Play menu. Its stages are in the Story tab of the Leaderboards, and its creatures their place in the game's Bestiary."),
        master=('Master Quest', 'Opens once you have beaten **Ganon** and **Vaati**. One life, one hero, and stages drawn from both games, harder and harder. The first is always **Inside the Deku Tree**. Before you leave, the Great Deku Tree lends his **relics**, chosen only once; the six Seals are active and every upgrade is free. Your weapons and their levels stay with you. There is no fusion during a run: the Tree offers one **after each win**. At 7:00, **Morshu** comes to sell his goods; from the sixth stage on, a mini-boss takes his place. At the Tree, Pause lets you save and quit. Closing the game during a stage restarts it, once only. The leaderboard counts the stages won.'),
        stages_intro="Stages open one after the other: win one to open the next. Each has its own weather, music, mid-boss "
                     "and final boss. Two more stages hide behind red curtains: it's up to you to find out how to raise them.",
        mid_boss="Mid-boss",
        final_boss="Final boss",
        relic="Relic",
        ch_meta="8. Between Runs",
        meta_intro="At the end of a run, part of the green rupees you collected becomes **red rupees**, banked for good "
                   "(more if you win). Spend them from the title screen, in the Shop.",
        shop_h="Kakariko Shop",
        shop_intro="Permanent upgrades, bought level by level. The music you buy plays in the **Jukebox**, one track at a time or shuffled.",
        fairy_h="The Great Fairy",
        fairy_intro="Blessings bought once and for all. **Offerings** change how your name looks on the online leaderboards: three colors, then five **golden frames**, each pricier than the last (up to 10 billion rupees), each given at the fountain in a short scene. Confirm an offering you already bought to choose the effect of your name, or the plain name.",
        relics_h="Relics",
        relics_intro="The first win on each stage grants its relic; champions offer others. Five relics can be equipped at "
                     "once, with **at most one legendary and two rares**, in the **Preparations** screen (right after choosing "
                     "the stage), sorted by rank: legendary (gold), rare (purple), common (blue). Every legendary gives one extra projectile.",
        seals_h="Challenges: Ganon's Seals",
        seals_intro="Optional challenges, set in the **Preparations** screen: each seal makes runs harder, but earns more "
                    "rupees and points. Next to them, the **Test Your Luck** checkbox draws one perk and one flaw at random, with no change to score or rupees; new draw after a 90-second run with it. Not convinced by the draw? The wheel draws a new one for red rupees, twice as expensive each time.",
        diff_h="Difficulties",
        diff_intro="Four difficulties, chosen in the Preparations screen. The harder, the higher the bank and the score.",
        profile_h="Collection, achievements and save",
        profile="The Collection shows the active player's bestiary, weapons, items and fusions. In the bestiary, confirm (or "
                "click) an enemy you have defeated to open its card: its animated sprite at its real size and its "
                "statistics; Left/Right moves to the next one. Weapons, fusions and items have their card too (level 1 "
                "and max level, effects, fusions). In the **Gallery**, Link walks among the trophies, weapons, items, "
                "figurines (bought with red rupees) and the statues of unlocked characters: confirm in front of a "
                "plinth to open its card (dash to cross the room faster); the Great Fairy, at the back, shows your progress. Achievements gather the trophies (bronze, silver, gold: "
                "wins, bosses, collections...) and the statistics. The **online save** takes care of "
                "itself, after every run and every purchase. Its **permanent code**, five words given by the fairy, brings all your "
                "progress back on any device: write it down in a notebook and show it to no one. You will find it in Options, Save "
                "tab, with a 6-letter code that **links your devices** and the export of your progress as text. Before you turn online save off, the Save tab explains what happens: the online copy is deleted, linked devices stop syncing, and each one keeps its progress.",
        ch_scores="9. Score and Leaderboards",
        score_h="The score",
        score=[
            "Every run, won or lost, gets a score:",
            "**20 points** per enemy defeated, **10 points** per second survived (a won run is always worth **10,000** time points), and points for each boss and the victory that depend on the difficulty: **2,500** and **15,000** on Easy, **5,000** and **15,000** on Normal, **10,000** and **30,000** on Hard, **20,000** and **50,000** on Hero (each Ganon's Seal adds **5,000** per boss and about **8,000** for the victory). Everything is multiplied by the **difficulty** and the active **Ganon's Seals**. Last, every **rupee** you picked up adds **10 points**.",
            "**Combo**: chaining enemies fills a gauge. Halfway, each one is worth **1.25 times** its points, then **1.5 times** once it is full and in flames; taking a hit empties it. Each **fusion** gives **500 green rupees**, and beating the **4:30 mid-boss** fast is worth points too. Beating a **world record** pays **5,000,000 red rupees** (**1,000,000** for the first record of a leaderboard).",
            "When the **final boss** appears, enemies defeated and time stop counting: beating it fast adds a **bonus** to the time, bosses and victory points: +100% under 5 seconds, 8% less for every 5 seconds, nothing after 1 minute.",
            "A **deathless victory** adds, at the end, **50,000** points on Easy, **100,000** on Normal, **150,000** on Hard and **250,000** on Hero; with a single death (saved by a fairy): **20,000**, **40,000**, **60,000** and **100,000**. Seals do not change this bonus. The end-of-run summary and each run's window in the leaderboards break the score down, and the leaderboards show the deaths.",
            "Multiplier: x0.5 on Easy, x1 on Normal, x2 on Hard, x4 on Hero; each Seal adds 25% (up to x10 on Hero with all six Seals). Banked rupees follow the same idea: Easy never pays more than "
            "Normal, and every Seal pays more.",
            "Each player keeps their ten best runs on every stage. Runs you quit and runs shorter than 30 seconds "
            "don't count.",
        ],
        boards_h="The Leaderboards screen",
        boards=[
            ("ui.scores_mine", "Your ten best runs on the chosen stage. Confirm a run to open its window: its build, Watch (the replay) and Publish. After the stages, the Daily Challenge entry keeps your best run of each day, with its date. The All choice gathers every run you finished, won or not. In a replay, a click on the time bar jumps to that moment."),
            ("ui.score_mode", "Solo, or co-op with 2, 3 or 4 players: each number of players has its own leaderboards."),
            ("ui.scores_story", "First choose A Link to the Past or The Minish Cap. Every stage at a glance, with its top 3 and your place. Confirm a stage to open its world top 100, solo or co-op: the podium, then everyone else. Confirm a run to see its build and watch its replay (a co-op replay follows the player who created the room)."),
            ("ui.daily", "Opens once you win the Palace of Darkness. Same character, stage, Seals, relics and luck for everyone, on Hard or Hero depending on the day, with every Kakariko "
                         "upgrade and Great Fairy blessing, even if you haven't bought them. Every unlockable weapon is open and no relic can be won there. Unlimited tries (runs of at least 3 minutes): your best of the day counts and is sent "
                         "on its own. The top three win 1,000,000, 500,000 and 250,000 red rupees, every other player 100,000. A new "
                         "challenge every day."),
            ("ui.medals", "Three columns: on the left, your gold, silver and bronze medals from the Daily Challenge; in the middle, the **Legends of Hyrule**, those of the solo stage leaderboards: 1st gold, 2nd silver, 3rd bronze; on the right, the **Knights of Hyrule**, the same in co-op."),
            ("ui.scores_history", "In the Daily Challenge tab: the podium of the last 7 Daily Challenges, once each day is over. Confirm a run to see its build and watch its replay. The full history is on the game's website."),
        ],
        publish_h="Publishing a score",
        publish=[
            "Confirm a run in My runs: it goes to the world leaderboard under your **profile name**. With the **Publish my wins** option, won runs go there automatically. The server checks that the run is plausible, then replays it from its replay: a score that cannot be found again is removed; if the name is refused, rename the profile in the Players screen.",
            "Only the name and the run are sent (stage, version, score, time, enemies, level, character, difficulty). "
            "No personal data is asked for. The leaderboard is only contacted when you open the World or Daily "
            "Challenge tabs, or publish a run.",
            "A co-op run is published under the names of the whole team; any player of the team can send it, once.",
        ],
        ch_bestiary="10. Bestiary of Hyrule",
        bestiary_intro="The creatures you will meet. Don't trust the numbers too much: difficulty and Seals make them tougher "
                       "and more dangerous.",
        stat_hp="HP",
        stat_dmg="Damage",
        stat_speed="Speed",
        boss_tag="Boss",
        ch_tips="11. Survivor's Tips",
        tips=[
            "The **Flute** can be offered from your very first run: its bird sweeps a whole line of enemies. Fused with the **Cucco**, it becomes **Great Flight**: three birds, and now and then a small fairy that restores a heart if you are hurt.",
            "First run? On the first stage, a fairy revives new players once per run, and the Great Fairy gives them enough for their first purchases.",
            "Never stand still: circle around the horde rather than cutting through it.",
            "The dash makes you invulnerable for a moment: keep it to escape when surrounded.",
            "Look for pink fusions: an evolved weapon changes a run.",
            "Elites drop chests: don't let them slip away.",
            "When the thief Boo appears, follow the arrow: every second it steals more rupees.",
            "Bad start? Banked rupees are never lost: every run makes you stronger.",
            "Ganon's Seals multiply the score: ideal for climbing the world leaderboard.",
        ],
        back_h="A Survivor to the Past",
        back=[
            "Unofficial, free and non-commercial fan game.",
            "Website: {site}",
            "Discord: {discord}",
            "Source code: {repo}",
        ],
        back_credits="Sprites, music and sounds: *The Legend of Zelda: A Link to the Past* (Nintendo, 1991). "
                     "Sprite sheets: see CREDITS.md. Engine and game: the open-source A Survivor to the Past project.",
        page="Page",
    ),
}

# allemand, espagnol, italien, portugais, japonais : manual_text_more.py
from manual_text_more import T_MORE  # noqa: E402

T.update(T_MORE)
