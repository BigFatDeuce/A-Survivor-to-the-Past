"""Textes du manuel en allemand, espagnol, italien, portugais et japonais (meme structure que manual_text.T,
traduits depuis l'anglais). A relire a chaque version, comme manual_text.py."""

T_MORE = {
    "de": dict(
        file="Handbuch",
        booklet="SPIELANLEITUNG",
        cover_note="Inoffizielles, kostenloses und nicht kommerzielles Fan-Spiel",
        notice_h="Vor dem Spielen",
        notice=[
            "Danke, dass du dich für **A Survivor to the Past** entschieden hast. Dieses Heft erklärt alles, was du "
            "wissen musst, um die Horden Hyrules zu überleben. Lies es vor dem Spielen und halte es griffbereit: die "
            "Monster warten nicht.",
            "**A Survivor to the Past** ist ein **inoffizielles**, kostenloses und nicht kommerzielles Fan-Spiel, von "
            "Fans zum Spaß gemacht. Es wird von Nintendo weder produziert noch genehmigt oder unterstützt. *The Legend "
            "of Zelda* und *A Link to the Past* sind Marken von Nintendo; die originalen Sprites, Musik und Klänge "
            "gehören Nintendo. Die Autoren der Sprite-Sheets werden in der Datei CREDITS.md genannt.",
        ],
        needs_h="Was du brauchst",
        needs=[
            "**Windows 10 oder 11** (64 Bit), **Linux**, **macOS**, einen Linux-Handheld (PortMaster), ein Smartphone "
            "oder Tablet mit **Android 8** oder neuer, oder einen aktuellen **Webbrowser** für die Browser-Version.",
            "Eine Tastatur (und Maus), einen **Controller** (Xbox, PlayStation, Switch Pro und die meisten USB-Controller) "
            "oder einen **Touchscreen**.",
        ],
        toc_h="Inhalt",
        legend_h="Die Legende von Hyrule",
        legend=[
            "Vor langer Zeit wurde das Königreich Hyrule von einem jungen Helden in Grün gerettet. Der Zauberer Agahnim "
            "wurde besiegt, Ganon in der Schattenwelt versiegelt, und über dem Triforce kehrte Frieden ein.",
            "Doch kein Siegel hält ewig. In einer stürmischen Nacht öffneten sich die Tore der Schattenwelt einen "
            "Spalt, und eine Flut von Monstern ergoss sich über Hyrule: verfluchte Soldaten, Moblins, Leunen und "
            "Kreaturen, die seit Jahrhunderten niemand mehr gesehen hatte.",
            "Es gibt keine Dungeons mehr zu erkunden, keine Rätsel mehr zu lösen: nur Wellen, immer größer. Um jedes "
            "Tor zu schließen, musst du durchhalten, bis sein Herr erscheint, ihn besiegen und dann durch den Ausgang "
            "gehen, den er bewachte.",
            "Du bist dieser Überlebende. Jede Rubine, die du aufsammelst, macht dich stärker, jede Truhe kann eine Waffe "
            "zur Legende machen. Und wenn du fällst, hilft das Verdiente dem, der als Nächstes das Schwert ergreift.",
        ],
        legend_quote="Überleben, wieder und wieder... bis die Morgendämmerung nach Hyrule zurückkehrt.",
        ch_start="1. Bevor du beginnst",
        install_h="Installieren und starten",
        install=[
            "**Windows**: entpacke das **ganze** Archiv in einen Ordner (Dokumente, Desktop...) und starte "
            "„A Survivor to the Past.exe“. Das Spiel ist nicht signiert, daher kann Windows „Der Computer wurde durch "
            "Windows geschützt“ anzeigen: klicke auf „Weitere Informationen“, dann auf „Trotzdem ausführen“.",
            "**Linux, macOS, Handhelds (PortMaster) und Android**: lade auf derselben Download-Seite das Archiv für dein "
            "System (oder die .apk-Datei für Android) und folge seiner README.txt. Auf einem Handheld kopierst du den "
            "Spielordner in den ports-Ordner von PortMaster: dann erscheint es in der Spieleliste.",
            "**Browser**: öffne die Website des Spiels und wähle „Im Browser spielen“. Deine Einstellungen und Spieler "
            "bleiben in diesem Browser gespeichert.",
            "**Updates**: beim Start prüft das Spiel, ob es eine neue Version gibt. Im Modus „Automatisch“ lädt es sie "
            "herunter und installiert sie beim nächsten Start. Deine Spieler und Einstellungen bleiben immer erhalten.",
        ],
        title_h="Der Titelbildschirm",
        title_txt="Im Gewitter, am Ufer des Hylia-Sees, bietet der Titelbildschirm nach einer Einleitung, die jede Taste überspringt:",
        menu=[
            ("ui.play", "Wähle einen Modus (A Link to the Past, The Minish Cap oder Master Quest), eine Figur, dann eine Stage, und zieh los."),
            ("ui.coop", "Online zusammen spielen (2 bis 4): erstelle einen Raum oder tritt einem mit seinem Code bei."),
            ("ui.player_item", "Der aktive Spieler (Name und Avatar). Öffnet den Spielerbildschirm."),
            ("ui.shop", "Gib deine roten Rubine aus: Verbesserungen in Kakariko, Segen der Großen Fee, Figuren, Outfits, Musik."),
            ("ui.custom", "Gib den Figuren deiner Wahl andere Werte, eine andere Startwaffe oder eine Aura."),
            ("ui.collection", "Bestiarium, Waffen, Gegenstände und Fusionen des aktiven Spielers, und die **Galerie**, in der Link zwischen Trophäen, Waffen, Gegenständen, Figuren und Statuen umhergeht."),
            ("ui.exploits", "Trophäen (Bronze, Silber, Gold) und Statistiken des aktiven Spielers."),
            ("ui.scores", "Die besten Punktzahlen jeder Stage: deine, die der anderen Spieler, die der Welt."),
            ("ui.options", "Ton, Bild, Retro-Filter (auch auf dem Titelbild), Leistungsmodus (fünf Stufen, eine blendet nur die Schadenszahlen aus), Rand feindlicher Schüsse (3 Stile), Sprache, Steuerung, Updates und Speicherstand."),
            ("ui.about", "Credits und Links (Website, Discord, Quellcode) und der Abspann zum erneuten Ansehen."),
        ],
        players_h="Der Spielerbildschirm",
        players=[
            "Bis zu **fünf Spieler** können sich das Spiel auf demselben Computer teilen. Jeder hat einen Namen, einen "
            "Avatar (dreißig Figuren und Monster aus A Link to the Past) und seinen eigenen Fortschritt: gewonnene "
            "Stages, gesparte Rubine, Käufe, Relikte, Bestiarium und Bestwerte.",
            "Beim allerersten Start fragt das Spiel nach einem **Namen**, dann nach einem **Porträt**: der Spieler wird "
            "erst gespeichert, wenn beides gewählt ist.",
            "Wähle einen leeren Platz, um einen Spieler zu **erstellen**, oder einen anderen Spieler, um **mit ihm zu "
            "spielen**. Beim aktiven Spieler bestätigst du, um ihn **umzubenennen**, und wechselst mit Links/Rechts den "
            "**Avatar**.",
            "**Löschen** entfernt den aktiven Spieler und seinen ganzen Fortschritt, nach drei Bestätigungen. "
            "Vorsicht: das lässt sich nicht rückgängig machen.",
        ],
        name_h="Einen Namen eingeben",
        name=[
            "Mit einer Tastatur tippst du den Namen einfach ein (höchstens 12 Zeichen), Rücktaste zum Löschen, Enter zum "
            "Bestätigen, Esc zum Abbrechen. Mit Controller oder Maus wählst du die Buchstaben im Raster, dann "
            "„Bestätigen“.",
        ],
        ch_controls="2. Steuerung",
        controls_intro="Spiele mit Tastatur, Tastatur und Maus oder Controller. Jede Spieltaste lässt sich unter "
                       "Optionen > Steuerung ändern.",
        controls_cols=("Aktion", "Tastatur", "Maus", "Controller"),
        controls=[
            ("Bewegen", "W A S D / Pfeiltasten", "", "Linker Stick / Steuerkreuz"),
            ("Zielen und angreifen", "J", "Linksklick (zielt auf den Zeiger)", "X / rechter Trigger"),
            ("Dash (schnelles Ausweichen)", "Leertaste / K", "Rechtsklick", "A / linker Trigger"),
            ("Automatische oder manuelle Angriffe", "Tab / R", "", "Y"),
            ("Pause", "Esc / P", "", "Start"),
            ("Heran- / herauszoomen (4 Stufen)", "E / Q", "Mausrad", "R / L"),
            ("Menüs: bestätigen", "Enter / Leertaste / J", "Linksklick", "A"),
            ("Menüs: zurück", "Esc / Rücktaste", "Rechtsklick", "B"),
            ("Menüs: vorheriger / nächster Reiter", "Q / E", "Klick auf den Reiter", "L / R"),
            ("Figuren: Farbe", "R", "Klick auf die Pfeile", "Y"),
            ("Figuren: Favorit", "N", "Klick auf den Stern", "Linker Trigger"),
            ("Figuren, Laden: suchen", "F", "Klick auf den Knopf", "X"),
            ("Jukebox: nächstes Stück", "M", "", "Rechter Trigger"),
            ("Menüs: Liste scrollen", "Pfeiltasten", "Mausrad", "Linker Stick / Steuerkreuz"),
            ("Vollbild", "F11 / Alt + Enter", "", "Select"),
        ],
        vibration="Unter Windows, Linux und im Browser vibriert der Controller in den großen Momenten; in den Optionen lässt sich das abschalten.",
        controls_note="Die Buchstaben sind die einer QWERTY-Tastatur. Standardmäßig greifen deine Waffen von selbst den "
                      "nächsten Gegner an; im manuellen Modus zielen sie dorthin, wohin du zielst. "
                      "Waffen mit einem einzigen Ziel greifen zuerst einen Boss in Reichweite an. Der Bumerang fliegt immer "
                      "in deine Laufrichtung: ein kleiner Punktbogen um deine Figur zeigt die Richtung und füllt sich, "
                      "während er nachlädt.",
        touch_note="**Touchscreen**: lege den Daumen auf die linke Bildschirmhälfte, und darunter erscheint ein Joystick "
                   "zum Bewegen. Auf der rechten Hälfte zielt ein zweiter Joystick (im manuellen Modus schlagen deine "
                   "Waffen in seine Richtung). Die Knöpfe unten rechts lösen den Dash aus und wechseln den Angriffsmodus "
                   "(A / M); oben rechts Pause und die Zoom-Lupe. In Menüs tippst du zum Auswählen und ziehst zum Scrollen.",
        ch_screen="3. Der Spielbildschirm",
        screen_intro="Alles, was du während eines Laufs im Auge behalten solltest:",
        hud=[
            ("Herzen", "Deine Lebensenergie. Bei null ist der Lauf verloren (außer eine Fee belebt dich wieder)."),
            ("Erfahrungsleiste", "Füllt sich mit den gesammelten Rubinen. Wenn sie voll ist: Stufenaufstieg und eine Verbesserung zur Wahl."),
            ("Zeit", "Die Uhr des Laufs. Der Zwischenboss erscheint gegen 4:30, der Endboss um 9:30."),
            ("Rubine", "Grün: die im Lauf gesammelten Rubine. Rot: rote Rubine, die Währung des Ladens, die du am "
                       "Ende des Laufs behältst."),
            ("Waffen und Gegenstände", "Deine 6 Waffenplätze und 6 Gegenstandsplätze, mit ihren Stufen."),
            ("Relikte", "Direkt darunter, in goldenen Feldern: die für diesen Lauf ausgerüsteten Relikte."),
            ("Leben in Reserve", "Oben rechts, unter den besiegten Gegnern: wie viele Feen dich noch wiederbeleben können."),
            ("Lebensleisten", "Oben am Bildschirm für Bosse (zwei Schilde darüber: der Boss ist immun); unter Minibossen, Champions und dem diebischen Boo."),
            ("Randpfeile", "Sie zeigen zu Truhen (gold), wandernden Champions (lila), dem Boo (grün) und der Bob-omb."),
        ],
        ch_run="4. Ablauf eines Laufs",
        run=[
            "Ein Lauf dauert etwa zehn Minuten. Die Monsterwellen werden immer größer; deine Waffen schlagen von selbst "
            "zu, an dir ist es, dich zu bewegen, auszuweichen und deine Verbesserungen gut zu wählen.",
            "Gegen **4:30** taucht ein Zwischenboss auf. Um **9:30** erwacht der **Endboss**: besiege ihn, und das "
            "**Ausgangsportal** öffnet sich. Tritt hinein, um die Stage zu gewinnen.",
        ],
        levelup_h="Stufenaufstieg",
        levelup=[
            "Jede Stufe bietet **drei Möglichkeiten**: eine neue Waffe, einen neuen Gegenstand oder eine Verbesserung "
            "von dem, was du schon hast (bis Stufe 4 für Waffen, 3 für Gegenstände).",
            "**Rosa** angezeigte Möglichkeiten können mit einer Waffe oder einem Gegenstand, die du schon besitzt, "
            "**fusionieren**: das ist der Weg zu einer Evolution. Der Partner, den du schon hast, hüpft auf der Karte.",
            "Unter den Karten bietet **Neu würfeln** drei neue Möglichkeiten, und **Überspringen** beendet die Stufe, "
            "ohne etwas zu nehmen. Du hast **je 2 pro Lauf**; der Laden und zwei Relikte wandernder Champions geben mehr.",
            "Sechs Waffen müssen **verdient** werden: Schleuder, Rocs Feder, Leuchtfeuer, Wirbelkrug, Feen-Okarina und Dins Feuerinferno "
            "erscheinen erst, wenn du einmal einen bestimmten **Boss** besiegt hast (Hinox, Lanmola, Helmasaurus King, Arrghus, Moldorm, Agahnim). Die Waffe kann schon im selben Lauf angeboten werden, danach in jedem Lauf; die "
            "Rekorde verraten, welchen Boss du besiegen musst.",
            "Jeder Bonus (Stärke, Glück, Fläche...) hat ein **Maximum**, das auf den Karten, in der Pause und auf der Seite **Werte** der Vorbereitung steht. Was darüber liegt, zählt nicht.",
        ],
        chest_h="Truhen und Evolutionen",
        chest=[
            "**Elite**-Gegner (goldener Umriss) lassen eine Truhe fallen. Sie enthält Verbesserungen oder eine "
            "**Evolution**: eine Waffe auf Höchststufe wird zusammen mit ihrem ebenfalls voll verbesserten "
            "Partner-Gegenstand zu ihrer legendären Form. Bosse lassen eine große Truhe fallen.",
            "Manche Gegenstände passen zu **zwei Waffen**, aber ein Gegenstand dient **nur einer Fusion pro Lauf**: die "
            "erste bereite Waffe gewinnt ihn; sind beide gleichzeitig bereit, lässt dich die Truhe wählen. "
            "Beim Stufenaufstieg steht „oder“ zwischen den möglichen Fusionsgegenständen: eine Waffe verschmilzt nur mit einem davon. Ein Gegenstand, den zwei deiner Waffen brauchen, hat einen orangen Rahmen (Schild „Nur eine Fusion“), ein schon belegter ist grau („Schon belegt“). Hast du eine Waffe und den Gegenstand ihrer **ultimativen Fusion**, kommt diese immer zuerst: die Waffe wartet darauf, und keine andere Waffe nimmt ihn („Ultimativ zuerst“).",
        ],
        drops_h="Was auf dem Boden liegt",
        drops=[
            ("rupee", "**Rubin** (grün, blau oder rot): Erfahrung und Rubine für die Bank."),
            ("heart", "**Herz**: stellt etwas Leben wieder her."),
            ("fairy", "**Fee**: stellt dein ganzes Leben wieder her."),
            ("magnet", "**Käfernetz**: zieht alle fallengelassenen Rubine an, wo sie auch sind."),
            ("medallion", "**Eispfeil**: friert alle Gegner ein (Bosse nur kurz)."),
            ("star", "**Stern**: 5 Sekunden unbesiegbar und schneller (+25 %), und jeder berührte Gegner erleidet 100 Schaden."),
            ("hammer", "**Hammer**: nimmt den Gegnern auf dem Bildschirm (außer Bossen) die halbe Lebenskraft und betäubt sie."),
            ("arrows", "**Doppelpfeile**: 5 Sekunden lang doppelt so viele Schüsse, doppelt so schnell."),
            ("shield", "**Schild**: 5 Sekunden lang kein Schaden."),
            ("mushroom", "**Puffshroom**: 5 Sekunden lang verlangsamen und zermürben seine Sporen die Gegner um dich herum, und die Hälfte ihrer Treffer geht daneben."),
            ("bomb", "**Bob-omb** (selten): sprengt alle Gegner weg, wo sie auch sind (außer Bossen und Champions)."),
        ],
        drops_note="Büsche, Krüge und andere Dekoration gehen kaputt und verbergen manchmal Rubine, Herzen, Feen, Eispfeile oder Sterne. Diese Gegenstände sind selten: **Glück** bringt mehr davon, bei +100 % doppelt so viele.",
        shots_h="Gegnerische Schüsse",
        shots="Bogenschützen, Leunen, Zauberer und Bosse schießen. Ihre Geschosse haben einen klaren Rand (drei Stile in den Optionen), und ihre "
              "Trefferzone ist etwas kleiner als ihre Zeichnung: ein Streifschuss zählt nicht. Wie in den alten Spielen "
              "blinkt ein Geschoss, kurz bevor es verschwindet. "
              "Pfeile und die Samen der Schleuder zerstören gegnerische Geschosse, die sie kreuzen, außer im Bogen "
              "geworfene und die der Bosse.",
        encounters_h="Begegnungen",
        champion="**Wandernde Champions**: irgendwo wartet ein stärkerer Gegner; ein Pfeil zeigt den Weg. Besiege ihn für "
                 "eine Belohnung deiner Wahl: einen Segen, eine besondere Waffenverbesserung oder ein Relikt, das du "
                 "behältst, wenn du die Stage gewinnst.",
        thief="**Diebischer Boo**: zwei- oder dreimal pro Lauf erscheint ein Boo und stiehlt nach und nach deine Rubine "
              "(bis zu 30 %). Er flitzt davon, wenn du näherkommst, und verschwindet nach 45 Sekunden mit seiner Beute. "
              "Fang ihn und besiege ihn: er **gibt zurück, was er gestohlen hat**, und zieht alle Rubine am Boden an!",
        merchant="**Waffenhändler**: zu Beginn einer Runde bietet er einmal an, deine Startwaffe gegen eine von sechs anderen zu tauschen, für rote Rubine. Er bleibt nicht lange!",
        hyu="**Hyu**: erscheint um **8:30** und geht um **9:00**. Besiegst du ihn rechtzeitig, lässt er einen Puffshroom und rote Rubine zurück, kurz vor dem Endboss.",
        guest=("Mini-Boss", "Jede Stage hat ihren eigenen: Er kommt um **7:00**, mit eigener Musik und eigenen Angriffen, die sich bei halbem Leben ändern. Besiege ihn vor **8:30**: Er lässt einen Stern und einen großen Punktebonus zurück, und der Preis für den Trank der Hexe wird erstattet."),
        cave=("Höhle des Mad Batter", "Ein Segen der Großen Fee enthüllt sie: einmal pro Lauf, um **3:30**, öffnet sie sich für 15 Sekunden. Geh hinein und erhalte eines ihrer neun Geschenke für den ganzen Lauf. Ignorierst du sie, kommt ein Kettenhund heraus... und er ist nicht froh! Besiegst du ihn, bekommst du das Geschenk auch."),
        coop_h="Zusammen spielen: Online-Koop",
        coop=[
            "Von **2 bis 4 Spielern**, jeder an seinem eigenen Computer, Smartphone oder Browser, mit derselben "
            "Spielversion. Im **Online-Koop** erstellt ein Spieler einen Raum und teilt seinen **4-Buchstaben-Code**; die "
            "anderen geben ihn ein, um beizutreten. Jeder wählt Figur, Farbe und Relikte; nur der Gastgeber wählt Stage, "
            "Schwierigkeit und Siegel und startet dann den Lauf.",
            "Mit jedem Spieler haben die Gegner mehr Leben und kommen in größerer Zahl. Ein gefallener Spieler kann "
            "**wiederbelebt** werden: bleib drei Sekunden neben ihm.",
            "Wenn du eine Stufe aufsteigst oder eine Truhe öffnest, **läuft das Spiel** für die anderen **weiter**. "
            "Während du wählst, greift deine Figur nicht an, aber die Gegner ignorieren dich **10 Sekunden** lang "
            "(Countdown oben am Bildschirm); danach: schnell wählen!",
            "Im Koop gibt es keinen diebischen Boo, keinen wandernden Champion und keine Begegnungen; die Bob-omb ist "
            "noch da. Die Team-Punktzahl zählt die von allen besiegten Gegner.",
        ],
        ch_gear="5. Waffen und Gegenstände",
        gear_intro="Du beginnst mit der Waffe deiner Figur. Die anderen kommen mit den Stufenaufstiegen. Höchstens sechs "
                   "Waffen und sechs Gegenstände: jede Wahl zählt.",
        weapons_h="Waffen",
        passives_h="Gegenstände",
        evos_h="Evolutionen",
        evos_intro="Eine Waffe auf **Stufe 4** plus ihr Partner-Gegenstand auf **Höchststufe**: die nächste Truhe lässt sie sich entwickeln. Auf den Karten zeigt ein Partner, den du besitzt, seine Stufenpunkte neben dem Symbol.",
        evos_cols=("Waffe", "Gegenstand", "Evolution"),
        ch_chars="6. Figuren",
        chars_intro="Jede Figur hat eine Startwaffe und Werte aus ihrem eigenen Universum, mit gleich vielen Stärken wie Schwächen. Die anderen schaltest du beim Spielen frei. "
                    "Hier sind 20 der 431 Figuren, ausgewählt, weil sie sich in Größe, Fähigkeiten und Universum unterscheiden; die übrigen, darunter mehr als 300 aus den Sprites des A Link to the Past "
                    "Randomizer sind nach Universum sortiert (Links / Rechts auf dem Namen des Universums, über dem "
                    "Raster): einige werden durch Leistungen freigeschaltet, die übrigen im Laden gekauft (Reiter "
                    "Figuren), wie die Gruppe aus *Clair Obscur: Expedition 33*. "
                    "Jeden Tag nennt die Seite **Steckbriefe** im Raster die 5 freigeschalteten Figuren, die du am "
                    "wenigsten spielst: ein Lauf mit einer von ihnen bringt x1,5 rote Rubine auf die Bank. "
                    "Gewinnst du mit ihr, wird ihr Plakat mit **Gefasst** gestempelt und eine andere ersetzt sie. Jede gewonnene Stage schenkt außerdem eine **Aura**, einen farbigen Schein, den jede Figur tragen kann. Das Menü **Anpassen** gibt ihr diese Aura, andere Werte oder eine andere Startwaffe. **Suchen** findet eine Figur nach Name, Bonus, Startwaffe oder Favoriten und merkt sich 5 Suchen.",
        unlocked="Von Anfang an verfügbar.",
        ch_stages="7. Stages",
        dlc=("Der „DLC“", "Aus einem Scherz wurde Ernst: **sieben kostenlose Stages** in der Welt von *The Minish Cap*, mit ihren Monstern, Bossen, ihrer Musik und ihrem Ende. Gewinne die **ersten 3 Stages** und wähle dann **The Minish Cap** im Menü Spielen. Die Stages stehen im Reiter Story der Ranglisten, die Kreaturen ihren Platz im Bestiarium des Spiels."),
        master=('Master Quest', 'Öffnet sich, sobald du **Ganon** und **Vaati** besiegt hast. Ein Leben, ein Held und Stages aus beiden Spielen, immer schwerer. Die erste ist immer **Im Inneren des Dekubaums**. Vor dem Aufbruch leiht der Dekubaum seine **Relikte**, nur einmal wählbar; die sechs Siegel sind aktiv, und alle Verbesserungen sind dabei. Deine Waffen und ihre Stufen bleiben dir. Während eines Laufs gibt es keine Fusion: Der Baum bietet **nach jedem Sieg** eine an. Um 7:00 verkauft **Morshu** seine Waren; ab der sechsten Stage nimmt ein Mini-Boss seinen Platz ein. Beim Baum kannst du über Pause speichern und aufhören. Schließt du das Spiel mitten in einer Stage, beginnt sie neu, nur einmal. Die Rangliste zählt die gewonnenen Stages.'),
        stages_intro="Die Stages öffnen sich nacheinander: gewinne eine, um die nächste zu öffnen. Jede hat ihr eigenes "
                     "Wetter, ihre Musik, ihren Zwischenboss und ihren Endboss. Zwei weitere Stages verbergen sich hinter roten Vorhängen: finde heraus, wie sie sich heben.",
        mid_boss="Zwischenboss",
        final_boss="Endboss",
        relic="Relikt",
        ch_meta="8. Zwischen den Läufen",
        meta_intro="Am Ende eines Laufs wird ein Teil der gesammelten grünen Rubine zu **roten Rubinen**, dauerhaft "
                   "gespart (mehr bei einem Sieg). Gib sie vom Titelbildschirm aus im Laden aus.",
        shop_h="Laden von Kakariko",
        shop_intro="Dauerhafte Verbesserungen, Stufe für Stufe gekauft. Gekaufte Musik spielt in der **Jukebox**, Stück für Stück oder zufällig.",
        fairy_h="Die Große Fee",
        fairy_intro="Segen, ein für alle Mal gekauft. **Opfergaben** verändern deinen Namen in den Online-Bestenlisten: drei Farben, dann fünf immer teurere **Goldrahmen** (bis zu 10 Milliarden Rubine), jeder in einer kleinen Szene am Brunnen geopfert. Bestätige eine schon gekaufte Opfergabe, um den Effekt deines Namens oder den schlichten Namen zu wählen.",
        relics_h="Relikte",
        relics_intro="Der erste Sieg auf jeder Stage gibt ihr Relikt; Champions bieten weitere an. Fünf Relikte können "
                     "gleichzeitig ausgerüstet werden, davon **höchstens ein legendäres und zwei seltene**, im Bildschirm "
                     "**Vorbereitung** (gleich nach der Wahl der Stage), nach Rang sortiert: legendär (gold), selten (lila), gewöhnlich (blau). "
                     "Jedes legendäre Relikt gibt ein Projektil mehr.",
        seals_h="Herausforderungen: Ganons Siegel",
        seals_intro="Optionale Herausforderungen, eingestellt im Bildschirm **Vorbereitung**: jedes Siegel macht die "
                    "Läufe schwerer, bringt aber mehr Rubine und Punkte. Daneben lost das Kästchen **Glück versuchen** einen Bonus und einen Malus aus, ohne Punkte oder Rubine zu ändern; neue Auslosung nach einem Lauf von 90 Sekunden damit. Nicht überzeugt? Das Glücksrad zieht neu, für rote Rubine, jedes Mal doppelt so teuer.",
        diff_h="Schwierigkeitsgrade",
        diff_intro="Vier Schwierigkeitsgrade, gewählt in der Vorbereitung. Je schwerer, desto höher Bank und Punktzahl.",
        profile_h="Sammlung, Erfolge und Speicherstand",
        profile="Die Sammlung zeigt Bestiarium, Waffen, Gegenstände und Fusionen des aktiven Spielers. Im Bestiarium "
                "bestätigst (oder klickst) du einen besiegten Gegner, um seine Karte zu öffnen: sein animiertes Sprite in "
                "echter Größe und seine Werte; Links/Rechts geht zum nächsten. Waffen, Fusionen und Gegenstände haben "
                "auch ihre Karte (Stufe 1 und Höchststufe, Effekte, Fusionen). In der **Galerie** geht Link zwischen "
                "Trophäen, Waffen, Gegenständen, Figuren (mit roten Rubinen gekauft) und den Statuen freigeschalteter "
                "Figuren umher: bestätige vor einem Sockel, um seine Karte zu öffnen (mit dem Dash durchquerst du den "
                "Saal schneller); die Große Fee hinten zeigt deinen Fortschritt. Die Erfolge sammeln die Trophäen "
                "(Bronze, Silber, Gold: Siege, Bosse, Sammlungen...) und die Statistiken. Der **Online-Speicherstand** "
                "entsteht von selbst, nach jedem Lauf und jedem Kauf. Sein **dauerhafter Code**, fünf Wörter von der Fee, bringt "
                "deinen ganzen Fortschritt auf jedes Gerät zurück: schreib ihn in ein Notizbuch und zeig ihn niemandem. Du findest "
                "ihn unter Optionen, Reiter Speicherstand, dazu einen Code aus 6 Buchstaben, der **deine Geräte verknüpft**, und den "
                "Export als Text. Bevor du das Online-Speichern abschaltest, erklärt der Reiter Speicherstand, was passiert: Die Online-Kopie wird gelöscht, verknüpfte Geräte synchronisieren nicht mehr, und jedes behält seinen Fortschritt.",
        ch_scores="9. Punktzahl und Bestenlisten",
        score_h="Die Punktzahl",
        score=[
            "Jeder Lauf, gewonnen oder verloren, erhält eine Punktzahl:",
            "**20 Punkte** pro besiegtem Gegner, **10 Punkte** pro überlebter Sekunde (ein gewonnener Lauf zählt immer **10.000** Zeitpunkte), und für jeden Boss und den Sieg Punkte je nach Schwierigkeit: **2.500** und **15.000** auf Leicht, **5.000** und **15.000** auf Normal, **10.000** und **30.000** auf Schwer, **20.000** und **50.000** auf Held (jedes Siegel Ganons bringt **5.000** pro Boss und etwa **8.000** für den Sieg dazu). Alles wird mit dem **Schwierigkeitsgrad** und den aktiven **Siegeln Ganons** multipliziert. Zuletzt bringt jeder gesammelte **Rubin** **10 Punkte**.",
            "**Combo**: Gegner in Serie zu besiegen füllt eine Leiste. Ab der Hälfte zählt jeder **1,25-mal** so viel, voll und in Flammen **1,5-mal**; ein Treffer leert sie. Jede **Fusion** gibt **500 grüne Rubine**, und ein schneller Sieg über den **Zwischenboss bei 4:30** bringt ebenfalls Punkte. Ein gebrochener **Weltrekord** bringt **5.000.000 rote Rubine** (**1.000.000** für den ersten Rekord einer Rangliste).",
            "Sobald der **Endboss** erscheint, zählen besiegte Gegner und Zeit nicht mehr: Wer ihn schnell besiegt, erhält einen **Bonus** auf die Punkte für Zeit, Bosse und Sieg: +100 % unter 5 Sekunden, 8 % weniger je 5 Sekunden, nichts mehr nach 1 Minute.",
            "Ein **Sieg ohne Tod** bringt am Ende **50 000** Punkte auf Leicht, **100 000** auf Normal, **150 000** auf Schwer und **250 000** auf Held; mit nur einem Tod (von einer Fee gerettet): **20 000**, **40 000**, **60 000** und **100 000**. Siegel ändern diesen Bonus nicht. Die Bilanz am Ende und das Fenster jeder Runde in den Ranglisten schlüsseln den Punktestand auf, die Ranglisten zeigen die Tode.",
            "Multiplikator: x0,5 auf Leicht, x1 auf Normal, x2 auf Schwer, x4 auf Held; jedes Siegel fügt 25 % hinzu (bis x10 auf Held mit allen sechs Siegeln). Gesparte Rubine folgen derselben Idee: Leicht "
            "bringt nie mehr als Normal, und jedes Siegel bringt mehr.",
            "Jeder Spieler behält seine zehn besten Läufe auf jeder Stage. Abgebrochene Läufe und Läufe unter 30 "
            "Sekunden zählen nicht.",
        ],
        boards_h="Der Bildschirm Bestenlisten",
        boards=[
            ("ui.scores_mine", "Deine zehn besten Läufe auf der gewählten Stage. Bestätige einen Lauf, um sein Fenster zu öffnen: Ausrüstung, Ansehen (die Wiederholung) und Veröffentlichen. Nach den Stages behält der Eintrag Tagesaufgabe deinen besten Lauf jedes Tages, mit Datum. Die Auswahl Alle sammelt jeden beendeten Lauf, gewonnen oder nicht. In einer Wiederholung springt ein Klick auf die Zeitleiste zu diesem Moment."),
            ("ui.score_mode", "Solo oder Koop mit 2, 3 oder 4 Spielern: jede Spielerzahl hat ihre eigenen Bestenlisten."),
            ("ui.scores_story", "Wähle zuerst A Link to the Past oder The Minish Cap. Alle Stages auf einen Blick, mit ihren 3 Besten und deinem Platz. Bestätige eine Stage, um ihre weltweiten Top 100 zu öffnen, solo oder im Koop: das Podest, dann alle anderen. Bestätige einen Lauf, um seine Ausrüstung zu sehen und seine Wiederholung anzusehen (ein Koop-Replay folgt dem Spieler, der den Raum erstellt hat)."),
            ("ui.daily", "Öffnet sich, sobald du den Palast der Finsternis gewonnen hast. Gleiche Figur, Stage, Siegel, Relikte und gleiches Glück für alle, je nach Tag auf Schwer oder Held, mit allen Verbesserungen "
                         "aus Kakariko und allen Segen der Großen Fee, auch ohne sie gekauft zu haben. Alle freischaltbaren Waffen sind offen, und kein Relikt lässt sich dort gewinnen. Unbegrenzte Versuche (Läufe ab 3 Minuten): dein bester des Tages zählt und wird "
                         "von selbst gesendet. Die ersten drei gewinnen 1.000.000, 500.000 und 250.000 rote Rubine, alle "
                         "anderen Teilnehmer 100.000. Jeden Tag eine neue Herausforderung."),
            ("ui.medals", "Drei Spalten: links deine Gold-, Silber- und Bronzemedaillen aus der Tagesaufgabe, in der Mitte die **Legenden Hyrules**, die der Solo-Stage-Ranglisten: 1. Gold, 2. Silber, 3. Bronze, rechts die **Ritter Hyrules**, dasselbe im Koop."),
            ("ui.scores_history", "Im Reiter Tagesaufgabe: das Podium der letzten 7 Tagesaufgaben, sobald der Tag vorbei ist. Bestätige eine Runde, um ihre Ausrüstung und ihr Replay zu sehen. Der ganze Verlauf steht auf der Website des Spiels."),
        ],
        publish_h="Eine Punktzahl veröffentlichen",
        publish=[
            "Bestätige einen Lauf unter Meine Runden: er geht unter dem **Namen deines Profils** in die Weltrangliste. Mit der Option **Siege veröffentlichen** landen gewonnene Läufe automatisch dort. Der Server prüft, ob der Lauf plausibel ist, und spielt ihn dann aus seinem Replay nach: Eine Punktzahl, die sich nicht bestätigt, wird entfernt; wird der Name abgelehnt, benenne das Profil im Bildschirm Spieler um.",
            "Nur der Name und der Lauf werden gesendet (Stage, Version, Punktzahl, Zeit, Gegner, Stufe, Figur, "
            "Schwierigkeit). Es werden keine persönlichen Daten verlangt. Die Bestenliste wird nur kontaktiert, wenn du "
            "die Reiter Welt oder Tagesaufgabe öffnest oder einen Lauf veröffentlichst.",
            "Ein Koop-Lauf wird unter den Namen des ganzen Teams veröffentlicht; jeder Spieler des Teams kann ihn einmal "
            "senden.",
        ],
        ch_bestiary="10. Bestiarium von Hyrule",
        bestiary_intro="Die Kreaturen, denen du begegnen wirst. Trau den Zahlen nicht zu sehr: Schwierigkeit und Siegel "
                       "machen sie zäher und gefährlicher.",
        stat_hp="LP",
        stat_dmg="Schaden",
        stat_speed="Tempo",
        boss_tag="Boss",
        ch_tips="11. Tipps für Überlebende",
        tips=[
            "Die **Flöte** kann schon in deinem ersten Lauf angeboten werden: Ihr Vogel fegt eine ganze Reihe Gegner weg. Mit dem **Cucco** fusioniert wird sie zum **Großen Flug**: drei Vögel und ab und zu eine kleine Fee, die ein Herz heilt, wenn du verletzt bist.",
            "Erster Lauf? In der ersten Stage belebt eine Fee neue Spieler einmal pro Lauf wieder, und die Große Fee schenkt ihnen genug für die ersten Einkäufe.",
            "Bleib nie stehen: kreise um die Horde, statt mitten hindurchzugehen.",
            "Der Dash macht dich kurz unverwundbar: heb ihn auf, um aus einer Umzingelung zu entkommen.",
            "Achte auf rosa Fusionen: eine entwickelte Waffe verändert einen Lauf.",
            "Eliten lassen Truhen fallen: lass sie nicht entwischen.",
            "Wenn der diebische Boo erscheint, folge dem Pfeil: jede Sekunde stiehlt er mehr Rubine.",
            "Schlechter Start? Gesparte Rubine gehen nie verloren: jeder Lauf macht dich stärker.",
            "Ganons Siegel vervielfachen die Punktzahl: ideal, um in der Weltrangliste aufzusteigen.",
        ],
        back_h="A Survivor to the Past",
        back=[
            "Inoffizielles, kostenloses und nicht kommerzielles Fan-Spiel.",
            "Website: {site}",
            "Discord: {discord}",
            "Quellcode: {repo}",
        ],
        back_credits="Sprites, Musik und Klänge: *The Legend of Zelda: A Link to the Past* (Nintendo, 1991). "
                     "Sprite-Sheets: siehe CREDITS.md. Engine und Spiel: das quelloffene Projekt A Survivor to the Past.",
        page="Seite",
    ),
    "es": dict(
        file="Manual",
        booklet="MANUAL DE INSTRUCCIONES",
        cover_note="Fan game no oficial, gratuito y sin fines comerciales",
        notice_h="Antes de jugar",
        notice=[
            "Gracias por elegir **A Survivor to the Past**. Este manual explica todo lo que necesitas saber para "
            "sobrevivir a las hordas de Hyrule. Léelo antes de jugar y tenlo a mano: los monstruos no esperarán.",
            "**A Survivor to the Past** es un fan game **no oficial**, gratuito y sin fines comerciales, hecho por fans "
            "por diversión. No está producido, aprobado ni respaldado por Nintendo. *The Legend of Zelda* y *A Link to "
            "the Past* son marcas de Nintendo; los sprites, la música y los sonidos originales le pertenecen. Los "
            "autores de las hojas de sprites aparecen en el archivo CREDITS.md.",
        ],
        needs_h="Lo que necesitas",
        needs=[
            "**Windows 10 u 11** (64 bits), **Linux**, **macOS**, una consola portátil con Linux (PortMaster), un "
            "teléfono o tableta con **Android 8** o posterior, o un **navegador** reciente para la versión web.",
            "Un teclado (y un ratón), un **mando** (Xbox, PlayStation, Switch Pro y la mayoría de mandos USB) o una "
            "**pantalla táctil**.",
        ],
        toc_h="Índice",
        legend_h="La leyenda de Hyrule",
        legend=[
            "Hace mucho tiempo, el reino de Hyrule fue salvado por un joven héroe vestido de verde. El hechicero Agahnim "
            "fue derrotado, Ganon quedó sellado en el Mundo Oscuro y la paz volvió a la Trifuerza.",
            "Pero ningún sello dura para siempre. Una noche de tormenta, las puertas del Mundo Oscuro se entreabrieron "
            "y una marea de monstruos se derramó sobre Hyrule: soldados malditos, Moblins, Lynels y criaturas que nadie "
            "había visto en siglos.",
            "Ya no quedan mazmorras que explorar ni acertijos que resolver: solo oleadas, cada vez más grandes. Para "
            "cerrar cada puerta hay que resistir hasta que aparezca su amo, derrotarlo y cruzar la salida que "
            "custodiaba.",
            "Tú eres ese superviviente. Cada rupia que recoges te hace más fuerte, cada cofre puede convertir un arma en "
            "leyenda. Y si caes, lo que hayas ganado ayudará a quien empuñe la espada después.",
        ],
        legend_quote="Sobrevivir, una y otra vez... hasta que el alba vuelva a Hyrule.",
        ch_start="1. Antes de empezar",
        install_h="Instalar y ejecutar",
        install=[
            "**Windows**: extrae **todo** el archivo en una carpeta (Documentos, Escritorio...) y ejecuta "
            "«A Survivor to the Past.exe». El juego no está firmado, así que Windows puede mostrar «Windows protegió "
            "su PC»: haz clic en «Más información» y luego en «Ejecutar de todas formas».",
            "**Linux, macOS, consolas portátiles (PortMaster) y Android**: en la misma página de descarga, toma el archivo "
            "de tu sistema (o el archivo .apk para Android) y sigue su README.txt. En una consola, copia la carpeta del "
            "juego en la carpeta ports de PortMaster: aparecerá en la lista de juegos.",
            "**Navegador**: abre la web del juego y elige «Jugar en el navegador». Tus ajustes y jugadores se guardan "
            "en ese navegador.",
            "**Actualizaciones**: al iniciarse, el juego comprueba si hay una versión nueva. En modo «Automáticas» la "
            "descarga y la instala en el siguiente inicio. Tus jugadores y ajustes se conservan siempre.",
        ],
        title_h="La pantalla de título",
        title_txt="Bajo la tormenta, a orillas del lago de Hyrule, tras una introducción que cualquier botón salta, la pantalla de título ofrece:",
        menu=[
            ("ui.play", "Elige un modo (A Link to the Past, The Minish Cap o Master Quest), un personaje, luego un nivel, y en marcha."),
            ("ui.coop", "Jugar juntos en línea (de 2 a 4): crea una sala o únete a una con su código."),
            ("ui.player_item", "El jugador activo (nombre y avatar). Abre la pantalla de jugadores."),
            ("ui.shop", "Gasta tus rupias rojas: mejoras de Kakariko, bendiciones de la Gran Hada, personajes, trajes, música."),
            ("ui.custom", "Da a los personajes que quieras otras estadísticas, otra arma inicial o un aura."),
            ("ui.collection", "Bestiario, armas, objetos y fusiones encontrados por el jugador activo, y la **Galería**, donde Link pasea entre trofeos, armas, objetos, figuras y estatuas."),
            ("ui.exploits", "Trofeos (bronce, plata, oro) y estadísticas del jugador activo."),
            ("ui.scores", "Las mejores puntuaciones de cada nivel: las tuyas, las de los otros jugadores, las del mundo."),
            ("ui.options", "Sonido, imagen, filtros retro (también en la pantalla de título), modo rendimiento (cinco ajustes, uno solo oculta las cifras de daño), borde de los tiros enemigos (3 estilos), idioma, controles, actualizaciones y guardado."),
            ("ui.about", "Créditos y enlaces (web, Discord, código fuente), y los créditos finales para volver a verlos."),
        ],
        players_h="La pantalla de jugadores",
        players=[
            "Hasta **cinco jugadores** pueden compartir el juego en el mismo ordenador. Cada uno tiene un nombre, un "
            "avatar (treinta personajes y monstruos de A Link to the Past) y su propio progreso: niveles ganados, "
            "rupias ahorradas, compras, reliquias, bestiario y mejores puntuaciones.",
            "En el primer inicio, el juego pide un **nombre** y luego un **retrato**: el jugador solo se guarda cuando "
            "ambos están elegidos.",
            "Elige una casilla vacía para **crear** un jugador, u otro jugador para **jugar con él**. Sobre el jugador "
            "activo, confirma para **renombrarlo** y usa Izquierda/Derecha para cambiar el **avatar**.",
            "**Borrar** elimina al jugador activo y todo su progreso, tras tres confirmaciones. Cuidado: no hay "
            "vuelta atrás.",
        ],
        name_h="Escribir un nombre",
        name=[
            "Con teclado, escribe el nombre (12 caracteres como máximo), Retroceso para borrar, Intro para confirmar, "
            "Esc para cancelar. Con mando o ratón, elige las letras en la cuadrícula y luego «Confirmar».",
        ],
        ch_controls="2. Controles",
        controls_intro="Juega con teclado, teclado y ratón, o mando. Cada tecla de juego se puede cambiar en "
                       "Opciones > Controles.",
        controls_cols=("Acción", "Teclado", "Ratón", "Mando"),
        controls=[
            ("Moverse", "W A S D / flechas", "", "Stick izquierdo / cruceta"),
            ("Apuntar y atacar", "J", "Clic izquierdo (apunta al cursor)", "X / gatillo derecho"),
            ("Dash (esquiva rápida)", "Espacio / K", "Clic derecho", "A / gatillo izquierdo"),
            ("Ataques automáticos o manuales", "Tab / R", "", "Y"),
            ("Pausa", "Esc / P", "", "Start"),
            ("Acercar / alejar (4 niveles)", "E / Q", "Rueda", "R / L"),
            ("Menús: confirmar", "Intro / Espacio / J", "Clic izquierdo", "A"),
            ("Menús: volver", "Esc / Retroceso", "Clic derecho", "B"),
            ("Menús: pestaña anterior / siguiente", "Q / E", "Clic en la pestaña", "L / R"),
            ("Personajes: color", "R", "Clic en las flechas", "Y"),
            ("Personajes: favorito", "N", "Clic en la estrella", "Gatillo izquierdo"),
            ("Personajes, tienda: buscar", "F", "Clic en el botón", "X"),
            ("Gramola: música siguiente", "M", "", "Gatillo derecho"),
            ("Menús: desplazar una lista", "Flechas", "Rueda del ratón", "Stick izquierdo / cruceta"),
            ("Pantalla completa", "F11 / Alt + Intro", "", "Select"),
        ],
        vibration="En Windows, en Linux y en el navegador, el mando vibra en los grandes momentos; un ajuste de las Opciones lo desactiva.",
        controls_note="Las letras son las de un teclado QWERTY. Por defecto tus armas atacan solas al enemigo más cercano; "
                      "en modo manual apuntan hacia donde apuntas tú. "
                      "Las armas de un solo objetivo van primero a por un jefe a su alcance. El bumerán siempre sale hacia "
                      "donde caminas: un pequeño arco de puntos alrededor del personaje muestra su dirección y se ilumina "
                      "mientras se recarga.",
        touch_note="**Pantalla táctil**: pon el pulgar en la mitad izquierda de la pantalla y aparece un joystick debajo "
                   "para moverte. En la mitad derecha, un segundo joystick apunta (en modo manual tus armas golpean en su "
                   "dirección). Los botones de abajo a la derecha hacen el dash y cambian el modo de ataque (A / M); "
                   "arriba a la derecha, Pausa y la lupa del zoom. En los menús, toca para elegir y arrastra para desplazar.",
        ch_screen="3. La pantalla de juego",
        screen_intro="Todo lo que hay que vigilar durante una partida:",
        hud=[
            ("Corazones", "Tu vida. A cero, la partida está perdida (salvo que un hada te reviva)."),
            ("Barra de experiencia", "Se llena con las rupias recogidas. Llena: subes de nivel y eliges una mejora."),
            ("Tiempo", "El reloj de la partida. El subjefe llega hacia las 4:30, el jefe final a las 9:30."),
            ("Rupias", "Verdes: las rupias recogidas en la partida. Rojas: las rupias rojas, la moneda de la tienda, "
                       "que conservas al final de la partida."),
            ("Armas y objetos", "Tus 6 huecos de armas y 6 de objetos, con sus niveles."),
            ("Reliquias", "Justo debajo, en casillas doradas: las reliquias equipadas para esta partida."),
            ("Vidas de reserva", "Arriba a la derecha, bajo los enemigos derrotados: cuántas hadas pueden revivirte todavía."),
            ("Barras de vida", "Arriba de la pantalla para los jefes (dos escudos encima: el jefe es inmune); bajo los minijefes, los campeones y el Boo ladrón."),
            ("Flechas en el borde", "Señalan los cofres (dorado), los campeones errantes (morado), el Boo (verde) y el Bob-omb."),
        ],
        ch_run="4. Cómo es una partida",
        run=[
            "Una partida dura unos diez minutos. Las oleadas de monstruos no paran de crecer; tus armas golpean solas, "
            "a ti te toca moverte, esquivar y elegir bien tus mejoras.",
            "Hacia las **4:30** aparece un subjefe. A las **9:30** despierta el **jefe final**: derrótalo y se "
            "abre el **portal de salida**. Crúzalo para ganar el nivel.",
        ],
        levelup_h="Subir de nivel",
        levelup=[
            "Cada nivel ofrece **tres opciones**: un arma nueva, un objeto nuevo o una mejora de lo que ya tienes "
            "(hasta el nivel 4 para las armas, 3 para los objetos).",
            "Las opciones mostradas **en rosa** pueden **fusionarse** con un arma u objeto que ya tienes: es el camino "
            "hacia una evolución. El compañero que ya tienes salta sobre la carta.",
            "Bajo las cartas, **Cambiar** ofrece tres opciones nuevas y **Saltar** termina el nivel sin coger nada. "
            "Tienes **2 de cada por partida**; la tienda y dos reliquias de campeones errantes dan más.",
            "Seis armas hay que **ganárselas**: el tirachinas, la pluma de Roc, el farol, el ánfora de viento, la "
            "ocarina de las Hadas y el fuego de Din solo aparecen tras derrotar una vez a un **jefe** concreto (Hinox, Lanmola, Rey Helmasaurio, Arrghus, Moldorm, Agahnim). El arma puede ofrecerse en esa misma partida y luego en todas; "
            "los récords dicen qué jefe derrotar.",
            "Cada bono (poder, suerte, área...) tiene un **máximo**, que se ve en las cartas, en la pausa y en la página **Stats** de los Preparativos. Lo que lo supera no cuenta.",
        ],
        chest_h="Cofres y evoluciones",
        chest=[
            "Los enemigos **élite** (contorno dorado) sueltan un cofre. Contiene mejoras o una **evolución**: un arma a su "
            "nivel máximo, junto con su objeto compañero también al máximo, se convierte en su forma legendaria. Los "
            "jefes sueltan un cofre grande.",
            "Algunos objetos acompañan a **dos armas**, pero un objeto sirve **solo para una fusión por partida**: se lo "
            "lleva la primera arma lista; si ambas lo están a la vez, el cofre te deja elegir cuál evoluciona. "
            "Al subir de nivel, los objetos de fusión posibles van separados por «o»: un arma solo se fusiona con uno de ellos. Un objeto que quieren dos de tus armas lleva un marco naranja (etiqueta «Solo una fusión»), uno ya usado sale en gris («Ya usado»). Si tienes un arma y el objeto de su **fusión definitiva**, esta va siempre primero: el arma espera ese objeto y ninguna otra arma lo toma («Definitiva primero»).",
        ],
        drops_h="Lo que hay en el suelo",
        drops=[
            ("rupee", "**Rupia** (verde, azul o roja): experiencia y rupias para el banco."),
            ("heart", "**Corazón**: recupera un poco de vida."),
            ("fairy", "**Hada**: recupera toda tu vida."),
            ("magnet", "**Red cazabichos**: atrae todas las rupias caídas, estén donde estén."),
            ("medallion", "**Flecha de hielo**: congela a todos los enemigos (a los jefes solo un instante)."),
            ("star", "**Estrella**: 5 segundos de invencibilidad y velocidad (+25 %), y cada enemigo que tocas recibe 100 de daño."),
            ("hammer", "**Martillo**: quita la mitad de la vida a los enemigos en pantalla (salvo jefes) y los aturde."),
            ("arrows", "**Flechas dobles**: durante 5 segundos, el doble de disparos, el doble de rápido."),
            ("shield", "**Escudo**: ningún daño durante 5 segundos."),
            ("mushroom", "**Puffshroom**: durante 5 segundos, sus esporas frenan y desgastan a los enemigos a tu alrededor, y la mitad de sus golpes fallan."),
            ("bomb", "**Bob-omb** (rara): hace volar a todos los enemigos, estén donde estén (salvo jefes y campeones)."),
        ],
        drops_note="Arbustos, jarrones y otros decorados se rompen y a veces esconden rupias, corazones, hadas, flechas de hielo o estrellas. Estos objetos son raros: la **Suerte** da más, hasta el doble con +100 %.",
        shots_h="Disparos enemigos",
        shots="Arqueros, Lynels, magos y jefes disparan. Sus proyectiles tienen un borde bien nítido (tres estilos en las Opciones) y su zona de impacto es "
              "algo más pequeña que su dibujo: un roce no cuenta. Como en los juegos de antes, un proyectil a punto de "
              "desaparecer parpadea. "
              "Las flechas y las semillas del tirachinas destruyen los disparos enemigos que cruzan, salvo los "
              "lanzados en parábola y los de los jefes.",
        encounters_h="Encuentros",
        champion="**Campeones errantes**: un enemigo más fuerte espera en algún lugar; una flecha indica el camino. "
                 "Derrótalo para obtener la recompensa que elijas: una bendición, una mejora especial de arma o una "
                 "reliquia que conservas si ganas el nivel.",
        thief="**Boo ladrón**: dos o tres veces por partida aparece un Boo que roba tus rupias poco a poco (hasta un 30 %). "
              "Huye cuando te acercas y se marcha con su botín a los 45 segundos. Atrápalo y derrótalo: **devuelve lo "
              "robado** y atrae todas las rupias que quedan en el suelo.",
        merchant="**Mercader de armas**: al empezar la partida ofrece, una sola vez, cambiar tu arma inicial por una de otras seis, a cambio de rupias rojas. ¡No se queda mucho!",
        hyu="**Hyu**: aparece a las **8:30** y se va a las **9:00**. Véncelo a tiempo y deja un Puffshroom y rupias rojas, justo antes del jefe final.",
        guest=("Minijefe", "Cada fase tiene el suyo: llega a las **7:00**, con su música y sus ataques, que cambian a la mitad de su vida. Véncelo antes de las **8:30**: deja una estrella y un gran bonus de puntuación, y se te devuelve el precio de la poción de la Bruja."),
        cave=("Cueva del Mad Batter", "Una bendición de la Gran Hada la revela: una vez por partida, a las **3:30**, se abre durante 15 segundos. Entra y recibe uno de sus nueve regalos, para toda la partida. Si la ignoras, sale un Chomp Cadenas... ¡y no está contento! Vencerlo también da el regalo."),
        coop_h="Jugar juntos: cooperativo en línea",
        coop=[
            "De **2 a 4 jugadores**, cada uno en su ordenador, teléfono o navegador, con la misma versión del juego. En "
            "**Cooperativo en línea**, un jugador crea una sala y comparte su **código de 4 letras**; los demás lo "
            "escriben para unirse. Cada uno elige personaje, color y reliquias; solo el anfitrión elige el nivel, la "
            "dificultad y los Sellos, y luego inicia la partida.",
            "Con cada jugador, los enemigos tienen más vida y llegan en mayor número. Un jugador caído puede ser "
            "**reanimado**: quédate a su lado tres segundos.",
            "Cuando subes de nivel o abres un cofre, **la partida sigue** para los demás. Mientras eliges, tu personaje "
            "no ataca, pero los enemigos te ignoran durante **10 segundos** (cuenta atrás arriba de la pantalla); "
            "después, ¡elige rápido!",
            "En cooperativo no hay Boo ladrón, ni campeón errante, ni encuentros; el Bob-omb sigue ahí. La puntuación del "
            "equipo cuenta los enemigos derrotados por todos.",
        ],
        ch_gear="5. Armas y objetos",
        gear_intro="Empiezas con el arma de tu personaje. Las demás llegan al subir de nivel. Seis armas y seis objetos como "
                   "máximo: cada elección cuenta.",
        weapons_h="Armas",
        passives_h="Objetos",
        evos_h="Evoluciones",
        evos_intro="Un arma a **nivel 4** más su objeto compañero al **nivel máximo**: el siguiente cofre la hace evolucionar. En las cartas de nivel, un compañero que ya tienes muestra sus puntos de nivel junto a su icono.",
        evos_cols=("Arma", "Objeto", "Evolución"),
        ch_chars="6. Personajes",
        chars_intro="Cada personaje tiene un arma inicial y estadísticas sacadas de su universo, con tantas ventajas como defectos. Los demás se desbloquean "
                    "jugando. Aquí tienes 20 de los 431 personajes, elegidos por sus diferencias de tamaño, habilidades y universo; los demás, entre ellos más de 300 de los sprites del A Link to the Past "
                    "Randomizer, están ordenados por universo (Izquierda / Derecha sobre el nombre del universo, encima de "
                    "la cuadrícula): algunos se desbloquean con hazañas, el resto se compra en la tienda (pestaña "
                    "Personajes), como el grupo de *Clair Obscur: Expedition 33*. Cada día, la página **Se busca** de "
                    "la cuadrícula señala los 5 personajes desbloqueados que menos juegas: una partida con uno de ellos "
                    "da x1,5 rupias rojas en el banco. Gana con él: su cartel queda sellado **Capturado** y otro ocupa su lugar. Cada nivel ganado regala además un **aura**, un halo de color que puede llevar cualquier personaje. El menú **Personalizar** le da esa aura, otras estadísticas u otra arma inicial. **Buscar** encuentra un personaje por nombre, bono, arma inicial o favoritos, y guarda 5 búsquedas.",
        unlocked="Disponible desde el principio.",
        ch_stages="7. Niveles",
        dlc=("El «DLC»", "Una broma hecha realidad: **siete niveles gratuitos** en el mundo de *The Minish Cap*, con sus monstruos, sus jefes, su música y su final. Gana los **3 primeros niveles** y elige **The Minish Cap** en el menú Jugar. Sus niveles están en la pestaña Historia de las Clasificaciones, y sus criaturas su sitio en el Bestiario del juego."),
        master=('Master Quest', 'Se abre al vencer a **Ganon** y a **Vaati**. Una vida, un héroe y niveles de los dos juegos, cada vez más duros. El primero siempre es **Interior del Árbol Deku**. Antes de partir, el Gran Árbol Deku presta sus **reliquias**, que se eligen una sola vez; los seis Sellos están activos y todas las mejoras van incluidas. Conservas tus armas y sus niveles. No hay fusiones durante la partida: el árbol ofrece una **tras cada victoria**. A las 7:00, **Morshu** viene a vender sus objetos; desde el sexto nivel, un minijefe ocupa su lugar. En el árbol, Pausa permite guardar y salir. Cerrar el juego en pleno nivel lo reinicia, una sola vez. La clasificación cuenta los niveles ganados.'),
        stages_intro="Los niveles se abren uno tras otro: gana uno para abrir el siguiente. Cada uno tiene su clima, su "
                     "música, su subjefe y su jefe final. Otros dos niveles se esconden tras telones rojos: te toca descubrir cómo levantarlos.",
        mid_boss="Subjefe",
        final_boss="Jefe final",
        relic="Reliquia",
        ch_meta="8. Entre partidas",
        meta_intro="Al final de una partida, parte de las rupias verdes recogidas se convierte en **rupias rojas**, "
                   "ahorradas para siempre (más si ganas). Gástalas desde la pantalla de título, en la Tienda.",
        shop_h="Tienda de Kakariko",
        shop_intro="Mejoras permanentes, compradas nivel a nivel. La música comprada suena en la **Gramola**, una a una o en orden aleatorio.",
        fairy_h="La Gran Hada",
        fairy_intro="Bendiciones compradas de una vez para siempre. Las **ofrendas** cambian el aspecto de tu nombre en las clasificaciones en línea: tres colores y luego cinco **marcos dorados** cada vez más caros (hasta 10 000 millones de rupias), cada uno entregado en la fuente en una pequeña escena. Confirma una ofrenda ya comprada para elegir el efecto de tu nombre, o el nombre simple.",
        relics_h="Reliquias",
        relics_intro="La primera victoria en cada nivel da su reliquia; los campeones ofrecen otras. Se pueden equipar cinco "
                     "reliquias a la vez, con **una legendaria y dos raras como máximo**, en la pantalla de **Preparativos** "
                     "(justo después de elegir el nivel), ordenadas por rango: legendaria (oro), rara (morado), común (azul). "
                     "Todas las legendarias dan un proyectil más.",
        seals_h="Desafíos: los Sellos de Ganon",
        seals_intro="Desafíos opcionales, ajustados en la pantalla de **Preparativos**: cada sello hace las partidas más "
                    "difíciles, pero da más rupias y puntos. Al lado, la casilla **Prueba tu suerte** sortea una ventaja y una desventaja, sin cambiar la puntuación ni las rupias; nuevo sorteo tras una partida de 90 segundos con ella. ¿No te convence el sorteo? La ruleta sortea de nuevo por rupias rojas, el doble de caro cada vez.",
        diff_h="Dificultades",
        diff_intro="Cuatro dificultades, elegidas en los Preparativos. Cuanto más difícil, más suben el banco y la puntuación.",
        profile_h="Colección, hazañas y guardado",
        profile="La Colección muestra el bestiario, las armas, los objetos y las fusiones del jugador activo. En el "
                "bestiario, confirma (o haz clic en) un enemigo ya derrotado para abrir su ficha: su sprite animado a "
                "tamaño real y sus estadísticas; Izquierda/Derecha pasa al siguiente. Las armas, fusiones y objetos "
                "también tienen su ficha (nivel 1 y nivel máximo, efectos, fusiones). En la **Galería**, Link pasea entre "
                "los trofeos, las armas, los objetos, las figuras (compradas con rupias rojas) y las estatuas de los "
                "personajes desbloqueados: confirma ante un pedestal para abrir su ficha (con el dash cruzas la sala más "
                "rápido); la Gran Hada, al fondo, muestra tu progreso. Las Hazañas reúnen los trofeos (bronce, plata, "
                "oro: victorias, jefes, colecciones...) y las estadísticas. El **guardado en línea** se hace solo, "
                "tras cada partida y cada compra. Su **código permanente**, cinco palabras que da el hada, devuelve todo tu "
                "progreso en cualquier dispositivo: apúntalo en un cuaderno y no se lo enseñes a nadie. Lo encontrarás en "
                "Opciones, pestaña Guardado, con un código de 6 letras que **vincula tus dispositivos** y la exportación del "
                "progreso como texto. Antes de desactivar el guardado en línea, la pestaña Guardado explica lo que ocurre: la copia en línea se borra, los dispositivos vinculados dejan de sincronizarse y cada uno conserva su progreso.",
        ch_scores="9. Puntuación y clasificaciones",
        score_h="La puntuación",
        score=[
            "Cada partida, ganada o perdida, recibe una puntuación:",
            "**20 puntos** por enemigo derrotado, **10 puntos** por segundo sobrevivido (una partida ganada vale siempre **10.000** puntos de tiempo), y por cada jefe y la victoria unos puntos que dependen de la dificultad: **2.500** y **15.000** en Fácil, **5.000** y **15.000** en Normal, **10.000** y **30.000** en Difícil, **20.000** y **50.000** en Héroe (cada Sello de Ganon añade **5.000** por jefe y unos **8.000** por la victoria). Todo se multiplica por la **dificultad** y los **Sellos de Ganon** activos. Por último, cada **rupia** recogida suma **10 puntos**.",
            "**Combo**: encadenar enemigos llena una barra. A la mitad, cada uno vale **1,25 veces** sus puntos, y **1,5 veces** cuando está llena y en llamas; un golpe recibido la vacía. Cada **fusión** da **500 rupias verdes**, y vencer rápido al **subjefe de 4:30** también da puntos. Batir un **récord mundial** da **5 000 000 rupias rojas** (**1 000 000** por el primer récord de una clasificación).",
            "Cuando aparece el **jefe final**, los enemigos derrotados y el tiempo dejan de contar: vencerlo rápido añade un **bono** a los puntos del tiempo, los jefes y la victoria: +100 % en menos de 5 segundos, 8 % menos cada 5 segundos, nada después de 1 minuto.",
            "Una **victoria sin morir** suma al final **50 000** puntos en Fácil, **100 000** en Normal, **150 000** en Difícil y **250 000** en Héroe; con una sola muerte (salvado por un hada): **20 000**, **40 000**, **60 000** y **100 000**. Los Sellos no cambian este bono. El resumen final y la ventana de cada partida en las clasificaciones desglosan la puntuación, y las clasificaciones muestran las muertes.",
            "Multiplicador: x0,5 en Fácil, x1 en Normal, x2 en Difícil, x4 en Héroe; cada Sello añade un 25 % (hasta x10 en Héroe con los seis Sellos). Las rupias ahorradas siguen la misma idea: Fácil nunca da "
            "más que Normal, y cada Sello da más.",
            "Cada jugador conserva sus diez mejores partidas en cada nivel. Las partidas abandonadas y las de menos de "
            "30 segundos no cuentan.",
        ],
        boards_h="La pantalla de clasificaciones",
        boards=[
            ("ui.scores_mine", "Tus diez mejores partidas en el nivel elegido. Confirma una partida para abrir su ventana: su equipo, Ver (la repetición) y Publicar. Tras las fases, la entrada Reto del día guarda tu mejor partida de cada día, con su fecha. La opción Todas reúne todas tus partidas terminadas, ganadas o no. En una repetición, un clic en la barra de tiempo salta a ese momento."),
            ("ui.score_mode", "Solo, o cooperativo con 2, 3 o 4 jugadores: cada número de jugadores tiene sus propias clasificaciones."),
            ("ui.scores_story", "Elige primero A Link to the Past o The Minish Cap. Todas las fases de un vistazo, con sus 3 primeros y tu puesto. Confirma una fase para abrir su top 100 mundial, en solitario o en cooperativo: el podio y luego todos los demás. Confirma una partida para ver su equipo y su repetición (la repetición de un cooperativo sigue al jugador que creó la sala)."),
            ("ui.daily", "Se abre al ganar el Palacio de la Oscuridad. Mismo personaje, nivel, Sellos, reliquias y misma suerte para todos, en Difícil o Héroe según el día, con todas las mejoras "
                         "de Kakariko y todas las bendiciones de la Gran Hada, aunque no las hayas comprado. Todas las armas desbloqueables están abiertas y no se gana ninguna reliquia. Intentos ilimitados (partidas de al menos 3 minutos): cuenta la mejor del día y se "
                         "envía sola. Los tres primeros ganan 1 000 000, 500 000 y 250 000 rupias rojas, los demás "
                         "participantes 100 000. Un desafío nuevo cada día."),
            ("ui.medals", "Tres columnas: a la izquierda, tus medallas de oro, plata y bronce del Reto del día; en el centro, las **Leyendas de Hyrule**, las de las clasificaciones de las fases en solitario: 1.º oro, 2.º plata, 3.º bronce; a la derecha, los **Caballeros de Hyrule**, lo mismo en cooperativo."),
            ("ui.scores_history", "En la pestaña Reto del día: el podio de los 7 últimos Retos del día, una vez terminado cada día. Confirma una partida para ver su equipo y su repetición. El historial completo está en la web del juego."),
        ],
        publish_h="Publicar una puntuación",
        publish=[
            "Confirma una partida en Mis partidas: va a la clasificación mundial con el **nombre de tu perfil**. Con la opción **Publicar mis victorias**, las partidas ganadas van allí solas. El servidor comprueba que la partida sea verosímil y luego la vuelve a jugar desde su repetición: una puntuación que no se recupera se retira; si el nombre se rechaza, cambia el nombre del perfil en la pantalla Jugadores.",
            "Solo se envían el nombre y la partida (nivel, versión, puntuación, tiempo, enemigos, nivel de personaje, "
            "personaje, dificultad). No se piden datos personales. La clasificación solo se contacta cuando abres las "
            "pestañas Mundo o Reto del día, o publicas una partida.",
            "Una partida cooperativa se publica con los nombres de todo el equipo; cualquier jugador del equipo puede "
            "enviarla, una vez.",
        ],
        ch_bestiary="10. Bestiario de Hyrule",
        bestiary_intro="Las criaturas que encontrarás. No te fíes demasiado de los números: la dificultad y los Sellos las "
                       "hacen más resistentes y peligrosas.",
        stat_hp="PV",
        stat_dmg="Daño",
        stat_speed="Velocidad",
        boss_tag="Jefe",
        ch_tips="11. Consejos de superviviente",
        tips=[
            "La **Flauta** puede aparecer desde tu primera partida: su pájaro barre toda una línea de enemigos. Fusionada con el **Cuco**, se convierte en **Gran Vuelo**: tres pájaros y, de vez en cuando, una pequeña hada que cura un corazón si estás herido.",
            "¿Primera partida? En el primer nivel, un hada revive una vez por partida a los jugadores nuevos, y la Gran Hada les da para sus primeras compras.",
            "No te quedes quieto nunca: rodea a la horda en lugar de atravesarla.",
            "El dash te hace invulnerable un instante: guárdalo para escapar cuando te rodeen.",
            "Busca las fusiones en rosa: un arma evolucionada cambia una partida.",
            "Los élites sueltan cofres: no los dejes escapar.",
            "Cuando aparezca el Boo ladrón, sigue la flecha: cada segundo roba más rupias.",
            "¿Mal comienzo? Las rupias ahorradas nunca se pierden: cada partida te hace más fuerte.",
            "Los Sellos de Ganon multiplican la puntuación: ideales para subir en la clasificación mundial.",
        ],
        back_h="A Survivor to the Past",
        back=[
            "Fan game no oficial, gratuito y sin fines comerciales.",
            "Web: {site}",
            "Discord: {discord}",
            "Código fuente: {repo}",
        ],
        back_credits="Sprites, música y sonidos: *The Legend of Zelda: A Link to the Past* (Nintendo, 1991). "
                     "Hojas de sprites: ver CREDITS.md. Motor y juego: el proyecto de código abierto A Survivor to the Past.",
        page="Página",
    ),
    "it": dict(
        file="Manuale",
        booklet="LIBRETTO DI ISTRUZIONI",
        cover_note="Fan game non ufficiale, gratuito e non commerciale",
        notice_h="Prima di giocare",
        notice=[
            "Grazie per aver scelto **A Survivor to the Past**. Questo libretto spiega tutto ciò che serve per "
            "sopravvivere alle orde di Hyrule. Leggilo prima di giocare e tienilo a portata di mano: i mostri non "
            "aspetteranno.",
            "**A Survivor to the Past** è un fan game **non ufficiale**, gratuito e non commerciale, fatto da fan per "
            "divertimento. Non è prodotto, approvato né sostenuto da Nintendo. *The Legend of Zelda* e *A Link to the "
            "Past* sono marchi di Nintendo; gli sprite, le musiche e i suoni originali le appartengono. Gli autori dei "
            "fogli di sprite sono citati nel file CREDITS.md.",
        ],
        needs_h="Cosa ti serve",
        needs=[
            "**Windows 10 o 11** (64 bit), **Linux**, **macOS**, una console portatile Linux (PortMaster), uno "
            "smartphone o un tablet **Android 8** o più recente, oppure un **browser** recente per la versione web.",
            "Una tastiera (e un mouse), un **controller** (Xbox, PlayStation, Switch Pro e la maggior parte dei "
            "controller USB) o uno **schermo touch**.",
        ],
        toc_h="Indice",
        legend_h="La leggenda di Hyrule",
        legend=[
            "Tanto tempo fa, il regno di Hyrule fu salvato da un giovane eroe vestito di verde. Lo stregone Agahnim fu "
            "sconfitto, Ganon fu sigillato nel Mondo Oscuro e la pace tornò sulla Triforza.",
            "Ma nessun sigillo dura per sempre. Una notte di tempesta, le porte del Mondo Oscuro si socchiusero e una "
            "marea di mostri si riversò su Hyrule: soldati maledetti, Moblin, Lynel e creature che nessuno vedeva da "
            "secoli.",
            "Non ci sono più dungeon da esplorare né enigmi da risolvere: solo ondate, sempre più grandi. Per chiudere "
            "ogni porta bisogna resistere finché il suo padrone non si mostra, sconfiggerlo e poi varcare l'uscita che "
            "sorvegliava.",
            "Tu sei quel sopravvissuto. Ogni rupia raccolta ti rende più forte, ogni scrigno può trasformare un'arma in "
            "leggenda. E se cadi, ciò che hai guadagnato aiuterà chi impugnerà la spada dopo di te.",
        ],
        legend_quote="Sopravvivere, ancora e ancora... finché l'alba non tornerà su Hyrule.",
        ch_start="1. Prima di iniziare",
        install_h="Installare e avviare",
        install=[
            "**Windows**: estrai **tutto** l'archivio in una cartella (Documenti, Desktop...), poi avvia "
            "«A Survivor to the Past.exe». Il gioco non è firmato, quindi Windows può mostrare «PC protetto da "
            "Windows»: clicca su «Ulteriori informazioni», poi su «Esegui comunque».",
            "**Linux, macOS, console portatili (PortMaster) e Android**: dalla stessa pagina di download, prendi "
            "l'archivio del tuo sistema (o il file .apk per Android) e segui il suo README.txt. Su console, copia la "
            "cartella del gioco nella cartella ports di PortMaster: comparirà nella lista dei giochi.",
            "**Browser**: apri il sito del gioco e scegli «Gioca nel browser». Impostazioni e giocatori restano "
            "salvati in quel browser.",
            "**Aggiornamenti**: all'avvio il gioco controlla se esiste una nuova versione. In modalità «Automatici» la "
            "scarica e la installa all'avvio successivo. Giocatori e impostazioni vengono sempre conservati.",
        ],
        title_h="La schermata del titolo",
        title_txt="Sotto la tempesta, sulla riva del lago di Hyrule, dopo un'introduzione che ogni tasto salta, la schermata del titolo propone:",
        menu=[
            ("ui.play", "Scegli una modalità (A Link to the Past, The Minish Cap o Master Quest), un personaggio, poi uno stage, e parti."),
            ("ui.coop", "Gioca online insieme (da 2 a 4): crea una stanza o entra in una con il suo codice."),
            ("ui.player_item", "Il giocatore attivo (nome e avatar). Apre la schermata dei giocatori."),
            ("ui.shop", "Spendi le rupie rosse: potenziamenti di Calbarico, benedizioni della Grande Fata, personaggi, costumi, musica."),
            ("ui.custom", "Dai ai personaggi che vuoi altre statistiche, un'altra arma iniziale o un'aura."),
            ("ui.collection", "Bestiario, armi, oggetti e fusioni trovati dal giocatore attivo, e la **Galleria**, dove Link passeggia tra trofei, armi, oggetti, statuine e statue."),
            ("ui.exploits", "Trofei (bronzo, argento, oro) e statistiche del giocatore attivo."),
            ("ui.scores", "I migliori punteggi di ogni stage: i tuoi, quelli degli altri giocatori, quelli del mondo."),
            ("ui.options", "Audio, video, filtri retrò (anche sulla schermata del titolo), modalità prestazioni (cinque livelli, uno nasconde solo i numeri di danno), bordo dei colpi nemici (3 stili), lingua, comandi, aggiornamenti e salvataggio."),
            ("ui.about", "Riconoscimenti e link (sito, Discord, codice sorgente), e i titoli di coda da rivedere."),
        ],
        players_h="La schermata dei giocatori",
        players=[
            "Fino a **cinque giocatori** possono condividere il gioco sullo stesso computer. Ognuno ha un nome, un "
            "avatar (trenta personaggi e mostri di A Link to the Past) e i propri progressi: stage vinti, rupie "
            "risparmiate, acquisti, reliquie, bestiario e migliori punteggi.",
            "Al primo avvio il gioco chiede un **nome**, poi un **ritratto**: il giocatore viene salvato solo quando "
            "entrambi sono scelti.",
            "Scegli uno spazio vuoto per **creare** un giocatore, o un altro giocatore per **giocare con lui**. Sul "
            "giocatore attivo, conferma per **rinominarlo** e usa Sinistra/Destra per cambiare l'**avatar**.",
            "**Elimina** cancella il giocatore attivo e tutti i suoi progressi, dopo tre conferme. Attenzione: "
            "non si torna indietro.",
        ],
        name_h="Inserire un nome",
        name=[
            "Con la tastiera, scrivi il nome (al massimo 12 caratteri), Backspace per cancellare, Invio per confermare, "
            "Esc per annullare. Con controller o mouse, scegli le lettere nella griglia, poi «Conferma».",
        ],
        ch_controls="2. Comandi",
        controls_intro="Gioca con tastiera, tastiera e mouse o controller. Ogni tasto di gioco si può cambiare in "
                       "Opzioni > Comandi.",
        controls_cols=("Azione", "Tastiera", "Mouse", "Controller"),
        controls=[
            ("Muoversi", "W A S D / frecce", "", "Levetta sinistra / croce"),
            ("Mirare e attaccare", "J", "Clic sinistro (mira al cursore)", "X / grilletto destro"),
            ("Scatto (schivata rapida)", "Spazio / K", "Clic destro", "A / grilletto sinistro"),
            ("Attacchi automatici o manuali", "Tab / R", "", "Y"),
            ("Pausa", "Esc / P", "", "Start"),
            ("Avvicinare / allontanare (4 livelli)", "E / Q", "Rotellina", "R / L"),
            ("Menu: conferma", "Invio / Spazio / J", "Clic sinistro", "A"),
            ("Menu: indietro", "Esc / Backspace", "Clic destro", "B"),
            ("Menu: scheda precedente / successiva", "Q / E", "Clic sulla scheda", "L / R"),
            ("Personaggi: colore", "R", "Clic sulle frecce", "Y"),
            ("Personaggi: preferito", "N", "Clic sulla stella", "Grilletto sinistro"),
            ("Personaggi, negozio: cerca", "F", "Clic sul pulsante", "X"),
            ("Jukebox: brano successivo", "M", "", "Grilletto destro"),
            ("Menu: scorrere una lista", "Frecce", "Rotellina", "Levetta sinistra / croce"),
            ("Schermo intero", "F11 / Alt + Invio", "", "Select"),
        ],
        vibration="Su Windows, su Linux e nel browser, il controller vibra nei grandi momenti; un'impostazione nelle Opzioni lo disattiva.",
        controls_note="Le lettere sono quelle di una tastiera QWERTY. Di base le tue armi attaccano da sole il nemico più "
                      "vicino; in modalità manuale mirano dove miri tu. "
                      "Le armi a bersaglio singolo puntano prima a un boss a portata. Il boomerang parte sempre dove "
                      "cammini: un piccolo arco di punti attorno al personaggio ne mostra la direzione e si accende mentre "
                      "si ricarica.",
        touch_note="**Schermo touch**: appoggia il pollice sulla metà sinistra dello schermo e sotto compare un joystick per "
                   "muoverti. Sulla metà destra, un secondo joystick mira (in modalità manuale le armi colpiscono nella "
                   "sua direzione). I pulsanti in basso a destra fanno lo scatto e cambiano la modalità d'attacco (A / M); "
                   "in alto a destra, Pausa e la lente dello zoom. Nei menu, tocca per scegliere e trascina per scorrere.",
        ch_screen="3. La schermata di gioco",
        screen_intro="Tutto ciò da tenere d'occhio durante una partita:",
        hud=[
            ("Cuori", "La tua vita. A zero la partita è persa (a meno che una fata non ti rianimi)."),
            ("Barra dell'esperienza", "Si riempie con le rupie raccolte. Piena: sali di livello e scegli un potenziamento."),
            ("Tempo", "L'orologio della partita. Il mini-boss arriva verso le 4:30, il boss finale alle 9:30."),
            ("Rupie", "Verdi: le rupie raccolte nella partita. Rosse: le rupie rosse, la moneta del negozio, che "
                      "conservi alla fine della partita."),
            ("Armi e oggetti", "I tuoi 6 spazi per le armi e 6 per gli oggetti, con i loro livelli."),
            ("Reliquie", "Subito sotto, in caselle dorate: le reliquie equipaggiate per questa partita."),
            ("Vite di riserva", "In alto a destra, sotto i nemici sconfitti: quante fate possono ancora rianimarti."),
            ("Barre della vita", "In cima allo schermo per i boss (due scudi sopra: il boss è immune); sotto i miniboss, i campioni e il Boo ladro."),
            ("Frecce sul bordo", "Indicano gli scrigni (oro), i campioni erranti (viola), il Boo (verde) e la Bob-omba."),
        ],
        ch_run="4. Come si svolge una partita",
        run=[
            "Una partita dura una decina di minuti. Le ondate di mostri continuano a crescere; le tue armi colpiscono "
            "da sole, a te tocca muoverti, schivare e scegliere bene i potenziamenti.",
            "Verso le **4:30** compare un mini-boss. Alle **9:30** si sveglia il **boss finale**: sconfiggilo e si "
            "apre il **portale d'uscita**. Attraversalo per vincere lo stage.",
        ],
        levelup_h="Salire di livello",
        levelup=[
            "Ogni livello offre **tre scelte**: una nuova arma, un nuovo oggetto o un potenziamento di ciò che hai già "
            "(fino al livello 4 per le armi, 3 per gli oggetti).",
            "Le scelte mostrate **in rosa** possono **fondersi** con un'arma o un oggetto che possiedi già: è la strada "
            "verso un'evoluzione. Il compagno che hai già saltella sulla carta.",
            "Sotto le carte, **Rilancia** offre tre nuove scelte e **Salta** chiude il livello senza prendere nulla. Ne "
            "hai **2 di ciascuno per partita**; il negozio e due reliquie dei campioni erranti ne danno di più.",
            "Sei armi vanno **guadagnate**: la fionda, la piuma di Roc, il lume, la giara del vento, l'ocarina delle "
            "fate e il fuoco di Din compaiono solo dopo aver sconfitto una volta un certo **boss** (Hinox, Lanmola, Re Helmasaur, Arrghus, Moldorm, Agahnim). L'arma può essere offerta già in quella "
            "partita, poi in tutte le successive; i record dicono quale boss sconfiggere.",
            "Ogni bonus (potenza, fortuna, area...) ha un **massimo**, mostrato sulle carte, nella pausa e nella pagina **Stats** dei Preparativi. Quello che lo supera non conta.",
        ],
        chest_h="Scrigni ed evoluzioni",
        chest=[
            "I nemici **élite** (contorno dorato) lasciano uno scrigno. Contiene potenziamenti o un'**evoluzione**: "
            "un'arma al livello massimo, insieme al suo oggetto compagno anch'esso al massimo, diventa la sua forma "
            "leggendaria. I boss lasciano un grande scrigno.",
            "Alcuni oggetti accompagnano **due armi**, ma un oggetto serve **una sola fusione per partita**: lo prende "
            "la prima arma pronta; se lo sono entrambe insieme, lo scrigno ti lascia scegliere quale evolve. "
            "Al passaggio di livello, gli oggetti di fusione possibili sono separati da «o»: un'arma si fonde con uno solo di essi. Un oggetto che serve a due tue armi ha una cornice arancione (etichetta «Una sola fusione»), uno già usato è grigio («Già usato»). Se hai un'arma e l'oggetto della sua **fusione suprema**, questa viene sempre prima: l'arma aspetta quell'oggetto e nessun'altra arma lo prende («Prima la suprema»).",
        ],
        drops_h="Cosa c'è per terra",
        drops=[
            ("rupee", "**Rupia** (verde, blu o rossa): esperienza e rupie per la banca."),
            ("heart", "**Cuore**: ridà un po' di vita."),
            ("fairy", "**Fata**: ridà tutta la vita."),
            ("magnet", "**Retino**: attira tutte le rupie cadute, ovunque siano."),
            ("medallion", "**Freccia di ghiaccio**: congela tutti i nemici (i boss solo per un istante)."),
            ("star", "**Stella**: 5 secondi di invincibilità e velocità (+25%), e ogni nemico toccato subisce 100 danni."),
            ("hammer", "**Martello**: toglie metà della vita ai nemici sullo schermo (tranne i boss) e li stordisce."),
            ("arrows", "**Frecce doppie**: per 5 secondi, il doppio dei colpi, al doppio della velocità."),
            ("shield", "**Scudo**: nessun danno per 5 secondi."),
            ("mushroom", "**Puffshroom**: per 5 secondi le sue spore rallentano e logorano i nemici intorno a te, e metà dei loro colpi ti manca."),
            ("bomb", "**Bob-omba** (rara): spazza via tutti i nemici, ovunque siano (tranne boss e campioni)."),
        ],
        drops_note="Cespugli, vasi e altre decorazioni si rompono e a volte nascondono rupie, cuori, fate, frecce di ghiaccio o stelle. Questi oggetti sono rari: la **Fortuna** ne dà di più, fino al doppio a +100%.",
        shots_h="Colpi nemici",
        shots="Arcieri, Lynel, maghi e boss sparano. I loro proiettili hanno un bordo ben netto (tre stili nelle Opzioni) e la loro zona di "
              "impatto è un po' più piccola del disegno: un colpo di striscio non conta. Come nei giochi di una volta, "
              "un proiettile che sta per sparire lampeggia. "
              "Le frecce e i semi della fionda distruggono i colpi nemici che incrociano, tranne quelli lanciati a "
              "parabola e quelli dei boss.",
        encounters_h="Incontri",
        champion="**Campioni erranti**: un nemico più forte aspetta da qualche parte; una freccia indica la strada. "
                 "Sconfiggilo per una ricompensa a scelta: una benedizione, un potenziamento speciale dell'arma o una "
                 "reliquia che tieni se vinci lo stage.",
        thief="**Boo ladro**: due o tre volte per partita compare un Boo che ruba le tue rupie poco a poco (fino al 30%). "
              "Scappa quando ti avvicini e se ne va col bottino dopo 45 secondi. Prendilo e sconfiggilo: **restituisce "
              "quanto rubato** e attira tutte le rupie rimaste a terra!",
        merchant="**Mercante d'armi**: all'inizio della partita propone, una sola volta, di scambiare la tua arma iniziale con una di altre sei, per rupie rosse. Non resta a lungo!",
        hyu="**Hyu**: arriva alle **8:30** e se ne va alle **9:00**. Battilo in tempo e lascia un Puffshroom e rupie rosse, proprio prima del boss finale.",
        guest=("Mini-boss", "Ogni stage ha il suo: arriva alle **7:00**, con la sua musica e i suoi attacchi, che cambiano a metà della sua vita. Battilo prima delle **8:30**: lascia una stella e un grande bonus di punteggio, e il prezzo della pozione della Strega ti viene restituito."),
        cave=("Grotta del Mad Batter", "Una benedizione della Grande Fata la rivela: una volta per partita, alle **3:30**, si apre per 15 secondi. Entra per ricevere uno dei suoi nove doni, che dura tutta la partita. Se la ignori, ne esce un Categnaccio... e non è contento! Anche sconfiggerlo dà il dono."),
        coop_h="Giocare insieme: cooperativa online",
        coop=[
            "Da **2 a 4 giocatori**, ognuno sul proprio computer, telefono o browser, con la stessa versione del gioco. "
            "In **Cooperativa online**, un giocatore crea una stanza e condivide il suo **codice di 4 lettere**; gli "
            "altri lo scrivono per entrare. Ognuno sceglie personaggio, colore e reliquie; solo l'host sceglie stage, "
            "difficoltà e Sigilli, poi avvia la partita.",
            "Con ogni giocatore i nemici hanno più vita e arrivano più numerosi. Un giocatore caduto può essere "
            "**rianimato**: resta accanto a lui per tre secondi.",
            "Quando sali di livello o apri uno scrigno, **la partita continua** per gli altri. Mentre scegli, il tuo "
            "personaggio non attacca, ma i nemici ti ignorano per **10 secondi** (conto alla rovescia in cima allo "
            "schermo); dopo, scegli in fretta!",
            "In cooperativa non ci sono il Boo ladro, i campioni erranti né gli incontri; la Bob-omba c'è ancora. Il "
            "punteggio della squadra conta i nemici sconfitti da tutti.",
        ],
        ch_gear="5. Armi e oggetti",
        gear_intro="Parti con l'arma del tuo personaggio. Le altre arrivano salendo di livello. Al massimo sei armi e sei "
                   "oggetti: ogni scelta conta.",
        weapons_h="Armi",
        passives_h="Oggetti",
        evos_h="Evoluzioni",
        evos_intro="Un'arma al **livello 4** più il suo oggetto compagno al **livello massimo**: il prossimo scrigno la fa evolvere. Sulle carte di livello, un compagno che possiedi mostra i suoi punti di livello accanto all'icona.",
        evos_cols=("Arma", "Oggetto", "Evoluzione"),
        ch_chars="6. Personaggi",
        chars_intro="Ogni personaggio ha un'arma iniziale e statistiche prese dal suo universo, con tanti pregi quanti difetti. Gli altri si sbloccano giocando. "
                    "Ecco 20 dei 431 personaggi, scelti perché diversi per taglia, abilità e universo; gli altri, tra cui più di 300 dagli sprite dell'A Link to the Past Randomizer, sono "
                    "ordinati per universo (Sinistra / Destra sul nome dell'universo, sopra la griglia): alcuni si "
                    "sbloccano con delle imprese, gli altri si comprano nel negozio (scheda Personaggi), come il gruppo "
                    "di *Clair Obscur: Expedition 33*. Ogni giorno la pagina **Ricercati** della griglia indica i 5 "
                    "personaggi sbloccati che usi di meno: una partita con uno di loro porta x1,5 rupie rosse in banca. "
                    "Vinci con lui: il suo manifesto viene timbrato **Catturato** e un altro prende il suo posto. Ogni stage vinto regala anche un'**aura**, un alone colorato che ogni personaggio può indossare. Il menu **Personalizza** gli dà quest'aura, altre statistiche o un'altra arma iniziale. **Cerca** trova un personaggio per nome, bonus, arma iniziale o preferiti, e conserva 5 ricerche.",
        unlocked="Disponibile fin dall'inizio.",
        ch_stages="7. Stage",
        dlc=("Il «DLC»", "Uno scherzo diventato realtà: **sette stage gratuiti** nel mondo di *The Minish Cap*, con i suoi mostri, i suoi boss, le sue musiche e il suo finale. Vinci i **primi 3 stage**, poi scegli **The Minish Cap** nel menu Gioca. I suoi stage sono nella scheda Storia delle Classifiche, e le sue creature un posto nel Bestiario del gioco."),
        master=('Master Quest', "Si apre dopo aver battuto **Ganon** e **Vaati**. Una vita, un eroe e stage presi dai due giochi, sempre più duri. Il primo è sempre **Dentro l'Albero Deku**. Prima di partire, il Grande Albero Deku presta le sue **reliquie**, da scegliere una volta sola; i sei Sigilli sono attivi e tutti i potenziamenti sono inclusi. Le tue armi e i loro livelli restano con te. Non ci sono fusioni durante la partita: l'albero ne offre una **dopo ogni vittoria**. Alle 7:00 **Morshu** viene a vendere i suoi oggetti; dal sesto stage in poi un mini-boss prende il suo posto. All'albero, Pausa permette di salvare e uscire. Chiudere il gioco durante uno stage lo fa ricominciare, una volta sola. La classifica conta gli stage vinti."),
        stages_intro="Gli stage si aprono uno dopo l'altro: vincine uno per aprire il successivo. Ognuno ha il suo meteo, la "
                     "sua musica, il suo mini-boss e il suo boss finale. Altri due stage si nascondono dietro sipari rossi: sta a te scoprire come alzarli.",
        mid_boss="Mini-boss",
        final_boss="Boss finale",
        relic="Reliquia",
        ch_meta="8. Tra una partita e l'altra",
        meta_intro="Alla fine di una partita, una parte delle rupie verdi raccolte diventa **rupie rosse**, messe da parte "
                   "per sempre (di più se vinci). Spendile dalla schermata del titolo, nel Negozio.",
        shop_h="Negozio di Calbarico",
        shop_intro="Potenziamenti permanenti, comprati livello dopo livello. La musica comprata suona nel **Jukebox**, un brano alla volta o in ordine casuale.",
        fairy_h="La Grande Fata",
        fairy_intro="Benedizioni comprate una volta per tutte. Le **offerte** cambiano l'aspetto del tuo nome nelle classifiche online: tre colori, poi cinque **cornici dorate** sempre più care (fino a 10 miliardi di rupie), ognuna donata alla fontana in una breve scena. Conferma un'offerta già comprata per scegliere l'effetto del tuo nome, o il nome semplice.",
        relics_h="Reliquie",
        relics_intro="La prima vittoria in ogni stage dà la sua reliquia; i campioni ne offrono altre. Si possono equipaggiare "
                     "cinque reliquie alla volta, con **al massimo una leggendaria e due rare**, nella schermata **Preparativi** "
                     "(subito dopo la scelta dello stage), ordinate per rango: leggendaria (oro), rara (viola), comune (blu). "
                     "Tutte le leggendarie danno un proiettile in più.",
        seals_h="Sfide: i Sigilli di Ganon",
        seals_intro="Sfide facoltative, impostate nella schermata **Preparativi**: ogni sigillo rende le partite più dure, "
                    "ma fa guadagnare più rupie e punti. Accanto, la casella **Tenta la fortuna** estrae un bonus e un malus, senza cambiare punteggio né rupie; nuova estrazione dopo una partita di 90 secondi con essa. Non ti convince l'estrazione? La ruota estrae di nuovo per rupie rosse, ogni volta al doppio del prezzo.",
        diff_h="Difficoltà",
        diff_intro="Quattro difficoltà, scelte nei Preparativi. Più è difficile, più salgono la banca e il punteggio.",
        profile_h="Raccolta, imprese e salvataggio",
        profile="La Raccolta mostra il bestiario, le armi, gli oggetti e le fusioni del giocatore attivo. Nel bestiario, "
                "conferma (o clicca) un nemico già sconfitto per aprire la sua scheda: il suo sprite animato a grandezza "
                "reale e le sue statistiche; Sinistra/Destra passa al successivo. Anche armi, fusioni e oggetti hanno la "
                "loro scheda (livello 1 e livello massimo, effetti, fusioni). Nella **Galleria**, Link passeggia tra "
                "trofei, armi, oggetti, statuine (comprate con le rupie rosse) e le statue dei personaggi sbloccati: "
                "conferma davanti a un piedistallo per aprire la sua scheda (con lo scatto attraversi la sala più in "
                "fretta); la Grande Fata, in fondo, mostra i tuoi progressi. Le Imprese riuniscono i trofei (bronzo, "
                "argento, oro: vittorie, boss, collezioni...) e le statistiche. Il **salvataggio online** si fa da "
                "solo, dopo ogni partita e ogni acquisto. Il suo **codice permanente**, cinque parole date dalla fata, riporta tutti "
                "i tuoi progressi su qualsiasi dispositivo: scrivilo su un quaderno e non mostrarlo a nessuno. Lo trovi in Opzioni, "
                "scheda Salvataggio, con un codice di 6 lettere che **collega i tuoi dispositivi** e l'esportazione dei progressi "
                "come testo. Prima di disattivare il salvataggio online, la scheda Salvataggio spiega cosa succede: la copia online viene cancellata, i dispositivi collegati smettono di sincronizzarsi e ognuno conserva i suoi progressi.",
        ch_scores="9. Punteggio e classifiche",
        score_h="Il punteggio",
        score=[
            "Ogni partita, vinta o persa, riceve un punteggio:",
            "**20 punti** per nemico sconfitto, **10 punti** per secondo di sopravvivenza (una partita vinta vale sempre **10.000** punti di tempo), e per ogni boss e la vittoria punti che dipendono dalla difficoltà: **2.500** e **15.000** in Facile, **5.000** e **15.000** in Normale, **10.000** e **30.000** in Difficile, **20.000** e **50.000** in Eroe (ogni Sigillo di Ganon aggiunge **5.000** per boss e circa **8.000** per la vittoria). Il tutto è moltiplicato per la **difficoltà** e i **Sigilli di Ganon** attivi. Infine, ogni **rupia** raccolta aggiunge **10 punti**.",
            "**Combo**: sconfiggere nemici in serie riempie una barra. A metà ognuno vale **1,25 volte** i suoi punti, e **1,5 volte** quando è piena e in fiamme; un colpo subito la svuota. Ogni **fusione** dà **500 rupie verdi**, e anche battere in fretta il **mini-boss dei 4:30** dà punti. Battere un **record mondiale** dà **5.000.000 rupie rosse** (**1.000.000** per il primo record di una classifica).",
            "Quando appare il **boss finale**, i nemici sconfitti e il tempo non contano più: batterlo in fretta aggiunge un **bonus** ai punti del tempo, dei boss e della vittoria: +100 % sotto i 5 secondi, l'8 % in meno ogni 5 secondi, niente dopo 1 minuto.",
            "Una **vittoria senza morire** aggiunge alla fine **50 000** punti a Facile, **100 000** a Normale, **150 000** a Difficile e **250 000** a Eroe; con una sola morte (salvati da una fata): **20 000**, **40 000**, **60 000** e **100 000**. I Sigilli non cambiano questo bonus. Il riepilogo finale e la finestra di ogni partita nelle classifiche scompongono il punteggio, e le classifiche mostrano le morti.",
            "Moltiplicatore: x0,5 in Facile, x1 in Normale, x2 in Difficile, x4 in Eroe; ogni Sigillo aggiunge il 25% (fino a x10 in Eroe con tutti e sei i Sigilli). Le rupie messe da parte seguono la "
            "stessa idea: Facile non dà mai più di Normale, e ogni Sigillo dà di più.",
            "Ogni giocatore conserva le sue dieci migliori partite in ogni stage. Le partite abbandonate e quelle "
            "sotto i 30 secondi non contano.",
        ],
        boards_h="La schermata delle classifiche",
        boards=[
            ("ui.scores_mine", "Le tue dieci migliori partite nello stage scelto. Conferma una partita per aprire la sua finestra: equipaggiamento, Guarda (il replay) e Pubblica. Dopo i livelli, la voce Sfida del giorno tiene la tua partita migliore di ogni giorno, con la data. La scelta Tutti riunisce ogni partita finita, vinta o no. In un replay, un clic sulla barra del tempo salta a quel momento."),
            ("ui.score_mode", "Solo, o cooperativa a 2, 3 o 4 giocatori: ogni numero di giocatori ha le sue classifiche."),
            ("ui.scores_story", "Scegli prima A Link to the Past o The Minish Cap. Tutti i livelli a colpo d'occhio, con i loro primi 3 e il tuo posto. Conferma un livello per aprire la sua top 100 mondiale, in singolo o in cooperativa: il podio, poi tutti gli altri. Conferma una partita per vederne l'equipaggiamento e il replay (il replay di una cooperativa segue il giocatore che ha creato la stanza)."),
            ("ui.daily", "Si apre dopo aver vinto il Palazzo dell'Oscurità. Stesso personaggio, stage, Sigilli, reliquie e stessa fortuna per tutti, a Difficile o a Eroe secondo il giorno, con tutti i "
                         "potenziamenti di Calbarico e tutte le benedizioni della Grande Fata, anche senza averli comprati. Tutte le armi da sbloccare sono aperte e nessuna reliquia si vince. Tentativi illimitati (partite di almeno 3 minuti): conta la migliore "
                         "del giorno, inviata da sola. I primi tre vincono 1.000.000, 500.000 e 250.000 rupie rosse, gli altri "
                         "partecipanti 100.000. Una nuova sfida ogni giorno."),
            ("ui.medals", "Tre colonne: a sinistra le tue medaglie d'oro, d'argento e di bronzo della Sfida del giorno; al centro le **Leggende di Hyrule**, quelle delle classifiche dei livelli in singolo: 1º oro, 2º argento, 3º bronzo; a destra i **Cavalieri di Hyrule**, lo stesso in cooperativa."),
            ("ui.scores_history", "Nella scheda Sfida del giorno: il podio delle ultime 7 Sfide del giorno, a giornata conclusa. Conferma una partita per vederne l'equipaggiamento e il replay. La cronologia completa è sul sito del gioco."),
        ],
        publish_h="Pubblicare un punteggio",
        publish=[
            "Conferma una partita in Le mie partite: va nella classifica mondiale con il **nome del tuo profilo**. Con l'opzione **Pubblica le vittorie**, le partite vinte ci vanno da sole. Il server controlla che la partita sia plausibile, poi la rigioca dal suo replay: un punteggio che non si ritrova viene tolto; se il nome viene rifiutato, rinomina il profilo nella schermata Giocatori.",
            "Vengono inviati solo il nome e la partita (stage, versione, punteggio, tempo, nemici, livello, "
            "personaggio, difficoltà). Non vengono chiesti dati personali. La classifica viene contattata solo quando "
            "apri le schede Mondo o Sfida del giorno, o pubblichi una partita.",
            "Una partita in cooperativa viene pubblicata con i nomi di tutta la squadra; qualsiasi giocatore della "
            "squadra può inviarla, una volta.",
        ],
        ch_bestiary="10. Bestiario di Hyrule",
        bestiary_intro="Le creature che incontrerai. Non fidarti troppo dei numeri: difficoltà e Sigilli le rendono più "
                       "resistenti e pericolose.",
        stat_hp="PV",
        stat_dmg="Danni",
        stat_speed="Velocità",
        boss_tag="Boss",
        ch_tips="11. Consigli da sopravvissuto",
        tips=[
            "Il **Flauto** può comparire fin dalla prima partita: il suo uccello spazza un'intera fila di nemici. Fuso con il **Cucco**, diventa il **Grande Volo**: tre uccelli e, ogni tanto, una piccola fata che cura un cuore se sei ferito.",
            "Prima partita? Nel primo stage una fata rianima i nuovi giocatori una volta per partita, e la Grande Fata regala loro di che fare i primi acquisti.",
            "Non restare mai fermo: gira intorno all'orda invece di attraversarla.",
            "Lo scatto ti rende invulnerabile per un attimo: tienilo per fuggire quando sei circondato.",
            "Cerca le fusioni in rosa: un'arma evoluta cambia una partita.",
            "Le élite lasciano scrigni: non lasciartele sfuggire.",
            "Quando compare il Boo ladro, segui la freccia: ogni secondo ruba più rupie.",
            "Brutto inizio? Le rupie messe da parte non si perdono mai: ogni partita ti rende più forte.",
            "I Sigilli di Ganon moltiplicano il punteggio: ideali per scalare la classifica mondiale.",
        ],
        back_h="A Survivor to the Past",
        back=[
            "Fan game non ufficiale, gratuito e non commerciale.",
            "Sito: {site}",
            "Discord: {discord}",
            "Codice sorgente: {repo}",
        ],
        back_credits="Sprite, musiche e suoni: *The Legend of Zelda: A Link to the Past* (Nintendo, 1991). "
                     "Fogli di sprite: vedi CREDITS.md. Motore e gioco: il progetto open source A Survivor to the Past.",
        page="Pagina",
    ),
    "pt": dict(
        file="Manual",
        booklet="MANUAL DE INSTRUÇÕES",
        cover_note="Fan game não oficial, gratuito e sem fins comerciais",
        notice_h="Antes de jogar",
        notice=[
            "Obrigado por escolher **A Survivor to the Past**. Este manual explica tudo o que você precisa saber para "
            "sobreviver às hordas de Hyrule. Leia antes de jogar e deixe-o por perto: os monstros não vão esperar.",
            "**A Survivor to the Past** é um fan game **não oficial**, gratuito e sem fins comerciais, feito por fãs por "
            "diversão. Ele não é produzido, aprovado nem apoiado pela Nintendo. *The Legend of Zelda* e *A Link to the "
            "Past* são marcas da Nintendo; os sprites, músicas e sons originais pertencem a ela. Os autores das folhas "
            "de sprites estão creditados no arquivo CREDITS.md.",
        ],
        needs_h="O que você precisa",
        needs=[
            "**Windows 10 ou 11** (64 bits), **Linux**, **macOS**, um portátil Linux (PortMaster), um celular ou tablet "
            "com **Android 8** ou mais recente, ou um **navegador** recente para a versão web.",
            "Um teclado (e um mouse), um **controle** (Xbox, PlayStation, Switch Pro e a maioria dos controles USB) ou "
            "uma **tela sensível ao toque**.",
        ],
        toc_h="Sumário",
        legend_h="A lenda de Hyrule",
        legend=[
            "Há muito tempo, o reino de Hyrule foi salvo por um jovem herói vestido de verde. O feiticeiro Agahnim foi "
            "derrotado, Ganon foi selado no Mundo Sombrio e a paz voltou à Triforça.",
            "Mas nenhum selo dura para sempre. Numa noite de tempestade, os portões do Mundo Sombrio se entreabriram e "
            "uma maré de monstros invadiu Hyrule: soldados amaldiçoados, Moblins, Lynels e criaturas que ninguém via "
            "havia séculos.",
            "Não há mais masmorras para explorar nem enigmas para resolver: só ondas, cada vez maiores. Para fechar "
            "cada portão, é preciso resistir até que seu mestre apareça, derrotá-lo e então atravessar a saída que ele "
            "guardava.",
            "Você é esse sobrevivente. Cada rupia que você pega o deixa mais forte, cada baú pode transformar uma arma "
            "em lenda. E se você cair, o que ganhou ajudará quem empunhar a espada em seguida.",
        ],
        legend_quote="Sobreviver, de novo e de novo... até que o amanhecer volte a Hyrule.",
        ch_start="1. Antes de começar",
        install_h="Instalar e iniciar",
        install=[
            "**Windows**: extraia **todo** o arquivo numa pasta (Documentos, Área de Trabalho...) e abra "
            "“A Survivor to the Past.exe”. O jogo não é assinado, então o Windows pode mostrar “O Windows protegeu o "
            "computador”: clique em “Mais informações” e depois em “Executar assim mesmo”.",
            "**Linux, macOS, portáteis (PortMaster) e Android**: na mesma página de download, baixe o arquivo do seu "
            "sistema (ou o arquivo .apk para Android) e siga o README.txt dele. Num portátil, copie a pasta do jogo "
            "para a pasta ports do PortMaster: ele aparecerá na lista de jogos.",
            "**Navegador**: abra o site do jogo e escolha “Jogar no navegador”. Suas configurações e jogadores ficam "
            "guardados nesse navegador.",
            "**Atualizações**: ao iniciar, o jogo verifica se há uma versão nova. No modo “Automáticas”, ele a baixa e "
            "instala na próxima inicialização. Seus jogadores e configurações são sempre mantidos.",
        ],
        title_h="A tela de título",
        title_txt="Sob a tempestade, à beira do lago de Hyrule, depois de uma introdução que qualquer botão pula, a tela de título oferece:",
        menu=[
            ("ui.play", "Escolha um modo (A Link to the Past, The Minish Cap ou Master Quest), um personagem, depois uma fase, e parta."),
            ("ui.coop", "Jogar juntos online (de 2 a 4): crie uma sala ou entre numa com o código dela."),
            ("ui.player_item", "O jogador ativo (nome e avatar). Abre a tela de jogadores."),
            ("ui.shop", "Gaste suas rupias vermelhas: melhorias de Kakariko, bênçãos da Grande Fada, personagens, roupas, músicas."),
            ("ui.custom", "Dê aos personagens que quiser outros atributos, outra arma inicial ou uma aura."),
            ("ui.collection", "Bestiário, armas, itens e fusões encontrados pelo jogador ativo, e a **Galeria**, onde Link passeia entre troféus, armas, itens, miniaturas e estátuas."),
            ("ui.exploits", "Troféus (bronze, prata, ouro) e estatísticas do jogador ativo."),
            ("ui.scores", "As melhores pontuações de cada fase: as suas, as dos outros jogadores, as do mundo."),
            ("ui.options", "Som, imagem, filtros retrô (inclusive na tela de título), modo desempenho (cinco ajustes, um só oculta os números de dano), contorno dos tiros inimigos (3 estilos), idioma, controles, atualizações e salvamento."),
            ("ui.about", "Créditos e links (site, Discord, código-fonte), e os créditos finais para rever."),
        ],
        players_h="A tela de jogadores",
        players=[
            "Até **cinco jogadores** podem dividir o jogo no mesmo computador. Cada um tem um nome, um avatar (trinta "
            "personagens e monstros de A Link to the Past) e o próprio progresso: fases vencidas, rupias guardadas, "
            "compras, relíquias, bestiário e melhores pontuações.",
            "Na primeira vez, o jogo pede um **nome** e depois um **retrato**: o jogador só é salvo quando os dois "
            "foram escolhidos.",
            "Escolha um espaço vazio para **criar** um jogador, ou outro jogador para **jogar com ele**. No jogador "
            "ativo, confirme para **renomear** e use Esquerda/Direita para trocar o **avatar**.",
            "**Apagar** exclui o jogador ativo e todo o progresso dele, depois de três confirmações. Cuidado: não "
            "tem volta.",
        ],
        name_h="Digitar um nome",
        name=[
            "Com teclado, digite o nome (no máximo 12 caracteres), Backspace para apagar, Enter para confirmar, Esc "
            "para cancelar. Com controle ou mouse, escolha as letras na grade e depois “Confirmar”.",
        ],
        ch_controls="2. Controles",
        controls_intro="Jogue com teclado, teclado e mouse, ou controle. Cada tecla de jogo pode ser trocada em "
                       "Opções > Controles.",
        controls_cols=("Ação", "Teclado", "Mouse", "Controle"),
        controls=[
            ("Mover-se", "W A S D / setas", "", "Analógico esquerdo / direcional"),
            ("Mirar e atacar", "J", "Clique esquerdo (mira no cursor)", "X / gatilho direito"),
            ("Dash (esquiva rápida)", "Espaço / K", "Clique direito", "A / gatilho esquerdo"),
            ("Ataques automáticos ou manuais", "Tab / R", "", "Y"),
            ("Pausa", "Esc / P", "", "Start"),
            ("Aproximar / afastar (4 níveis)", "E / Q", "Roda", "R / L"),
            ("Menus: confirmar", "Enter / Espaço / J", "Clique esquerdo", "A"),
            ("Menus: voltar", "Esc / Backspace", "Clique direito", "B"),
            ("Menus: aba anterior / seguinte", "Q / E", "Clique na aba", "L / R"),
            ("Personagens: cor", "R", "Clique nas setas", "Y"),
            ("Personagens: favorito", "N", "Clique na estrela", "Gatilho esquerdo"),
            ("Personagens, loja: pesquisar", "F", "Clique no botão", "X"),
            ("Jukebox: próxima música", "M", "", "Gatilho direito"),
            ("Menus: rolar uma lista", "Setas", "Roda do mouse", "Analógico esquerdo / direcional"),
            ("Tela cheia", "F11 / Alt + Enter", "", "Select"),
        ],
        vibration="No Windows, no Linux e no navegador, o controle vibra nos grandes momentos; um ajuste nas Opções desliga a vibração.",
        controls_note="As letras são as de um teclado QWERTY. Por padrão, suas armas atacam sozinhas o inimigo mais "
                      "próximo; no modo manual, elas miram para onde você mira. "
                      "As armas de alvo único miram primeiro um chefe ao alcance. O bumerangue sempre vai na direção em que "
                      "você anda: um pequeno arco de pontos ao redor do personagem mostra a direção e se acende enquanto "
                      "ele recarrega.",
        touch_note="**Tela sensível ao toque**: coloque o polegar na metade esquerda da tela e um joystick aparece embaixo "
                   "dele para mover. Na metade direita, um segundo joystick mira (no modo manual suas armas atacam na "
                   "direção dele). Os botões no canto inferior direito fazem o dash e trocam o modo de ataque (A / M); no "
                   "canto superior direito, Pausa e a lupa do zoom. Nos menus, toque para escolher e arraste para rolar.",
        ch_screen="3. A tela de jogo",
        screen_intro="Tudo o que vale vigiar durante uma partida:",
        hud=[
            ("Corações", "Sua vida. Em zero, a partida está perdida (a menos que uma fada o reviva)."),
            ("Barra de experiência", "Enche com as rupias coletadas. Cheia: você sobe de nível e escolhe uma melhoria."),
            ("Tempo", "O relógio da partida. O subchefe chega por volta de 4:30, o chefe final às 9:30."),
            ("Rupias", "Verdes: as rupias coletadas na partida. Vermelhas: as rupias vermelhas, a moeda da loja, que "
                       "você guarda ao fim da partida."),
            ("Armas e itens", "Seus 6 espaços de armas e 6 de itens, com os níveis."),
            ("Relíquias", "Logo abaixo, em casas douradas: as relíquias equipadas para esta partida."),
            ("Vidas de reserva", "No alto à direita, abaixo dos inimigos derrotados: quantas fadas ainda podem reviver você."),
            ("Barras de vida", "No topo da tela para os chefes (dois escudos acima: o chefe está imune); embaixo dos minichefes, dos campeões e do Boo ladrão."),
            ("Setas na borda", "Apontam para os baús (dourado), os campeões errantes (roxo), o Boo (verde) e o Bob-omb."),
        ],
        ch_run="4. Como é uma partida",
        run=[
            "Uma partida dura cerca de dez minutos. As ondas de monstros não param de crescer; suas armas atacam "
            "sozinhas, cabe a você se mover, desviar e escolher bem as melhorias.",
            "Por volta de **4:30** aparece um subchefe. Às **9:30** desperta o **chefe final**: derrote-o e o "
            "**portal de saída** se abre. Atravesse-o para vencer a fase.",
        ],
        levelup_h="Subir de nível",
        levelup=[
            "Cada nível oferece **três escolhas**: uma arma nova, um item novo ou uma melhoria do que você já tem (até o nível 4 para armas, 3 para itens).",
            "As escolhas mostradas **em rosa** podem se **fundir** com uma arma ou item que você já tem: é o caminho para "
            "uma evolução. O parceiro que você já tem pula na carta.",
            "Abaixo das cartas, **Trocar** oferece três novas escolhas e **Pular** encerra o nível sem pegar nada. Você "
            "tem **2 de cada por partida**; a loja e duas relíquias de campeões errantes dão mais.",
            "Seis armas precisam ser **conquistadas**: o estilingue, a pena de Roc, a lanterna, o jarro de vento, a "
            "ocarina das Fadas e o fogo de Din só aparecem depois de derrotar uma vez um certo **chefe** (Hinox, Lanmola, Rei Helmasaur, Arrghus, Moldorm, Agahnim). A arma pode ser oferecida já nessa partida e "
            "depois em todas; os recordes dizem qual chefe derrotar.",
            "Cada bônus (poder, sorte, área...) tem um **máximo**, mostrado nas cartas, na pausa e na página **Status** dos Preparativos. O que passa dele não conta.",
        ],
        chest_h="Baús e evoluções",
        chest=[
            "Inimigos **de elite** (contorno dourado) deixam um baú. Ele traz melhorias ou uma **evolução**: uma arma no "
            "nível máximo, junto com seu item parceiro também no máximo, vira sua forma lendária. Os chefes deixam um "
            "baú grande.",
            "Alguns itens combinam com **duas armas**, mas um item serve **só para uma fusão por partida**: fica com a "
            "primeira arma pronta; se as duas ficarem prontas ao mesmo tempo, o baú deixa você escolher qual evolui. "
            "Ao subir de nível, os itens de fusão possíveis vêm separados por «ou»: uma arma só se funde com um deles. Um item que duas armas suas querem ganha uma moldura laranja (etiqueta «Só uma fusão»), um item já usado fica cinza («Já usado»). Se você tem uma arma e o item da sua **fusão suprema**, ela vem sempre primeiro: a arma espera esse item e nenhuma outra arma o pega («Suprema primeiro»).",
        ],
        drops_h="O que fica no chão",
        drops=[
            ("rupee", "**Rupia** (verde, azul ou vermelha): experiência e rupias para o banco."),
            ("heart", "**Coração**: recupera um pouco de vida."),
            ("fairy", "**Fada**: recupera toda a sua vida."),
            ("magnet", "**Rede de insetos**: puxa todas as rupias caídas, onde quer que estejam."),
            ("medallion", "**Flecha de gelo**: congela todos os inimigos (os chefes só por um instante)."),
            ("star", "**Estrela**: 5 segundos de invencibilidade e velocidade (+25%), e cada inimigo tocado sofre 100 de dano."),
            ("hammer", "**Martelo**: tira metade da vida dos inimigos na tela (exceto chefes) e os atordoa."),
            ("arrows", "**Flechas duplas**: por 5 segundos, o dobro de tiros, duas vezes mais rápido."),
            ("shield", "**Escudo**: nenhum dano por 5 segundos."),
            ("mushroom", "**Puffshroom**: por 5 segundos, seus esporos freiam e desgastam os inimigos ao seu redor, e metade dos golpes deles erra."),
            ("bomb", "**Bob-omb** (raro): explode todos os inimigos, onde quer que estejam (exceto chefes e campeões)."),
        ],
        drops_note="Arbustos, vasos e outros cenários quebram e às vezes escondem rupias, corações, fadas, flechas de gelo ou estrelas. Esses itens são raros: a **Sorte** dá mais deles, até o dobro com +100%.",
        shots_h="Tiros inimigos",
        shots="Arqueiros, Lynels, magos e chefes atiram. Os projéteis têm um contorno bem nítido (três estilos nas Opções) e sua área de acerto é "
              "um pouco menor que o desenho: um raspão não conta. Como nos jogos antigos, um projétil prestes a sumir "
              "pisca. "
              "As flechas e as sementes do estilingue destroem os tiros inimigos que cruzam, exceto os lançados em "
              "arco e os dos chefes.",
        encounters_h="Encontros",
        champion="**Campeões errantes**: um inimigo mais forte espera em algum lugar; uma seta mostra o caminho. Derrote-o "
                 "para ganhar a recompensa que quiser: uma bênção, uma melhoria especial de arma ou uma relíquia que "
                 "você guarda se vencer a fase.",
        thief="**Boo ladrão**: duas ou três vezes por partida aparece um Boo que rouba suas rupias aos poucos (até 30%). "
              "Ele foge quando você se aproxima e vai embora com o saque depois de 45 segundos. Pegue-o e derrote-o: "
              "ele **devolve o que roubou** e puxa todas as rupias que ainda estão no chão!",
        merchant="**Mercador de armas**: no início da partida ele oferece, uma única vez, trocar sua arma inicial por uma de outras seis, por rupias vermelhas. Ele não fica muito tempo!",
        hyu="**Hyu**: aparece às **8:30** e vai embora às **9:00**. Vença-o a tempo e ele deixa um Puffshroom e rupias vermelhas, logo antes do chefe final.",
        guest=("Minichefe", "Cada fase tem o seu: ele chega às **7:00**, com sua música e seus ataques, que mudam na metade da vida. Vença-o antes das **8:30**: ele deixa uma estrela e um grande bônus de pontos, e o preço da poção da Bruxa é devolvido."),
        cave=("Caverna do Mad Batter", "Uma bênção da Grande Fada a revela: uma vez por partida, às **3:30**, ela se abre por 15 segundos. Entre e receba um dos seus nove presentes, que dura a partida toda. Se ignorar, um Chain Chomp sai de lá... e ele não está feliz! Vencê-lo também dá o presente."),
        coop_h="Jogar juntos: cooperativo online",
        coop=[
            "De **2 a 4 jogadores**, cada um no seu computador, celular ou navegador, com a mesma versão do jogo. No "
            "**Cooperativo online**, um jogador cria uma sala e compartilha o **código de 4 letras**; os outros o "
            "digitam para entrar. Cada um escolhe personagem, cor e relíquias; só o anfitrião escolhe fase, "
            "dificuldade e Selos, e então inicia a partida.",
            "A cada jogador, os inimigos ganham mais vida e vêm em maior número. Um jogador caído pode ser "
            "**reanimado**: fique ao lado dele por três segundos.",
            "Quando você sobe de nível ou abre um baú, **a partida continua** para os outros. Enquanto você escolhe, seu "
            "personagem não ataca, mas os inimigos o ignoram por **10 segundos** (contagem no topo da tela); depois "
            "disso, escolha rápido!",
            "No cooperativo não há Boo ladrão, campeão errante nem encontros; o Bob-omb continua lá. A pontuação da "
            "equipe conta os inimigos derrotados por todos.",
        ],
        ch_gear="5. Armas e itens",
        gear_intro="Você começa com a arma do seu personagem. As outras vêm ao subir de nível. No máximo seis armas e seis "
                   "itens: cada escolha importa.",
        weapons_h="Armas",
        passives_h="Itens",
        evos_h="Evoluções",
        evos_intro="Uma arma no **nível 4** mais seu item parceiro no **nível máximo**: o próximo baú a faz evoluir. Nas cartas de nível, um parceiro que você tem mostra seus pontos de nível ao lado do ícone.",
        evos_cols=("Arma", "Item", "Evolução"),
        ch_chars="6. Personagens",
        chars_intro="Cada personagem tem uma arma inicial e atributos tirados do seu universo, com tantas vantagens quanto defeitos. Os outros são desbloqueados "
                    "jogando. Aqui estão 20 dos 431 personagens, escolhidos por suas diferenças de tamanho, habilidades e universo; os outros, entre eles mais de 300 dos sprites do A Link to the Past "
                    "Randomizer, estão organizados por universo (Esquerda / Direita no nome do universo, acima da grade): "
                    "alguns são desbloqueados por façanhas, o resto é comprado na loja (aba Personagens), como o grupo de "
                    "*Clair Obscur: Expedition 33*. Todo dia, a página **Procurados** da grade aponta os 5 personagens "
                    "desbloqueados que você menos joga: uma partida com um deles rende x1,5 rupias vermelhas no banco. "
                    "Vença com ele: seu cartaz é carimbado **Capturado** e outro toma o lugar. Cada fase vencida também dá uma **aura**, um halo colorido que qualquer personagem pode usar. O menu **Personalizar** dá a ele essa aura, outros atributos ou outra arma inicial. **Pesquisar** encontra um personagem por nome, bônus, arma inicial ou favoritos, e guarda 5 pesquisas.",
        unlocked="Disponível desde o início.",
        ch_stages="7. Fases",
        dlc=("O “DLC”", "Uma piada que virou verdade: **sete fases gratuitas** no mundo de *The Minish Cap*, com seus monstros, chefes, músicas e final. Vença as **3 primeiras fases** e escolha **The Minish Cap** no menu Jogar. As fases ficam na aba História dos Rankings, e as criaturas o seu lugar no Bestiário do jogo."),
        master=('Master Quest', 'Abre ao vencer **Ganon** e **Vaati**. Uma vida, um herói e fases dos dois jogos, cada vez mais difíceis. A primeira é sempre **Dentro da Árvore Deku**. Antes de partir, a Grande Árvore Deku empresta suas **relíquias**, escolhidas uma única vez; os seis Selos ficam ativos e todas as melhorias estão incluídas. Suas armas e seus níveis ficam com você. Não há fusão durante a partida: a árvore oferece uma **após cada vitória**. Às 7:00, **Morshu** vem vender seus itens; a partir da sexta fase, um minichefe toma o lugar dele. Na árvore, a Pausa permite salvar e sair. Fechar o jogo no meio de uma fase a reinicia, uma única vez. A classificação conta as fases vencidas.'),
        stages_intro="As fases se abrem uma após a outra: vença uma para abrir a seguinte. Cada uma tem seu clima, sua "
                     "música, seu subchefe e seu chefe final. Outras duas fases se escondem atrás de cortinas vermelhas: descubra como erguê-las.",
        mid_boss="Subchefe",
        final_boss="Chefe final",
        relic="Relíquia",
        ch_meta="8. Entre partidas",
        meta_intro="No fim de uma partida, parte das rupias verdes coletadas vira **rupias vermelhas**, guardadas para "
                   "sempre (mais se você vencer). Gaste-as na tela de título, na Loja.",
        shop_h="Loja de Kakariko",
        shop_intro="Melhorias permanentes, compradas nível por nível. As músicas compradas tocam no **Jukebox**, uma a uma ou em ordem aleatória.",
        fairy_h="A Grande Fada",
        fairy_intro="Bênçãos compradas de uma vez por todas. As **oferendas** mudam o visual do seu nome nas classificações online: três cores e depois cinco **molduras douradas** cada vez mais caras (até 10 bilhões de rupias), cada uma entregue na fonte numa pequena cena. Confirme uma oferenda já comprada para escolher o efeito do seu nome, ou o nome simples.",
        relics_h="Relíquias",
        relics_intro="A primeira vitória em cada fase dá a relíquia dela; os campeões oferecem outras. Dá para equipar cinco "
                     "relíquias ao mesmo tempo, com **no máximo uma lendária e duas raras**, na tela de **Preparativos** "
                     "(logo depois de escolher a fase), ordenadas por categoria: lendária (ouro), rara (roxo), comum (azul). "
                     "Todas as lendárias dão um projétil a mais.",
        seals_h="Desafios: os Selos de Ganon",
        seals_intro="Desafios opcionais, ajustados na tela de **Preparativos**: cada selo deixa as partidas mais difíceis, "
                    "mas rende mais rupias e pontos. Ao lado, a caixa **Teste sua sorte** sorteia uma vantagem e uma desvantagem, sem mudar a pontuação nem as rupias; novo sorteio após uma partida de 90 segundos com ela. Não gostou do sorteio? A roleta sorteia de novo por rupias vermelhas, o dobro do preço a cada vez.",
        diff_h="Dificuldades",
        diff_intro="Quatro dificuldades, escolhidas nos Preparativos. Quanto mais difícil, mais sobem o banco e a pontuação.",
        profile_h="Coleção, façanhas e salvamento",
        profile="A Coleção mostra o bestiário, as armas, os itens e as fusões do jogador ativo. No bestiário, confirme (ou "
                "clique em) um inimigo já derrotado para abrir a ficha dele: o sprite animado em tamanho real e as "
                "estatísticas; Esquerda/Direita passa ao seguinte. Armas, fusões e itens também têm ficha (nível 1 e "
                "nível máximo, efeitos, fusões). Na **Galeria**, Link passeia entre troféus, armas, itens, miniaturas "
                "(compradas com rupias vermelhas) e as estátuas dos personagens desbloqueados: confirme diante de um "
                "pedestal para abrir a ficha (com o dash você atravessa o salão mais rápido); a Grande Fada, ao fundo, "
                "mostra seu progresso. As Façanhas reúnem os troféus (bronze, prata, ouro: vitórias, chefes, "
                "coleções...) e as estatísticas. O **salvamento online** acontece sozinho, depois de cada partida e de "
                "cada compra. Seu **código permanente**, cinco palavras dadas pela fada, devolve todo o seu progresso em qualquer "
                "aparelho: anote-o num caderno e não o mostre a ninguém. Você o encontra em Opções, aba Salvamento, com um código "
                "de 6 letras que **conecta seus aparelhos** e a exportação do progresso como texto. Antes de desativar o salvamento online, a aba Salvamento explica o que acontece: a cópia online é apagada, os dispositivos vinculados deixam de sincronizar e cada um mantém seu progresso.",
        ch_scores="9. Pontuação e classificações",
        score_h="A pontuação",
        score=[
            "Cada partida, vencida ou perdida, recebe uma pontuação:",
            "**20 pontos** por inimigo derrotado, **10 pontos** por segundo sobrevivido (uma partida vencida vale sempre **10.000** pontos de tempo), e por cada chefe e pela vitória pontos que dependem da dificuldade: **2.500** e **15.000** no Fácil, **5.000** e **15.000** no Normal, **10.000** e **30.000** no Difícil, **20.000** e **50.000** no Herói (cada Selo de Ganon adiciona **5.000** por chefe e cerca de **8.000** pela vitória). Tudo é multiplicado pela **dificuldade** e pelos **Selos de Ganon** ativos. Por fim, cada **rupia** coletada soma **10 pontos**.",
            "**Combo**: derrotar inimigos em sequência enche uma barra. Na metade, cada um vale **1,25 vez** os pontos, e **1,5 vez** com ela cheia e em chamas; levar um golpe a esvazia. Cada **fusão** dá **500 rupias verdes**, e vencer rápido o **subchefe de 4:30** também vale pontos. Bater um **recorde mundial** dá **5.000.000 rupias vermelhas** (**1.000.000** pelo primeiro recorde de uma classificação).",
            "Quando o **chefe final** aparece, inimigos derrotados e tempo deixam de contar: vencê-lo rápido adiciona um **bônus** aos pontos do tempo, dos chefes e da vitória: +100% em menos de 5 segundos, 8% a menos a cada 5 segundos, nada depois de 1 minuto.",
            "Uma **vitória sem morrer** soma no fim **50 000** pontos no Fácil, **100 000** no Normal, **150 000** no Difícil e **250 000** no Herói; com uma só morte (salvo por uma fada): **20 000**, **40 000**, **60 000** e **100 000**. Os Selos não mudam este bônus. O resumo final e a janela de cada partida nas classificações detalham a pontuação, e as classificações mostram as mortes.",
            "Multiplicador: x0,5 no Fácil, x1 no Normal, x2 no Difícil, x4 no Herói; cada Selo soma 25% (até x10 no Herói com os seis Selos). As rupias guardadas seguem a mesma ideia: o Fácil nunca rende "
            "mais que o Normal, e cada Selo rende mais.",
            "Cada jogador guarda suas dez melhores partidas em cada fase. Partidas abandonadas e as de menos de 30 "
            "segundos não contam.",
        ],
        boards_h="A tela de classificações",
        boards=[
            ("ui.scores_mine", "Suas dez melhores partidas na fase escolhida. Confirme uma partida para abrir sua janela: equipamento, Assistir (o replay) e Publicar. Depois das fases, a entrada Desafio do dia guarda a sua melhor partida de cada dia, com a data. A opção Todas reúne todas as partidas terminadas, vencidas ou não. Em um replay, um clique na barra de tempo pula para o momento."),
            ("ui.score_mode", "Solo, ou cooperativo com 2, 3 ou 4 jogadores: cada número de jogadores tem suas classificações."),
            ("ui.scores_story", "Escolha primeiro A Link to the Past ou The Minish Cap. Todas as fases num relance, com seus 3 primeiros e a sua posição. Confirme uma fase para abrir o top 100 mundial dela, solo ou em cooperativo: o pódio, depois todos os outros. Confirme uma partida para ver seu equipamento e seu replay (o replay de um cooperativo segue o jogador que criou a sala)."),
            ("ui.daily", "Abre ao vencer o Palácio das Trevas. Mesmo personagem, fase, Selos, relíquias e mesma sorte para todos, no Difícil ou no Herói conforme o dia, com todas as melhorias "
                         "de Kakariko e todas as bênçãos da Grande Fada, mesmo sem tê-las comprado. Todas as armas desbloqueáveis ficam abertas e nenhuma relíquia é ganha. Tentativas ilimitadas (partidas de pelo menos 3 minutos): vale a melhor do dia, "
                         "enviada sozinha. Os três primeiros ganham 1.000.000, 500.000 e 250.000 rupias vermelhas, os outros "
                         "participantes 100.000. Um novo desafio todo dia."),
            ("ui.medals", "Três colunas: à esquerda, suas medalhas de ouro, prata e bronze do Desafio do dia; no meio, as **Lendas de Hyrule**, as dos rankings das fases no solo: 1º ouro, 2º prata, 3º bronze; à direita, os **Cavaleiros de Hyrule**, o mesmo no cooperativo."),
            ("ui.scores_history", "Na aba Desafio do dia: o pódio dos 7 últimos Desafios do dia, depois de cada dia terminar. Confirme uma partida para ver o equipamento e o replay. O histórico completo está no site do jogo."),
        ],
        publish_h="Publicar uma pontuação",
        publish=[
            "Confirme uma partida em Minhas partidas: ela vai para a classificação mundial com o **nome do seu perfil**. Com a opção **Publicar vitórias**, as partidas vencidas vão para lá sozinhas. O servidor verifica se a partida é plausível e depois a joga de novo a partir do seu replay: uma pontuação que não se confirma é retirada; se o nome for recusado, renomeie o perfil na tela Jogadores.",
            "Só o nome e a partida são enviados (fase, versão, pontuação, tempo, inimigos, nível, personagem, "
            "dificuldade). Nenhum dado pessoal é pedido. A classificação só é contatada quando você abre as abas Mundo "
            "ou Desafio do dia, ou publica uma partida.",
            "Uma partida cooperativa é publicada com os nomes de toda a equipe; qualquer jogador da equipe pode enviá-la, "
            "uma vez.",
        ],
        ch_bestiary="10. Bestiário de Hyrule",
        bestiary_intro="As criaturas que você vai encontrar. Não confie demais nos números: a dificuldade e os Selos as "
                       "deixam mais resistentes e perigosas.",
        stat_hp="PV",
        stat_dmg="Dano",
        stat_speed="Velocidade",
        boss_tag="Chefe",
        ch_tips="11. Dicas de sobrevivente",
        tips=[
            "A **Flauta** pode aparecer desde a sua primeira partida: o pássaro varre uma linha inteira de inimigos. Fundida com o **Cuco**, vira o **Grande Voo**: três pássaros e, de vez em quando, uma pequena fada que cura um coração se você estiver ferido.",
            "Primeira partida? Na primeira fase, uma fada revive novos jogadores uma vez por partida, e a Grande Fada dá o bastante para as primeiras compras.",
            "Nunca fique parado: contorne a horda em vez de atravessá-la.",
            "O dash deixa você invulnerável por um instante: guarde-o para escapar quando estiver cercado.",
            "Procure as fusões em rosa: uma arma evoluída muda uma partida.",
            "Os de elite deixam baús: não os deixe escapar.",
            "Quando o Boo ladrão aparecer, siga a seta: a cada segundo ele rouba mais rupias.",
            "Começo ruim? Rupias guardadas nunca se perdem: cada partida deixa você mais forte.",
            "Os Selos de Ganon multiplicam a pontuação: ideais para subir na classificação mundial.",
        ],
        back_h="A Survivor to the Past",
        back=[
            "Fan game não oficial, gratuito e sem fins comerciais.",
            "Site: {site}",
            "Discord: {discord}",
            "Código-fonte: {repo}",
        ],
        back_credits="Sprites, músicas e sons: *The Legend of Zelda: A Link to the Past* (Nintendo, 1991). "
                     "Folhas de sprites: veja CREDITS.md. Motor e jogo: o projeto de código aberto A Survivor to the Past.",
        page="Página",
    ),
    "ja": dict(
        file="Manual",
        booklet="とりあつかい せつめいしょ",
        cover_note="非公式・無料・非営利のファンゲーム",
        notice_h="あそぶ まえに",
        notice=[
            "**A Survivor to the Past** をえらんでくれて、ありがとう。この説明書には、ハイラルの大群を生きのびるために"
            "知っておきたいことが、すべて書いてあります。あそぶ前に読んで、手もとに置いておこう。モンスターは待って"
            "くれません。",
            "**A Survivor to the Past** は、ファンが楽しみのために作った**非公式**・無料・非営利のファンゲームです。"
            "任天堂が制作・承認・支援したものではありません。*ゼルダの伝説* と *神々のトライフォース* は任天堂の"
            "商標であり、元のスプライト・音楽・効果音は任天堂のものです。スプライトシートの作者は CREDITS.md に"
            "記載されています。",
        ],
        needs_h="ひつような もの",
        needs=[
            "**Windows 10 / 11**(64ビット)、**Linux**、**macOS**、Linux の携帯ゲーム機(PortMaster)、"
            "**Android 8** 以降のスマートフォン・タブレット、またはブラウザ版のための新しい**ウェブブラウザ**。",
            "キーボード(とマウス)、**コントローラー**(Xbox、PlayStation、Switch Pro、多くの USB コントローラー)、"
            "または**タッチスクリーン**。",
        ],
        toc_h="もくじ",
        legend_h="ハイラルの でんせつ",
        legend=[
            "むかしむかし、ハイラル王国は緑の服を着た若き勇者に救われました。魔道士アグニムはたおされ、ガノンは"
            "闇の世界に封じられ、トライフォースのもとに平和がもどりました。",
            "けれど、永遠につづく封印はありません。ある嵐の夜、闇の世界の扉がわずかに開き、モンスターの波がハイラルへ"
            "あふれ出しました。呪われた兵士、モリブリン、ライネル、そして何百年も姿を見せなかった魔物たち。",
            "もう探検するダンジョンも、解く謎もありません。あるのは、どんどん大きくなる波だけ。扉をひとつずつ閉じるには、"
            "その主が姿を見せるまで耐えぬき、たおして、守られていた出口をくぐるしかありません。",
            "きみこそが、その生き残り。ルピーをひろうたびに強くなり、宝箱ひとつで武器が伝説に変わることも。たとえ"
            "たおれても、手に入れたものは、次に剣をとる者の力になります。",
        ],
        legend_quote="生きのびろ、何度でも…… ハイラルに夜明けがもどるまで。",
        ch_start="1. はじめる まえに",
        install_h="インストールと きどう",
        install=[
            "**Windows**:アーカイブを**まるごと**フォルダー(ドキュメント、デスクトップなど)に展開し、"
            "「A Survivor to the Past.exe」を起動します。ゲームに署名がないため、Windows が「Windows によって PC が"
            "保護されました」と表示することがあります。「詳細情報」→「実行」をクリックしてください。",
            "**Linux、macOS、携帯ゲーム機(PortMaster)、Android**:同じダウンロードページで、自分のシステム用の"
            "アーカイブ(Android は .apk ファイル)を選び、中の README.txt にしたがってください。携帯ゲーム機では、"
            "ゲームのフォルダーを PortMaster の ports フォルダーにコピーすると、ゲーム一覧に表示されます。",
            "**ブラウザ**:ゲームのサイトを開き、「ブラウザで遊ぶ」を選びます。設定とプレイヤーはそのブラウザに"
            "保存されます。",
            "**アップデート**:起動時に新しいバージョンがあるか確認します。「じどう」モードでは、ダウンロードして"
            "次の起動時にインストールします。プレイヤーと設定はいつもそのまま残ります。",
        ],
        title_h="タイトル がめん",
        title_txt="嵐の中、ハイラルの湖のほとりで、イントロ(どのボタンでもとばせます)のあと、タイトル画面には次のメニューがあります:",
        menu=[
            ("ui.play", "モード(A Link to the Past、The Minish Cap、Master Quest)を選び、キャラクターとステージを選んで出発。"),
            ("ui.coop", "オンラインでいっしょに遊ぶ(2〜4人):ルームを作るか、コードで参加します。"),
            ("ui.player_item", "いまのプレイヤー(名前とアバター)。プレイヤー画面を開きます。"),
            ("ui.shop", "赤いルピーを使う:カカリコの強化、大妖精の祝福、キャラクター、衣装、音楽。"),
            ("ui.custom", "好きなキャラクターに、ほかの能力値、ほかの最初の武器、オーラをあたえます。"),
            ("ui.collection", "いまのプレイヤーが見つけたモンスター、武器、アイテム、合成。トロフィーや像のあいだをリンクが歩く**ギャラリー**もここです。"),
            ("ui.exploits", "いまのプレイヤーのトロフィー(銅・銀・金)と記録。"),
            ("ui.scores", "各ステージのベストスコア:自分、ほかのプレイヤー、世界。"),
            ("ui.options", "音、映像、レトロフィルター(タイトル画面にも)、けいりょうモード(5段階、ダメージ ひょうじ だけ けす せってい も)、言語、操作、アップデート、セーブ。"),
            ("ui.about", "クレジットとリンク(サイト、Discord、ソースコード)、エンディングのスタッフロールも見られます。"),
        ],
        players_h="プレイヤー がめん",
        players=[
            "同じコンピューターで、最大**5人のプレイヤー**がゲームを共有できます。それぞれ名前、アバター"
            "(神々のトライフォースのキャラクターとモンスター30種)、自分の進行状況を持ちます:クリアしたステージ、"
            "ためたルピー、購入品、レリック、ずかん、ベストスコア。",
            "最初の起動では、まず**名前**、つぎに**顔**を選びます。両方を選んだときにプレイヤーが保存されます。",
            "空いている枠を選ぶとプレイヤーを**作成**、ほかのプレイヤーを選ぶと**そのプレイヤーで遊び**ます。"
            "いまのプレイヤーの上で決定すると**名前を変更**、左右で**アバター**を変えられます。",
            "**さくじょ**は、3回の確認のあと、いまのプレイヤーとその進行状況をすべて消します。元にはもどせません。",
        ],
        name_h="なまえの にゅうりょく",
        name=[
            "キーボードなら名前をそのまま入力(12文字まで)、Backspace で消去、Enter で決定、Esc で取り消し。"
            "コントローラーやマウスなら、表から文字を選んで「けってい」。",
        ],
        ch_controls="2. そうさ ほうほう",
        controls_intro="キーボード、キーボードとマウス、コントローラーで遊べます。ゲーム中のキーは、すべて"
                       "オプション > そうさ せってい で変更できます。",
        controls_cols=("アクション", "キーボード", "マウス", "コントローラー"),
        controls=[
            ("移動", "W A S D / 矢印キー", "", "左スティック / 十字キー"),
            ("ねらって攻撃", "J", "左クリック(カーソルをねらう)", "X / 右トリガー"),
            ("ダッシュ(すばやい回避)", "Space / K", "右クリック", "A / 左トリガー"),
            ("自動攻撃 / 手動攻撃", "Tab / R", "", "Y"),
            ("ポーズ", "Esc / P", "", "Start"),
            ("ズームイン / アウト(4段階)", "E / Q", "ホイール", "R / L"),
            ("メニュー:決定", "Enter / Space / J", "左クリック", "A"),
            ("メニュー:もどる", "Esc / Backspace", "右クリック", "B"),
            ("メニュー:前 / 次のタブ", "Q / E", "タブをクリック", "L / R"),
            ("キャラクター:色", "R", "矢印をクリック", "Y"),
            ("キャラクター:お気に入り", "N", "星をクリック", "左トリガー"),
            ("キャラクター、ショップ:けんさく", "F", "ボタンをクリック", "X"),
            ("おんがく:次の曲", "M", "", "右トリガー"),
            ("メニュー:リストをスクロール", "矢印キー", "マウスホイール", "左スティック / 十字キー"),
            ("フルスクリーン", "F11 / Alt + Enter", "", "Select"),
        ],
        vibration="Windows・Linux・ブラウザ版では、大きな見せ場でコントローラーが振動します。オプションでオフにできます。",
        controls_note="文字は QWERTY キーボードの配置です。ふだんは武器がいちばん近い敵を自動で攻撃します。"
                      "手動モードでは、きみがねらった方向に攻撃します。"
                      "ねらう相手が1体だけの武器は、近くにボスがいればボスを先にねらいます。ブーメランはいつも歩いている方向へ"
                      "飛びます。キャラクターのまわりの小さな点の弧が向きを示し、再使用までの間に少しずつ光ります。",
        touch_note="**タッチスクリーン**:画面の左半分に親指を置くと、その下に移動用のスティックが出ます。右半分では"
                   "2つ目のスティックでねらいます(手動モードでは、その方向に武器が攻撃します)。右下のボタンでダッシュと"
                   "攻撃モードの切りかえ(A / M)、右上にポーズとズームのルーペ。メニューではタップで選び、"
                   "ドラッグでスクロールします。",
        ch_screen="3. ゲーム がめん",
        screen_intro="プレイ中に気をつけておきたいもの:",
        hud=[
            ("ハート", "きみの体力。ゼロになるとゲームオーバー(妖精が生き返らせてくれないかぎり)。"),
            ("経験値バー", "集めたルピーでたまります。いっぱいになるとレベルアップして、強化を1つ選べます。"),
            ("タイム", "プレイの時計。中ボスは4:30ごろ、ラスボスは9:30に現れます。"),
            ("ルピー", "緑:プレイ中に集めたルピー。赤:赤いルピー。ショップのお金で、プレイが終わっても残ります。"),
            ("武器とアイテム", "武器6枠とアイテム6枠、それぞれのレベル。"),
            ("レリック", "そのすぐ下の金色の枠:このプレイで装備しているレリック。"),
            ("のこりの命", "右上、たおした敵の数の下。あと何回、妖精が生き返らせてくれるか。"),
            ("体力バー", "ボスは画面の上に(上に盾が2つ出ているあいだ、ボスは無敵)、ミニボス・チャンピオン・どろぼうテレサは本体の下に表示されます。"),
            ("画面はしの矢印", "宝箱(金)、さまようチャンピオン(紫)、テレサ(緑)、ボムへいの方向を示します。"),
        ],
        ch_run="4. ゲームの ながれ",
        run=[
            "1回のプレイは約10分。モンスターの波はどんどん大きくなります。武器は自動で攻撃するので、きみは動いて、"
            "よけて、強化をうまく選びましょう。",
            "**4:30**ごろに中ボスが現れます。**9:30**には**ラスボス**が目を覚まします。たおすと**出口のポータル**が開きます。"
            "くぐればステージクリアです。",
        ],
        levelup_h="レベルアップ",
        levelup=[
            "レベルアップのたびに**3つの選択肢**:新しい武器、新しいアイテム、または持っているものの強化"
            "(武器はレベル4まで、アイテムは3まで)。",
            "**ピンク**で表示された選択肢は、持っている武器やアイテムと**合成**できます。進化への道です。すでに"
            "持っているパートナーがカードの上でぴょんぴょんはねます。",
            "カードの下の**ひきなおす**で新しい3つの選択肢、**スキップ**で何も取らずにレベルを終えます。"
            "**1回のプレイでそれぞれ2回**。ショップと、さまようチャンピオンの2つのレリックで増やせます。",
            "6つの武器は**手に入れる**必要があります。パチンコ、ロックの はね、ランタン、かぜの ツボ、ようせいの オカリナ、"
            "ディンの ほのおは、決まった**ボス**(ヒノックス、ランモーラ、ヘルマキング、アーガス、モルドーム、アグニム)を一度たおすと出るようになります。そのプレイの中でもすぐに出ることがあり、以後は毎回出ます。"
            "どのボスをたおせばいいかは記録画面でわかります。",
            "どのボーナス(力、運、範囲など)にも**最大**があり、カード、ポーズ画面、じゅんび画面の**つよさ**ページで見られます。最大をこえた分は数えません。",
        ],
        chest_h="たからばこと しんか",
        chest=[
            "**エリート**の敵(金色のふち)は宝箱を落とします。中身は強化か**進化**:最大レベルの武器と、同じく最大"
            "レベルのパートナーアイテムがそろうと、伝説の姿に変わります。ボスは大きな宝箱を落とします。",
            "**2つの武器**と組めるアイテムもありますが、1つのアイテムが使えるのは**1回のプレイで1つの合成だけ**です。"
            "先に準備ができた武器が使います。両方同時なら、宝箱でどちらを進化させるか選べます。"
            "レベルアップのとき、合成できるアイテムは「か」でつながっています:武器が合成できるのはどれか1つだけです。2つの武器が使いたいアイテムはオレンジのわく(「がったいは ひとつ」)、もう使われたアイテムは灰色(「つかわれた」)になります。武器と、その**究極の合成**のアイテムを持っていると、究極の合成がいつも先です:武器はそのアイテムを待ち、ほかの武器はそれを使いません(「きゅうきょくが さき」)。",
        ],
        drops_h="じめんに おちている もの",
        drops=[
            ("rupee", "**ルピー**(緑・青・赤):経験値と、バンクにためるルピー。"),
            ("heart", "**ハート**:体力を少し回復。"),
            ("fairy", "**妖精**:体力を全回復。"),
            ("magnet", "**むしとりあみ**:おちているルピーをどこにあってもすべて引きよせる。"),
            ("medallion", "**こおりの矢**:すべての敵をこおらせる(ボスは一しゅんだけ)。"),
            ("star", "**スター**:5秒間むてきで移動が25%速くなり、さわった敵に100ダメージ。"),
            ("hammer", "**ハンマー**:画面の敵(ボスはのぞく)のたいりょくを半分にして、しびれさせる。"),
            ("arrows", "**ダブルアロー**:5秒間、たまの数が2倍、速さも2倍。"),
            ("shield", "**たて**:5秒間、ダメージを受けない。"),
            ("mushroom", "**ケムリダケ**:5秒間、ほうしがまわりの敵をおそくして体力をけずり、敵の攻撃の半分がはずれます。"),
            ("bomb", "**ボムへい**(レア):敵をどこにいてもすべてふきとばす(ボスとチャンピオンはのぞく)。"),
        ],
        drops_note="草むら、つぼ、そのほかの飾りはこわれて、ルピー、ハート、妖精、こおりの矢、スターがかくれていることがあります。アイテムはめずらしく、**運**が高いほど多く出ます(+100%で2倍)。",
        shots_h="てきの こうげき",
        shots="弓兵、ライネル、魔法使い、ボスは弾をうちます。弾にははっきりしたふちどりがあり(オプションで3種類)、当たり判定は見た目より少し小さいので、"
              "かすっただけならセーフ。むかしのゲームと同じく、消える直前の弾は点滅します。"
              "矢とパチンコのタネは、ぶつかった敵の弾を消します(山なりに飛ぶ弾とボスの弾は消せません)。",
        encounters_h="であい",
        champion="**さまようチャンピオン**:どこかに強い敵が待っていて、矢印が道を示します。たおすと好きなごほうびを"
                 "選べます:祝福、武器の特別な強化、またはステージをクリアすれば持ち帰れるレリック。",
        thief="**どろぼうテレサ**:1回のプレイで2〜3回、テレサが現れてルピーを少しずつぬすみます(最大30%)。近づくと"
              "にげて、45秒たつと獲物を持って去ります。つかまえてたおせば、**ぬすんだ分を返し**、地面に残ったルピーも"
              "ぜんぶ引きよせます!",
        merchant="**ぶきや**:プレイのはじめに、さいしょの武器をほかの6つの武器の1つと1回だけ交換してくれます(赤ルピーが必要)。すぐにいなくなるので急いで!",
        hyu="**ヒュー**:**8:30**に現れて、**9:00**に帰ります。時間内にたおすと、ラスボスの直前にケムリダケと赤いルピーを落とします。",
        guest=("ミニボス", "どのステージにも1体。**7:00**に専用の曲とともに現れ、体力が半分になると攻撃が変わります。**8:30**までにたおすと、スターと大きなスコアボーナスがもらえ、まじょの薬の代金も戻ってきます。"),
        cave=("マッドバッターの どうくつ", "大妖精の祝福で見つかります。1回のプレイに1度だけ、**3:30**から15秒間ひらきます。中に入ると、9つのおくりもののうち1つが、そのプレイのあいだずっともらえます。ほうっておくと、ワンワンが出てきて... ごきげんななめです! たおせば、同じおくりものがもらえます。"),
        coop_h="いっしょに あそぶ:オンライン きょうりょく",
        coop=[
            "**2〜4人**で、それぞれ自分のコンピューター、スマホ、ブラウザから、同じバージョンのゲームで遊びます。"
            "**オンライン きょうりょく**では、1人がルームを作って**4文字のコード**を伝え、ほかの人はそのコードを入力"
            "して参加します。各自がキャラクター、色、レリックを選び、ホストだけがステージ、むずかしさ、封印を選んで"
            "スタートします。",
            "人数が多いほど、敵の体力と数が増えます。たおれた仲間は**復活**させられます:3秒間そばにいてあげましょう。",
            "だれかがレベルアップや宝箱を開けているあいだも、**ゲームはほかの人には進みつづけます**。選んでいるあいだ、"
            "きみのキャラクターは攻撃しませんが、敵は**10秒間**きみを無視します(画面上にカウントダウン)。そのあとは"
            "急いで選ぼう!",
            "きょうりょくプレイには、どろぼうテレサ、さまようチャンピオン、出会いはありません。ボムへいは出ます。"
            "チームのスコアは、全員がたおした敵を数えます。",
        ],
        ch_gear="5. ぶきと アイテム",
        gear_intro="キャラクターの武器を持ってスタートします。ほかの武器はレベルアップで手に入ります。武器もアイテムも"
                   "最大6つ:ひとつひとつの選択が大切です。",
        weapons_h="ぶき",
        passives_h="アイテム",
        evos_h="しんか",
        evos_intro="**レベル4**の武器と、**最大レベル**のパートナーアイテム:次の宝箱で進化します。レベルアップのカードでは、持っているパートナーのアイコンの横にレベルの点が表示されます。",
        evos_cols=("ぶき", "アイテム", "しんか"),
        ch_chars="6. キャラクター",
        chars_intro="キャラクターには、それぞれの世界にちなんだ最初の武器と能力があり、長所と短所は同じだけです。ほかのキャラクターは遊ぶうちに解放され"
                    "ます。ここでは431人のうち、大きさ、能力、世界がそれぞれちがう20人を紹介します。ほかにも、神々のトライフォース ランダマイザーの"
                    "スプライトから300以上のキャラクターが世界ごとに並んでいます(表の上の世界名で左右)。実績で解放される"
                    "ものもあれば、ショップ(キャラ タブ)で買うものもあります。*Clair Obscur: Expedition 33* の一行も"
                    "そのひとつです。毎日、表の**おたずねもの**ページに、あまり使っていない解放ずみのキャラクター5人が"
                    "のります。その1人でプレイすると、赤ルピーが1.5倍になります。"
                    "そのキャラで勝つと、はりがみに**つかまえた**のはんこが押され、べつのキャラに入れかわります。ステージに勝つたびに、どのキャラでも身につけられる色つきの光**オーラ**ももらえます。**カスタマイズ**では、オーラ、ほかの能力値、ほかの最初の武器をあたえられます。**けんさく**は、名前、ボーナス、最初の武器、お気に入りでキャラをさがし、5つまでおぼえます。",
        unlocked="さいしょから つかえる。",
        ch_stages="7. ステージ",
        dlc=("「DLC」", "じょうだんから生まれた**無料の7ステージ**。『ふしぎのぼうし』の世界を舞台に、モンスター、ボス、音楽、エンディングまでそろっています。**最初の3ステージ**をクリアしたら、「あそぶ」メニューで『ふしぎのぼうし』を選びましょう。ランキングは「ストーリー」のタブにあり、モンスターはゲーム内の図鑑にのります。"),
        master=('Master Quest', '**ガノン**と**グフー**を倒すと開きます。命はひとつ、勇者はひとり。2つのゲームのステージが続き、どんどん手ごわくなります。最初はいつも**デクの樹の中**。出発の前に、デクの樹サマが**レリック**を貸してくれます(選べるのは一度だけ)。6つの封印がすべて働き、強化はすべて付いています。武器とレベルはそのまま次へ。プレイ中に合体はなく、**勝つたびに**デクの樹がひとつ授けてくれます。7:00には**モーシュ**が品物を売りに来ます。6つめのステージからは、かわりにミニボスが現れます。デクの樹のところでは、ポーズからセーブしてやめられます。ステージの途中でゲームを閉じると、一度だけやりなおしになります。ランキングは勝ったステージの数です。'),
        stages_intro="ステージは1つずつ開きます:クリアすると次が開きます。どのステージにも、それぞれの天気、音楽、中ボス、"
                     "ラスボスがあります。赤いカーテンのうしろに、あと2つのステージがかくれています。開け方は、きみがさがしましょう。",
        mid_boss="中ボス",
        final_boss="ラスボス",
        relic="レリック",
        ch_meta="8. プレイの あいだに",
        meta_intro="プレイが終わると、集めた緑のルピーの一部が**赤いルピー**になり、ずっとたまります(クリアすると多め)。"
                   "タイトル画面のショップで使いましょう。",
        shop_h="カカリコの ショップ",
        shop_intro="レベルごとに買う、永続的な強化。買った曲は**おんがく**で、1曲ずつでもシャッフルでも聞けます。",
        fairy_h="だいようせい",
        fairy_intro="一度買えばずっと続く祝福。**おそなえ**で、オンラインランキングの名前が変わります。3つの色のあとに、だんだん高くなる5つの**きんのがくぶち**（最大100億ルピー）。どれも泉の小さな場面でささげます。買ったささげものを決定すると、名前の効果や普通の名前を選べます。",
        relics_h="レリック",
        relics_intro="各ステージの初クリアでそのレリックがもらえます。チャンピオンもほかのレリックをくれます。**じゅんび**画面"
                     "(ステージを選んだすぐあと)で同時に5つまで装備できます(**レジェンドは1つ、レアは2つまで**)。"
                     "ランク順に並びます:レジェンド(金)、レア(紫)、ノーマル(青)。レジェンドはどれも弾が1つふえます。",
        seals_h="チャレンジ:ガノンの ふういん",
        seals_intro="**じゅんび**画面で設定する、自由参加のチャレンジ。封印ごとにプレイはむずかしくなりますが、ルピーと"
                    "ポイントが増えます。となりの**うんだめし**は、長所と短所を1つずつ抽選します。スコアもルピーも変わりません。これで90秒プレイすると、また抽選されます。引いた結果がいやなら、赤ルピーでルーレットをもう1回。そのたびに値段は2倍になります。",
        diff_h="むずかしさ",
        diff_intro="むずかしさは4段階で、じゅんび画面で選びます。むずかしいほど、バンクとスコアが上がります。",
        profile_h="ずかん、じっせき、セーブ",
        profile="ずかんでは、いまのプレイヤーのモンスター、武器、アイテム、合成を見られます。モンスターずかんで、たおした"
                "ことのある敵を決定(またはクリック)すると、そのカードが開きます:実物大で動くスプライトと能力値。左右で"
                "次へ。武器、合成、アイテムにもカードがあります(レベル1と最大レベル、効果、合成)。**ギャラリー**では、"
                "トロフィー、武器、アイテム、フィギュア(赤いルピーで購入)、解放したキャラクターの像のあいだをリンクが"
                "歩きます。台座の前で決定するとカードが開きます(ダッシュで部屋をすばやく移動できます)。奥にいる大妖精が"
                "進み具合を教えてくれます。じっせきには、トロフィー(銅・銀・金:クリア、ボス、コレクションなど)と記録が"
                "まとまっています。**オンラインセーブ**は、プレイと買いもののたびに自動で行われます。妖精がくれる5つの"
                "ことば(**ずっと つかえる コード**)があれば、どのデバイスでもすべての進行状況がもどります。ノートに書いて、"
                "だれにも見せないでください。オプションのセーブ タブで、いつでも見られます。**デバイスをリンク**する6文字の"
                "コードと、テキストでの書き出しもそこにあります。オンラインセーブを切る前に、セーブ タブが何が起きるかを説明します:オンラインのコピーは消え、リンクしたデバイスは同期しなくなり、それぞれの進行状況はそのまま残ります。",
        ch_scores="9. スコアと ランキング",
        score_h="スコア",
        score=[
            "クリアしても負けても、プレイごとにスコアがつきます:",
            "たおした敵1体につき**20点**、生きのびた1秒につき**10点**(勝ったプレイの時間の点は、いつも**10,000点**)。ボスとクリアの点は むずかしさで かわります: やさしいは**2,500点**と**15,000点**、ふつうは**5,000点**と**15,000点**、むずかしいは**10,000点**と**30,000点**、ゆうしゃは**20,000点**と**50,000点**(ガノンの封印 1つごとに ボス**5,000点**、クリア やく**8,000点**ふえる)。すべてに**むずかしさ**と、使っている**ガノンの封印**の倍率がかかります。さいごに、ひろった**ルピー**1つにつき**10点**がふえます。",
            "**コンボ**：敵を続けて倒すとゲージがたまります。半分で1体のスコアが**1.25倍**、満タンで燃えると**1.5倍**。ダメージを受けると空になります。**合体**1回ごとに**緑ルピー500**、**4:30の中ボス**を早く倒してもスコアが増えます。**世界記録**を破ると**赤ルピー5,000,000**（ランキング最初の記録は**1,000,000**）。",
            "**最後のボス**が出たら、たおした敵と時間はもう数えません。ボスを早くたおすと 時間・ボス・クリアの点に**ボーナス**:5秒未満で+100%、5秒ごとに8%ずつ減り、1分をこえるとなし。",
            "**一度もたおれずに勝つ**と、さいごに やさしい **50 000点**、ふつう **100 000点**、むずかしい **150 000点**、ゆうしゃ **250 000点** がくわわります。たおれたのが1回(妖精にたすけられた)なら **20 000**、**40 000**、**60 000**、**100 000点**。封印はこのボーナスをかえません。さいごのまとめと、ランキングの各プレイのウィンドウで点のうちわけが、ランキングでたおれた回数が見られます。",
            "倍率:やさしい x0.5、ふつう x1、むずかしい x2、ゆうしゃ x4。封印1つごとに +25% (ゆうしゃで封印6つすべてなら最大 x10)。ためるルピーも同じ考え方です:やさしいが ふつうより多くもらえることは"
            "なく、封印はどれも多くもらえます。",
            "プレイヤーごとに、各ステージのベスト10プレイが残ります。やめたプレイと30秒未満のプレイは数えません。",
        ],
        boards_h="ランキング がめん",
        boards=[
            ("ui.scores_mine", "選んだステージでの自分のベスト10。プレイを決定すると、そうび・リプレイ・公開のウィンドウが開きます。ステージのあとの「きょうの チャレンジ」には、毎日のベストが日付つきで残ります。「すべて」では、勝ち負けに関係なく、終わったプレイが全部見られます。リプレイでは時間のバーをクリックすると、その場面へ飛びます。"),
            ("ui.score_mode", "ソロ、または2・3・4人のきょうりょく:人数ごとにランキングがあります。"),
            ("ui.scores_story", "まず A Link to the Past か The Minish Cap を選びます。すべての ステージと その 3いまで、じぶんの じゅんいが ひと目で わかります。ステージを決定すると 世界トップ100(ソロときょうりょくプレイ):ひょうしょうだい、そして ほかの みんな。プレイを決定すると、そうびとリプレイが見られます(きょうりょくプレイの リプレイは へやを つくった プレイヤーの してん)。"),
            ("ui.daily", "やみの しんでんを クリアすると あそべます。全員が同じキャラクター、ステージ、封印、レリック、同じ運で、むずかしさは日によって むずかしい か ゆうしゃ。"
                         "カカリコの強化と ようせいの祝福は、買っていなくても全員にすべて付きます。解放する武器はすべて使え、レリックは手に入りません。挑戦は何回でも(3分以上のプレイ)。その日のベストが自動で送られます。"
                         "上位3人に赤ルピー1000000、500000、250000、ほかの参加者全員に100000。毎日新しいチャレンジ。"),
            ("ui.medals", "みっつに わかれています: ひだりは きょうの チャレンジで手に入れた金、銀、銅のメダル、まんなかは **ハイラルのでんせつ**、ソロの ステージ ランキングの1位(金)、2位(銀)、3位(銅)のメダル、みぎは **ハイラルのきしだん**、きょうりょくの おなじ メダル。"),
            ("ui.scores_history", "きょうの チャレンジの タブで: さいごの 7かいぶんの きょうの チャレンジの 1い・2い・3い(その日が おわってから)。プレイを けっていすると そうびと リプレイが みられます。ぜんぶの りれきは ゲームの サイトに あります。"),
        ],
        publish_h="スコアの こうかい",
        publish=[
            "じぶんの きろくで プレイを決定すると、**プロフィールの名前**で世界ランキングに送られます。**しょうりを とうこう**をオンにすると、勝ったプレイは自動で送られます。サーバーはプレイがありえるものかを確認し、リプレイで もういちど プレイします。おなじ スコアに ならなければ けされます。名前がことわられたら、プレイヤー画面でプロフィールの名前を変えてください。",
            "送られるのは名前とプレイの内容だけです(ステージ、バージョン、スコア、タイム、敵の数、レベル、キャラクター、"
            "むずかしさ)。個人情報はたずねません。ランキングに接続するのは、せかいタブや きょうの チャレンジタブを開いた"
            "ときと、プレイを公開したときだけです。",
            "きょうりょくプレイは、チーム全員の名前で公開されます。チームのだれでも1回だけ送れます。",
        ],
        ch_bestiary="10. ハイラル モンスターずかん",
        bestiary_intro="出会うことになるモンスターたち。数字を信じすぎないように:むずかしさと封印で、もっとタフで危険に"
                       "なります。",
        stat_hp="HP",
        stat_dmg="ダメージ",
        stat_speed="スピード",
        boss_tag="ボス",
        ch_tips="11. いきのこる ための ヒント",
        tips=[
            "**ふえ**は最初のプレイから出てきます。とりが てきの列を まるごと なぎはらいます。**コッコ**と合体すると**おおはばたき**になり、3わの とりが とび、けがをしていると ときどき ハート1こぶんの ちいさな ようせいを おとします。",
            "はじめてのプレイ? さいしょのステージでは、新しいプレイヤーは1回のプレイにつき1度だけ妖精が起こしてくれます。大妖精からは、さいしょの買い物に使えるルピーももらえます。",
            "立ち止まらないこと:大群の中を通らず、まわりをぐるりと回ろう。",
            "ダッシュ中は一瞬だけ無敵:囲まれたときのために取っておこう。",
            "ピンクの合成をさがそう:進化した武器はプレイを変える。",
            "エリートは宝箱を落とす:にがさないように。",
            "どろぼうテレサが出たら矢印を追おう:1秒ごとにぬすまれるルピーが増える。",
            "出だしが悪くても大丈夫:ためたルピーはなくならない。プレイのたびに強くなる。",
            "ガノンの封印はスコアを何倍にもする:世界ランキングを上がるならこれ。",
        ],
        back_h="A Survivor to the Past",
        back=[
            "非公式・無料・非営利のファンゲーム。",
            "サイト:{site}",
            "Discord:{discord}",
            "ソースコード:{repo}",
        ],
        back_credits="スプライト・音楽・効果音:*ゼルダの伝説 神々のトライフォース*(任天堂、1991年)。"
                     "スプライトシート:CREDITS.md を参照。エンジンとゲーム:オープンソースの A Survivor to the Past "
                     "プロジェクト。",
        page="ページ",
    ),
}
