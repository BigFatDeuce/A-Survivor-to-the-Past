-- 1.7.0 : classement de la Master Quest (worker/quest.js). Avant le deploiement du worker.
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
