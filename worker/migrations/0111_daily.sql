-- 1.1.1 : defi du jour (worker/daily.js)
-- npx wrangler d1 execute astp-scores --remote --file worker/migrations/0111_daily.sql
CREATE TABLE IF NOT EXISTS daily_days (
  day INTEGER PRIMARY KEY,
  map TEXT NOT NULL,
  character TEXT NOT NULL,
  -- Sceaux du jour, separes par des virgules
  seals TEXT NOT NULL DEFAULT '',
  seed INTEGER NOT NULL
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
  PRIMARY KEY (day, key_hash)
);
CREATE INDEX IF NOT EXISTS daily_rank ON daily (day, score DESC, created ASC);
CREATE INDEX IF NOT EXISTS daily_key ON daily (key_hash, claimed);
-- cle du joueur sur ses parties solo (nom du profil, renommage : POST /api/name)
ALTER TABLE scores ADD COLUMN key_hash TEXT NOT NULL DEFAULT '';
CREATE INDEX IF NOT EXISTS scores_key ON scores (key_hash);
