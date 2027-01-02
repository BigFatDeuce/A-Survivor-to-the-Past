//! 1.5.3 : historique des parties (Classements, « Mes parties », stage « Tous ») : toutes les parties finies de ce joueur sur
//! cet appareil, de la derniere a la plus ancienne, avec leur replay. Dans son propre fichier (`runs_1.json`) : la sauvegarde
//! en ligne a une taille limitee, elle ne garde que les meilleures parties (`Profile::scores`, `daily_runs`).
use crate::profile::{slot_file, Profile, ScoreRecord, SLOTS};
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

/// La meme partie (stage, bilan), lue dans l'historique ou dans les meilleures parties ? Deux replays differents : deux parties ;
/// l'un des deux peut manquer (efface). Pas la date : `add` l'avance si l'horloge a recule.
fn same(ma: &str, a: &ScoreRecord, mb: &str, b: &ScoreRecord) -> bool {
    let twin = a.score == b.score && a.time == b.time && a.kills == b.kills && a.character == b.character && ma == mb;
    twin && (a.replay.is_none() || b.replay.is_none() || a.replay == b.replay)
}

/// Meilleures parties du profil, avec leur stage.
fn best(p: &Profile) -> impl Iterator<Item = (&str, &ScoreRecord)> {
    let coop = p.coop_scores.iter().map(|(k, l)| (k.split('/').next().unwrap_or(k), l));
    let lists = p.scores.iter().map(|(k, l)| (k.as_str(), l)).chain(coop);
    lists.flat_map(|(k, l)| l.iter().map(move |r| (k, r))).chain(p.daily_runs.iter().map(|r| (r.daily.as_ref().map_or("", |d| d.1.as_str()), r)))
}

/// Replays de ses quetes (la meilleure, celle en cours).
fn of_quests(p: &Profile) -> impl Iterator<Item = &String> {
    p.quests.iter().filter_map(|q| q.replay.as_ref()).chain(p.quest.iter().filter_map(|q| q.replay.as_ref())).map(|r| &r.0)
}

/// Replays que montrent ses Classements et son historique.
pub fn shown(root: &Path, p: &Profile) -> std::collections::BTreeSet<String> {
    load(root, p).into_iter().filter_map(|h| h.rec.replay).chain(best(p).filter_map(|(_, r)| r.replay.clone())).collect()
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
            // comme le profil : une copie, avant que la prochaine partie ne le remplace
            if !cfg!(target_arch = "wasm32") {
                let _ = storage::write(root, &format!("runs_{}.broken.json", p.slot + 1), &t);
            }
            Vec::new()
        })
    });
    let known = runs.len();
    for (map, r) in best(p) {
        match runs[..known].iter_mut().find(|h| same(&h.map, &h.rec, map, r)) {
            Some(h) => h.rec.published |= r.published,
            None => runs.push(Run { map: map.into(), rec: ScoreRecord { at: date(root, r), ..r.clone() } }),
        }
    }
    // tri stable : a la meme seconde, l'ordre du fichier
    runs.sort_by_key(|h| std::cmp::Reverse(h.rec.at));
    runs
}

fn save(root: &Path, slot: usize, runs: &[Run]) -> bool {
    let r = serde_json::to_string(runs).map_err(|e| e.to_string()).and_then(|t| storage::write(root, &file(slot), &t));
    if let Err(e) = &r {
        log::warn!("historique non garde : {e}");
    }
    r.is_ok()
}

/// Retire de `gone` les replays que montre un autre joueur de cet appareil (sauvegarde copiee) : leurs fichiers restent. Cherches
/// dans le texte de ses fichiers : une cle est une empreinte de 16 chiffres.
fn keep_shared(root: &Path, slot: usize, gone: &mut Vec<String>) {
    for s in (0..SLOTS).filter(|&s| s != slot) {
        for name in [slot_file(s), file(s)] {
            if gone.is_empty() {
                return;
            }
            if let Some(t) = storage::read(root, &name) {
                gone.retain(|k| !t.contains(k.as_str()));
            }
        }
    }
}

/// Partie finie : en tete de l'historique, son replay avec elle. `p` : profil avec la partie deja comptee ; `dropped` : replays
/// sortis des meilleures parties, gardes tant que l'historique les montre. Faux : son replay n'a pas pu etre ecrit (disque plein,
/// stockage bloque), la partie reste sans lui.
pub fn add(root: &Path, p: &Profile, run: Run, text: Option<&str>, dropped: &[String]) -> bool {
    let mut runs = load(root, p);
    // deja la par les meilleures parties ; horloge reculee : la derniere jouee reste en tete
    runs.retain(|h| !same(&h.map, &h.rec, &run.map, &run.rec));
    let at = run.rec.at.max(runs.first().map_or(0, |h| h.rec.at));
    let key = run.rec.replay.clone();
    runs.insert(0, Run { rec: ScoreRecord { at, ..run.rec }, ..run });
    let kept: Vec<&String> = best(p).filter_map(|(_, r)| r.replay.as_ref()).chain(of_quests(p)).collect();
    let mut gone: Vec<String> = dropped.iter().filter(|k| !runs.iter().any(|h| h.rec.replay.as_ref() == Some(k))).cloned().collect();
    gone.extend(runs.iter().skip(KEEP).filter_map(|h| h.rec.replay.clone()));
    runs.truncate(KEEP);
    for h in runs.iter_mut().filter(|h| h.rec.replay.is_some()).skip(KEEP_REPLAYS) {
        if !kept.contains(&h.rec.replay.as_ref().unwrap()) {
            gone.extend(h.rec.replay.take());
        }
    }
    gone.retain(|k| !kept.contains(&k));
    keep_shared(root, p.slot, &mut gone);
    // navigateur (5 Mo en tout) : la place d'abord ; sur disque, rien ne part avant que la nouvelle liste soit enregistree
    if cfg!(target_arch = "wasm32") {
        for k in gone.drain(..) {
            storage::remove(root, &replay::file(&k));
        }
    }
    let mut written = true;
    if let (Some(t), Some(k)) = (text, &key) {
        // navigateur plein : les plus vieux replays de l'historique laissent leur place
        while let Err(e) = storage::write(root, &replay::file(k), t) {
            let old = runs.iter_mut().skip(1).rev().find(|h| h.rec.replay.as_ref().is_some_and(|r| !kept.contains(&r)));
            let Some(old) = old.filter(|_| cfg!(target_arch = "wasm32")).and_then(|h| h.rec.replay.take()) else {
                log::warn!("replay non garde : {e}");
                runs[0].rec.replay = None;
                written = false;
                break;
            };
            storage::remove(root, &replay::file(&old));
        }
    }
    if save(root, p.slot, &runs) {
        for k in &gone {
            storage::remove(root, &replay::file(k));
        }
    } else if let Some(k) = key.filter(|k| !kept.contains(&k)) {
        // l'ancienne liste reste : personne ne montre ce replay
        storage::remove(root, &replay::file(&k));
    }
    written
}

/// Replay garde hors de l'historique (Master Quest). Navigateur plein : les plus vieux replays de l'historique laissent leur place.
pub fn keep_replay(root: &Path, p: &Profile, key: &str, text: &str) -> bool {
    let mut runs: Option<Vec<Run>> = None;
    while let Err(e) = storage::write(root, &replay::file(key), text) {
        let runs = runs.get_or_insert_with(|| load(root, p));
        let kept: Vec<&String> = best(p).filter_map(|(_, r)| r.replay.as_ref()).chain(of_quests(p)).collect();
        let old = runs.iter_mut().rev().find(|h| h.rec.replay.as_ref().is_some_and(|r| !kept.contains(&r)));
        let Some(old) = old.filter(|_| cfg!(target_arch = "wasm32")).and_then(|h| h.rec.replay.take()) else {
            log::warn!("replay non garde : {e}");
            return false;
        };
        storage::remove(root, &replay::file(&old));
        save(root, p.slot, runs);
    }
    true
}

/// Efface ces replays, sauf ceux que montre un autre joueur de cet appareil.
pub fn drop_replays(root: &Path, slot: usize, mut gone: Vec<String>) {
    keep_shared(root, slot, &mut gone);
    for k in gone {
        storage::remove(root, &replay::file(&k));
    }
}

/// Partie publiee dans le classement mondial.
pub fn published(root: &Path, p: &Profile, map: &str, rec: &ScoreRecord) {
    let mut runs = load(root, p);
    if let Some(h) = runs.iter_mut().find(|h| same(&h.map, &h.rec, map, rec)) {
        h.rec.published = true;
        save(root, p.slot, &runs);
    }
}

/// Joueur efface : son historique et ses replays (sauf ceux qu'un autre joueur montre aussi : sauvegarde copiee).
pub fn delete(root: &Path, p: &Profile, others: &[Option<Profile>]) {
    let of = |p: &Profile| -> Vec<String> { load(root, p).into_iter().filter_map(|h| h.rec.replay).chain(of_quests(p).cloned()).collect() };
    let kept: Vec<String> = others.iter().flatten().filter(|o| o.slot != p.slot).flat_map(of).collect();
    for k in of(p).into_iter().filter(|k| !kept.contains(k)) {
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
        published(&dir, &p, "desert", &runs[1].rec);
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

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("astp-runs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn run(map: &str, key: &str, at: u64) -> Run {
        Run { map: map.into(), rec: ScoreRecord { score: 500, time: 300.0, kills: 40, character: "link".into(), at, replay: Some(key.into()), ..Default::default() } }
    }

    fn maps(rows: &[Run]) -> Vec<&str> {
        rows.iter().map(|h| h.map.as_str()).collect()
    }

    /// 1.7.0 : deux parties au meme bilan sur deux stages, ou deux fois sur le meme avec un autre replay : toutes gardees, et
    /// publier l'une ne marque qu'elle ; une partie relue dans les meilleures n'est pas comptee deux fois.
    #[test]
    fn twin_runs_stay_apart() {
        let d = dir("twins");
        let mut p = Profile::fresh(0, "ZELDA", 0);
        for (map, key, at) in [("swamp", "a", 100), ("desert", "b", 200), ("desert", "c", 300)] {
            let r = run(map, key, at);
            p.add_score(map, r.rec.clone());
            assert!(add(&d, &p, r, Some(key), &[]));
        }
        assert_eq!(maps(&load(&d, &p)), ["desert", "desert", "swamp"]);
        published(&d, &p, "swamp", &run("swamp", "a", 100).rec);
        published(&d, &p, "desert", &run("desert", "c", 300).rec);
        assert_eq!(load(&d, &p).iter().map(|h| h.rec.published).collect::<Vec<_>>(), [true, false, true]);
        // replay sorti de l'historique : toujours la meme partie que celle des meilleures
        let mut rows = load(&d, &p);
        rows[2].rec.replay = None;
        save(&d, 0, &rows);
        assert_eq!(load(&d, &p).len(), 3);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// 1.7.0 : disque plein : la partie reste, sans replay ; liste non enregistree : rien de l'ancienne n'est efface.
    #[test]
    fn a_failed_write_loses_nothing_older() {
        let d = dir("full");
        let there = |k: &str| d.join(replay::file(k)).exists();
        // un dossier a la place du fichier temporaire : l'ecriture echoue
        let block = |name: String| std::fs::create_dir(d.join(format!("{name}.tmp"))).unwrap();
        let p = Profile::fresh(0, "ZELDA", 0);
        block(replay::file("bad"));
        assert!(!add(&d, &p, run("swamp", "bad", 1), Some("x"), &[]));
        assert_eq!(load(&d, &p)[0].rec.replay, None);
        let rows: Vec<Run> = (0..KEEP_REPLAYS as u64).map(|k| Run { map: "swamp".into(), rec: ScoreRecord { score: k, ..run("", &format!("k{k}"), k + 2).rec } }).collect();
        for h in &rows {
            storage::write(&d, &replay::file(h.rec.replay.as_ref().unwrap()), "x").unwrap();
        }
        save(&d, 0, &rows);
        block(file(0));
        add(&d, &p, run("desert", "new", 999), Some("x"), &[]);
        assert_eq!(load(&d, &p).len(), KEEP_REPLAYS);
        assert!((0..KEEP_REPLAYS).all(|k| there(&format!("k{k}"))) && !there("new"));
        // le disque va mieux : la plus ancienne laisse sa place
        std::fs::remove_dir(d.join(format!("{}.tmp", file(0)))).unwrap();
        add(&d, &p, run("desert", "new", 999), Some("x"), &[]);
        assert!(there("new") && there("k1") && !there("k0"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// 1.7.0 : sauvegarde copiee sur un autre joueur : le replay qu'il montre encore reste ; historique illisible : une copie reste.
    #[test]
    fn shared_replays_and_broken_history_are_kept() {
        let d = dir("shared");
        let there = |k: &str| d.join(replay::file(k)).exists();
        let (old, key) = ("0123456789abcdef", "fedcba9876543210");
        let p = Profile::fresh(0, "ZELDA", 0);
        let mut copy = Profile::fresh(1, "LINK", 0);
        copy.add_score("swamp", run("swamp", old, 1).rec);
        copy.try_save(&d).unwrap();
        for k in [old, key] {
            storage::write(&d, &replay::file(k), "x").unwrap();
        }
        add(&d, &p, run("desert", "0000000000000000", 5), Some("x"), &[old.into(), key.into()]);
        assert!(there(old) && !there(key));
        storage::write(&d, &file(0), "[{").unwrap();
        assert!(load(&d, &p).is_empty());
        assert_eq!(storage::read(&d, "runs_1.broken.json").as_deref(), Some("[{"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
