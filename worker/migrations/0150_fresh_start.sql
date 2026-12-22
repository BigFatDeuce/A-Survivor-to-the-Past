-- 1.5.0 : nouvel equilibrage, classements remis a zero. Les parties d'avant sortent des classements mais restent dans
-- `scores_before_150` (lue par personne : la page d'archives du site est un fichier, research/tools/make_archive.py).
-- Leurs replays, illisibles en 1.5.0, partent au menage quotidien (`dropReplays`). Le defi du jour, ses medailles, les
-- pseudos, les offrandes et les sauvegardes ne changent pas.
-- Apres 0145_pending.sql et une copie complete de la base ; juste avant `wrangler deploy`.
DROP INDEX IF EXISTS scores_board;
DROP INDEX IF EXISTS scores_players;
DROP INDEX IF EXISTS scores_map_players;
DROP INDEX IF EXISTS scores_name;
DROP INDEX IF EXISTS scores_ip;
DROP INDEX IF EXISTS scores_key;
DROP INDEX IF EXISTS scores_record;
DROP INDEX IF EXISTS scores_lname;
DROP INDEX IF EXISTS scores_pending;
ALTER TABLE scores RENAME TO scores_before_150;
-- empreintes d'adresse : effacees tout de suite (le menage des 30 jours ne lit que `scores`)
UPDATE scores_before_150 SET ip = '' WHERE ip != '';
CREATE TABLE scores (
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
  ip TEXT NOT NULL,
  created INTEGER NOT NULL,
  title INTEGER NOT NULL DEFAULT 0,
  players INTEGER NOT NULL DEFAULT 1,
  key_hash TEXT NOT NULL DEFAULT '',
  seals TEXT,
  build TEXT,
  replay TEXT,
  falls INTEGER,
  parts TEXT,
  record INTEGER NOT NULL DEFAULT 0,
  verified INTEGER
);
CREATE INDEX scores_board ON scores (map, version, score DESC);
CREATE INDEX scores_players ON scores (map, version, players, score DESC);
CREATE INDEX scores_map_players ON scores (map, players, score DESC);
CREATE INDEX scores_name ON scores (map, version, name);
CREATE INDEX scores_ip ON scores (ip, created);
CREATE INDEX scores_key ON scores (key_hash);
CREATE INDEX scores_record ON scores (record, created DESC, id DESC);
CREATE INDEX scores_lname ON scores (map, players, lower(name), score DESC, created);
CREATE INDEX scores_pending ON scores (version) WHERE verified = 0;
