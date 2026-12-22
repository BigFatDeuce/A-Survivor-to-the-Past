<p align="center"><img src="media/icon.png" width="128" height="128" alt="A Survivor to the Past"></p>
<h1 align="center">A Survivor to the Past</h1>
<p align="center"><i>A survivors-like in the world of <b>A Link to the Past</b>: hold out against hordes of Hyrule's monsters.</i></p>
<p align="center"><a href="https://discord.gg/dt4aP5VK4D"><img alt="Discord" src="https://img.shields.io/badge/Discord-5865F2?logo=discord&logoColor=white"></a> <img alt="Windows Linux macOS Android Web" src="https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS%20%C2%B7%20Android%20%C2%B7%20Web-e0a030"> <a href="LICENSE"><img alt="GPL-3.0" src="https://img.shields.io/badge/code-GPL--3.0-3a7bd5"></a> <img alt="Rust" src="https://img.shields.io/badge/Rust-wgpu-b7410e?logo=rust&logoColor=white"></p>
<p align="center"><a href="https://github.com/BigFatDeuce/A-Survivor-to-the-Past/releases/latest"><b>⬇ Download</b></a> · <a href="https://a-survivor-to-the-past.holy-c.men/play/"><b>▶ Play in your browser</b></a> · <a href="https://www.youtube.com/watch?v=BZv89aNEAwU"><b>🎬 Trailer</b></a></p>
<p align="center"><b>English</b> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="media/gameplay.gif" alt="" width="100%"></p>

## What is it?

**A Survivor to the Past** is an unofficial fan game made for fun. It mixes the formula of *survivors-like* games (your weapons attack on their own, the waves never stop, every level offers new powers) with the sprites, music and sounds of *The Legend of Zelda: A Link to the Past* (SNES, 1991).

Move Link through ever-growing hordes, pick up rupees to level up, choose one upgrade out of three, open the chests dropped by elites and evolve your weapons into their legendary forms. Each stage lasts about ten minutes: a mid-boss arrives at 4:30, the final boss at 9:30, and beating it opens the way out. Between runs, spend your rupees on permanent upgrades.

## Highlights

- **10 stages** from Hyrule Field to the Pyramid of Power, each with its own weather, music, mid-boss and boss, up to Agahnim and Ganon. And **two hidden ones** behind their curtains
- **384 playable characters** across six universes, unlocked through feats or bought with red rupees
- **19 weapons**, the **Master Sword** and **14 passive items**, with their **fusions**
- **Progression between runs**: Kakariko shop, Great Fairy blessings, relics, colored auras, 4 difficulties and Ganon's seals
- **Online co-op for 2 to 4 players** and a **world leaderboard**, solo and co-op, with the **replay** of every run and **verified** scores
- A **Daily Challenge** on Hard or Hero: the same character, stage, Seals, relics and luck for everyone (no relic to win, every weapon open), with red rupee rewards for the top three
- Collection, Gallery and 62 trophies, 5 local profiles, online saves shared between devices
- Original SNES graphics, music and sounds, retro video filters, 7 languages
- **Windows, Linux, macOS, Android, retro handhelds (PortMaster) and the browser**

## Screenshots

<table>
<tr>
<td width="50%" align="center"><img src="media/horde.png" alt="A horde at 3:00"><br><sub>A horde at 3:00</sub></td>
<td width="50%" align="center"><img src="media/boss.png" alt="Final boss: Ganon"><br><sub>Final boss: Ganon</sub></td>
</tr>
<tr>
<td width="50%" align="center"><img src="media/chars.png" alt="Character select"><br><sub>Character select</sub></td>
<td width="50%" align="center"><img src="media/mountain.png" alt="Death Mountain: the Giant Lynel"><br><sub>Death Mountain: the Giant Lynel</sub></td>
</tr>
<tr>
<td width="50%" align="center"><img src="media/levelup.png" alt="Level up: choose 1 of 3"><br><sub>Level up: choose 1 of 3</sub></td>
<td width="50%" align="center"><img src="media/shop.png" alt="Kakariko shop: permanent upgrades"><br><sub>Kakariko shop: permanent upgrades</sub></td>
</tr>
<tr>
<td width="50%" align="center"><img src="media/replay.png" alt="Watching a replay"><br><sub>Watching a replay</sub></td>
<td width="50%" align="center"><img src="media/evolution.png" alt="Evolution chest"><br><sub>Evolution chest</sub></td>
</tr>
</table>

## Play

**Windows**: download the latest version from the [Releases page](https://github.com/BigFatDeuce/A-Survivor-to-the-Past/releases/latest), extract the whole zip and launch `A Survivor to the Past.exe`. Windows may warn that the game is not signed: click *More info* → *Run anyway*. **Linux, macOS and handhelds** (PortMaster, experimental): same page, take the zip for your system and follow its `README.txt`. **Android** (phones and tablets, touch controls or a controller): same page, download the `.apk` and open it (allow installs from your browser); the game tells you when a new version is out: install the new `.apk` over the old one, your saves are kept. The game then **updates itself**: at launch it checks GitHub for a new version, downloads it in the background and installs it at the next launch (Options → Updates: Automatic / Ask me / Off). Your settings are kept and no personal data is sent: updates only contact GitHub, and the world leaderboard only contacts the game's website when you open it, play the Daily Challenge or publish a run (profile name and score).

**Browser**: [play directly on the website](https://a-survivor-to-the-past.holy-c.men/play/), nothing to install. It works best on a computer, in Chrome, Edge or Firefox, and your progress is saved in the browser. You can also build the game from source with [Rust](https://rustup.rs) (stable):

```sh
git clone https://github.com/BigFatDeuce/A-Survivor-to-the-Past.git
cd A-Survivor-to-the-Past
cargo run --release -p game
```

On Linux, also install the ALSA and udev development packages (`libasound2-dev`, `libudev-dev`).

## Controls

| Action | Keyboard / mouse | Gamepad |
|---|---|---|
| Move | WASD / arrows | Left stick / D-pad |
| Attack (manual mode) | J / left click | X / right trigger |
| Dash | Space / right click | A / left trigger |
| Auto or manual attack | Tab / R | Y |
| Pause | Esc / P | Start |
| Fullscreen · info · screenshot | F11 · F3 · F12 | Select · – · – |

## Community

This is a project made for fun. For other projects, sharing, ideas, suggestions or bug reports, come and talk on **[Discord](https://discord.gg/dt4aP5VK4D)**.

Website: [a-survivor-to-the-past.holy-c.men](https://a-survivor-to-the-past.holy-c.men/)

---

## Legal

**A Survivor to the Past** is an **unofficial, free and non-commercial fan game**, made for fun. **Selling it, or any part of it, is forbidden.**

*The Legend of Zelda*, *A Link to the Past*, *The Minish Cap*, their characters, graphics, music and sound effects are trademarks and copyrighted works of **Nintendo**. All Nintendo assets used here belong to Nintendo. This project is not affiliated with, sponsored or endorsed by Nintendo.

The [GPL-3.0 license](LICENSE) only covers the source code written for this project; it grants no rights over Nintendo's assets. Sprite sheets come from the rips shared by the community of *The Spriters Resource* — thanks to their authors.

The name of every sprite ripper and artist (Barack Obama, Mister Man, Nemau, Aztec Warrior, Deathbringer, Barubary, Vaati, Mister Mike, Ragnarockerbunny and many more) is listed in **[CREDITS.md](CREDITS.md)**. The other characters belong to their owners:

- **Nintendo**: *Super Mario* (Mario, Luigi, Princess Peach, Toad, Toadette, Captain Toadette, Yoshi, Birdo, Wario, Bowser, Bowsette, Roy Koopa, Boo, Cat Boo, Goomba, Lakitu, Bullet Bill, Cheep Cheep, Piranha Plant, Bandit, Shy Guy, Shy Gal, Vivian, Geno, Mario and Cappy, Tanooki Mario, the mushroom), *Metroid* (Samus, Zero Suit Samus, Baby Metroid), *Kirby* (Kirby, Kirby Falcon, Kirby Game & Watch, Gooey, with HAL Laboratory), *F-Zero* (Blue Falcon), *Star Fox* (Arwing), *Game & Watch* (Mr. Game & Watch), *EarthBound* (Ness, Paula), *Animal Crossing* (Beau, Rover), *Splatoon* (Inkling), *StarTropics* (Mike Jones), *Xenoblade Chronicles* (Nia, with Monolith Soft)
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
- Manga and anime, owned by their authors and publishers: *Dragon Ball* (Vegeta, Future Trunks: Bird Studio, Shueisha), *One Piece* (Luffy: Eiichiro Oda, Shueisha), *One-Punch Man* (Saitama: ONE, Shueisha), *Gintama* (Katsura: Hideaki Sorachi, Shueisha), *Naruto* (Naruto, Sasuke, Sakura, Kakashi, Gaara, Rock Lee, Might Guy, Zabuza, Jiraiya, Konohamaru: Masashi Kishimoto, Shueisha), *Sailor Moon* (Naoko Takeuchi, Kodansha)

The other characters of the Randomizer community (streamers' avatars, pets, original creations) belong to their creators, listed in **[CREDITS.md](CREDITS.md)**.

Rights holders: to have content removed, open an issue or contact us on [Discord](https://discord.gg/dt4aP5VK4D).
