//! Armes au banc : chacune seule, au niveau maximal, dans des situations controlees (cible fixe a trois distances, anneau
//! d'ennemis immobiles) puis en vrai (horde et boss, joueur expert simule).
use super::pilots::{Kind, Pilot};
use super::{par, sample, short, table, Lab};
use crate::balance::{equip, mid_passives};
use serde_json::{json, Value};
use sim::glam::Vec2;
use sim::upgrades::Offer;
use sim::{Event, PlayerInput, World, DT};

#[derive(Clone, Copy, Debug)]
pub enum Scene {
    /// Une cible fixe a cette distance (px).
    Lone(f32),
    /// 400 ennemis immobiles, jusqu'a 260 px : ce que l'arme peut donner au mieux.
    Ring,
    /// Horde d'un stage a cet instant, et vie des ennemis (x).
    Horde(&'static str, f32, f32),
    /// Boss du milieu ou de la fin du stage, horde comprise.
    Boss(&'static str, bool),
}

const SCENES: [(&str, Scene); 9] = [
    ("cible_30", Scene::Lone(30.0)),
    ("cible_90", Scene::Lone(90.0)),
    ("cible_160", Scene::Lone(160.0)),
    ("anneau", Scene::Ring),
    ("debut", Scene::Horde("hyrule_field", 30.0, 1.0)),
    ("milieu", Scene::Horde("swamp", 330.0, 2.0)),
    ("fin", Scene::Horde("pyramid", 400.0, 2.0)),
    ("boss_milieu", Scene::Boss("swamp", false)),
    ("boss_fin", Scene::Boss("pyramid", true)),
];

/// Mesures d'une scene. `hits` : touches/s ; `volley` : ennemis touches a chaque pas ou l'arme touche ; `reach` : distance
/// des touches (moitie, 95 %) ; `useful` : part des degats qui a servi (le reste depasse la vie des ennemis) ; `held` :
/// part du temps ou un ennemi proche est fige.
pub const METRICS: [&str; 11] = ["dps", "boss_dps", "kills", "taken", "hurts", "hits", "volley", "reach50", "reach95", "useful", "held"];

const RING: usize = 400;
/// Ennemis en vie au plus pendant une mesure en vrai.
const CROWD: u32 = 500;

pub fn weapons(lab: &Lab) -> Value {
    let cells: Vec<(usize, usize)> =
        (0..lab.c.weapons.len()).filter(|&k| lab.wants(&lab.c.weapon_ids[k])).flat_map(|k| (0..SCENES.len()).map(move |s| (k, s))).filter(|&(k, s)| SCENES[s].0 != "debut" || !lab.c.weapons[k].evolved).collect();
    // precision : ennemis vaincus pour une horde, degats au boss pour un boss, degats sinon
    let runs = sample(lab, &cells, |r| if r[1] > 0.0 { r[1] } else if r[2] > 0.0 { r[2] } else { r[0] }, |&(k, s), seed| scene(lab, k as u16, SCENES[s], seed).to_vec());
    let meta: Vec<Value> = (0..lab.c.weapons.len())
        .map(|k| {
            let d = &lab.c.weapons[k];
            let from: Vec<&String> = (0..lab.c.weapons.len()).filter(|&b| lab.c.weapons[b].recipes().any(|e| e.into == lab.c.weapon_ids[k])).map(|b| &lab.c.weapon_ids[b]).collect();
            json!({ "id": lab.c.weapon_ids[k], "fusion": d.evolved, "kind": format!("{:?}", d.kind), "from": from, "levels": d.max_level() })
        })
        .collect();
    json!({
        "metrics": METRICS,
        "weapons": meta,
        "cells": cells.iter().zip(&runs).map(|(&(k, s), r)| json!({ "id": lab.c.weapon_ids[k], "scene": SCENES[s].0, "runs": table(r) })).collect::<Vec<_>>(),
    })
}

/// Vie qu'avait un ennemi ordinaire vaincu maintenant (pour le gaspillage).
fn life(w: &World, kind: u16, elite: bool) -> f64 {
    let d = &w.content.enemies[kind as usize];
    if d.boss {
        return 0.0;
    }
    (d.hp * (1.0 + w.time / 60.0 * w.content.rules.hp_growth) * w.mods.enemy_hp * w.map.enemy_hp * if elite { w.content.rules.elite_hp } else { 1.0 }) as f64
}

fn scene(lab: &Lab, k: u16, (name, s): (&str, Scene), seed: u64) -> [f64; 11] {
    let c = &lab.c;
    let (map, secs) = match s {
        Scene::Lone(_) | Scene::Ring => ("hyrule_field", 20.0),
        Scene::Horde(m, ..) => (m, 60.0),
        Scene::Boss(m, _) => (m, 60.0),
    };
    let mut w = lab.world(c, "link", map, seed);
    // la cible seule est a droite : certaines armes partent dans la direction du regard
    w.player.facing = Vec2::X;
    let live = matches!(s, Scene::Horde(..) | Scene::Boss(..));
    w.player.god = !live;
    (w.player.base_hp, w.player.hp) = (1e9, 1e9);
    let items = if live && name != "debut" { mid_passives(c) } else { vec![] };
    equip(&mut w, &[k], &items);
    let mut from = 0.0f32;
    match s {
        Scene::Lone(d) => lone(&mut w, d),
        Scene::Ring => ring(&mut w),
        Scene::Horde(_, at, hp) => {
            if name == "debut" {
                // debut de partie : niveau 1
                w.weapons.clear();
                w.add_weapon(k);
                w.recompute_stats();
            }
            w.mods.enemy_hp = hp;
            w.mods.boss_hp = 1.0 / hp;
            w.skip_to(at);
            from = at + 15.0;
        }
        Scene::Boss(_, last) => {
            let m = &c.maps[map];
            let b = if last { m.final_boss.as_ref() } else { m.boss.as_ref() }.unwrap();
            w.skip_to(b.at - 15.0);
            from = f32::INFINITY;
        }
    }
    // une arme seule ne tue pas tout : au-dela, les ennemis loin de l'ecran ne changent rien a la mesure, sauf sa duree
    w.map.max_enemies = w.map.max_enemies.min(CROWD);
    let home = w.horde.pos.clone();
    let mut pilot = Pilot::new(Kind::Expert, seed);
    let (mut dmg, mut boss, mut taken, mut useful) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let (mut kills, mut hurts, mut hits, mut volleys, mut held, mut near) = (0u32, 0u32, 0u32, 0u32, 0u64, 0u64);
    let mut reach: Vec<f32> = vec![];
    let mut end = f32::INFINITY;
    let mut span = 0.0;
    for _ in 0..200 * 60 {
        let input = match s {
            Scene::Lone(_) => PlayerInput { aim: Some(Vec2::X), ..Default::default() },
            Scene::Ring => PlayerInput::default(),
            _ => pilot.input(&w),
        };
        w.tick(&input);
        let on = w.time >= from;
        let mut volley = 0;
        for e in std::mem::take(&mut w.events) {
            match e {
                Event::BossSpawned { .. } if from.is_infinite() => (from, end) = (w.time, w.time + secs),
                Event::BossDied { .. } if from.is_finite() && matches!(s, Scene::Boss(..)) => end = w.time,
                _ if !on => {}
                Event::EnemyHit { damage, pos, kind, .. } => {
                    dmg += damage as f64;
                    boss += if w.content.enemies[kind as usize].boss { damage as f64 } else { 0.0 };
                    volley += 1;
                    if hits % 7 == 0 {
                        reach.push((pos - w.player.pos).length());
                    }
                    hits += 1;
                }
                Event::EnemyKilled { kind, elite, .. } => {
                    kills += 1;
                    useful += life(&w, kind, elite);
                }
                Event::PlayerHurt { damage, .. } => {
                    hurts += 1;
                    taken += damage as f64;
                }
                _ => {}
            }
        }
        if on {
            volleys += (volley > 0) as u32;
            span += DT;
            if w.ticks.is_multiple_of(12) {
                for i in 0..w.horde.len() {
                    if (w.horde.pos[i] - w.player.pos).length_squared() < 120.0 * 120.0 {
                        near += 1;
                        held += w.horde.held(i) as u64;
                    }
                }
            }
        }
        match s {
            Scene::Lone(_) | Scene::Ring => {
                for (i, &p) in home.iter().enumerate() {
                    w.horde.pos[i] = p;
                    w.horde.knock[i] = Vec2::ZERO;
                }
            }
            _ => {
                w.pending_levels = 0;
                w.pending_chests.clear();
                w.pending_rewards = 0;
                // le boss se bat contre l'arme telle quelle : aucun objet ramasse ne compte
                w.player.star = 0.0;
                w.player.rapid = w.player.rapid.min(DT);
            }
        }
        if end.is_infinite() && from.is_finite() {
            end = from + secs;
        }
        if w.time >= end {
            break;
        }
    }
    let t = span.max(DT) as f64;
    reach.sort_by(f32::total_cmp);
    let q = |p: f32| reach.get(((reach.len() as f32 * p) as usize).min(reach.len().saturating_sub(1))).map_or(0.0, |&v| v as f64);
    // une cible seule vaut un boss : memes facteurs
    let as_boss = c.weapons[k as usize].boss as f64 * World::BOSS_FREE_DAMAGE as f64;
    let boss = if matches!(s, Scene::Lone(_)) { dmg * as_boss } else { boss };
    [
        dmg / t,
        if matches!(s, Scene::Horde(..) | Scene::Ring) { 0.0 } else { boss / t },
        kills as f64 / t * 60.0,
        taken / t,
        hurts as f64 / t * 60.0,
        hits as f64 / t,
        hits as f64 / volleys.max(1) as f64,
        q(0.5),
        q(0.95),
        if matches!(s, Scene::Horde(..)) && dmg > 0.0 { (useful / dmg).min(1.0) } else { 0.0 },
        held as f64 / near.max(1) as f64,
    ]
}

fn dummy(w: &mut World, at: Vec2) {
    let kind = w.content.enemy_index("soldier_green").expect("ennemi");
    let i = w.spawn_enemy(kind, at);
    (w.horde.hp[i], w.horde.max_hp[i]) = (1e9, 1e9);
}

fn lone(w: &mut World, d: f32) {
    w.spawning = false;
    let at = w.player.pos + Vec2::new(d, 0.0);
    dummy(w, at);
}

fn ring(w: &mut World) {
    w.spawning = false;
    for j in 0..RING {
        dummy(w, Vec2::from_angle(j as f32 * 2.399_963) * (14.0 + (j as f32 / RING as f32).sqrt() * 246.0));
    }
}

/// Degats par seconde contre des cibles immobiles (anneau ou cible seule), heros immobile et tourne vers la droite.
pub fn still(lab: &Lab, s: Scene, seed: u64, secs: f32, build: impl Fn(&mut World)) -> f64 {
    let mut w = lab.world(&lab.c, "link", "hyrule_field", seed);
    w.player.god = true;
    w.player.facing = Vec2::X;
    build(&mut w);
    match s {
        Scene::Lone(d) => lone(&mut w, d),
        _ => ring(&mut w),
    }
    let home = w.horde.pos.clone();
    let input = PlayerInput { aim: matches!(s, Scene::Lone(_)).then_some(Vec2::X), ..Default::default() };
    let mut dmg = 0.0f64;
    for _ in 0..(secs / DT) as u32 {
        w.tick(&input);
        dmg += w.events.drain(..).map(|e| if let Event::EnemyHit { damage, .. } = e { damage as f64 } else { 0.0 }).sum::<f64>();
        w.pending_levels = 0;
        for (i, &p) in home.iter().enumerate() {
            w.horde.pos[i] = p;
            w.horde.knock[i] = Vec2::ZERO;
        }
    }
    dmg / secs as f64
}

/// Gain de chaque niveau d'arme : (degats/s dans l'anneau, sur une cible a 30 px).
pub fn levels(lab: &Lab) -> Value {
    let cells: Vec<(usize, u32)> = (0..lab.c.weapons.len()).filter(|&k| lab.wants(&lab.c.weapon_ids[k])).flat_map(|k| (1..=lab.c.weapons[k].max_level()).map(move |l| (k, l))).collect();
    let runs = par(&cells, |&(k, level)| {
        // plusieurs graines : les armes errantes (tornades, fees) dependent du hasard
        [Scene::Ring, Scene::Lone(30.0)].map(|s| {
            let one = |seed| {
                still(lab, s, seed, 15.0, |w| {
                    w.weapons.clear();
                    w.add_weapon(k as u16);
                    (1..level).for_each(|_| w.apply_offer(Offer::UpgradeWeapon(k as u16)));
                })
            };
            (1..=4).map(one).sum::<f64>() / 4.0
        })
    });
    json!(cells.iter().zip(runs).map(|(&(k, l), r)| json!([lab.c.weapon_ids[k], l, short(r[0]), short(r[1])])).collect::<Vec<_>>())
}
