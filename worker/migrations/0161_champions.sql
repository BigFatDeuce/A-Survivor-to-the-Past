-- 1.6.1 : rubis offerts une seule fois a ceux qui tiennent un record du monde a la sortie de la 1.6.1 (les suivants sont payes en le
-- battant, `RECORD_PRIZE`). Avant le deploiement du worker. Coop : chaque joueur de l'equipe dont le pseudo a un proprietaire.
CREATE TABLE IF NOT EXISTS champions (
  map TEXT NOT NULL,
  players INTEGER NOT NULL,
  key_hash TEXT NOT NULL,
  -- rubis rouges : 5 000 000, ou 1 000 000 si personne d'autre n'est classe
  amount INTEGER NOT NULL,
  claimed INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (map, players, key_hash)
);
WITH best AS (
  SELECT *, CASE WHEN EXISTS (SELECT 1 FROM scores o WHERE o.map = b.map AND o.players = b.players AND COALESCE(o.verified, 1) = 1
    AND lower(o.name) != lower(b.name)) THEN 5000000 ELSE 1000000 END AS amount FROM (
    SELECT map, players, name, key_hash, ROW_NUMBER() OVER (PARTITION BY map, players ORDER BY score DESC, created ASC) AS rk
    FROM scores WHERE COALESCE(verified, 1) = 1
  ) b WHERE rk = 1
)
INSERT OR IGNORE INTO champions (map, players, key_hash, amount)
  SELECT map, players, key_hash, amount FROM best WHERE players = 1 AND key_hash != ''
  UNION
  SELECT b.map, b.players, n.key_hash, b.amount FROM best b JOIN names n ON instr(' + ' || lower(b.name) || ' + ', ' + ' || n.name || ' + ') > 0 WHERE b.players > 1;
