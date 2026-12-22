-- 1.4.3 : parties en attente de verification, cherchees toutes les 15 min par le cron (worker/verify.js)
CREATE INDEX IF NOT EXISTS scores_pending ON scores (version) WHERE verified = 0;
CREATE INDEX IF NOT EXISTS daily_pending ON daily (version) WHERE verified = 0;
