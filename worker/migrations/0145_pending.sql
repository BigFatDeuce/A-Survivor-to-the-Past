-- 1.4.5 : parties en attente de verification, cherchees toutes les 15 min par le cron (worker/verify.js)
CREATE INDEX IF NOT EXISTS scores_pending ON scores (version) WHERE verified = 0;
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
