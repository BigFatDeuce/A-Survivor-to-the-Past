-- 1.1.3 : offrande de la Grande Fee gardee par joueur (pseudo en minuscules) : toutes ses parties,
-- anciennes comprises, et le defi du jour l'affichent, plus seulement les parties envoyees apres l'achat.
-- npx wrangler d1 execute astp-scores --remote --file worker/migrations/0113_titles.sql
CREATE TABLE IF NOT EXISTS titles (
  name TEXT PRIMARY KEY,
  title INTEGER NOT NULL
);
INSERT INTO titles (name, title)
SELECT lower(name), MAX(title) FROM scores WHERE players = 1 AND title > 0 GROUP BY lower(name)
ON CONFLICT (name) DO UPDATE SET title = max(title, excluded.title);
