# Le labo

Le vrai jeu, ouvert pour qu'on voie dedans : ce que chaque arme touche, combien elle fait, ce que chaque bonus y change.
Tout tourne sans profil et sans serveur de jeu, et rien ne modifie le jeu.

```
python research/tools/lab.py page             la page : tout se fait d'ici
python research/tools/lab.py                  tout mesurer (une demi-heure environ)
python research/tools/lab.py avant            garde la version du jeu du moment, pour la comparer après un changement
python research/tools/lab.py rapide           la même chose, moins précise
python research/tools/lab.py armes --seul bow,silver_bow
python research/tools/lab.py comparer HEAD~3 armes butin      les données d'un commit contre celles du dossier
python research/tools/lab.py comparer avant.json apres.json   deux résultats déjà rangés
python research/tools/lab.py essayer essai.json               des réglages sur une copie des données, avant / après
python research/tools/lab.py export                           la page et ses résultats dans un seul fichier, à envoyer
python research/tools/lab.py intensif         en plus : les tests d'abus et les parties au hasard (avant une version)
```

La page s'ouvre depuis n'importe quel appareil du réseau local, à l'adresse affichée au lancement. Elle refuse toute adresse
hors du réseau local et ne lance que les mesures du labo, une à la fois. Quand le jeu ou ses données ont changé, elle
recompile d'elle-même son banc d'essai (quelques minutes) ; en attendant, l'ancien reste servi.

## Une seule mesure partout

`crates/game/src/lab/bench.rs` met un héros équipé dans une situation et compte ses dégâts. Ce même code tourne :

- **à l'écran**, dans la page (`live.rs`, `game/bench_view.rs`) : ce sont les images et les règles du jeu, compilées pour le
  navigateur avec l'option `banc` ; les zones dessinées sont les formes que la simulation vient de comparer aux ennemis
  (`crates/sim/src/probe.rs`), pas une copie ;
- **sans image**, dans des fils du navigateur : une minute de jeu en une fraction de seconde, pour n'importe quelle panoplie ;
- **sur tous les cœurs du PC**, pour les grands tableaux.

La simulation étant la même au bit près partout, les chiffres le sont aussi.

| Situation | Ce qui s'y passe |
|---|---|
| Ennemis autour | des ennemis immobiles tous les 24 px : la zone se lit d'un coup d'œil |
| Une cible | un ennemi (ou un boss) immobile, à la distance et du côté choisis |
| Foule | 120 ennemis d'un stage, qui poursuivent le héros et ne meurent jamais |
| Boss | le boss (ou un des cinq mini-boss) se bat pour de vrai, avec une vie sans fin ; le DPS « 1 contre 1 » est la moyenne des dix boss de fin |
| Boss et foule | les deux à la fois ; compte les dégâts au boss |
| Vraie vague | la horde d'un stage à un instant donné : elle arrive, meurt et revient |

Hors des cibles immobiles, un joueur simulé dirige le héros. Avec un boss, il se tient à la distance où l'arme est à l'aise.

« Comparer toutes les armes avec ces réglages », sous le jeu, donne le DPS des 40 armes et fusions dans la situation à l'écran
(moyenne de trois parties d'une minute) ; un clic sur une case met cette arme à l'écran, rien d'autre ne change. Un essai
d'équilibrage reste à l'arme pour laquelle il a été fait : on en règle plusieurs, la grille suit. Dans une vraie vague, un coup
compte en entier même si l'ennemi avait moins de vie.

« Avant » compare au même réglage dans une version gardée du jeu : `python research/tools/lab.py avant` garde celle du moment
(dans `dist/web-lab-avant`), à lancer avant de changer l'équilibrage. La grille donne alors l'écart de chaque arme avec elle-même,
et « Côte à côte » montre les deux versions en direct.

## Les mesures rangées

| Partie | Ce qu'elle mesure |
|---|---|
| `armes` | DPS sur 1 minute de chaque arme : à chaque niveau, puis tous les bonus au cap, puis tout ce que le jeu peut donner sans cap ; dans la foule, contre chacun des dix boss, contre un boss dans la foule, sur une cible ; zone et portée |
| `bonus` | ce que chaque bonus à son cap et chaque objet au dernier niveau changent à chaque arme |
| `duos` | toutes les paires d'armes : dégâts ensemble, comparés à la somme de chacune seule |
| `objets` | l'apport de chaque objet à quatre armes, dans de vraies hordes |
| `stages` | parties entières par stage et par joueur : chutes, niveaux, durée des boss |
| `butin` | le même joueur sur chaque stage, sans Chance et à +100 % : décor cassé, objets spéciaux, rubis |
| `anomalies` | parties absurdes ou au hasard surveillées, plantages, parties rejouées à l'identique, relecture des données |
| `personnages` | chaque personnage avec son arme de départ et chaque lot de statistiques avec toutes les armes de départ : DPS à côté de la même arme sans bonus, cœurs armure comprise |
| `habitudes` | les joueurs simulés contre de vraies parties du classement (à relancer si on touche aux joueurs simulés) |

Résultats : `notes/lab/*.json`. Un essai est une liste de réglages : `section`, `fichier`, `dans` (texte après lequel
chercher), `avant`, `apres`.

## Lire les chiffres

- **DPS** : dégâts par seconde sur 60 secondes, coups critiques et temps perdu compris. **±** : l'incertitude ; un écart plus
  petit ne veut rien dire.
- **Le banc dit-il vrai ?** (onglet Tests) : le classement des armes sur le banc contre leur force dans de vraies parties, une
  fois corrigée du joueur, du stage et des objets.
- Une mesure trop incertaine reçoit d'elle-même des parties en plus (`--graines 3,8` : trois au moins, huit au plus).
- *à corriger* : un vrai bug. *à vérifier* : une situation anormale. *trop fort*, *trop faible* : comparé à l'arme médiane.
- Les armes sont jugées seules : une arme de soutien (qui fige ou repousse) vaut plus dans une vraie panoplie. Voir les duos.

## Les joueurs simulés

`expert`, `moyen` et `débutant` ne voient que l'écran, décident plusieurs fois par seconde, ratent une partie des dangers,
gardent leur élan, ramassent, chassent, cassent des buissons et esquivent. Leurs réglages viennent d'un tiers des vraies
parties ; les autres ont servi à vérifier. Les autres joueurs ne servent qu'à débusquer des anomalies : immobile, tout
droit, en rond, tremblant, collé aux ennemis, casseur, dash sans arrêt, ascète (ne ramasse rien), touches au hasard.

## Modifier

- Mesures : `crates/game/src/lab/` (Rust). Calculs et seuils : `analyse.py`. Ce que la page reçoit : `results.py`, `game.py`.
- Page : `page.html`, `page.css`, `page.js` (résultats, tests), `bench.js` (banc d'essai), `live.html` (le jeu), `measure.js`
  (mesures sans image). Serveur : `serve.py`.
