-- 1.0 : sauvegarde en ligne par appareils lies (worker/save.js).
-- A lancer AVANT de deployer le worker 1.0 :
--   npx wrangler d1 execute astp-scores --remote --file worker/migrations/0100_saves.sql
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
