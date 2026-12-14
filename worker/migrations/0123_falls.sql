-- 1.2.3 : chutes de la partie (vie a 0, fee comprise) ; NULL : parties precedentes
-- npx wrangler d1 execute astp-scores --remote --file worker/migrations/0123_falls.sql
ALTER TABLE scores ADD COLUMN falls INTEGER;
ALTER TABLE daily ADD COLUMN falls INTEGER;
-- detail du score (JSON, comme profile::ScoreParts) ; NULL : parties precedentes
ALTER TABLE scores ADD COLUMN parts TEXT;
ALTER TABLE daily ADD COLUMN parts TEXT;
