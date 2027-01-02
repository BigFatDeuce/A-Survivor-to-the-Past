-- 1.1.4 : un pseudo appartient aux cles de joueur qui l'avaient deja (appareils lies : meme cle) ; une autre
-- personne ne peut plus le prendre (refus "name_taken") ni cumuler ses medailles avec les siennes.
-- npx wrangler d1 execute astp-scores --remote --file worker/migrations/0114_names.sql
CREATE TABLE IF NOT EXISTS names (
  name TEXT NOT NULL,
  key_hash TEXT NOT NULL,
  PRIMARY KEY (name, key_hash)
);
INSERT OR IGNORE INTO names (name, key_hash)
SELECT lower(name), key_hash FROM scores WHERE players = 1 AND key_hash != ''
UNION SELECT lower(name), key_hash FROM daily;
