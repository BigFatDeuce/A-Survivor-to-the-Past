-- 1.2.1 : Sceaux (NULL : inconnus, parties precedentes ; vide : aucun) et equipement de fin de partie (JSON)
-- npx wrangler d1 execute astp-scores --remote --file worker/migrations/0121_build.sql
ALTER TABLE scores ADD COLUMN seals TEXT;
ALTER TABLE scores ADD COLUMN build TEXT;
ALTER TABLE daily ADD COLUMN build TEXT;
-- replays des parties (texte du jeu) ; scores.replay et daily.replay : leur id
CREATE TABLE IF NOT EXISTS replays (id TEXT PRIMARY KEY, data TEXT NOT NULL, created INTEGER NOT NULL);
ALTER TABLE scores ADD COLUMN replay TEXT;
ALTER TABLE daily ADD COLUMN replay TEXT;
