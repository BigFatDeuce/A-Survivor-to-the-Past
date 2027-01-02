-- Base du classement en ligne (Cloudflare D1).
-- Creation : npx wrangler d1 execute astp-scores --remote --file worker/schema.sql
CREATE TABLE IF NOT EXISTS scores (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  map TEXT NOT NULL,
  version TEXT NOT NULL,
  name TEXT NOT NULL,
  score INTEGER NOT NULL,
  time REAL NOT NULL,
  kills INTEGER NOT NULL,
  level INTEGER NOT NULL,
  bosses INTEGER NOT NULL,
  won INTEGER NOT NULL,
  character TEXT NOT NULL,
  difficulty INTEGER NOT NULL,
  mult REAL NOT NULL,
  -- empreinte salee de l'adresse IP (limite d'envois), videe au bout de 30 jours
  ip TEXT NOT NULL,
  created INTEGER NOT NULL,
  -- 0.6.3 : titre offert a la Grande Fee (0 : aucun) ; base existante : worker/migrations/0063_title.sql
  title INTEGER NOT NULL DEFAULT 0,
  -- 0.9 : joueurs de la partie (1 : solo, 2 a 4 : coop) ; base existante : worker/migrations/0090_coop.sql
  players INTEGER NOT NULL DEFAULT 1,
  -- 1.1.1 : empreinte de la cle du joueur (solo ; vide avant) ; base existante : worker/migrations/0111_daily.sql
  key_hash TEXT NOT NULL DEFAULT '',
  -- 1.2.1 : Sceaux (NULL : inconnus ; vide : aucun) et equipement (JSON) ; base existante : worker/migrations/0121_build.sql
  seals TEXT,
  build TEXT,
  -- 1.2.1 : id du replay (table replays)
  replay TEXT,
  -- 1.2.3 : chutes de la partie (NULL : avant) ; base existante : worker/migrations/0123_falls.sql
  falls INTEGER,
  -- 1.2.3 : detail du score (JSON, comme profile::ScoreParts) ; NULL : avant
  parts TEXT,
  -- 1.3.2 : 1 si la partie battait, a son envoi, toutes celles du meme stage et nombre de joueurs (records du
  -- monde de l'ecran titre) ; base existante : worker/migrations/0132_records.sql
  record INTEGER NOT NULL DEFAULT 0,
  -- 1.4.1 : 1 quand le replay redonne le score, 0 en attente (cachee des classements), NULL : partie d'avant (montree) ;
  -- migrations/0141_verify.sql
  verified INTEGER
);
CREATE INDEX IF NOT EXISTS scores_board ON scores (map, version, score DESC);
CREATE INDEX IF NOT EXISTS scores_players ON scores (map, version, players, score DESC);
CREATE INDEX IF NOT EXISTS scores_map_players ON scores (map, players, score DESC);
CREATE INDEX IF NOT EXISTS scores_name ON scores (map, version, name);
CREATE INDEX IF NOT EXISTS scores_ip ON scores (ip, created);
CREATE INDEX IF NOT EXISTS scores_key ON scores (key_hash);
CREATE INDEX IF NOT EXISTS scores_record ON scores (record, created DESC, id DESC);
-- 1.3.2 : parties d'un pseudo (place, doublons, parties gardees) ; base existante : worker/migrations/0133_name_index.sql
CREATE INDEX IF NOT EXISTS scores_lname ON scores (map, players, lower(name), score DESC, created);
-- 1.4.5 : parties en attente (relues toutes les 15 min) ; base existante : worker/migrations/0145_pending.sql
CREATE INDEX IF NOT EXISTS scores_pending ON scores (version) WHERE verified = 0;
-- 0.8.1 : journal des envois (limite par heure et par jour), purge au bout d'un jour ;
-- base existante : worker/migrations/0081_submits.sql
CREATE TABLE IF NOT EXISTS submits (
  ip TEXT NOT NULL,
  created INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS submits_ip ON submits (ip, created);
-- 1.0 : sauvegarde en ligne (worker/save.js) ; base existante : worker/migrations/0100_saves.sql
CREATE TABLE IF NOT EXISTS saves (
  id TEXT PRIMARY KEY,
  key_hash TEXT NOT NULL,
  data TEXT NOT NULL,
  rev INTEGER NOT NULL,
  -- empreinte salee de l'adresse IP de creation (limite de creations), videe au bout de 30 jours
  ip TEXT NOT NULL,
  created INTEGER NOT NULL,
  updated INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS saves_ip ON saves (ip, created);
-- codes de liaison a usage unique (10 minutes)
CREATE TABLE IF NOT EXISTS links (
  code TEXT PRIMARY KEY,
  id TEXT NOT NULL,
  key TEXT NOT NULL,
  expires INTEGER NOT NULL
);
-- 1.5.1 : code permanent d'une sauvegarde en ligne (cinq mots, worker/words.js) ; base existante :
-- worker/migrations/0151_codes.sql
CREATE TABLE IF NOT EXISTS codes (
  words TEXT PRIMARY KEY,
  save TEXT NOT NULL UNIQUE,
  -- cle de la sauvegarde, en clair : le code permanent la rend a un nouvel appareil
  key TEXT NOT NULL,
  -- pseudo du joueur : pour retrouver le code de quelqu'un qui l'a perdu
  name TEXT NOT NULL DEFAULT '',
  created INTEGER NOT NULL
);
-- 1.1.1 : defi du jour (worker/daily.js) ; base existante : worker/migrations/0111_daily.sql
CREATE TABLE IF NOT EXISTS daily_days (
  day INTEGER PRIMARY KEY,
  map TEXT NOT NULL,
  character TEXT NOT NULL,
  -- Sceaux du jour, separes par des virgules
  seals TEXT NOT NULL DEFAULT '',
  seed INTEGER NOT NULL,
  -- 1.4.2 : difficulte du jour (2 Difficile, 3 Heros ; NULL : jour d'avant, Heros) ; base existante : migrations/0142_daily_difficulty.sql
  difficulty INTEGER
);
-- meilleure partie du jour par joueur (empreinte SHA-256 de sa cle) ; claimed : recompense versee
CREATE TABLE IF NOT EXISTS daily (
  day INTEGER NOT NULL,
  key_hash TEXT NOT NULL,
  name TEXT NOT NULL,
  score INTEGER NOT NULL,
  time REAL NOT NULL,
  kills INTEGER NOT NULL,
  won INTEGER NOT NULL,
  created INTEGER NOT NULL,
  claimed INTEGER NOT NULL DEFAULT 0,
  -- 1.2.1 : equipement de fin de partie (JSON) et id du replay (table replays)
  build TEXT,
  replay TEXT,
  -- 1.2.3 : chutes de la partie ; base existante : migrations/0123_falls.sql
  falls INTEGER,
  parts TEXT,
  -- 1.4.1 : comme scores.verified (0 : en attente, cachee)
  verified INTEGER,
  -- 1.4.1 : version du jeu de la partie (verification par replay)
  version TEXT,
  PRIMARY KEY (day, key_hash)
);
-- 1.4.1 : parties dont le replay ne redonne pas le score, sorties de leur classement (worker/verify.js)
CREATE TABLE IF NOT EXISTS rejected (id INTEGER PRIMARY KEY AUTOINCREMENT, tbl TEXT NOT NULL, row TEXT NOT NULL, got INTEGER, created INTEGER NOT NULL);
-- 1.2.1 : replays des parties classees (texte du jeu, 400 Ko au plus) ; base existante : migrations/0121_build.sql
-- 1.4.1 : data en BLOB gzip (worker/replays.js) ; texte pour les plus anciens
CREATE TABLE IF NOT EXISTS replays (id TEXT PRIMARY KEY, data TEXT NOT NULL, created INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS daily_rank ON daily (day, score DESC, created ASC);
CREATE INDEX IF NOT EXISTS daily_key ON daily (key_hash, claimed);
CREATE INDEX IF NOT EXISTS daily_pending ON daily (version) WHERE verified = 0;
-- 1.4.5 : defi du jour : parties en attente de verification, a part ; la meilleure partie verifiee du joueur
-- (daily) reste montree tant que la nouvelle n'est pas confirmee. Une ligne par partie envoyee.
CREATE TABLE IF NOT EXISTS daily_wait (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  day INTEGER NOT NULL,
  key_hash TEXT NOT NULL,
  name TEXT NOT NULL,
  score INTEGER NOT NULL,
  time REAL NOT NULL,
  kills INTEGER NOT NULL,
  won INTEGER NOT NULL,
  created INTEGER NOT NULL,
  build TEXT,
  replay TEXT,
  falls INTEGER,
  parts TEXT,
  version TEXT,
  verified INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS daily_wait_key ON daily_wait (key_hash, day);
-- 1.1.3 : offrande (titre) de chaque pseudo, gardee pour tous ses scores (migrations/0113_titles.sql)
CREATE TABLE IF NOT EXISTS titles (name TEXT PRIMARY KEY, title INTEGER NOT NULL);
-- 1.1.4 : proprietaires des pseudos (migrations/0114_names.sql)
CREATE TABLE IF NOT EXISTS names (name TEXT NOT NULL, key_hash TEXT NOT NULL, PRIMARY KEY (name, key_hash));
-- 1.6.1 : records du monde tenus a la sortie de la 1.6.1, payes une fois ; base existante : worker/migrations/0161_champions.sql
CREATE TABLE IF NOT EXISTS champions (
  map TEXT NOT NULL,
  players INTEGER NOT NULL,
  key_hash TEXT NOT NULL,
  -- rubis rouges : 5 000 000, ou 1 000 000 si personne d'autre n'est classe
  amount INTEGER NOT NULL,
  claimed INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (map, players, key_hash)
);
-- 1.7.0 : Master Quest (worker/quest.js) ; base existante : worker/migrations/0170_quests.sql
CREATE TABLE IF NOT EXISTS quests (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  -- deux lignes par joueur au plus : sa meilleure quete verifiee, et celle qui attend de l'etre
  key_hash TEXT NOT NULL,
  -- graine de la quete : la meme quete renvoyee est reconnue
  seed TEXT NOT NULL,
  name TEXT NOT NULL,
  character TEXT NOT NULL,
  wins INTEGER NOT NULL,
  time REAL NOT NULL,
  kills INTEGER NOT NULL,
  level INTEGER NOT NULL,
  -- stages gagnes dans l'ordre (separes par des virgules), et celui de la mort
  stages TEXT NOT NULL,
  fell TEXT,
  build TEXT,
  version TEXT NOT NULL,
  created INTEGER NOT NULL,
  record INTEGER NOT NULL DEFAULT 0,
  prize INTEGER NOT NULL DEFAULT 0,
  -- derniere partie de la quete (table replays) ; 0 : pas encore rejouee par le verificateur, cachee du classement
  replay TEXT,
  verified INTEGER NOT NULL DEFAULT 0,
  UNIQUE (key_hash, verified)
);
CREATE INDEX IF NOT EXISTS quests_rank ON quests (wins DESC, time DESC, created ASC);
