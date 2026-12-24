-- 1.5.1 : code permanent d'une sauvegarde en ligne (cinq mots, worker/words.js). Avant le deploiement du worker.
CREATE TABLE IF NOT EXISTS codes (
  words TEXT PRIMARY KEY,
  save TEXT NOT NULL UNIQUE,
  -- cle de la sauvegarde, en clair : le code permanent la rend a un nouvel appareil
  key TEXT NOT NULL,
  -- pseudo du joueur : pour retrouver le code de quelqu'un qui l'a perdu
  name TEXT NOT NULL DEFAULT '',
  created INTEGER NOT NULL
);
