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
    /// Ennemis immobiles en damier tout autour : ce que l'arme touche vraiment (filme seulement).
    Field,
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

/// Arme de niveau 1, au niveau maximal, puis avec la Lanterne au maximum (bonus de zone).
const FIELDS: [(&str, Scene); 3] = [("zone_1", Scene::Field), ("zone_max", Scene::Field), ("zone_plus", Scene::Field)];
/// Pas du damier (px) : une case du sol.
pub const TILE: f32 = 16.0;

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

fn scene(lab: &Lab, k: u16, what: (&'static str, Scene), seed: u64) -> [f64; 11] {
    let (mut w, mut b) = Bench::new(lab, k, what, seed);
    for _ in 0..200 * 60 {
        let input = b.input(&w);
        w.tick(&input);
        let events = std::mem::take(&mut w.events);
        if !b.after(&mut w, &events) {
            break;
        }
    }
    b.result(&w, k)
}

/// Un banc en cours. Le monde est a part : le jeu peut le montrer a l'ecran (`film`).
pub struct Bench {
    s: Scene,
    /// Debut et fin de la mesure (s), et sa duree.
    pub from: f32,
    end: f32,
    secs: f32,
    home: Vec<Vec2>,
    pilot: Pilot,
    dmg: f64,
    boss: f64,
    taken: f64,
    useful: f64,
    kills: u32,
    hurts: u32,
    hits: u32,
    volleys: u32,
    held: u64,
    near: u64,
    reach: Vec<f32>,
    span: f32,
    /// Damier : ennemis, et heure de leur derniere touche.
    pub touched: Vec<(Vec2, f32)>,
}

impl Bench {
    fn new(lab: &Lab, k: u16, (name, s): (&'static str, Scene), seed: u64) -> (World, Bench) {
        let c = &lab.c;
        let (map, secs) = match s {
            Scene::Lone(_) | Scene::Ring | Scene::Field => ("hyrule_field", 20.0),
            Scene::Horde(m, ..) => (m, 60.0),
            Scene::Boss(m, _) => (m, 60.0),
        };
        let mut w = lab.world(c, "link", map, seed);
        // la cible seule est a droite : certaines armes partent dans la direction du regard
        w.player.facing = Vec2::X;
        let live = matches!(s, Scene::Horde(..) | Scene::Boss(..));
        w.player.god = !live;
        (w.player.base_hp, w.player.hp) = (1e9, 1e9);
        let items = match name {
            "zone_plus" => {
                let lamp = c.passive_index("lamp").expect("lanterne");
                vec![(lamp, c.passives[lamp as usize].levels.len() as u32)]
            }
            _ if live && name != "debut" => mid_passives(c),
            _ => vec![],
        };
        equip(&mut w, &[k], &items);
        if matches!(name, "debut" | "zone_1") {
            // debut de partie : niveau 1
            w.weapons.clear();
            w.add_weapon(k);
            w.recompute_stats();
        }
        let mut from = 0.0f32;
        match s {
            Scene::Lone(d) => lone(&mut w, d),
            Scene::Ring => ring(&mut w),
            Scene::Field => field(&mut w),
            Scene::Horde(_, at, hp) => {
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
        let touched = if matches!(s, Scene::Field) { home.iter().map(|&p| (p, f32::NEG_INFINITY)).collect() } else { vec![] };
        let pilot = Pilot::new(Kind::Expert, seed);
        let b = Bench {
            s,
            from,
            end: f32::INFINITY,
            secs,
            home,
            pilot,
            dmg: 0.0,
            boss: 0.0,
            taken: 0.0,
            useful: 0.0,
            kills: 0,
            hurts: 0,
            hits: 0,
            volleys: 0,
            held: 0,
            near: 0,
            reach: vec![],
            span: 0.0,
            touched,
        };
        (w, b)
    }

    pub fn input(&mut self, w: &World) -> PlayerInput {
        match self.s {
            Scene::Lone(_) => PlayerInput { aim: Some(Vec2::X), ..Default::default() },
            Scene::Ring | Scene::Field => PlayerInput::default(),
            _ => self.pilot.input(w),
        }
    }

    /// Apres un pas : compte, remet les cibles en place. Faux : mesure finie.
    pub fn after(&mut self, w: &mut World, events: &[Event]) -> bool {
        let on = w.time >= self.from;
        let mut volley = 0;
        for e in events {
            match *e {
                Event::BossSpawned { .. } if self.from.is_infinite() => (self.from, self.end) = (w.time, w.time + self.secs),
                Event::BossDied { .. } if self.from.is_finite() && matches!(self.s, Scene::Boss(..)) => self.end = w.time,
                _ if !on => {}
                Event::EnemyHit { damage, pos, kind, .. } => {
                    if let Some(t) = self.touched.iter_mut().min_by(|a, b| a.0.distance_squared(pos).total_cmp(&b.0.distance_squared(pos))) {
                        t.1 = w.time;
                    }
                    self.dmg += damage as f64;
                    self.boss += if w.content.enemies[kind as usize].boss { damage as f64 } else { 0.0 };
                    volley += 1;
                    if self.hits.is_multiple_of(7) {
                        self.reach.push((pos - w.player.pos).length());
                    }
                    self.hits += 1;
                }
                Event::EnemyKilled { kind, elite, .. } => {
                    self.kills += 1;
                    self.useful += life(w, kind, elite);
                }
                Event::PlayerHurt { damage, .. } => {
                    self.hurts += 1;
                    self.taken += damage as f64;
                }
                _ => {}
            }
        }
        if on {
            self.volleys += (volley > 0) as u32;
            self.span += DT;
            if w.ticks.is_multiple_of(12) {
                for i in 0..w.horde.len() {
                    if (w.horde.pos[i] - w.player.pos).length_squared() < 120.0 * 120.0 {
                        self.near += 1;
                        self.held += w.horde.held(i) as u64;
                    }
                }
            }
        }
        match self.s {
            Scene::Lone(_) | Scene::Ring | Scene::Field => {
                for (i, &p) in self.home.iter().enumerate() {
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
        if self.end.is_infinite() && self.from.is_finite() {
            self.end = self.from + self.secs;
        }
        w.time < self.end
    }

    /// Damier : ennemis touches au moins une fois.
    pub fn count(&self) -> usize {
        self.touched.iter().filter(|t| t.1.is_finite()).count()
    }

    fn result(&mut self, w: &World, k: u16) -> [f64; 11] {
        let t = self.span.max(DT) as f64;
        self.reach.sort_by(f32::total_cmp);
        let reach = &self.reach;
        let q = |p: f32| reach.get(((reach.len() as f32 * p) as usize).min(reach.len().saturating_sub(1))).map_or(0.0, |&v| v as f64);
        // une cible seule vaut un boss : memes facteurs
        let as_boss = w.content.weapons[k as usize].boss as f64 * World::BOSS_FREE_DAMAGE as f64;
        let boss = if matches!(self.s, Scene::Lone(_)) { self.dmg * as_boss } else { self.boss };
        [
            self.dmg / t,
            if matches!(self.s, Scene::Horde(..) | Scene::Ring) { 0.0 } else { boss / t },
            self.kills as f64 / t * 60.0,
            self.taken / t,
            self.hurts as f64 / t * 60.0,
            self.hits as f64 / t,
            self.hits as f64 / self.volleys.max(1) as f64,
            q(0.5),
            q(0.95),
            if matches!(self.s, Scene::Horde(..)) && self.dmg > 0.0 { (self.useful / self.dmg).min(1.0) } else { 0.0 },
            self.held as f64 / self.near.max(1) as f64,
        ]
    }
}

/// Le banc de cette arme pret a etre filme : avance sans image jusqu'a `late` secondes apres le debut de la mesure.
pub fn film(weapon: &str, name: &str, late: f32) -> (World, Bench) {
    let lab = Lab::load();
    let k = lab.c.weapon_index(weapon).unwrap_or_else(|| panic!("arme inconnue : {weapon}"));
    let what = *SCENES.iter().chain(&FIELDS).find(|s| s.0 == name).unwrap_or_else(|| panic!("scene inconnue : {name}"));
    // rend l'heure du premier coup apres un silence, passe `end`
    let run = |end: f32, stop: bool| {
        let (mut w, mut b) = Bench::new(&lab, k, what, 1);
        let mut last = 0.0;
        while w.time < b.from + end {
            let input = b.input(&w);
            w.tick(&input);
            let events = std::mem::take(&mut w.events);
            b.after(&mut w, &events);
            if events.iter().any(|e| matches!(e, Event::EnemyHit { .. })) {
                if stop && w.time > 6.0 && w.time - last > 0.5 {
                    break;
                }
                last = w.time;
            }
        }
        (w, b)
    };
    if !matches!(what.1, Scene::Field) {
        return run(late, false);
    }
    // damier : juste avant un coup, rien de touche encore
    let (w, mut b) = run(run(16.0, true).0.time - 0.8, false);
    b.touched.iter_mut().for_each(|t| t.1 = f32::NEG_INFINITY);
    (w, b)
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

fn field(w: &mut World) {
    w.spawning = false;
    w.map.props.clear();
    for (x, y) in (-10..=10).flat_map(|y| (-10..=10).map(move |x| (x, y))).filter(|&p| p != (0, 0)) {
        let at = w.player.pos + Vec2::new(x as f32, y as f32) * TILE;
        dummy(w, at);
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

/// Damier filme : le marteau touche plus d'ennemis au niveau maximal, encore plus avec un bonus de zone.
#[test]
fn field_grows() {
    let n = ["zone_1", "zone_max", "zone_plus"].map(|scene| {
        let (mut w, mut b) = film("hammer", scene, 0.0);
        assert_eq!(b.count(), 0);
        for _ in 0..120 {
            let input = b.input(&w);
            w.tick(&input);
            let events = std::mem::take(&mut w.events);
            b.after(&mut w, &events);
        }
        b.count()
    });
    assert!(0 < n[0] && n[0] < n[1] && n[1] < n[2], "{n:?}");
}
