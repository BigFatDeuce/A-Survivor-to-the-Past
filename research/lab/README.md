# Le labo

Banc d'essai du jeu, sans fenêtre, sans profil et sans serveur : il joue des centaines de parties et de mesures en
parallèle, puis écrit un rapport avec des verdicts.

```
python research/tools/lab.py                  tout (environ dix minutes)
python research/tools/lab.py page             la page interactive : lancer, suivre, explorer, essayer un réglage
python research/tools/lab.py rapide           la même chose, moins précise (environ cinq minutes)
python research/tools/lab.py armes --seul bow,silver_bow
python research/tools/lab.py butin stages     seulement ces parties
python research/tools/lab.py comparer HEAD~3 armes butin      les données d'un commit contre celles du dossier
python research/tools/lab.py comparer avant.json apres.json   deux résultats déjà rangés
python research/tools/lab.py essayer essai.json               des réglages sur une copie des données, avant / après
python research/tools/lab.py film                            filme les trois sortes de tests (une fois suffit)
python research/tools/lab.py zones                           la zone touchée par chaque arme : niveau 1, max, avec bonus de zone
python research/tools/lab.py intensif         en plus : les tests d'abus et les parties au hasard (avant une version)
```

La page interactive s'ouvre depuis n'importe quel appareil du réseau local, avec le lien affiché au lancement (il contient
une clé, rangée dans `notes/lab/.cle`). Elle refuse toute adresse hors du réseau local, ne lance que les bancs du labo, un
seul à la fois, et ne change jamais les données du jeu : un réglage s'essaie sur une copie.

Les résultats (`.json`) et les rapports (`.html`, à ouvrir dans un navigateur) vont dans `notes/lab/`. Commencer par
`…_resume.html` : l'essentiel en une minute, une fiche par problème. Le rapport complet donne tous les chiffres.

Un essai est une liste de réglages : `quoi` (l'arme ou le stage de la fiche), `section`, `fichier`, `dans` (texte après
lequel chercher), `avant`, `apres`, et si on veut `reglage` et `avis`, repris dans la fiche. Le jeu lui-même ne change pas.

Les clips de la page courte montrent les vrais bancs, joués par le vrai jeu (option de compilation `film`, jamais publiée).
Ils servent à voir les conditions des tests : pas besoin de les refaire à chaque mesure.

| Partie | Ce qu'elle mesure |
|---|---|
| `armes` | chaque arme seule, au maximum : cible à 30, 90 et 160 px, 400 ennemis immobiles, début, horde du milieu et de la fin, boss du milieu et de la fin ; dégâts, ennemis vaincus, dégâts subis, portée, gaspillage, temps figés |
| `niveaux` | ce que gagne chaque niveau d'arme, dans la foule et sur une cible |
| `objets` | l'apport de chaque objet passif et de chaque caractéristique, avec et sans, sur les mêmes parties |
| `stages` | parties entières par stage et par joueur : chutes, niveaux, durée des boss |
| `butin` | le même joueur sur chaque stage, sans Chance et à +100 % : décor cassé, objets spéciaux, rubis |
| `anomalies` | parties absurdes ou au hasard surveillées, plantages, parties rejouées à l'identique, joueurs qui ne font qu'une chose, relecture des données |
| `personnages` | les 368 personnages, quatre premières minutes (long, à demander) |
| `habitudes` | les joueurs simulés contre de vraies parties du classement (à relancer si on touche aux joueurs simulés) |

## Les joueurs simulés

`expert`, `moyen` et `débutant` ne voient que l'écran, décident plusieurs fois par seconde, ratent une partie des dangers,
gardent leur élan, ramassent, chassent, cassent des buissons et esquivent. Leurs réglages viennent d'un tiers des vraies
parties ; les autres ont servi à vérifier. Les autres joueurs ne servent qu'à débusquer des anomalies : immobile, tout
droit, en rond, tremblant, collé aux ennemis, casseur, dash sans arrêt, ascète (ne ramasse rien), touches au hasard.

## Lire les chiffres

- **100 %** : la médiane des armes de base. **±** : l'incertitude ; un écart plus petit ne veut rien dire.
- Une mesure trop incertaine reçoit d'elle-même des parties en plus (`--graines 3,8` : trois au moins, huit au plus).
- *à corriger* : un vrai bug. *à vérifier* : une situation anormale à regarder. *trop fort*, *trop faible* : équilibrage.
  *à savoir* : une information, pas un problème.
- Les armes sont jugées seules : une arme de soutien (qui fige ou repousse) vaut plus dans une vraie panoplie.

## Modifier

Mesures : `crates/game/src/lab/` (Rust). Calculs et seuils : `analyse.py`. Pages : `resume.py` (court), `report.py` (complet).
