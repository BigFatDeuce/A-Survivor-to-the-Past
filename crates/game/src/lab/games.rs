//! Parties entieres jouees par un joueur simule : stages, butin, objets passifs, personnages, et comparaison avec les
//! parties de vrais joueurs.
use super::pilots::{Kind, Pilot, HUMANS};
use super::trace::{Meter, Trace};
use super::arms::{still, Scene};
use super::{lite, par, short, table, Lab};
use crate::reward::{self, Reward};
use crate::soak;
use serde_json::{json, Value};
use sim::defs::{Content, Stat};
use sim::mods::RunMods;
use sim::{Event, World, DT};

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
    crate::stages::stage_ids(&lab.c).into_iter().filter(|m| lab.wants(m) && ![crate::stages::WTF, crate::stages::RUSH].contains(&m.as_str())).collect()
}

/// Chaque stage, par quatre joueurs : debutant et moyen « en route » (achats au prorata du rang du stage, comme quelqu'un
/// qui les fait dans l'ordre), moyen avec tout, tous en Normal ; expert avec tout, en Heros. Fees sans fin : les chutes se
/// comptent, la partie va au bout.
pub fn stages(lab: &Lab) -> Value {
    let mut list = vec![];
    let all = crate::stages::stage_ids(&lab.c);
    for map in stage_list(lab) {
        let far = all.iter().position(|m| *m == map).unwrap_or(0) as f32 / 9.0;
        for (kind, share, profil) in [(Kind::Novice, far, "en route"), (Kind::Medium, far, "en route"), (Kind::Medium, 1.0, "complet"), (Kind::Expert, 1.0, "heros")] {
            let (mods, locked) = lab.progress(share, if profil == "heros" { 3 } else { 1 });
            let tag = json!({ "map": map, "pilot": kind.name(), "profil": profil });
            list.push((tag, Play { minutes: full_time(lab, &map), map: map.clone(), character: "link".into(), seed: 0, kind, mods: RunMods { revives: u32::MAX, ..mods }, locked }));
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
                list.push((tag, Play { minutes: full_time(lab, &map), map: map.clone(), character: "link".into(), seed: 0, kind, mods, locked }));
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
    let kits: Vec<Vec<u16>> = kits.iter().map(|k| k.iter().filter_map(|w| c.weapon_index(w)).collect()).collect();
    let stats: Vec<(&str, Stat, f32)> = vec![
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
    type Cell = (String, Option<u16>, Option<(Stat, f32)>);
    let mut cells: Vec<Cell> = vec![("rien".into(), None, None)];
    cells.extend((0..c.passives.len()).map(|k| (c.passive_ids[k].clone(), Some(k as u16), None)));
    cells.extend(stats.iter().map(|&(n, s, v)| (n.to_string(), None, Some((s, v)))));
    // en vrai, chaque partie diverge des le premier ecart : beaucoup de graines, les memes avec et sans l'objet
    let seeds = lab.seeds.1;
    let jobs: Vec<(usize, u64)> = (0..cells.len()).flat_map(|i| (1..=seeds).map(move |s| (i, s))).collect();
    let runs = par(&jobs, |&(i, seed)| {
        let (_, passive, stat) = &cells[i];
        let build = |w: &mut World, kit: &[u16]| {
            let items: Vec<(u16, u32)> = passive.map(|p| (p, c.passives[p as usize].max_level())).into_iter().collect();
            crate::balance::equip(w, kit, &items);
            w.add_run_stats(&stat.map(|s| vec![s]).unwrap_or_default());
        };
        let mut sum = [0.0f64; 5];
        for (n, kit) in kits.iter().enumerate() {
            // degats : cibles immobiles, sans hasard de deplacement
            let [crowd, lone] = [Scene::Ring, Scene::Lone(60.0)].map(|s| still(lab, s, seed, 12.0, |w| build(w, kit)));
            (sum[0], sum[1]) = (sum[0] + crowd, sum[1] + lone);
            for (map, at, secs) in [("swamp", 330.0f32, 60.0f32), ("pyramid", 400.0, 60.0)] {
                let mut w = lab.world(c, "link", map, seed * 10 + n as u64);
                (w.player.base_hp, w.player.hp) = (1e9, 1e9);
                w.mods.enemy_hp = 2.0;
                build(&mut w, kit);
                w.skip_to(at);
                let mut pilot = Pilot::new(Kind::Expert, seed);
                for _ in 0..((secs + 15.0) / DT) as u32 {
                    let input = pilot.input(&w);
                    w.tick(&input);
                    let on = w.time > at + 15.0;
                    for e in std::mem::take(&mut w.events) {
                        match e {
                            _ if !on => {}
                            Event::EnemyKilled { .. } => sum[2] += 1.0,
                            Event::PlayerHurt { damage, .. } => sum[3] += damage as f64,
                            Event::Pickup { value, kind, .. } if kind.is_rupee() => sum[4] += value as f64,
                            _ => {}
                        }
                    }
                    w.pending_levels = 0;
                    w.pending_chests.clear();
                    w.pending_rewards = 0;
                }
            }
        }
        // par seconde (degats) ou par minute, moyenne des situations
        vec![sum[0] / 2.0, sum[1] / 2.0, sum[2] / 4.0, sum[3] / 4.0, sum[4] / 4.0]
    });
    let rows = cells.iter().zip(runs.chunks(seeds as usize));
    json!({ "metrics": ["dps", "boss_dps", "kills", "taken", "rupees"], "cells": rows.map(|(c, r)| json!({ "id": c.0, "runs": table(r) })).collect::<Vec<_>>() })
}

/// Tous les personnages, puis les lots de la Personnalisation portes par Link (`custom.<id>` ; `custom.` : aucune
/// statistique), six premieres minutes, profil neuf en Difficile (avec tout achete, tous vident l'ecran), fees sans fin.
pub fn characters(lab: &Lab) -> Value {
    let own = lab.full.characters.iter().map(|(k, d)| (k.clone(), k.clone(), d.stats.clone(), None));
    let bare = std::iter::once((String::new(), vec![])).chain(lab.meta.custom.stats.iter().map(|s| (s.id.clone(), s.stats.clone())));
    let sets = bare.map(|(k, s)| (format!("custom.{k}"), "link".to_string(), s.clone(), Some(s)));
    let ids: Vec<_> = own.chain(sets).filter(|x| lab.wants(&x.0)).collect();
    let maps = ["hyrule_field", "dark_palace"];
    let jobs: Vec<(usize, usize, u64)> = (0..ids.len()).flat_map(|i| (0..maps.len()).flat_map(move |m| (1..=lab.seeds.0).map(move |s| (i, m, s)))).collect();
    let (mods, locked) = lab.progress(0.0, 2);
    let runs = par(&jobs, |&(i, m, seed)| {
        let (_, who, _, own) = &ids[i];
        let c = lite(&lab.full, &[who]);
        let mods = RunMods { revives: u32::MAX, own_stats: own.clone(), ..mods.clone() };
        let t = play(lab, &c, &Play { map: maps[m].into(), character: who.clone(), seed, kind: Kind::Medium, mods, locked: locked.clone(), minutes: 6.0 }).trace;
        [t.kills as f64, t.taken as f64, t.falls as f64, *t.level.last().unwrap_or(&1) as f64]
    });
    let n = maps.len() * lab.seeds.0 as usize;
    json!({
        "metrics": ["kills", "taken", "falls", "level"],
        "cells": ids.iter().zip(runs.chunks(n)).map(|((id, who, stats, _), r)| {
            json!({ "id": id, "weapon": lab.full.characters[who].weapon, "stats": stats.iter().map(|s| json!([format!("{:?}", s.0), short(s.1 as f64)])).collect::<Vec<_>>(), "runs": table(&r.iter().map(|v| v.to_vec()).collect::<Vec<_>>()) })
        }).collect::<Vec<_>>(),
    })
}

/// Chaque vraie partie (`LAB_REPLAYS`, avec son bilan `.trace`), rejouee par les joueurs simules dans les memes
/// conditions : stage, personnage, graine, progression et armes debloquees.
pub fn habits(lab: &Lab) -> Value {
    let Ok(dir) = std::env::var("LAB_REPLAYS") else { return json!([]) };
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    // `LAB_EACH=3` : une partie sur trois (reglage des robots) ; `-3` : les autres (verification sur des parties jamais vues)
    let each: i64 = super::env("LAB_EACH", "1").parse().unwrap();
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
        pack(&play(lab, &c, &Play { map: r.map.clone(), character: r.character.clone(), seed: r.seed, kind, mods, locked: r.locked.clone(), minutes: full_time(lab, &r.map) }).trace)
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
    }
}

/// Garde les verifications de `soak` : une seule liste de regles.
pub fn invariants(w: &World, peaks: &mut [usize; 4]) {
    soak::check(w, peaks);
}
