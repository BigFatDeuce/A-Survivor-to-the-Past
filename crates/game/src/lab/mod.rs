//! Le labo (1.5.1) : banc d'essai complet du jeu, sans fenetre. Il joue des milliers de mesures en parallele et ecrit des
//! chiffres bruts (une valeur par graine) ; `python research/tools/lab.py` le lance, calcule les verdicts, compare deux
//! versions et ecrit le rapport. Voir `research/lab/README.md`.
//!
//! - `trace` : mouchard d'une partie ; `pilots` : joueurs simules ; `arms` : armes au banc ; `games` : parties entieres
//!   (stages, butin, objets, personnages, habitudes des vrais joueurs) ; `bugs` : anomalies et failles.
//!
//! Variables : `LAB` (sections, separees par des virgules), `LAB_SEEDS` (min,max), `LAB_GOAL` (precision visee),
//! `LAB_ONLY` (noms, morceaux de noms), `LAB_ROOT` (autre dossier contenant `data/`), `LAB_OUT` (fichier de resultats),
//! `LAB_REPLAYS` (dossier de vrais replays).
pub mod arms;
mod bugs;
mod games;
mod pilots;
mod trace;

use crate::meta::Meta;
use crate::profile::Profile;
use serde_json::{json, Value};
use sim::defs::Content;
use sim::mods::RunMods;
use sim::World;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

pub struct Lab {
    /// Contenu allege : un monde copie tout son contenu, 368 personnages compris.
    pub c: Content,
    pub full: Content,
    pub meta: Meta,
    /// Demi-taille visible des tirs ennemis, comme en jeu.
    pub shot_hit: Vec<f32>,
    pub seeds: (u64, u64),
    /// Erreur type relative visee : une mesure plus incertaine recoit des graines en plus.
    pub goal: f64,
    pub only: Vec<String>,
}

fn env(k: &str, d: &str) -> String {
    std::env::var(k).ok().filter(|v| !v.is_empty()).unwrap_or(d.into())
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

impl Lab {
    pub fn load() -> Lab {
        let root = PathBuf::from(env("LAB_ROOT", repo().to_str().unwrap()));
        let full = crate::content::load_content(&root);
        let atlas: assetkit::meta::AtlasMeta = ron::from_str(&std::fs::read_to_string(repo().join("assets/gen/atlas.ron")).unwrap()).unwrap();
        let size = |s: &String| atlas.sprites.get(s).and_then(|a| a.values().next()).map_or(0.0, |a| 0.5 * a.frames[0].w.min(a.frames[0].h) as f32);
        let shot_hit = sim::enemies::collect_shot_sprites(&full).iter().map(size).collect();
        let seeds: Vec<u64> = env("LAB_SEEDS", "3,8").split(',').map(|v| v.parse().unwrap()).collect();
        Lab {
            c: lite(&full, &["link"]),
            meta: Meta::load(&root),
            full,
            shot_hit,
            seeds: (seeds[0], *seeds.last().unwrap()),
            goal: env("LAB_GOAL", "0.05").parse().unwrap(),
            only: env("LAB_ONLY", "").split(',').filter(|s| !s.is_empty()).map(str::to_string).collect(),
        }
    }

    pub fn wants(&self, name: &str) -> bool {
        self.only.is_empty() || self.only.iter().any(|o| name.contains(o.as_str()))
    }

    pub fn world(&self, c: &Content, character: &str, map: &str, seed: u64) -> World {
        let mut w = World::new(c.clone(), character, map, seed);
        w.shot_hit = self.shot_hit.clone();
        w
    }

    /// Progression d'un joueur : part de la boutique, des benedictions, des reliques et des armes deja obtenue (0 : profil
    /// neuf, 1 : tout) ; difficulte de 0 (facile) a 3 (heros).
    pub fn progress(&self, share: f32, difficulty: usize) -> (RunMods, Vec<u16>) {
        let part = |n: usize| (n as f32 * share).round() as usize;
        let mut p = Profile { difficulty, ..Default::default() };
        p.shop.extend(self.meta.shop.iter().map(|s| (s.id.clone(), part(s.max as usize) as u32)));
        p.blessings.extend(self.meta.blessings.iter().take(part(self.meta.blessings.len())).map(|b| b.id.clone()));
        let relics = ["crystal_ball", "pendant_wisdom", "emerald", "green_tunic", "magic_jar", "big_key"];
        p.equipped = relics.iter().take(part(relics.len())).map(|r| r.to_string()).collect();
        p.relics = p.equipped.iter().cloned().collect();
        let mut locked: Vec<u16> = (0..self.c.weapons.len() as u16).filter(|&k| self.c.weapons[k as usize].unlock.is_some()).collect();
        locked.drain(..part(locked.len()));
        (self.meta.run_mods(&p), locked)
    }
}

/// Copie du contenu avec ces personnages seulement.
pub fn lite(c: &Content, keep: &[&str]) -> Content {
    let characters = keep.iter().filter_map(|k| c.characters.get_key_value(*k)).map(|(k, v)| (k.clone(), v.clone())).collect();
    Content {
        characters,
        rules: c.rules.clone(),
        weapons: c.weapons.clone(),
        weapon_ids: c.weapon_ids.clone(),
        passives: c.passives.clone(),
        passive_ids: c.passive_ids.clone(),
        enemies: c.enemies.clone(),
        enemy_ids: c.enemy_ids.clone(),
        maps: c.maps.clone(),
    }
}

/// `f` sur chaque element, en parallele, dans l'ordre des elements.
pub fn par<I: Sync, T: Send>(items: &[I], f: impl Fn(&I) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<T>>> = Mutex::new((0..items.len()).map(|_| None).collect());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|sc| {
        for _ in 0..threads.min(items.len()) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(it) = items.get(i) else { break };
                let r = f(it);
                out.lock().unwrap()[i] = Some(r);
            });
        }
    });
    out.into_inner().unwrap().into_iter().map(Option::unwrap).collect()
}

/// Erreur type relative de la moyenne.
fn spread(v: &[f64]) -> f64 {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    let var = v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    if m.abs() < 1e-9 { 0.0 } else { (var / n).sqrt() / m.abs() }
}

/// Mesure chaque case sur `seeds.0` graines, puis donne des graines en plus aux cases encore incertaines (la mesure
/// `key`), jusqu'a `seeds.1` : la precision va la ou il en faut. Memes graines pour toutes les cases (ecarts apparies).
pub fn sample<C: Sync>(lab: &Lab, cells: &[C], key: impl Fn(&[f64]) -> f64 + Sync, f: impl Fn(&C, u64) -> Vec<f64> + Sync) -> Vec<Vec<Vec<f64>>> {
    let mut runs: Vec<Vec<Vec<f64>>> = cells.iter().map(|_| vec![]).collect();
    let mut todo: Vec<(usize, u64)> = (0..cells.len()).flat_map(|i| (1..=lab.seeds.0).map(move |s| (i, s))).collect();
    while !todo.is_empty() {
        for (&(i, _), r) in todo.iter().zip(par(&todo, |&(i, s)| f(&cells[i], s))) {
            runs[i].push(r);
        }
        todo = (0..cells.len())
            .filter(|&i| spread(&runs[i].iter().map(|r| key(r)).collect::<Vec<_>>()) > lab.goal)
            .flat_map(|i| {
                let n = runs[i].len() as u64;
                (n + 1..=(n + 2).min(lab.seeds.1)).map(move |s| (i, s))
            })
            .collect();
    }
    runs
}

/// Arrondi a 4 chiffres : le fichier reste lisible et leger.
pub fn short(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return 0.0;
    }
    let k = 10f64.powi(3 - v.abs().log10().floor() as i32);
    (v * k).round() / k
}

pub fn table(runs: &[Vec<f64>]) -> Value {
    json!(runs.iter().map(|r| r.iter().map(|&v| short(v)).collect::<Vec<_>>()).collect::<Vec<_>>())
}

/// Entree unique : `LAB=arms,games cargo test --release -p game lab_run -- --ignored --nocapture` (ou `lab.py`).
#[test]
#[ignore]
fn lab_run() {
    let lab = Lab::load();
    let mut out = serde_json::Map::new();
    let sections = env("LAB", "arms");
    for s in sections.split(',') {
        let t = Instant::now();
        let v = match s {
            "arms" => arms::weapons(&lab),
            "levels" => arms::levels(&lab),
            "items" => games::items(&lab),
            "games" => games::stages(&lab),
            "loot" => games::loot(&lab),
            "chars" => games::characters(&lab),
            "habits" => games::habits(&lab),
            "bugs" => bugs::hunt(&lab),
            _ => panic!("section inconnue : {s}"),
        };
        let secs = t.elapsed().as_secs_f64();
        eprintln!("LAB {s} : {secs:.0} s");
        out.insert(s.into(), json!({ "secs": short(secs), "data": v }));
    }
    let text = serde_json::to_string(&Value::Object(out)).unwrap();
    match std::env::var("LAB_OUT") {
        Ok(f) => std::fs::write(f, text).unwrap(),
        Err(_) => println!("{text}"),
    }
}

/// Les outils eux-memes : un joueur simule est rejouable, se deplace, casse et ramasse ; l'immobile ne bouge pas.
#[test]
fn simulated_players_are_coherent() {
    let lab = Lab::load();
    let (mods, locked) = lab.progress(0.0, 1);
    let one = |kind| {
        let p = games::Play { map: "swamp".into(), character: "link".into(), seed: 5, kind, mods: RunMods { revives: u32::MAX, ..mods.clone() }, locked: locked.clone(), minutes: 2.0 };
        games::play(&lab, &lab.c, &p)
    };
    let r = par(&[pilots::Kind::Expert, pilots::Kind::Expert, pilots::Kind::Still, pilots::Kind::Breaker], |&k| one(k));
    assert_eq!(r[0].sum, r[1].sum, "le meme joueur simule doit rejouer la meme partie");
    let t = |i: usize| &r[i].trace;
    assert!(t(0).path > 2000.0 && t(0).kills > 20.0, "l'expert joue vraiment : {} px/min, {} vaincus/min", t(0).path, t(0).kills);
    assert!(t(2).path < 50.0, "l'immobile a bouge de {} px/min", t(2).path);
    assert!(t(3).broken > 2.0 * t(0).broken, "le casseur casse {}/min, l'expert {}/min", t(3).broken, t(0).broken);
}

/// Le banc voit ce qu'on lui change : +50 % de degats se lisent a +50 %, sur une cible comme dans la foule.
#[test]
fn bench_reads_a_known_change() {
    let lab = Lab::load();
    let k = lab.c.weapon_index("bow").unwrap();
    for s in [arms::Scene::Ring, arms::Scene::Lone(60.0)] {
        let dps = |might: f32| arms::still(&lab, s, 1, 10.0, |w| (crate::balance::equip(w, &[k], &[]), w.add_run_stats(&[(sim::defs::Stat::Might, might)])).1);
        let gain = dps(0.5) / dps(0.0);
        // l'arc et le personnage ont deja un peu de degats en plus : le gain se compte sur leur total
        assert!((1.35..1.6).contains(&gain), "{s:?} : x{gain:.2}");
    }
}
