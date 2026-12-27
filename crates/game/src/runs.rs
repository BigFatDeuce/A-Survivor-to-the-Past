//! 1.5.3 : historique des parties (Classements, « Mes parties », stage « Tous ») : toutes les parties finies de ce joueur sur
//! cet appareil, de la derniere a la plus ancienne, avec leur replay. Dans son propre fichier (`runs_1.json`) : la sauvegarde
//! en ligne a une taille limitee, elle ne garde que les meilleures parties (`Profile::scores`, `daily_runs`).
use crate::profile::{Profile, ScoreRecord};
use crate::{replay, storage};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Parties gardees, et replays (les plus recents ; ceux des meilleures parties restent toujours). Navigateur : ~5 Mo en tout.
const KEEP: usize = if cfg!(target_arch = "wasm32") { 300 } else { 1000 };
const KEEP_REPLAYS: usize = if cfg!(target_arch = "wasm32") { 15 } else { 200 };

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    pub map: String,
    pub rec: ScoreRecord,
}

fn file(slot: usize) -> String {
    format!("runs_{}.json", slot + 1)
}

fn same(a: &ScoreRecord, b: &ScoreRecord) -> bool {
    a.score == b.score && a.time == b.time && a.kills == b.kills && a.character == b.character
}

/// Meilleures parties du profil, avec leur stage.
fn best(p: &Profile) -> impl Iterator<Item = (&str, &ScoreRecord)> {
    let coop = p.coop_scores.iter().map(|(k, l)| (k.split('/').next().unwrap_or(k), l));
    let lists = p.scores.iter().map(|(k, l)| (k.as_str(), l)).chain(coop);
    lists.flat_map(|(k, l)| l.iter().map(move |r| (k, r))).chain(p.daily_runs.iter().map(|r| (r.daily.as_ref().map_or("", |d| d.1.as_str()), r)))
}

/// Date d'une partie d'avant l'historique : celle du fichier de son replay, sinon le jour de son defi (0 : inconnue).
fn date(root: &Path, r: &ScoreRecord) -> u64 {
    if r.at > 0 {
        return r.at;
    }
    r.replay.as_ref().and_then(|k| storage::modified(root, &replay::file(k))).unwrap_or(r.day() as u64 * 86_400)
}

/// Parties du joueur, de la derniere a la plus ancienne : l'historique, et les meilleures parties qui n'y sont pas (d'avant la
/// 1.5.3, ou jouees sur un autre appareil).
pub fn load(root: &Path, p: &Profile) -> Vec<Run> {
    let mut runs: Vec<Run> = storage::read(root, &file(p.slot)).map_or(Vec::new(), |t| {
        serde_json::from_str(&t).unwrap_or_else(|e| {
            log::warn!("historique illisible : {e}");
            Vec::new()
        })
    });
    let known = runs.len();
    for (map, r) in best(p) {
        match runs[..known].iter_mut().find(|h| same(&h.rec, r)) {
            Some(h) => h.rec.published |= r.published,
            None => runs.push(Run { map: map.into(), rec: ScoreRecord { at: date(root, r), ..r.clone() } }),
        }
    }
    // tri stable : a la meme seconde, l'ordre du fichier
    runs.sort_by_key(|h| std::cmp::Reverse(h.rec.at));
    runs
}

fn save(root: &Path, slot: usize, runs: &[Run]) {
    if let Err(e) = serde_json::to_string(runs).map_err(|e| e.to_string()).and_then(|t| storage::write(root, &file(slot), &t)) {
        log::warn!("historique non garde : {e}");
    }
}

/// Partie finie : en tete de l'historique, son replay avec elle. `p` : profil avec la partie deja comptee ; `dropped` : replays
/// sortis des meilleures parties, gardes tant que l'historique les montre.
pub fn add(root: &Path, p: &Profile, run: Run, text: Option<&str>, dropped: &[String]) {
    let mut runs = load(root, p);
    // deja la par les meilleures parties ; horloge reculee : la derniere jouee reste en tete
    runs.retain(|h| !same(&h.rec, &run.rec));
    let at = run.rec.at.max(runs.first().map_or(0, |h| h.rec.at));
    let key = run.rec.replay.clone();
    runs.insert(0, Run { rec: ScoreRecord { at, ..run.rec }, ..run });
    let kept: Vec<&String> = best(p).filter_map(|(_, r)| r.replay.as_ref()).collect();
    let mut gone: Vec<String> = dropped.iter().filter(|k| !runs.iter().any(|h| h.rec.replay.as_ref() == Some(k))).cloned().collect();
    gone.extend(runs.iter().skip(KEEP).filter_map(|h| h.rec.replay.clone()));
    runs.truncate(KEEP);
    for h in runs.iter_mut().filter(|h| h.rec.replay.is_some()).skip(KEEP_REPLAYS) {
        if !kept.contains(&h.rec.replay.as_ref().unwrap()) {
            gone.extend(h.rec.replay.take());
        }
    }
    for k in gone.iter().filter(|k| !kept.contains(k)) {
        storage::remove(root, &replay::file(k));
    }
    if let (Some(t), Some(k)) = (text, &key) {
        // navigateur plein : les plus vieux replays de l'historique laissent leur place
        while let Err(e) = storage::write(root, &replay::file(k), t) {
            let old = runs.iter_mut().skip(1).rev().find(|h| h.rec.replay.as_ref().is_some_and(|r| !kept.contains(&r)));
            let Some(old) = old.filter(|_| cfg!(target_arch = "wasm32")).and_then(|h| h.rec.replay.take()) else {
                log::warn!("replay non garde : {e}");
                break;
            };
            storage::remove(root, &replay::file(&old));
        }
    }
    save(root, p.slot, &runs);
}

/// Partie publiee dans le classement mondial.
pub fn published(root: &Path, p: &Profile, rec: &ScoreRecord) {
    let mut runs = load(root, p);
    if let Some(h) = runs.iter_mut().find(|h| same(&h.rec, rec)) {
        h.rec.published = true;
        save(root, p.slot, &runs);
    }
}

/// Joueur efface : son historique et ses replays (sauf ceux qu'un autre joueur montre aussi : sauvegarde copiee).
pub fn delete(root: &Path, p: &Profile, others: &[Option<Profile>]) {
    let kept: Vec<String> = others.iter().flatten().filter(|o| o.slot != p.slot).flat_map(|o| load(root, o)).filter_map(|h| h.rec.replay).collect();
    for k in load(root, p).into_iter().filter_map(|h| h.rec.replay).filter(|k| !kept.contains(k)) {
        storage::remove(root, &replay::file(&k));
    }
    storage::remove(root, &file(p.slot));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deux defis du meme jour, le second moins bon : les deux dans l'historique, dans l'ordre, chacun avec son replay.
    #[test]
    fn every_run_is_kept_newest_first_with_its_replay() {
        let dir = std::env::temp_dir().join(format!("astp-runs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let there = |k: &str| dir.join(replay::file(k)).exists();
        let mut p = Profile::fresh(0, "ZELDA", 0);
        let rec = |score, at, daily: bool| ScoreRecord { score, time: score as f32, at, replay: Some(format!("k{score}")), daily: daily.then(|| (5, "desert".into())), ..Default::default() };
        // une partie d'avant l'historique : sans date, elle passe apres
        p.add_score("swamp", rec(1, 0, false));
        for (score, at) in [(50, 100), (30, 200), (80, 300)] {
            let r = rec(score, at, true);
            let (_, drop) = p.add_daily(r.clone());
            add(&dir, &p, Run { map: "desert".into(), rec: r }, Some("x"), drop.as_slice());
        }
        let runs = load(&dir, &p);
        assert_eq!(runs.iter().map(|h| h.rec.score).collect::<Vec<_>>(), [80, 30, 50, 1]);
        assert_eq!((runs[1].map.as_str(), runs[3].map.as_str()), ("desert", "swamp"));
        assert!(["k80", "k30", "k50"].iter().all(|k| there(k)), "le replay d'un defi battu reste");
        // publiee : notee
        published(&dir, &p, &runs[1].rec);
        assert!(load(&dir, &p)[1].rec.published);
        // horloge reculee : en tete quand meme ; au-dela de la limite, les replays partent, sauf ceux des meilleures parties
        for k in 0..KEEP_REPLAYS as u64 + 5 {
            add(&dir, &p, Run { map: "swamp".into(), rec: rec(1000 + k, 10, false) }, Some("x"), &[]);
        }
        let runs = load(&dir, &p);
        assert_eq!(runs[0].rec.score, 1000 + KEEP_REPLAYS as u64 + 4);
        assert!(there("k80") && !there("k30") && !there("k50") && !there("k1000") && there(runs[0].rec.replay.as_ref().unwrap()));
        assert_eq!(runs.iter().find(|h| h.rec.score == 30).unwrap().rec.replay, None);
        // la liste a une taille limitee
        let many: Vec<Run> = (0..KEEP as u64 + 50).map(|k| Run { map: "swamp".into(), rec: ScoreRecord { replay: None, ..rec(5000 + k, 10, false) } }).collect();
        save(&dir, 0, &many);
        add(&dir, &p, Run { map: "swamp".into(), rec: rec(2, 20, false) }, None, &[]);
        assert!((KEEP..KEEP + 5).contains(&load(&dir, &p).len()));
        delete(&dir, &p, &[]);
        assert!(!there("k80") && storage::read(&dir, "runs_1.json").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
