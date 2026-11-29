<p align="center"><img src="media/icon.png" width="128" height="128" alt="A Survivor to the Past"></p>
<h1 align="center">A Survivor to the Past</h1>
<p align="center"><i>Ein Survivors-like in der Welt von <b>A Link to the Past</b>: Halte den Monsterhorden Hyrules stand.</i></p>
<p align="center"><a href="https://discord.gg/N8f62M2eaK"><img alt="Discord" src="https://img.shields.io/badge/Discord-5865F2?logo=discord&logoColor=white"></a> <img alt="Windows Linux macOS Android Web" src="https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS%20%C2%B7%20Android%20%C2%B7%20Web-e0a030"> <a href="LICENSE"><img alt="GPL-3.0" src="https://img.shields.io/badge/code-GPL--3.0-3a7bd5"></a> <img alt="Rust" src="https://img.shields.io/badge/Rust-wgpu-b7410e?logo=rust&logoColor=white"></p>
<p align="center"><a href="https://github.com/BigFatDeuce/A-Survivor-to-the-Past/releases/latest"><b>⬇ Herunterladen</b></a> · <a href="https://a-survivor-to-the-past.holy-c.men/play/"><b>▶ Im Browser spielen</b></a> · <a href="https://www.youtube.com/watch?v=BZv89aNEAwU"><b>🎬 Trailer</b></a></p>
<p align="center"><a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="media/gameplay.gif" alt="" width="100%"></p>

## Worum geht es?

**A Survivor to the Past** ist ein inoffizielles Fan-Spiel, aus Spaß gemacht. Es verbindet das Prinzip der *Survivors-likes* (deine Waffen greifen von selbst an, die Wellen hören nie auf, jede Stufe bringt neue Kräfte) mit den Sprites, der Musik und den Klängen von *The Legend of Zelda: A Link to the Past* (SNES, 1991).

Steuere Link durch immer größere Horden, sammle Rubine, um aufzusteigen, wähle eine von drei Verbesserungen, öffne die Truhen der Elite-Gegner und entwickle deine Waffen zu ihren legendären Formen. Jede Stage dauert etwa zehn Minuten: Bei 4:30 kommt ein Zwischenboss, bei 9:00 der Endboss, und sein Sieg öffnet den Ausgang. Zwischen den Runden gibst du deine Rubine für dauerhafte Verbesserungen aus.

## Highlights

- **10 Stages** von der Hyrule-Ebene bis zur Pyramide der Macht, jede mit eigenem Wetter, eigener Musik, Zwischenboss und Boss — bis zu Agahnim und Ganon
- **357 spielbare Figuren** aus sechs Universen, freigeschaltet durch Erfolge oder mit roten Rubinen gekauft
- **18 Waffen**, das **Master-Schwert** und **12 passive Gegenstände**, mit ihren **Fusionen**
- **Fortschritt zwischen den Läufen**: Laden in Kakariko, Segen der Großen Fee, Relikte, 4 Schwierigkeitsgrade und Ganons Siegel
- **Online-Koop für 2 bis 4 Spieler** und eine **Weltrangliste**, solo und im Koop
- Sammlung, Galerie und 59 Trophäen, 5 lokale Profile, Online-Spielstand für mehrere Geräte
- Originale SNES-Grafik, -Musik und -Sounds, Retro-Videofilter, 7 Sprachen
- **Windows, Linux, macOS, Android, Retro-Handhelds (PortMaster) und Browser**

## Bilder

<table>
<tr>
<td width="50%" align="center"><img src="media/horde.png" alt="Eine Horde bei 3:00"><br><sub>Eine Horde bei 3:00</sub></td>
<td width="50%" align="center"><img src="media/boss.png" alt="Endboss: Ganon"><br><sub>Endboss: Ganon</sub></td>
</tr>
<tr>
<td width="50%" align="center"><img src="media/chars.png" alt="Figurenauswahl"><br><sub>Figurenauswahl</sub></td>
<td width="50%" align="center"><img src="media/mountain.png" alt="Todesberg: der Riesen-Lynel"><br><sub>Todesberg: der Riesen-Lynel</sub></td>
</tr>
<tr>
<td width="50%" align="center"><img src="media/levelup.png" alt="Stufenaufstieg: 1 aus 3 wählen"><br><sub>Stufenaufstieg: 1 aus 3 wählen</sub></td>
<td width="50%" align="center"><img src="media/shop.png" alt="Laden von Kakariko: dauerhafte Verbesserungen"><br><sub>Laden von Kakariko: dauerhafte Verbesserungen</sub></td>
</tr>
</table>

## Spielen

**Windows**: Lade die neueste Version von der [Release-Seite](https://github.com/BigFatDeuce/A-Survivor-to-the-Past/releases/latest) herunter, entpacke das ganze Zip und starte `A Survivor to the Past.exe`. Windows warnt eventuell, dass das Spiel nicht signiert ist: Klicke auf *Weitere Informationen* → *Trotzdem ausführen*. **Linux, macOS und Handhelds** (PortMaster, experimentell): gleiche Seite, nimm das Zip für dein System und folge seiner `README.txt`. **Android** (Smartphones und Tablets, Touch-Steuerung): gleiche Seite, lade die `.apk` herunter und öffne sie (erlaube Installationen aus deinem Browser); sie aktualisiert sich nicht selbst. Danach **aktualisiert sich das Spiel selbst**: Beim Start prüft es auf GitHub, ob es eine neue Version gibt, lädt sie im Hintergrund herunter und installiert sie beim nächsten Start (Optionen → Updates: Automatisch / Nachfragen / Aus). Deine Einstellungen bleiben erhalten und es werden keine persönlichen Daten gesendet: Updates kontaktieren nur GitHub, und die Weltrangliste kontaktiert die Website des Spiels nur, wenn du sie öffnest oder eine Punktzahl veröffentlichst (Spitzname und Punktzahl).

**Browser**: [direkt auf der Website spielen](https://a-survivor-to-the-past.holy-c.men/play/), ohne Installation. Am besten am Computer, in Chrome, Edge oder Firefox; dein Fortschritt wird im Browser gespeichert. Du kannst das Spiel auch mit [Rust](https://rustup.rs) (stable) aus dem Quellcode bauen:

```sh
git clone https://github.com/BigFatDeuce/A-Survivor-to-the-Past.git
cd A-Survivor-to-the-Past
cargo run --release -p game
```

Unter Linux werden außerdem die Entwicklungspakete für ALSA und udev benötigt (`libasound2-dev`, `libudev-dev`).

## Steuerung

| Aktion | Tastatur / Maus | Controller |
|---|---|---|
| Bewegen | WASD / Pfeiltasten | Linker Stick / Steuerkreuz |
| Angreifen (manuell) | J / Linksklick | X / rechter Trigger |
| Sprint | Leertaste / Rechtsklick | A / linker Trigger |
| Auto- oder manueller Angriff | Tab / R | Y |
| Pause | Esc / P | Start |
| Vollbild · Info · Bildschirmfoto | F11 · F3 · F12 | Select · – · – |

## Community

Dies ist ein Projekt aus Spaß. Für andere Projekte, Austausch, Ideen, Vorschläge oder Fehlerberichte: komm auf den **[Discord](https://discord.gg/N8f62M2eaK)**.

Webseite: [a-survivor-to-the-past.holy-c.men](https://a-survivor-to-the-past.holy-c.men/)

---

## Rechtliches

**A Survivor to the Past** ist ein **inoffizielles, kostenloses und nicht kommerzielles Fan-Spiel**, aus Spaß gemacht. **Der Verkauf des Spiels oder von Teilen davon ist verboten.**

*The Legend of Zelda*, *A Link to the Past*, *The Minish Cap*, ihre Figuren, Grafiken, Musik und Soundeffekte sind Marken und urheberrechtlich geschützte Werke von **Nintendo**. Alle hier verwendeten Nintendo-Assets gehören Nintendo. Dieses Projekt steht in keiner Verbindung zu Nintendo und wird von Nintendo weder gesponsert noch unterstützt.

Die [GPL-3.0-Lizenz](LICENSE) gilt nur für den für dieses Projekt geschriebenen Quellcode; sie gewährt keinerlei Rechte an Nintendos Assets. Die Sprite-Sheets stammen aus den Rips der Community von *The Spriters Resource* — danke an ihre Autoren.

Die Namen aller Sprite-Ripper und Künstler (Barack Obama, Mister Man, Nemau, Aztec Warrior, Deathbringer, Barubary, Vaati, Mister Mike, Ragnarockerbunny und viele mehr) stehen in **[CREDITS.md](CREDITS.md)**. Mario und Shy Guy gehören ebenfalls Nintendo; *Sonic the Hedgehog* ist eine Marke von **SEGA**, *Among Us* von **Innersloth**, Simon Belmont (*Castlevania*) von **Konami**, Vivi (*Final Fantasy IX*) von **Square Enix** und die Figuren aus *Clair Obscur: Expedition 33* von **Sandfall Interactive**.

Rechteinhaber: Um Inhalte entfernen zu lassen, eröffne ein Issue oder kontaktiere uns auf [Discord](https://discord.gg/N8f62M2eaK).
