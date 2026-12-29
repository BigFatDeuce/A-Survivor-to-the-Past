//! Comportements ennemis (poursuite, vol, bonds, flanerie, charge, tir, patrons de boss),
//! separation de la horde, contact avec le joueur et projectiles ennemis.
use crate::arsenal::{EnemyShot, FALL_TIME, SPLIT_TIME};
use crate::defs::{Behavior, BossAction, Content, ShotDef};
use crate::horde::{face_from, ST_ACT, ST_MOVE, ST_REST, ST_WINDUP};
use crate::guest::{Phase, Who};
use crate::spores::{BOSS_SLOW, SLOW};
use crate::world::{Event, World, DT};
use glam::Vec2;

/// Tous les sprites de projectiles ennemis (pour l'affichage).
pub fn collect_shot_sprites(c: &Content) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |s: &ShotDef| {
        if !out.contains(&s.sprite) {
            out.push(s.sprite.clone());
        }
    };
    for e in &c.enemies {
        match &e.behavior {
            Behavior::Shooter { shot, .. } => add(shot),
            Behavior::Boss { actions } => {
                for a in actions {
                    if let Some(shot) = a.shot() {
                        add(shot);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// 1.4.1 : rayon de la boule du fleau.
pub const FLAIL_BALL: f32 = 7.0;

/// 1.4.1 : boule du fleau par rapport au boss, `t` secondes apres le debut du moulinet : la chaine
/// se deroule pendant la premiere demi-seconde.
pub fn flail_offset(t: f32, radius: f32, spin: f32) -> Vec2 {
    let reach = radius * (t / 0.5).clamp(0.25, 1.0);
    Vec2::from_angle(t * spin - std::f32::consts::FRAC_PI_2) * reach - Vec2::new(0.0, 10.0)
}

impl World {
    /// 1.4.1 : boule du fleau de l'ennemi `i` (position au sol) pendant son moulinet.
    pub fn flail_ball(&self, i: usize) -> Option<Vec2> {
        let h = &self.horde;
        let Behavior::Boss { actions, .. } = &self.content.enemies[h.kind[i] as usize].behavior else { return None };
        match actions.get(h.step[i] as usize % actions.len().max(1)) {
            Some(BossAction::Flail { time, radius, spin, .. }) if h.state[i] == ST_ACT => Some(h.pos[i] + flail_offset(time - h.timer[i], *radius, *spin)),
            _ => None,
        }
    }

    /// Action de boss en cours de l'ennemi `i`, une fois l'annonce passee.
    fn acting(&self, i: usize) -> Option<&BossAction> {
        let h = &self.horde;
        let Behavior::Boss { actions, .. } = &self.content.enemies[h.kind[i] as usize].behavior else { return None };
        actions.get(h.step[i] as usize % actions.len().max(1)).filter(|_| h.state[i] == ST_ACT && !h.held(i))
    }

    /// 1.6.0 : boss qui va se teleporter : la place ou il va reapparaitre, et ou en est l'annonce (0 a 1).
    pub fn landing(&self, i: usize) -> Option<(Vec2, f32)> {
        let h = &self.horde;
        let Behavior::Boss { actions, .. } = &self.content.enemies[h.kind[i] as usize].behavior else { return None };
        match actions.get(h.step[i] as usize % actions.len().max(1)) {
            Some(BossAction::Teleport { windup, .. }) if h.state[i] == ST_WINDUP => Some((h.vel[i], (1.0 - h.timer[i] / windup.max(0.05)).clamp(0.0, 1.0))),
            _ => None,
        }
    }

    /// 1.6.0 : portee de ce qu'il aspire.
    pub fn inhaling(&self, i: usize) -> Option<f32> {
        match self.acting(i) {
            Some(BossAction::Inhale { radius, .. }) => Some(*radius),
            _ => None,
        }
    }

    /// 1.6.0 : portee de l'electricite qui court autour de lui.
    pub fn shocking(&self, i: usize) -> Option<f32> {
        match self.acting(i) {
            Some(BossAction::Shock { radius, .. }) => Some(*radius),
            _ => None,
        }
    }

    /// 1.6.0 : il souffle ou il aspire : gueule ouverte.
    pub fn wide_open(&self, i: usize) -> bool {
        matches!(self.acting(i), Some(BossAction::Inhale { .. } | BossAction::Breath { .. }))
    }

    /// 1.4.1 : ennemi sous terre (Lanmola enfoui).
    #[inline]
    pub fn buried(&self, i: usize) -> bool {
        self.horde.z[i] < 0.0
    }
}

/// Tir demande pendant la mise a jour de la horde (applique ensuite).
struct ShotRequest {
    from: Vec2,
    at: Vec2,
    kind: u16,
    /// Action de boss (sinon le tir du comportement Shooter).
    boss_step: Option<u8>,
    power: f32,
    /// Dans les spores : un tir sur deux part de travers.
    blind: bool,
    /// Sens de son dessin (place de sa gueule).
    face: u8,
}

impl World {
    pub(crate) fn update_horde(&mut self) {
        let n = self.horde.len();
        self.accel.resize(n, Vec2::ZERO);
        // joueurs : chaque ennemi poursuit le plus proche des joueurs debout (solo : le joueur)
        let targets = self.targets();
        let slower = self.content.rules.shooter_cooldown;
        let t = self.time;
        // plus gros coup recu par chaque joueur ; ceux des ennemis aveugles par les spores a part
        let mut contact = [vec![None::<f32>; targets.len()], vec![None; targets.len()]];
        let mut shots: Vec<ShotRequest> = Vec::new();
        let mut summons: Vec<(u16, Vec2, u32, u8)> = Vec::new();
        let mut windups: Vec<(Vec2, u16)> = Vec::new();
        let mut slams: Vec<(Vec2, f32, f32, bool)> = Vec::new();
        let mut teleports: Vec<(Vec2, Vec2, u16)> = Vec::new();
        let mut digs: Vec<(Vec2, u16, bool)> = Vec::new();
        let mut pulls: Vec<(Vec2, f32, f32)> = Vec::new();
        let tempo = self.mods.boss_tempo.max(0.1);
        // 1.4.1 : boss de fin de stage plus rapide, avec ses morceaux (tete de Blind, yeux de Kholdstare)
        let fast: Vec<u32> = match self.final_uid {
            Some(u) => std::iter::once(u).chain(self.splits.iter().filter(|s| s.0 == u).flat_map(|s| s.1.iter().copied())).collect(),
            None => Vec::new(),
        };
        let final_speed = self.content.rules.final_boss_speed;
        // ceux qui gardent un boss (mains de Mazaal, yeux de Vaati) : leur place, de chaque cote ou en cercle
        let homes: Vec<(u32, Vec2)> = self.splits.iter().filter_map(|(boss, kids)| {
            let b = (0..self.horde.len()).find(|&j| self.horde.uid[j] == *boss)?;
            let sp = self.content.enemies[self.horde.kind[b] as usize].split.as_ref()?;
            (sp.orbit > 0.0 || sp.other.is_some()).then_some((self.horde.pos[b], kids, sp.orbit))
        }).flat_map(|(at, kids, orbit)| {
            let n = kids.len() as f32;
            kids.iter().enumerate().map(move |(k, &u)| {
                let side = if k % 2 == 0 { -crate::world::HAND } else { crate::world::HAND };
                let (sin, cos) = libm::sincosf(t * 0.9 + k as f32 / n * std::f32::consts::TAU);
                (u, at + if orbit > 0.0 { Vec2::new(cos * orbit, sin * orbit * 0.8) } else { Vec2::new(side, 8.0) })
            })
        }).collect();
        // 1.5.2 : mini-boss qui arrive, change de phase ou s'en va : il ne blesse personne ; le Gardien ne bouge jamais
        let rooted = self.guest.filter(|k| k.who == Who::Guardian).map(|k| k.uid);
        // ni la foule ni les coups ne le deplacent : il marcherait a reculons
        let steady = self.guest.map(|k| k.uid);
        let harmless = self.guest.filter(|k| !matches!(k.phase, Phase::First | Phase::Second)).map(|k| k.uid);
        {
            let h = &mut self.horde;
            let grid = &self.grid;
            let defs = &self.content.enemies;
            for i in 0..n {
                if h.hp[i] <= 0.0 {
                    self.accel[i] = Vec2::ZERO;
                    continue;
                }
                let kind = h.kind[i];
                let def = &defs[kind as usize];
                let x = h.pos[i];
                let pp = nearest(&targets, x).pos;
                let to = pp - x;
                let dist = to.length().max(0.001);
                let dirp = to / dist;
                h.hurt[i] += DT;
                let held = h.held(i);
                let blind = h.spore[i].0 > 0.0;
                let ph = (h.seed[i] & 1023) as f32 * 0.00614;
                let mut want = if held {
                    Vec2::ZERO
                } else {
                    match &def.behavior {
                        Behavior::Chase => dirp * def.speed,
                        Behavior::Flutter { amp, freq } => {
                            let a = libm::sinf(t * freq + ph) * amp;
                            let (s, c) = libm::sincosf(a);
                            h.z[i] = 10.0 + libm::sinf(t * freq * 2.0 + ph) * 3.0;
                            Vec2::new(dirp.x * c - dirp.y * s, dirp.x * s + dirp.y * c) * def.speed
                        }
                        Behavior::Hop { rest, jump, speed } => {
                            h.timer[i] += DT;
                            let cycle = rest + jump;
                            if h.timer[i] >= cycle {
                                h.timer[i] -= cycle;
                            }
                            if h.timer[i] < *rest {
                                h.z[i] = 0.0;
                                h.vel[i] = dirp;
                                Vec2::ZERO
                            } else {
                                let u = (h.timer[i] - rest) / jump;
                                h.z[i] = 4.0 * u * (1.0 - u) * 14.0;
                                h.vel[i] * *speed
                            }
                        }
                        Behavior::Flee { rest, jump, speed, range } => {
                            h.timer[i] += DT;
                            let cycle = rest + jump;
                            if h.timer[i] >= cycle {
                                h.timer[i] -= cycle;
                            }
                            if h.timer[i] < *rest {
                                h.z[i] = 0.0;
                                // direction du prochain bond : loin du joueur, avec un ecart qui change
                                let side = Vec2::from_angle(libm::sinf(t * 0.9 + ph * 5.0) * 0.9);
                                let away = -dirp;
                                let rot = Vec2::new(away.x * side.x - away.y * side.y, away.x * side.y + away.y * side.x);
                                h.vel[i] = if dist < *range { rot } else { Vec2::from_angle(ph * 6.0 + t * 0.4) };
                                Vec2::ZERO
                            } else {
                                let u = (h.timer[i] - rest) / jump;
                                h.z[i] = 4.0 * u * (1.0 - u) * 12.0;
                                let sp = if dist < *range { *speed } else { *speed * 0.35 };
                                h.vel[i] * sp
                            }
                        }
                        Behavior::Wander { turn } => {
                            let a = ph * 6.0 + libm::sinf(t * 0.55 + ph) * turn + libm::sinf(t * 1.3 + ph * 3.0) * turn * 0.5;
                            let drift = Vec2::from_angle(a);
                            (dirp * 0.55 + drift * 0.6).normalize_or(dirp) * def.speed
                        }
                        Behavior::Charger { range, windup, speed, time, rest } => {
                            h.timer[i] -= DT;
                            match h.state[i] {
                                ST_WINDUP => {
                                    if h.timer[i] <= 0.0 {
                                        h.state[i] = ST_ACT;
                                        h.timer[i] = *time;
                                        h.vel[i] = dirp;
                                    }
                                    Vec2::ZERO
                                }
                                ST_ACT => {
                                    if h.timer[i] <= 0.0 {
                                        h.state[i] = ST_REST;
                                        h.timer[i] = *rest;
                                    }
                                    h.vel[i] * *speed
                                }
                                ST_REST => {
                                    if h.timer[i] <= 0.0 {
                                        h.state[i] = ST_MOVE;
                                    }
                                    dirp * def.speed * 0.3
                                }
                                _ => {
                                    if dist < *range && h.timer[i] <= 0.0 {
                                        h.state[i] = ST_WINDUP;
                                        h.timer[i] = *windup;
                                        windups.push((x, kind));
                                    }
                                    dirp * def.speed
                                }
                            }
                        }
                        Behavior::Shooter { range, keep, cooldown, windup, .. } => {
                            h.timer[i] -= DT;
                            match h.state[i] {
                                ST_WINDUP => {
                                    if h.timer[i] <= 0.0 {
                                        h.state[i] = ST_MOVE;
                                        let slow = if def.boss { 1.0 } else { slower };
                                        h.timer[i] = cooldown * slow * (0.8 + (h.seed[i] % 41) as f32 / 100.0);
                                        shots.push(ShotRequest { from: x, at: pp, kind, boss_step: None, power: h.power[i], blind, face: h.face[i] });
                                    }
                                    Vec2::ZERO
                                }
                                _ => {
                                    if dist < *range && h.timer[i] <= 0.0 {
                                        h.state[i] = ST_WINDUP;
                                        h.timer[i] = *windup;
                                    }
                                    if dist > *keep {
                                        dirp * def.speed
                                    } else if dist < keep * 0.65 {
                                        -dirp * def.speed * 0.6
                                    } else {
                                        // tourne autour du joueur
                                        let side = if h.seed[i] & 1 == 0 { 1.0 } else { -1.0 };
                                        dirp.perp() * side * def.speed * 0.5
                                    }
                                }
                            }
                        }
                        Behavior::Guided => h.vel[i],
                        Behavior::Boss { actions, .. } => {
                            if actions.is_empty() {
                                dirp * def.speed
                            } else {
                                let step = h.step[i] as usize % actions.len();
                                h.timer[i] -= DT;
                                let mut next = false;
                                let v = match &actions[step] {
                                    BossAction::Walk(secs) => {
                                        if h.state[i] == ST_MOVE {
                                            h.state[i] = ST_ACT;
                                            // 1.4.1 : marche entre deux attaques plus courte aux difficultes hautes
                                            h.timer[i] = *secs / tempo;
                                        }
                                        if h.timer[i] <= 0.0 {
                                            next = true;
                                        }
                                        // rattrape le joueur s'il est loin
                                        let catch = if dist > 220.0 { 2.5 } else { 1.0 };
                                        dirp * def.speed * catch
                                    }
                                    BossAction::Charge { windup, speed, time } => match h.state[i] {
                                        ST_MOVE => {
                                            h.state[i] = ST_WINDUP;
                                            h.timer[i] = *windup;
                                            windups.push((x, kind));
                                            Vec2::ZERO
                                        }
                                        ST_WINDUP => {
                                            if h.timer[i] <= 0.0 {
                                                h.state[i] = ST_ACT;
                                                h.timer[i] = *time;
                                                h.vel[i] = dirp;
                                            }
                                            Vec2::ZERO
                                        }
                                        _ => {
                                            if h.timer[i] <= 0.0 {
                                                next = true;
                                            }
                                            h.vel[i] * *speed
                                        }
                                    },
                                    BossAction::Throw { windup, .. } => match h.state[i] {
                                        ST_MOVE => {
                                            h.state[i] = ST_WINDUP;
                                            h.timer[i] = *windup;
                                            windups.push((x, kind));
                                            Vec2::ZERO
                                        }
                                        _ => {
                                            if h.timer[i] <= 0.0 {
                                                shots.push(ShotRequest { from: x, at: pp, kind, boss_step: Some(step as u8), power: h.power[i], blind, face: h.face[i] });
                                                next = true;
                                            }
                                            Vec2::ZERO
                                        }
                                    },
                                    BossAction::Summon { count, .. } => {
                                        summons.push((kind, x, *count, step as u8));
                                        next = true;
                                        Vec2::ZERO
                                    }
                                    BossAction::Leap { windup, time, radius, damage } => match h.state[i] {
                                        ST_MOVE => {
                                            h.state[i] = ST_WINDUP;
                                            h.timer[i] = *windup;
                                            windups.push((x, kind));
                                            Vec2::ZERO
                                        }
                                        ST_WINDUP => {
                                            if h.timer[i] <= 0.0 {
                                                // vise la ou le joueur se trouve, sans le depasser de trop
                                                h.state[i] = ST_ACT;
                                                h.timer[i] = *time;
                                                h.vel[i] = to.clamp_length_max(260.0) / time.max(0.05);
                                            }
                                            Vec2::ZERO
                                        }
                                        _ => {
                                            let u = 1.0 - (h.timer[i] / time.max(0.05)).clamp(0.0, 1.0);
                                            h.z[i] = 4.0 * u * (1.0 - u) * 40.0;
                                            if h.timer[i] <= 0.0 {
                                                h.z[i] = 0.0;
                                                slams.push((x, *radius, damage * h.power[i], blind));
                                                next = true;
                                                Vec2::ZERO
                                            } else {
                                                h.vel[i]
                                            }
                                        }
                                    },
                                    // 1.4.1 : sous terre, z < 0 : ni touche ni touchable (absent de la grille)
                                    BossAction::Burrow { windup, time, speed, still } => match h.state[i] {
                                        ST_MOVE => {
                                            h.state[i] = ST_WINDUP;
                                            h.timer[i] = *windup;
                                            windups.push((x, kind));
                                            Vec2::ZERO
                                        }
                                        ST_WINDUP => {
                                            if h.timer[i] <= 0.0 {
                                                h.state[i] = ST_ACT;
                                                h.timer[i] = *time + *still;
                                                h.z[i] = -1.0;
                                                digs.push((x, kind, true));
                                            }
                                            Vec2::ZERO
                                        }
                                        _ => {
                                            if h.timer[i] <= 0.0 {
                                                h.z[i] = 0.0;
                                                digs.push((x, kind, false));
                                                slams.push((x, h.radius[i] * 2.0, def.damage * h.power[i], blind));
                                                next = true;
                                            }
                                            if h.timer[i] > *still { dirp * *speed } else { Vec2::ZERO }
                                        }
                                    },
                                    BossAction::Flail { windup, time, radius, damage, spin } => match h.state[i] {
                                        ST_MOVE => {
                                            h.state[i] = ST_WINDUP;
                                            h.timer[i] = *windup;
                                            windups.push((x, kind));
                                            Vec2::ZERO
                                        }
                                        ST_WINDUP => {
                                            if h.timer[i] <= 0.0 {
                                                h.state[i] = ST_ACT;
                                                h.timer[i] = *time;
                                            }
                                            Vec2::ZERO
                                        }
                                        _ => {
                                            let ball = x + flail_offset(*time - h.timer[i], *radius, *spin);
                                            let dmg = damage * h.power[i];
                                            let contact = &mut contact[blind as usize];
                                            for (k, tg) in targets.iter().enumerate() {
                                                if tg.can_hurt && (tg.pos - ball).length() < tg.radius + FLAIL_BALL && contact[k].is_none_or(|d| dmg > d) {
                                                    contact[k] = Some(dmg);
                                                }
                                            }
                                            if h.timer[i] <= 0.0 {
                                                next = true;
                                            }
                                            dirp * def.speed * 0.4
                                        }
                                    },
                                    BossAction::Rest(secs) => {
                                        if h.state[i] != ST_REST {
                                            h.state[i] = ST_REST;
                                            h.timer[i] = *secs;
                                        } else if h.timer[i] <= 0.0 {
                                            next = true;
                                        }
                                        Vec2::ZERO
                                    }
                                    BossAction::Breath { windup, time, .. } | BossAction::Inhale { windup, time, .. } | BossAction::Shock { windup, time, .. } => match h.state[i] {
                                        ST_MOVE => {
                                            h.state[i] = ST_WINDUP;
                                            h.timer[i] = *windup;
                                            windups.push((x, kind));
                                            Vec2::ZERO
                                        }
                                        ST_WINDUP => {
                                            if h.timer[i] <= 0.0 {
                                                h.state[i] = ST_ACT;
                                                h.timer[i] = *time;
                                                h.vel[i] = dirp;
                                            }
                                            Vec2::ZERO
                                        }
                                        _ => {
                                            if h.timer[i] <= 0.0 {
                                                next = true;
                                            }
                                            match &actions[step] {
                                                BossAction::Breath { time, shots: n, sweep, .. } => {
                                                    // le tir `k` part quand on passe k / n du souffle
                                                    let n = (*n).max(1) as f32;
                                                    let at = |left: f32| ((1.0 - left / time.max(0.05)) * n).clamp(0.0, n);
                                                    let (now, was) = (at(h.timer[i]), at(h.timer[i] + DT));
                                                    if now.ceil() > was.ceil() || was == 0.0 {
                                                        let a = (sweep * (was.ceil() / (n - 1.0).max(1.0) - 0.5)).to_radians();
                                                        let to = Vec2::new(libm::cosf(a), libm::sinf(a)).rotate(h.vel[i]);
                                                        shots.push(ShotRequest { from: x, at: x + to * 600.0, kind, boss_step: Some(step as u8), power: h.power[i], blind, face: h.face[i] });
                                                    }
                                                    Vec2::ZERO
                                                }
                                                BossAction::Inhale { pull, radius, .. } => {
                                                    pulls.push((x, *pull, *radius));
                                                    Vec2::ZERO
                                                }
                                                BossAction::Shock { radius, damage, .. } => {
                                                    let dmg = damage * h.power[i];
                                                    let contact = &mut contact[blind as usize];
                                                    for (k, tg) in targets.iter().enumerate() {
                                                        if tg.can_hurt && (tg.pos - x).length() < radius + tg.radius * 0.5 && contact[k].is_none_or(|d| dmg > d) {
                                                            contact[k] = Some(dmg);
                                                        }
                                                    }
                                                    dirp * def.speed * 0.7
                                                }
                                                _ => Vec2::ZERO,
                                            }
                                        }
                                    },
                                    BossAction::Teleport { windup, range } => match h.state[i] {
                                        ST_MOVE => {
                                            // 1.6.0 : la place est choisie des l'annonce, pour la montrer au sol (`landing`)
                                            let a = libm::sinf(t * 1.7 + ph * 5.0) * std::f32::consts::PI + libm::atan2f(dirp.y, dirp.x);
                                            h.vel[i] = pp + Vec2::from_angle(a + std::f32::consts::PI) * *range;
                                            h.state[i] = ST_WINDUP;
                                            h.timer[i] = *windup;
                                            windups.push((x, kind));
                                            Vec2::ZERO
                                        }
                                        _ => {
                                            if h.timer[i] <= 0.0 {
                                                let dest = std::mem::take(&mut h.vel[i]);
                                                teleports.push((x, dest, kind));
                                                h.pos[i] = dest;
                                                h.prev[i] = dest;
                                                next = true;
                                            }
                                            Vec2::ZERO
                                        }
                                    },
                                };
                                if next {
                                    h.step[i] = ((step + 1) % actions.len()) as u8;
                                    h.state[i] = ST_MOVE;
                                    h.timer[i] = 0.0;
                                }
                                v
                            }
                        }
                    }
                };
                // une main sans coup en cours revient a sa place, a cote du boss
                let idle = matches!(h.state[i], ST_MOVE | ST_REST)
                    || matches!(&def.behavior, Behavior::Boss { actions } if matches!(actions[h.step[i] as usize % actions.len()], BossAction::Walk(_)));
                if !held && !homes.is_empty() && idle {
                    if let Some((_, home)) = homes.iter().find(|m| m.0 == h.uid[i]) {
                        let back = *home - x;
                        // il les a laisses loin derriere (Vaati se teleporte)
                        want = (back * 3.0).clamp_length_max(if back.length() > 190.0 { 520.0 } else { 170.0 });
                    }
                }
                want *= self.mods.enemy_speed;
                if fast.contains(&h.uid[i]) {
                    want *= final_speed;
                }
                if blind {
                    want *= if def.boss { BOSS_SLOW } else { SLOW };
                }
                if steady == Some(h.uid[i]) {
                    h.knock[i] = Vec2::ZERO;
                }
                // sonne par un coup : ralenti
                let kl = h.knock[i].length();
                if kl > 25.0 {
                    want *= 0.15;
                }
                let mut a = want + h.knock[i];
                // separation (les volants l'ignorent)
                if !def.flying {
                    let r = h.radius[i];
                    let (cx, cy) = grid.coords(x);
                    let mut checked = 0;
                    'outer: for oy in -1..=1 {
                        for ox in -1..=1 {
                            let (nx, ny) = (cx + ox, cy + oy);
                            if nx < 0 || ny < 0 || nx >= grid.w || ny >= grid.h {
                                continue;
                            }
                            for &j in grid.cell(nx, ny) {
                                let j = j as usize;
                                if j == i {
                                    continue;
                                }
                                let s = x - h.pos[j];
                                let sep = r + h.radius[j];
                                let d2 = s.length_squared();
                                if d2 < sep * sep && d2 > 1e-4 {
                                    let d = d2.sqrt();
                                    // le boss pousse sans etre pousse
                                    let w = if steady == Some(h.uid[i]) { 0.0 } else if def.boss { 0.1 } else { 11.0 };
                                    a += s * ((sep - d) * w / d);
                                }
                                checked += 1;
                                if checked >= 28 {
                                    break 'outer;
                                }
                            }
                        }
                    }
                }
                self.accel[i] = a;
                // 1.6.0 : un mini-boss qui frappe regarde ou son coup part (`duel`), pas ou le joueur s'est sauve
                if !held && !(steady == Some(h.uid[i]) && matches!(h.state[i], ST_WINDUP | ST_ACT)) {
                    let look = if h.state[i] == ST_WINDUP || want.length_squared() < 1.0 { dirp } else { want };
                    h.face[i] = face_from(look, h.face[i]);
                }
                // contact avec les joueurs ; les volants (Keese, vautours, Bari) planent a hauteur de tete :
                // leur altitude est visuelle, ils touchent toujours (avant 1.1.1, jamais : z >= 7)
                let low = (h.z[i] >= 0.0 && h.z[i] < 6.0) || matches!(def.behavior, Behavior::Flutter { .. });
                if low && h.freeze[i] <= 0.0 && harmless != Some(h.uid[i]) && !(def.daze > 0.0 && h.stun[i] > 0.0) && !(def.boss && h.state[i] == ST_REST) {
                    let dmg = def.damage * h.power[i];
                    let contact = &mut contact[blind as usize];
                    for (k, tg) in targets.iter().enumerate() {
                        // le Gardien : son corps, pas ses pattes
                        let rr = tg.radius + h.radius[i] * if rooted == Some(h.uid[i]) { 0.5 } else { 0.75 };
                        if tg.can_hurt && dmg > 0.0 && (tg.pos - x).length().max(0.001) < rr && contact[k].is_none_or(|d| dmg > d) {
                            contact[k] = Some(dmg);
                        }
                    }
                }
            }
            let props = &self.map.props;
            let solid = props.iter().any(|p| p.solid);
            for i in 0..n {
                if rooted == Some(h.uid[i]) {
                    h.knock[i] = Vec2::ZERO;
                    continue;
                }
                h.pos[i] += self.accel[i] * DT;
                h.knock[i] *= 0.84;
                if solid {
                    let def = &defs[h.kind[i] as usize];
                    // les volants passent au-dessus, les boss renversent tout
                    if !def.flying && !def.boss && steady != Some(h.uid[i]) {
                        let side = if h.seed[i] & 2 == 0 { 1.0 } else { -1.0 };
                        let pp = nearest(&targets, h.pos[i]).pos;
                        h.pos[i] = crate::props::resolve(props, self.prop_seed, h.pos[i], h.radius[i] * 0.8, pp - h.pos[i], side);
                    }
                }
            }
        }
        for (pos, kind) in windups {
            self.events.push(Event::Windup { pos, kind });
        }
        for s in shots {
            self.enemy_fire(s);
        }
        for (kind, at, count, step) in summons {
            self.boss_summon(kind, at, count, step);
        }
        for (pos, radius, damage, blind) in slams {
            self.events.push(Event::BossSlam { pos, radius });
            let contact = &mut contact[blind as usize];
            for (k, tg) in targets.iter().enumerate() {
                if tg.can_hurt && (tg.pos - pos).length() < radius + tg.radius && !tg.dashing {
                    contact[k] = Some(contact[k].unwrap_or(0.0).max(damage));
                }
            }
        }
        for (at, pull, radius) in pulls {
            for tg in &targets {
                let to = at - tg.pos;
                let far = to.length();
                if tg.alive && !tg.dashing && far < radius && far > 14.0 {
                    self.front(tg.slot);
                    self.player.pos += to / far * pull * (1.0 - 0.5 * far / radius) * DT;
                }
            }
            self.front(targets.first().map_or(0, |t| t.slot));
        }
        for (from, to, kind) in teleports {
            self.events.push(Event::Teleport { from, to, kind });
        }
        for (pos, kind, down) in digs {
            self.events.push(Event::Burrow { pos, kind, down });
        }
        // un coup sur passe d'abord ; sinon celui d'un aveugle, une fois sur deux
        let [mut contact, blind] = contact;
        for (k, d) in blind.into_iter().enumerate() {
            if d.is_some() && contact[k].is_none() && !self.half_blind(targets[k].slot) {
                contact[k] = d;
            }
        }
        self.hurt_targets(&targets, &contact);
    }

    /// Joueurs dans l'ordre des places, pour les ennemis.
    pub(crate) fn targets(&self) -> Vec<Target> {
        let mut v: Vec<Target> = std::iter::once(&self.player)
            .chain(self.others.iter().map(|h| &h.player))
            // coop : un joueur qui choisit (protege) n'est ni vise ni touche
            .map(|p| {
                let alive = p.alive && !p.shielded();
                Target { slot: p.slot, pos: p.pos, radius: p.radius, alive, can_hurt: alive && p.invuln <= 0.0 && !p.god && p.star <= 0.0, dashing: p.dashing() }
            })
            .collect();
        v.sort_by_key(|t| t.slot);
        v
    }

    /// Degats aux joueurs touches (chacun au premier plan a son tour, puis retour a l'ordre commun).
    fn hurt_targets(&mut self, targets: &[Target], dmg: &[Option<f32>]) {
        for (tg, d) in targets.iter().zip(dmg) {
            if let Some(d) = *d {
                self.front(tg.slot);
                self.hurt_player(d);
            }
        }
        self.front(targets.first().map_or(0, |t| t.slot));
    }

    fn shot_def(&self, kind: u16, boss_step: Option<u8>) -> Option<ShotDef> {
        match &self.content.enemies[kind as usize].behavior {
            Behavior::Shooter { shot, .. } => Some(shot.clone()),
            Behavior::Boss { actions, .. } => match boss_step.and_then(|s| actions.get(s as usize)) {
                Some(a) => a.shot().cloned(),
                _ => None,
            },
            _ => None,
        }
    }

    fn enemy_fire(&mut self, mut r: ShotRequest) {
        let Some(shot) = self.shot_def(r.kind, r.boss_step) else { return };
        // aveugle par les spores : une fois sur deux, il vise franchement a cote
        if r.blind && self.rng.chance(0.5) {
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            r.at = r.from + Vec2::from_angle(self.rng.range(0.6, 1.2) * side).rotate(r.at - r.from);
        }
        let sprite = self.shot_sprites.iter().position(|s| *s == shot.sprite).unwrap_or(0) as u16;
        let from = match shot.muzzle {
            Some((dx, dy, reach)) => r.from + Vec2::new(dx, dy) + (r.at - r.from).normalize_or(Vec2::Y) * reach,
            None => r.from - Vec2::new(0.0, 8.0),
        };
        // 1.6.0 : gros boss a gueule (Gleerok, Octorok) : le tir vise en sort ; un joueur plus pres que la gueule est vise depuis le corps
        let mouth = self.content.enemies[r.kind as usize].mouth.filter(|_| !shot.ring && !shot.lob).map(|m| match r.face {
            crate::horde::FACE_DOWN => r.from + Vec2::from(m[0]),
            crate::horde::FACE_UP => r.from + Vec2::from(m[2]),
            f => r.from + Vec2::new(if f == crate::horde::FACE_LEFT { -m[1].0 } else { m[1].0 }, m[1].1),
        });
        let body = r.at - Vec2::new(0.0, 6.0) - from;
        let (from, base) = match mouth {
            Some(m) => {
                let to = r.at - Vec2::new(0.0, 6.0) - m;
                (m, if to.dot(body) > 0.0 && to.length() > 24.0 { to } else { body })
            }
            None => (from, body),
        };
        let base = base.normalize_or(Vec2::Y);
        let n = shot.count.max(1);
        let spread = if shot.ring { std::f32::consts::TAU / n as f32 } else { shot.spread.to_radians() };
        // tirs un peu plus lents que les valeurs de enemies.ron (lisibilite), zone de contact
        // un peu plus petite que le sprite (regle shot_hitbox)
        let speed = shot.speed * self.content.rules.shot_speed;
        let boss = matches!(self.content.enemies[r.kind as usize].behavior, Behavior::Boss { .. });
        let hit = match self.shot_hit.get(sprite as usize).copied().filter(|&v| v > 0.0) {
            Some(v) => v * self.content.rules.shot_hitbox,
            None => shot.radius * self.content.rules.shot_hitbox,
        };
        // 1.4.1 : glace qui tombe, eclairs : le premier impact sur le joueur, les autres autour
        if shot.fall > 0.0 || shot.bolt {
            let scatter = shot.fall.max(1.0);
            for k in 0..n {
                let target = if k == 0 { r.at } else { r.at + self.rng.dir() * self.rng.range(scatter * 0.35, scatter) };
                self.shots.push(EnemyShot {
                    pos: target,
                    prev: target,
                    damage: shot.damage * r.power,
                    radius: shot.radius,
                    life: FALL_TIME + k as f32 * 0.12,
                    sprite,
                    lob: true,
                    flight: FALL_TIME + k as f32 * 0.12,
                    start: target,
                    target,
                    fall: !shot.bolt,
                    bolt: shot.bolt,
                    boss,
                    ..Default::default()
                });
            }
            self.events.push(Event::EnemyShot { pos: r.from, kind: r.kind });
            return;
        }
        for k in 0..n {
            let off = if shot.ring { k as f32 * spread } else { (k as f32 - (n - 1) as f32 * 0.5) * spread };
            let dir = Vec2::from_angle(libm::atan2f(base.y, base.x) + off);
            if shot.lob {
                // bombes : visent la position du joueur (+ dispersion)
                let target = r.at + dir.perp() * off * 40.0 + self.rng.dir() * self.rng.range(0.0, 14.0);
                let flight = ((target - r.from).length() / speed).clamp(0.5, 1.4);
                self.shots.push(EnemyShot {
                    pos: from,
                    prev: from,
                    vel: Vec2::ZERO,
                    damage: shot.damage * r.power,
                    radius: shot.radius,
                    life: flight + 0.55,
                    age: 0.0,
                    sprite,
                    lob: true,
                    z: 0.0,
                    flight,
                    start: r.from,
                    target,
                    dead: false,
                    boss,
                    ..Default::default()
                });
            } else {
                self.shots.push(EnemyShot {
                    pos: from,
                    prev: from,
                    vel: dir * speed,
                    damage: shot.damage * r.power,
                    radius: hit,
                    // 1.4.1 : le trident fait l'aller et le retour ; le feu qui eclate vole peu
                    life: if shot.returns > 0.0 {
                        shot.returns * 2.0 + 0.2
                    } else if shot.split > 0 {
                        SPLIT_TIME
                    } else {
                        4.0
                    },
                    age: 0.0,
                    sprite,
                    lob: false,
                    z: 0.0,
                    flight: 0.0,
                    start: from,
                    target: from,
                    dead: false,
                    turn: shot.returns,
                    split: shot.split.min(32) as u8,
                    boss,
                    ..Default::default()
                });
            }
        }
        self.events.push(Event::EnemyShot { pos: r.from, kind: r.kind });
    }

    fn boss_summon(&mut self, boss_kind: u16, at: Vec2, count: u32, step: u8) {
        let enemy = match &self.content.enemies[boss_kind as usize].behavior {
            Behavior::Boss { actions, .. } => match actions.get(step as usize) {
                Some(BossAction::Summon { enemy, .. }) => Some(enemy.clone()),
                _ => None,
            },
            _ => None,
        };
        let Some(k) = enemy.and_then(|e| self.content.enemy_index(&e)) else { return };
        let a0 = self.rng.f() * std::f32::consts::TAU;
        for j in 0..count {
            let a = a0 + j as f32 / count as f32 * std::f32::consts::TAU;
            self.spawn_enemy(k, at + Vec2::from_angle(a) * 40.0);
        }
        self.events.push(Event::Windup { pos: at, kind: boss_kind });
    }

    pub(crate) fn update_shots(&mut self) {
        let targets = self.targets();
        let mut hurt: Vec<Option<f32>> = vec![None; targets.len()];
        let mut blasts: Vec<(Vec2, f32)> = Vec::new();
        let mut shards: Vec<EnemyShot> = Vec::new();
        let mut hexes: Vec<(Vec2, f32)> = Vec::new();
        for s in self.shots.iter_mut() {
            s.prev = s.pos;
            s.age += DT;
            if s.lob {
                if s.age < s.flight {
                    let u = s.age / s.flight;
                    s.pos = s.start.lerp(s.target, u);
                    // 1.4.1 : la glace tombe droit du ciel, l'eclair frappe d'un coup (z nul)
                    s.z = if s.fall {
                        (1.0 - u) * 150.0
                    } else if s.bolt {
                        0.0
                    } else {
                        4.0 * u * (1.0 - u) * 48.0
                    };
                } else {
                    s.z = 0.0;
                    s.pos = s.target;
                    if s.age >= s.life {
                        s.dead = true;
                        blasts.push((s.pos, s.radius));
                        for (k, tg) in targets.iter().enumerate() {
                            if tg.alive && (tg.pos - s.pos).length() < s.radius + tg.radius {
                                hurt[k] = Some(hurt[k].unwrap_or(0.0).max(s.damage));
                            }
                        }
                    }
                }
            } else {
                if s.turn > 0.0 && s.age >= s.turn {
                    s.vel = -s.vel;
                    s.turn = 0.0;
                }
                if s.homing > 0.0 {
                    let to = nearest(&targets, s.pos).pos - Vec2::new(0.0, 6.0) - s.pos;
                    let turn = s.vel.angle_to(to).clamp(-s.homing * DT, s.homing * DT);
                    if turn.is_finite() {
                        s.vel = Vec2::new(libm::cosf(turn), libm::sinf(turn)).rotate(s.vel);
                    }
                }
                s.pos += s.vel * DT;
                if s.split > 0 && s.age >= s.life && !s.dead {
                    let n = s.split as usize;
                    let a0 = libm::atan2f(s.vel.y, s.vel.x);
                    let v = s.vel.length() * 0.85;
                    for j in 0..n {
                        let dir = Vec2::from_angle(a0 + j as f32 * std::f32::consts::TAU / n as f32);
                        shards.push(EnemyShot { pos: s.pos, prev: s.pos, vel: dir * v, damage: s.damage * 0.6, radius: s.radius * 0.8, life: 3.0, sprite: s.sprite, start: s.pos, target: s.pos, boss: s.boss, ..Default::default() });
                    }
                }
                // le premier joueur touche arrete le tir
                if let Some(k) = targets.iter().position(|tg| tg.alive && (tg.pos - Vec2::new(0.0, 6.0) - s.pos).length() < s.radius + tg.radius) {
                    s.dead = true;
                    hurt[k] = Some(hurt[k].unwrap_or(0.0).max(s.damage));
                }
                if s.age >= s.life {
                    s.dead = true;
                }
                if s.dead && s.magic {
                    hexes.push((s.pos + Vec2::new(0.0, 6.0), s.damage));
                }
            }
        }
        self.shots.retain(|s| !s.dead);
        self.shots.extend(shards);
        for (pos, damage) in hexes {
            self.open_hex(pos, damage);
        }
        for (pos, radius) in blasts {
            self.events.push(Event::ShotBlast { pos, radius });
        }
        // pendant un dash, les tirs ne blessent pas
        let hurt: Vec<Option<f32>> = targets.iter().zip(hurt).map(|(tg, d)| d.filter(|_| !tg.dashing)).collect();
        self.hurt_targets(&targets, &hurt);
    }
}

/// Un joueur vu par les ennemis.
#[derive(Clone, Copy)]
pub(crate) struct Target {
    slot: u8,
    pos: Vec2,
    radius: f32,
    alive: bool,
    can_hurt: bool,
    dashing: bool,
}

/// Joueur debout le plus proche (sinon le premier).
fn nearest(targets: &[Target], at: Vec2) -> Target {
    targets
        .iter()
        .filter(|t| t.alive)
        .min_by(|a, b| (a.pos - at).length_squared().total_cmp(&(b.pos - at).length_squared()))
        .or(targets.first())
        .copied()
        .expect("au moins un joueur")
}

