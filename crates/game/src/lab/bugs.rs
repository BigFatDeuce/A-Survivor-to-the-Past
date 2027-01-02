//! Chasse aux anomalies : parties absurdes ou au hasard sous surveillance, memes parties rejouees deux fois, robots qui
//! abusent d'une seule idee (une partie gagnee sans jouer est une faille), relecture des donnees.
use super::games::{invariants, play, random_play, Play};
use super::pilots::{Kind, HUMANS, ODD};
use super::run::{par, short, Lab};
use super::lite;
use serde_json::{json, Value};
use sim::defs::{Behavior, BossAction, DropDef};
use sim::{Event, World, DT};
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Surveillance d'une partie, pas apres pas. Les regles de `soak::check` (valeurs invalides) arretent la partie ; celles
/// d'ici notent ce qui parait anormal : `sorte|detail`, une fois par sorte et par detail.
#[derive(Default)]
pub struct Watch {
    odd: BTreeSet<String>,
    peaks: [usize; 4],
    /// Par arme : secondes avec un ennemi tout pres sans rien toucher.
    mute: BTreeMap<u16, f32>,
    empty: f32,
    walled: f32,
    safe: f32,
    /// Protection qui suit un coup recu ou une chute : elle ne compte pas.
    hurt: bool,
    time: f32,
    boss: f32,
    level: u32,
    kills: u32,
}

/// Un coup vaut au plus tant de fois les degats affiches de l'arme (critique, cartes et effets compris).
const BIG_HIT: f32 = 15.0;

impl Watch {
    fn note(&mut self, kind: &str, detail: String) {
        self.odd.insert(format!("{kind}|{detail}"));
    }

    pub fn tick(&mut self, w: &World) {
        if w.in_cave() {
            return;
        }
        let p = &w.player;
        self.time += DT;
        if p.level < self.level || p.kills < self.kills {
            self.note("compteur qui recule", format!("niveau {} vers {}, vaincus {} vers {}", self.level, p.level, self.kills, p.kills));
        }
        (self.level, self.kills) = (p.level, p.kills);
        self.hurt = w.events.iter().any(|e| matches!(e, Event::PlayerHurt { .. } | Event::Stung { .. } | Event::Revived { .. })) || self.hurt && p.invuln > 0.0;
        if self.hurt {
            // touche : il n'est pas a l'abri
        } else if p.invuln > 0.0 || p.star > 0.0 || p.guard > 0.0 || p.dashing() || p.jump > 0.0 {
            self.safe += DT;
        }
        for e in &w.events {
            if let Event::EnemyHit { weapon, damage, .. } = *e {
                self.mute.insert(weapon, 0.0);
                if let Some(s) = w.weapons.iter().find(|s| s.id == weapon) {
                    if damage > s.stats.damage.max(4.0) * BIG_HIT {
                        self.note("coup demesure", format!("{} : {:.0} pour {:.0} affiches", w.content.weapon_ids[weapon as usize], damage, s.stats.damage));
                    }
                }
            }
        }
        if w.events.len() > 6000 {
            self.note("trop d'evenements", format!("{} dans un pas", w.events.len()));
        }
        if (p.pos - p.prev).length() > 60.0 && !w.events.iter().any(|e| matches!(e, Event::CaveStep { .. } | Event::Warped { .. } | Event::CaveClosed { .. } | Event::CaveOpened { .. })) {
            self.note("bond du joueur", format!("{:.0} px en un pas sur {}", (p.pos - p.prev).length(), w.map_id));
        }
        if !w.ticks.is_multiple_of(30) {
            return;
        }
        invariants(w, &mut self.peaks);
        let h = &w.horde;
        let close = (0..h.len()).filter(|&i| h.hp[i] > 0.0 && h.z[i] >= 0.0 && (h.pos[i] - p.pos).length_squared() < 45.0 * 45.0).count();
        for s in &w.weapons {
            let t = self.mute.entry(s.id).or_default();
            // un ennemi a 45 px : a portee de toutes les armes ; on laisse passer quatre recharges
            *t = if close > 0 { *t + 0.5 } else { *t };
            if *t > (s.stats.cooldown + s.stats.duration) * 4.0 + 12.0 {
                *t = 0.0;
                let name = w.content.weapon_ids[s.id as usize].clone();
                self.note("arme muette", format!("{name} niveau {}", s.level));
            }
        }
        self.empty = if h.is_empty() && w.boss_uid.is_none() && w.final_at.is_none() && w.warp.is_none() { self.empty + 0.5 } else { 0.0 };
        if self.empty > 15.0 {
            self.empty = 0.0;
            self.note("stage vide", format!("{} vers {:.0} s", w.map_id, w.time));
        }
        // le centre du joueur dans un obstacle ; pousser sans fin dans un creux ne fait mordre que les pieds (2 px), c'est normal
        let free = sim::props::is_free(&w.map.props, w.prop_seed, p.pos, 1.0);
        self.walled = if free { 0.0 } else { self.walled + 0.5 };
        if self.walled > 2.0 {
            self.note("joueur dans le decor", w.map_id.clone());
        }
        for i in 0..w.pickups.len() {
            if w.pickups.pull[i] > 10.0 {
                self.note("objet attire qui n'arrive pas", format!("{:?}", w.pickups.kind[i]));
            }
        }
        self.boss = if w.boss_index().is_some() { self.boss + 0.5 } else { 0.0 };
        if let Some(b) = w.boss_index() {
            // un boss reste a portee : sinon le combat ne finit pas
            if (h.pos[b] - p.pos).length() > 900.0 {
                self.note("boss perdu au loin", w.content.enemy_ids[h.kind[b] as usize].clone());
            }
        }
        if w.portal.is_some_and(|at| !sim::props::is_free(&w.map.props, w.prop_seed, at, 4.0) || (at - p.pos).length() > 1500.0 && w.portal_t < 1.0) {
            self.note("porte mal placee", w.map_id.clone());
        }
        if w.shots.len() > 900 {
            self.note("trop de tirs", format!("{} sur {}", w.shots.len(), w.map_id));
        }
    }

    pub fn finish(mut self, w: &World) -> Vec<String> {
        let safe = self.safe / self.time.max(1.0);
        if safe > 0.55 && self.time > 60.0 {
            let mut kit: Vec<&str> = w.weapons.iter().map(|s| w.content.weapon_ids[s.id as usize].as_str()).collect();
            kit.sort();
            self.note("intouchable", format!("{:.0} % du temps ({})", safe * 100.0, kit.join(" ")));
        }
        self.odd.into_iter().collect()
    }
}

fn message(e: Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or("panique".into())
}

pub fn hunt(lab: &Lab) -> Value {
    let maps: Vec<String> = crate::stages::stage_ids(&lab.full).into_iter().chain(crate::stages::dlc_ids(&lab.full)).chain([crate::quest::FIRST.to_string()]).collect();
    let mut chars: Vec<&String> = lab.full.characters.keys().collect();
    chars.sort();
    let games: u64 = super::run::env("LAB_GAMES", "72").parse().unwrap();
    // 1. parties au hasard sous surveillance : robots d'anomalie et humains en alternance
    let seeds: Vec<u64> = (0..games).collect();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let runs = par(&seeds, |&k| {
        let kind = if k % 4 == 3 { HUMANS[(k / 4) as usize % 3] } else { ODD[k as usize % ODD.len()] };
        let p = random_play(lab, k, kind, &maps, &chars);
        let c = lite(&lab.full, &[&p.character]);
        let r = catch_unwind(AssertUnwindSafe(|| play(lab, &c, &p)));
        let tag = format!("graine {k}, {} avec {} sur {}", kind.name(), p.character, p.map);
        match r {
            Ok(o) => (tag, None, o.odd),
            Err(e) => (tag, Some(message(e)), vec![]),
        }
    });
    // 2. la meme partie deux fois : meme empreinte (replays, coop, verification des scores)
    let twice = par(&(0..8u64).collect::<Vec<_>>(), |&k| {
        let p = Play { minutes: 5.0, ..random_play(lab, 900 + k, if k % 2 == 0 { Kind::Fuzz } else { Kind::Expert }, &maps, &chars) };
        let c = lite(&lab.full, &[&p.character]);
        let one = || catch_unwind(AssertUnwindSafe(|| play(lab, &c, &p).sum)).unwrap_or(0);
        (one() != one()).then(|| format!("{} sur {} (graine {})", p.character, p.map, p.seed))
    });
    std::panic::set_hook(hook);
    json!({
        "games": games,
        "crashes": runs.iter().filter_map(|r| r.1.as_ref().map(|m| json!([r.0, m]))).collect::<Vec<_>>(),
        "odd": runs.iter().filter(|r| !r.2.is_empty()).map(|r| json!([r.0, r.2])).collect::<Vec<_>>(),
        "replays": twice.into_iter().flatten().collect::<Vec<_>>(),
        "cheese": cheese(lab),
        "data": data(lab),
    })
}

/// Failles : joueurs mortels (profil neuf, Normal) qui ne font qu'une chose. Duree de vie et ennemis vaincus, a cote de
/// ceux de vrais niveaux de jeu.
fn cheese(lab: &Lab) -> Value {
    let kinds: Vec<Kind> = HUMANS.iter().chain(&ODD).copied().collect();
    let maps = ["hyrule_field", "desert", "swamp", "pyramid"];
    let n = lab.seeds.0;
    let jobs: Vec<(usize, usize, u64)> = (0..kinds.len()).flat_map(|k| (0..maps.len()).flat_map(move |m| (1..=n).map(move |s| (k, m, s)))).collect();
    let (mods, locked) = lab.progress(0.0, 1);
    let runs = par(&jobs, |&(k, m, seed)| {
        let p = Play { map: maps[m].into(), character: "link".into(), seed, kind: kinds[k], mods: mods.clone(), locked: locked.clone(), minutes: 12.0, want: vec![] };
        let t = play(lab, &lab.c, &p).trace;
        (t.secs, t.kills * t.secs / 60.0, t.won)
    });
    let per = n as usize;
    json!(jobs
        .chunks(per)
        .zip(runs.chunks(per))
        .map(|(j, r)| {
            let mean = |f: &dyn Fn(&(f32, f32, bool)) -> f32| short((r.iter().map(f).sum::<f32>() / per as f32) as f64);
            json!({ "pilot": kinds[j[0].0].name(), "map": maps[j[0].1], "secs": mean(&|r| r.0), "kills": mean(&|r| r.1), "won": r.iter().filter(|r| r.2).count(), "runs": per })
        })
        .collect::<Vec<_>>())
}

/// Relecture des donnees : ce qui est ecrit mais ne sert pas, ou se contredit.
fn data(lab: &Lab) -> Vec<String> {
    let c = &lab.full;
    let mut out = vec![];
    // ennemis qu'aucun stage ni aucune regle n'appelle
    let mut used: BTreeSet<&str> = [&c.rules.bomb_enemy, &c.rules.thief.enemy, &c.rules.encounter.enemy, &c.rules.cave.enemy, &c.rules.hyu.enemy, ].into_iter().chain(c.rules.guests.list.keys()).map(|s| s.as_str()).collect();
    for m in c.maps.values() {
        used.extend(m.roles.values().map(|e| e.as_str()));
        used.extend(m.waves.iter().map(|w| w.enemy.as_str()));
        used.extend(m.bursts.iter().map(|b| b.enemy.as_str()));
        used.extend(m.elites.iter().map(|e| e.enemy.as_str()));
        used.extend(m.boss.iter().chain(&m.final_boss).map(|b| b.enemy.as_str()));
    }
    for e in &c.enemies {
        if let Behavior::Boss { actions } = &e.behavior {
            used.extend(actions.iter().filter_map(|a| if let BossAction::Summon { enemy, .. } = a { Some(enemy.as_str()) } else { None }));
        }
        used.extend(e.split.iter().flat_map(|s| std::iter::once(&s.enemy).chain(&s.other)).chain(e.turns.as_ref().map(|t| &t.1)).map(|s| s.as_str()));
    }
    let rush = c.maps.get(crate::stages::RUSH).map(|m| format!("{:?}", m.rush)).unwrap_or_default();
    out.extend(c.enemy_ids.iter().filter(|e| !used.contains(e.as_str()) && !rush.contains(&format!("\"{e}\""))).map(|e| format!("ennemi jamais rencontre : {e}")));
    // table du decor : total de 100, chances positives
    let total: f32 = c.rules.prop_drops.iter().map(|d| d.1).sum();
    if (total - 100.0).abs() > 0.01 || c.rules.prop_drops.iter().any(|d| d.1 < 0.0) {
        out.push(format!("butin du decor : les chances font {total} au lieu de 100"));
    }
    let special: Vec<&(DropDef, f32)> = c.rules.prop_drops.iter().filter(|d| d.0.is_special()).collect();
    if let Some(star) = special.iter().find(|d| d.0 == DropDef::Star) {
        out.extend(special.iter().filter(|d| d.1 < star.1).map(|d| format!("butin du decor : {:?} plus rare que l'etoile", d.0)));
    }
    // stages : de plus en plus durs, vagues dans l'ordre, deux boss
    let mut stages: Vec<(&String, &sim::defs::MapDef)> = c.maps.iter().filter(|(k, m)| m.order > 0 && ![crate::stages::WTF, crate::stages::RUSH].contains(&k.as_str())).collect();
    stages.sort_by_key(|m| m.1.order);
    for s in stages.windows(2) {
        let ((a, x), (b, y)) = (s[0], s[1]);
        for (name, u, v) in [("vie des ennemis", x.enemy_hp, y.enemy_hp), ("degats des ennemis", x.power, y.power)] {
            if v < u {
                out.push(format!("{b} vient apres {a} mais baisse : {name} {v} contre {u}"));
            }
        }
        let boss = |m: &sim::defs::MapDef| m.final_boss.as_ref().and_then(|b| b.hp).unwrap_or(0.0);
        if boss(y) < boss(x) {
            out.push(format!("{b} vient apres {a} mais son boss final a moins de vie ({:.0} contre {:.0})", boss(y), boss(x)));
        }
    }
    for (id, m) in &stages {
        out.extend(m.waves.iter().filter(|w| w.from >= w.to || w.rate.0 < 0.0).map(|w| format!("{id} : vague {} impossible", w.enemy)));
        if m.boss.is_none() || m.final_boss.is_none() {
            out.push(format!("{id} : il manque un boss"));
        }
    }
    // armes : une fusion se fabrique, une arme de base a une fusion
    for (k, d) in c.weapons.iter().enumerate() {
        let id = &c.weapon_ids[k];
        if d.evolved && !c.weapons.iter().any(|b| b.recipes().any(|e| e.into == *id)) {
            out.push(format!("fusion impossible a obtenir : {id}"));
        }
        if !d.evolved && d.recipes().next().is_none() {
            out.push(format!("arme sans fusion : {id}"));
        }
        out.extend(d.levels.iter().enumerate().filter(|l| l.1.is_empty()).map(|(l, _)| format!("{id} : niveau {} sans effet", l + 2)));
    }
    for p in &c.passive_ids {
        if !c.weapons.iter().any(|w| w.recipes().any(|e| e.passive == *p)) {
            out.push(format!("objet passif sans fusion : {p}"));
        }
    }
    out
}
