//! Parties entieres jouees par un joueur simule : stages, butin, objets passifs, et comparaison avec les parties de vrais
//! joueurs.
use super::pilots::{Kind, Pilot, HUMANS};
use super::trace::{Meter, Trace};
use super::bench::{Bench, Scene, Setup};
use super::run::{par, short, table, Lab};
use super::lite;
use crate::reward::{self, Reward};
use crate::soak;
use serde_json::{json, Value};
use sim::defs::{Content, Stat};
use sim::mods::RunMods;
use sim::World;

/// Une partie a jouer.
#[derive(Clone)]
pub struct Play {
    pub map: String,
    pub character: String,
    pub seed: u64,
    pub kind: Kind,
    pub mods: RunMods,
    pub locked: Vec<u16>,
    /// Duree maximale (min) ; la partie s'arrete aussi a la victoire ou a la mort.
    pub minutes: f32,
    /// Armes et objets vises (vide : au gre du robot).
    pub want: Vec<String>,
}

/// Resultat : bilan, empreinte finale, incoherences.
pub struct Outcome {
    pub trace: Trace,
    pub sum: u64,
    pub odd: Vec<String>,
}

/// Joue une partie comme le jeu : choix de niveau, coffres et cartes de champion resolus aussitot (le jeu ouvre un menu).
pub fn play(lab: &Lab, c: &Content, p: &Play) -> Outcome {
    let mut w = lab.world(c, &p.character, &p.map, p.seed);
    w.set_mods(p.mods.clone());
    w.locked_weapons = p.locked.clone();
    let mut pilot = Pilot::new(p.kind, p.seed);
    pilot.want = p.want.clone();
    let mut m = Meter::new(&w);
    let mut watch = super::bugs::Watch::default();
    // reliques deja toutes trouvees : les champions donnent des benedictions et des cartes d'arme
    let known = crate::profile::Profile { relics: lab.meta.relics.iter().map(|r| r.id.clone()).collect(), ..Default::default() };
    for _ in 0..(p.minutes * 3600.0) as u32 {
        let input = pilot.input(&w);
        w.tick(&input);
        m.tick(&w, 0);
        watch.tick(&w);
        w.events.clear();
        while w.pending_levels > 0 {
            w.pending_levels -= 1;
            let offers = w.roll_offers();
            let o = pilot.pick(&w, &offers);
            w.apply_offer(o);
        }
        while let Some(big) = w.pending_chests.pop() {
            w.open_chest(big);
        }
        while w.pending_rewards > 0 {
            w.pending_rewards -= 1;
            let cards = reward::roll(&w, &lab.meta, &known, &[], false, pilot.rng());
            let card = cards.iter().copied().find(|r| matches!(r, Reward::Boost { .. })).unwrap_or(cards[0]);
            reward::apply(&mut w, &lab.meta, card);
        }
        if w.won || !w.any_alive() {
            break;
        }
    }
    let mut trace = m.finish(&w);
    trace.character = p.character.clone();
    Outcome { trace, sum: w.checksum(), odd: watch.finish(&w) }
}

fn full_time(lab: &Lab, map: &str) -> f32 {
    lab.c.maps[map].duration / 60.0 + 2.5
}

/// Ce que le rapport garde d'une partie, en plus de la forme brute.
fn pack(t: &Trace) -> Value {
    let mut v = serde_json::to_value(t).unwrap();
    round(&mut v);
    v
}

fn round(v: &mut Value) {
    match v {
        Value::Number(n) if n.is_f64() => *v = json!(short(n.as_f64().unwrap())),
        Value::Array(a) => a.iter_mut().for_each(round),
        Value::Object(o) => o.values_mut().for_each(round),
        _ => {}
    }
}

/// Joue des groupes de parties : tous les groupes sur les memes graines.
fn groups(lab: &Lab, list: Vec<(Value, Play)>, seeds: u64) -> Value {
    let jobs: Vec<(usize, u64)> = (0..list.len()).flat_map(|i| (1..=seeds).map(move |s| (i, s))).collect();
    let runs = par(&jobs, |&(i, seed)| pack(&play(lab, &lab.c, &Play { seed: 100 + seed, ..list[i].1.clone() }).trace));
    let n = seeds as usize;
    json!(list.iter().zip(runs.chunks(n)).map(|((tag, _), r)| json!({ "tag": tag, "runs": r })).collect::<Vec<_>>())
}

fn stage_list(lab: &Lab) -> Vec<String> {
    let dlc = crate::stages::dlc_ids(&lab.c);
    crate::stages::stage_ids(&lab.c).into_iter().chain(dlc).chain([crate::quest::FIRST.to_string()]).filter(|m| lab.wants(m) && ![crate::stages::WTF, crate::stages::RUSH].contains(&m.as_str())).collect()
}

/// Avancement (0 a 1) d'un joueur qui arrive a ce stage ; ceux du « DLC » commencent au niveau du quatrieme.
fn far(lab: &Lab, map: &str) -> f32 {
    let m = &lab.c.maps[map];
    (if map == crate::quest::FIRST { 9 } else if m.dlc > 0 { m.dlc + 2 } else { m.order.saturating_sub(1) }) as f32 / 9.0
}

/// Chaque stage, par quatre joueurs : debutant et moyen « en route » (achats au prorata du rang du stage, comme quelqu'un
/// qui les fait dans l'ordre), moyen avec tout, tous en Normal ; expert avec tout, en Heros. Fees sans fin : les chutes se
/// comptent, la partie va au bout.
pub fn stages(lab: &Lab) -> Value {
    let mut list = vec![];
    for map in stage_list(lab) {
        let far = far(lab, &map);
        for (kind, share, profil) in [(Kind::Novice, far, "en route"), (Kind::Medium, far, "en route"), (Kind::Medium, 1.0, "complet"), (Kind::Expert, 1.0, "heros")] {
            let (mods, locked) = lab.progress(share, if profil == "heros" { 3 } else { 1 });
            let tag = json!({ "map": map, "pilot": kind.name(), "profil": profil });
            list.push((tag, Play { minutes: full_time(lab, &map), map: map.clone(), character: "link".into(), seed: 0, kind, mods: RunMods { revives: u32::MAX, ..mods }, locked, want: vec![] }));
        }
    }
    groups(lab, list, lab.seeds.1)
}

/// Butin : le meme joueur sur chaque stage, a trois niveaux de Chance, plus un joueur qui ne vise que les buissons :
/// separe ce qui vient du stage, du joueur et de la Chance.
pub fn loot(lab: &Lab) -> Value {
    // le decor casse varie beaucoup d'une partie a l'autre : plus de parties pour le joueur dont on tire le verdict
    let mut out = vec![];
    for (kind, seeds) in [(Kind::Expert, lab.seeds.1), (Kind::Breaker, lab.seeds.0)] {
        let mut list = vec![];
        for map in stage_list(lab) {
            for luck in [0.0f32, 1.0] {
                let (mut mods, locked) = lab.progress(1.0, 1);
                mods.revives = u32::MAX;
                // chance de depart exacte : celles du personnage (Link, -30 %) et des achats sont compensees
                let own: f32 = lab.c.characters["link"].stats.iter().chain(&mods.stats).filter(|s| s.0 == Stat::Luck).map(|s| s.1).sum();
                mods.stats.push((Stat::Luck, luck - own));
                let tag = json!({ "map": map, "pilot": kind.name(), "luck": luck });
                list.push((tag, Play { minutes: full_time(lab, &map), map: map.clone(), character: "link".into(), seed: 0, kind, mods, locked, want: vec![] }));
            }
        }
        if let Value::Array(a) = groups(lab, list, seeds) {
            out.extend(a);
        }
    }
    Value::Array(out)
}

/// Objets passifs et caracteristiques : apport de chacun, seul, a une panoplie moyenne (quatre armes de types
/// differents), au milieu et a la fin d'une partie. Premiere ligne : sans rien.
pub fn items(lab: &Lab) -> Value {
    let c = &lab.c;
    let kits = [["bow", "sword", "fire_rod", "bombs"], ["boomerang", "hammer", "ice_rod", "byrna"]];
    let stats: [(&str, Stat, f32); 9] = [
        ("degats +20 %", Stat::Might, 0.2),
        ("zone +20 %", Stat::Area, 0.2),
        ("recharge -10 %", Stat::Cooldown, -0.1),
        ("projectile +1", Stat::Amount, 1.0),
        ("duree +20 %", Stat::Duration, 0.2),
        ("vitesse des tirs +20 %", Stat::Speed, 0.2),
        ("marche +10 %", Stat::MoveSpeed, 0.1),
        ("armure +3", Stat::Armor, 3.0),
        ("chance +50 %", Stat::Luck, 0.5),
    ];
    type Cell = (String, Vec<(String, u32)>, Vec<(Stat, f32)>);
    let mut cells: Vec<Cell> = vec![("rien".into(), vec![], vec![])];
    cells.extend(c.passive_ids.iter().map(|p| (p.clone(), vec![(p.clone(), 0)], vec![])));
    cells.extend(stats.iter().map(|&(n, s, v)| (n.to_string(), vec![], vec![(s, v)])));
    // en vrai, chaque partie diverge des le premier ecart : beaucoup de graines, les memes avec et sans l'objet
    let seeds = lab.seeds.1;
    let jobs: Vec<(usize, u64)> = (0..cells.len()).flat_map(|i| (1..=seeds).map(move |s| (i, s))).collect();
    let runs = par(&jobs, |&(i, seed)| {
        let mut sum = [0.0f64; 5];
        for (n, kit) in kits.iter().enumerate() {
            let base = Setup { weapons: kit.iter().map(|k| (k.to_string(), 0)).collect(), items: cells[i].1.clone(), stats: cells[i].2.clone(), seed, enemy_hp: 2.0, ..Default::default() };
            let of = |s: Setup, secs| {
                let (mut w, mut b) = Bench::new(c, &lab.shot_hit, &s, false);
                b.run(&mut w, secs);
                b.meter
            };
            // degats : cibles immobiles, sans hasard de deplacement
            sum[0] += of(Setup { scene: Scene::Grid, ..base.clone() }, 12.0).dps() / 2.0;
            sum[1] += of(Setup { scene: Scene::Target, ..base.clone() }, 12.0).dps() / 2.0;
            // le reste, dans de vraies hordes, par minute
            for (map, at) in [("swamp", 330.0f32), ("pyramid", 400.0)] {
                let m = of(Setup { scene: Scene::Stage, map: map.into(), at, seed: seed * 10 + n as u64, ..base.clone() }, 60.0);
                for (s, v) in sum[2..].iter_mut().zip([m.kills as f64, m.taken as f64, m.rupees as f64]) {
                    *s += v / 4.0;
                }
            }
        }
        sum.to_vec()
    });
    let rows = cells.iter().zip(runs.chunks(seeds as usize));
    json!({ "metrics": ["dps", "boss_dps", "kills", "taken", "rupees"], "cells": rows.map(|(c, r)| json!({ "id": c.0, "runs": table(r) })).collect::<Vec<_>>() })
}

/// Chaque vraie partie (`LAB_REPLAYS`, avec son bilan `.trace`), rejouee par les joueurs simules dans les memes
/// conditions : stage, personnage, graine, progression et armes debloquees.
pub fn habits(lab: &Lab) -> Value {
    let Ok(dir) = std::env::var("LAB_REPLAYS") else { return json!([]) };
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    // `LAB_EACH=3` : une partie sur trois (reglage des robots) ; `-3` : les autres (verification sur des parties jamais vues)
    let each: i64 = super::run::env("LAB_EACH", "1").parse().unwrap();
    let files: Vec<_> = files.into_iter().enumerate().filter(|(i, _)| (*i as i64 % each.abs() == 0) == (each > 0)).map(|f| f.1).collect();
    let games: Vec<(crate::replay::Replay, Value)> = files
        .iter()
        .filter_map(|p| {
            let rep = crate::replay::Replay::from_text(&std::fs::read_to_string(p).ok()?)?;
            let real: Value = serde_json::from_str(&std::fs::read_to_string(p.with_extension("trace")).ok()?).ok()?;
            Some((rep, real))
        })
        .collect();
    let jobs: Vec<(usize, Kind)> = (0..games.len()).flat_map(|i| HUMANS.map(|k| (i, k))).collect();
    let runs = par(&jobs, |&(i, kind)| {
        let r = &games[i].0;
        let c = lite(&lab.full, &[&r.character]);
        let mods = RunMods { revives: u32::MAX, ..r.mods.clone().unwrap_or_default() };
        pack(&play(lab, &c, &Play { map: r.map.clone(), character: r.character.clone(), seed: r.seed, kind, mods, locked: r.locked.clone(), minutes: full_time(lab, &r.map), want: vec![] }).trace)
    });
    json!(games.iter().zip(runs.chunks(HUMANS.len())).map(|((_, real), r)| json!({ "reel": real, "expert": r[0], "moyen": r[1], "debutant": r[2] })).collect::<Vec<_>>())
}

/// Choix au hasard pour les robots d'anomalie : arme de depart, stage, personnage.
pub fn random_play(lab: &Lab, seed: u64, kind: Kind, maps: &[String], chars: &[&String]) -> Play {
    let mut r = sim::rng::Rng::new(seed ^ 0xab5e);
    let (mods, locked) = lab.progress(r.f(), r.below(4) as usize);
    Play {
        map: maps[r.below(maps.len() as u32) as usize].clone(),
        character: chars[r.below(chars.len() as u32) as usize].clone(),
        seed,
        kind,
        mods: RunMods { revives: u32::MAX, ..mods },
        locked,
        minutes: 12.0,
        want: vec![],
    }
}

/// Garde les verifications de `soak` : une seule liste de regles.
pub fn invariants(w: &World, peaks: &mut [usize; 4]) {
    soak::check(w, peaks);
}

/// 1.5.2 : combien de temps le mini-boss resiste, stage par stage, aux joueurs de `stages` (parties arretees a 8:45).
/// LAB_ONLY=desert LAB_SEEDS=3 cargo test -p game guest_times -- --ignored --nocapture
#[test]
#[ignore]
fn guest_times() {
    let lab = Lab::load();
    let who = [(Kind::Novice, false, 1), (Kind::Medium, false, 1), (Kind::Medium, true, 1), (Kind::Expert, true, 3)];
    let maps = stage_list(&lab);
    let jobs: Vec<(usize, usize, u64)> = (0..maps.len()).flat_map(|m| (0..who.len()).flat_map(move |k| (0..lab_seeds()).map(move |s| (m, k, s)))).collect();
    let runs = par(&jobs, |&(m, k, seed)| {
        let (kind, full, difficulty) = who[k];
        let far = far(&lab, &maps[m]);
        let (mods, locked) = lab.progress(if full { 1.0 } else { far }, difficulty);
        play(&lab, &lab.c, &Play { minutes: 8.75, map: maps[m].clone(), character: "link".into(), seed: 100 + seed, kind, mods: RunMods { revives: u32::MAX, ..mods }, locked, want: vec![] }).trace
    });
    println!("stage : debutant | moyen (en route) | moyen (tout) | expert Heros (tout) ; s : arrivee > mi-vie > fin (= vaincu, x parti, - pas venu ; b : coups recus)");
    for (m, r) in maps.iter().zip(runs.chunks(who.len() * lab_seeds() as usize)) {
        let cell = guest_cell;
        println!("{m:<16} {}", r.chunks(lab_seeds() as usize).map(|g| g.iter().map(cell).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join(" | "));
    }
}

#[cfg(test)]
fn guest_cell(t: &Trace) -> String {
    match t.guest {
        None => "-".to_string(),
        Some(k) => format!("{:.0}>{:.0}>{:.0}{} b{}", k.at, (k.fell - k.at).max(0.0), k.end - k.at, if k.dead { "=" } else { "x" }, k.stung),
    }
}

/// 1.5.2 : la meme mesure dans les conditions du meilleur record de chaque carte (`LAB_RECORDS` : `carte.rep`, le replay, et
/// `carte.build`, son equipement et ses sceaux) : personnage, achats, reliques et sceaux du record, et un robot expert qui vise
/// ses armes et ses objets.
#[test]
#[ignore]
fn record_guest_times() {
    let lab = Lab::load();
    let dir = std::path::PathBuf::from(std::env::var("LAB_RECORDS").expect("LAB_RECORDS"));
    let list: Vec<(crate::replay::Replay, Value, Vec<String>)> = lab.full.maps.keys().filter_map(|m| {
        let rep = crate::replay::Replay::from_text(&std::fs::read_to_string(dir.join(format!("{m}.rep"))).ok()?).expect("replay");
        let build: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{m}.build"))).ok()?).unwrap();
        let ids = |k: &str| build["build"][k].as_array().unwrap().iter().map(|x| x[0].as_str().unwrap().to_string()).collect::<Vec<_>>();
        let mut want = ids("weapons");
        want.extend(ids("items"));
        // ce qui mene a chaque fusion : l'arme de depart et l'objet partenaire
        for _ in 0..3 {
            for (k, d) in lab.full.weapons.iter().enumerate() {
                for r in d.recipes().filter(|r| want.contains(&r.into)).collect::<Vec<_>>() {
                    want.extend([lab.full.weapon_ids[k].clone(), r.passive.clone()]);
                }
            }
        }
        Some((rep, build, want))
    }).collect();
    assert!(!list.is_empty());
    let seeds = lab_seeds();
    let jobs: Vec<(usize, u64)> = (0..list.len()).flat_map(|m| (0..seeds).map(move |s| (m, s))).collect();
    let runs = par(&jobs, |&(m, seed)| {
        let (r, build, want) = &list[m];
        let c = lite(&lab.full, &[&r.character]);
        let mut mods = RunMods { revives: u32::MAX, ..r.mods.clone().unwrap_or_default() };
        if build["seals"].as_array().unwrap().iter().any(|s| s == "seal_fury") {
            // parties d'avant la 1.5.2 : le Sceau de fureur donnait 50 % de degats en plus, 30 % maintenant
            mods.enemy_damage *= 1.3 / 1.5;
        }
        play(&lab, &c, &Play { minutes: 8.75, map: r.map.clone(), character: r.character.clone(), seed: 100 + seed, kind: Kind::Expert, mods, locked: r.locked.clone(), want: want.clone() }).trace
    });
    for ((r, build, _), g) in list.iter().zip(runs.chunks(seeds as usize)) {
        println!("{:<16} {} sceaux | {}", r.map, build["seals"].as_array().unwrap().len(), g.iter().map(guest_cell).collect::<Vec<_>>().join(", "));
    }
}

/// Le mini-boss de chaque carte contre l'equipement complet du record (`<carte>.gear`), joueur invincible, foule comprise.
/// LAB_FOE=0 : le mini-boss seul, qui ne repart plus (son vrai temps) ; LAB_SHARE=0.5 : sa part de la vie du boss de mi-parcours.
/// LAB_RECORDS=dossier LAB_SEEDS=10 cargo test -p game record_gear_kills -- --ignored --nocapture
#[test]
#[ignore]
fn record_gear_kills() {
    use sim::Event;
    let lab = Lab::load();
    let dir = std::path::PathBuf::from(std::env::var("LAB_RECORDS").expect("LAB_RECORDS"));
    let list: Vec<(String, String, crate::game::Gear)> = lab.full.maps.keys().filter_map(|m| {
        let text = std::fs::read_to_string(dir.join(format!("{m}.gear"))).ok()?;
        let v: Value = serde_json::from_str(&text).unwrap();
        Some((m.clone(), v["character"].as_str().unwrap().into(), serde_json::from_value(v).unwrap()))
    }).collect();
    let seeds = lab_seeds();
    // mini-boss, puis boss de mi-parcours et boss final pour comparer
    let alone = std::env::var("LAB_FOE").is_ok();
    let share = std::env::var("LAB_SHARE").ok().map(|s| s.parse::<f32>().unwrap());
    let foes = if alone { 1 } else { 3 };
    let jobs: Vec<(usize, u8, u64)> = (0..list.len()).flat_map(|m| (0..foes).flat_map(move |b| (0..seeds).map(move |s| (m, b, s)))).collect();
    let runs = par(&jobs, |&(m, foe, seed)| {
        let (map, who, gear) = &list[m];
        let mut c = lite(&lab.full, &[who]);
        if let Some(s) = share {
            c.rules.guests.list.values_mut().for_each(|g| g.hp = s);
        }
        if alone {
            c.rules.guests.leave = 1e6;
            c.maps.get_mut(map).unwrap().final_boss = None;
        }
        let mut w = lab.world(&c, who, map, 100 + seed);
        let from = match foe {
            0 => 420.0,
            1 => c.maps[map].boss.as_ref().unwrap().at,
            _ => c.maps[map].final_boss.as_ref().unwrap().at,
        };
        w.skip_to(from - 40.0);
        gear.wear(&mut w);
        w.player.god = true;
        let worn = (w.weapons.iter().map(|x| (x.id, x.level)).collect::<Vec<_>>(), w.passives.len());
        assert_eq!(worn.0.len() + worn.1, gear.gear.len(), "{map} : equipement incomplet");
        let mut pilot = Pilot::new(Kind::Expert, seed);
        let (mut at, mut life, mut turned, mut dead) = (0.0, 0.0, None, None);
        while w.time < from + if alone { 175.0 } else { 95.0 } && dead.is_none() {
            let input = pilot.input(&w);
            w.tick(&input);
            for e in &w.events {
                match e {
                    Event::BossSpawned { .. } if foe > 0 && at == 0.0 => at = w.time,
                    Event::BossDied { .. } if foe > 0 => dead = Some(w.time - at),
                    Event::GuestSpawned { .. } => at = w.time,
                    Event::GuestTurned { .. } => turned = Some(w.time - at),
                    Event::GuestDefeated { .. } => dead = Some(w.time - at),
                    _ => {}
                }
            }
            if let Some(i) = if foe == 0 { w.guest_index() } else { (0..w.horde.pos.len()).find(|&i| w.content.enemies[w.horde.kind[i] as usize].boss) } {
                life = w.horde.hp[i].max(life);
            }
            w.events.clear();
            (w.pending_levels, w.pending_rewards) = (0, 0);
            w.pending_chests.clear();
        }
        (at, life, turned, dead)
    });
    for (k, g) in runs.chunks(seeds as usize).enumerate() {
        println!("{} {} : arrive a {:.0} s, {:.0} de vie | {}", list[k / foes as usize].0, ["mini-boss", "mi-parcours", "final"][k % foes as usize], g[0].0, g[0].1, g.iter().map(|r| format!("{}/{}", r.2.map_or("-".into(), |t| format!("{t:.1}")), r.3.map_or("reste".into(), |t| format!("{t:.1}")))).collect::<Vec<_>>().join(", "));
    }
}

#[cfg(test)]
fn lab_seeds() -> u64 {
    std::env::var("LAB_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(2)
}
