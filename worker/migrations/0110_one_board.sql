-- 1.0 : un seul classement par stage et nombre de joueurs, toutes versions confondues
CREATE INDEX IF NOT EXISTS scores_map_players ON scores (map, players, score DESC);
