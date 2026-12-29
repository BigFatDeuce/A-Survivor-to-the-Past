//! Ce que le joueur a fait avec chaque personnage : parties, victoires, meilleur score (fiche de l'ecran des personnages).
use crate::profile::Profile;
use crate::runs::Run;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Ecrite en trois nombres : la sauvegarde en ligne a une taille limitee.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "(u32, u32, u64)", into = "(u32, u32, u64)")]
pub struct CharStats {
    pub runs: u32,
    pub wins: u32,
    /// Meilleur score, seul (pas au Boss Rush : c'est un temps).
    pub best: u64,
}

impl From<(u32, u32, u64)> for CharStats {
    fn from((runs, wins, best): (u32, u32, u64)) -> Self {
        CharStats { runs, wins, best }
    }
}

impl From<CharStats> for (u32, u32, u64) {
    fn from(m: CharStats) -> Self {
        (m.runs, m.wins, m.best)
    }
}

impl CharStats {
    /// Le mieux des deux (autre appareil, historique).
    pub fn keep(&mut self, o: &CharStats) {
        *self = CharStats { runs: self.runs.max(o.runs), wins: self.wins.max(o.wins), best: self.best.max(o.best) };
    }
}

/// Les parties d'avant ces comptes, retrouvees dans l'historique (`runs`) : elles comptent aussi, une fois par joueur.
pub fn import(p: &mut Profile, runs: &[Run]) {
    let mut past: BTreeMap<String, CharStats> = BTreeMap::new();
    for r in runs.iter().map(|r| (&r.map, &r.rec)) {
        let solo = r.1.team.is_empty();
        // coop : le personnage de ce joueur dans l'equipe
        let Some(k) = (if solo { Some(0) } else { r.1.team.iter().position(|n| *n == p.name) }) else { continue };
        let Some(id) = r.1.character.split(',').nth(k).filter(|id| !id.is_empty()) else { continue };
        let m = past.entry(id.to_string()).or_default();
        m.runs += 1;
        m.wins += r.1.won as u32;
        if solo && r.0 != crate::stages::RUSH {
            m.best = m.best.max(r.1.score);
        }
    }
    for (id, &n) in &p.char_runs {
        let m = past.entry(id.clone()).or_default();
        m.runs = m.runs.max(n);
    }
    for (id, m) in &past {
        p.char_log.entry(id.clone()).or_default().keep(m);
    }
    p.char_log_past = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::ScoreRecord;

    fn run(map: &str, character: &str, team: &[&str], won: bool, score: u64) -> Run {
        Run { map: map.into(), rec: ScoreRecord { character: character.into(), team: team.iter().map(|s| s.to_string()).collect(), won, score, ..Default::default() } }
    }

    #[test]
    fn past_runs_count_once() {
        let mut p = Profile { name: "ZELDA".into(), ..Profile::new() };
        p.char_runs.insert("link".into(), 9);
        let runs = [
            run("desert", "link", &[], true, 500),
            run("desert", "link", &[], true, 400),
            run("desert", "link", &[], false, 900),
            // Boss Rush : un temps, pas un score
            run(crate::stages::RUSH, "link", &[], true, 99_999),
            // coop : le personnage de ce joueur
            run("desert", "ashe,shaco", &["LINK", "ZELDA"], true, 7_000),
            run("desert", "ashe,shaco", &["LINK", "SHEIK"], true, 7_000),
        ];
        import(&mut p, &runs);
        let link = CharStats { runs: 9, wins: 3, best: 900 };
        assert_eq!((p.char_log["link"], p.char_log["shaco"], p.char_log.len()), (link, CharStats { runs: 1, wins: 1, best: 0 }, 2));
        // relu (profil pas encore enregistre) : rien ne double
        import(&mut p, &runs);
        assert_eq!(p.char_log["link"], link);
        // relus tels quels, en trois nombres
        let t = ron::to_string(&link).unwrap();
        assert_eq!((t.as_str(), ron::from_str::<CharStats>(&t).unwrap()), ("(9,3,900)", link));
    }
}
