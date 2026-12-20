-- 1.4.1 : verification des scores par leur replay (worker/verify.js)
-- npx wrangler d1 execute astp-scores --remote --file worker/migrations/0141_verify.sql
ALTER TABLE scores ADD COLUMN verified INTEGER;
ALTER TABLE daily ADD COLUMN verified INTEGER;
-- version du jeu de la partie du defi (NULL avant : jamais verifiee)
ALTER TABLE daily ADD COLUMN version TEXT;
CREATE TABLE IF NOT EXISTS rejected (id INTEGER PRIMARY KEY AUTOINCREMENT, tbl TEXT NOT NULL, row TEXT NOT NULL, got INTEGER, created INTEGER NOT NULL);
