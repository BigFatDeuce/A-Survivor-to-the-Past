-- 1.3.2 : parties d'un pseudo lues par index (place apres un envoi, doublons, parties gardees) au lieu
-- de tout le classement du stage.
-- npx wrangler d1 execute astp-scores --remote --file worker/migrations/0133_name_index.sql
CREATE INDEX IF NOT EXISTS scores_lname ON scores (map, players, lower(name), score DESC, created);
