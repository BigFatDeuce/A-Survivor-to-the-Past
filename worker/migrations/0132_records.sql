-- 1.3.2 : records du monde de l'ecran titre marques a l'envoi (avant : recalcules sur toute la table a
-- chaque lecture, quota de lignes lues de D1 depasse). Parties deja gardees : meme calcul qu'avant.
-- npx wrangler d1 execute astp-scores --remote --file worker/migrations/0132_records.sql
ALTER TABLE scores ADD COLUMN record INTEGER NOT NULL DEFAULT 0;
UPDATE scores SET record = 1 WHERE id IN (
  SELECT id FROM (
    SELECT id, score, MAX(score) OVER (PARTITION BY map, players ORDER BY created, id
                                       ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING) AS prev
    FROM scores
  ) WHERE prev IS NULL OR score > prev
);
CREATE INDEX IF NOT EXISTS scores_record ON scores (record, created DESC, id DESC);
