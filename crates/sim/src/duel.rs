//! 1.5.2 : combats rapproches des mini-boss (`guest`). Shadow Link et Gay Link (plus grand) : coup d'epee, bond, puis le
//! tourbillon en deuxieme phase. Shadow Zelda : feux de Din sur la position du joueur, estoc de pres. Chaque coup s'annonce, sa
//! direction se fige juste avant de partir, et un gros coup laisse le temps de riposter.
use crate::guest::{Act, Guest, Who};
use crate::horde::{face_from, ST_ACT, ST_MOVE, ST_WINDUP};
use crate::world::{Event, World, DT};
use glam::Vec2;

/// Feu de Din : part de Shadow Zelda, eclate ou visait le sort.
#[derive(Clone, Copy, Debug)]
pub struct Blaze {
    pub from: Vec2,
    pub to: Vec2,
    /// Negatif : pas encore parti.
    pub age: f32,
    pub damage: f32,
}

/// Vol d'un feu, son souffle (rayon) et duree de l'explosion a l'ecran.
pub const FLIGHT: f32 = 0.95;
pub const BLAST: f32 = 42.0;
pub const BURST: f32 = 0.6;
/// Portees : coup d'epee, bond, tourbillon (Gay Link : `size` fois plus), estoc de Shadow Zelda (longueur, demi-largeur).
pub const SLASH: f32 = 46.0;
pub const LEAP: f32 = 125.0;
pub const SPIN: f32 = 52.0;
pub const THRUST: (f32, f32) = (56.0, 11.0);

/// Taille des coups.
pub fn size(who: Who) -> f32 {
    if who == Who::GayLink { 1.45 } else { 1.0 }
}

/// Annonce, duree du coup, repos ensuite (s).
pub fn timing(act: Act) -> (f32, f32, f32) {
    match act {
        Act::Slash => (0.45, 0.25, 0.35),
        Act::Lunge => (0.6, 0.3, 0.6),
        Act::Spin => (0.95, 0.75, 1.0),
        Act::Fire => (0.6, 0.4, 0.3),
        Act::Thrust => (0.4, 0.25, 0.4),
        Act::Laser | Act::None => (0.0, 0.0, 0.0),
    }
}

impl World {
    /// Avance vers le joueur jusqu'a `keep`, puis tourne autour de lui.
    fn guest_walks(&mut self, i: usize, k: &Guest, pp: Vec2, keep: f32, pace: f32) {
        let to = pp - self.horde.pos[i];
        let (dir, dist) = (to.normalize_or(Vec2::Y), to.length());
        let pull = ((dist - keep) / 30.0).clamp(-1.0, 1.0);
        let catch = if dist > 230.0 { 2.2 } else { 1.0 };
        let speed = self.content.enemies[self.horde.kind[i] as usize].speed * pace * catch;
        self.horde.vel[i] = (dir * pull + dir.perp() * k.side * (1.0 - pull.abs())).normalize_or_zero() * speed;
    }

    /// Prepare `act` ; vrai quand c'est le moment de choisir une attaque.
    fn guest_ready(&mut self, i: usize, k: &mut Guest) -> bool {
        if k.rest > 0.0 {
            k.rest -= DT;
            if k.rest <= 0.0 {
                k.act = Act::None;
            }
            self.horde.vel[i] = Vec2::ZERO;
            return false;
        }
        k.cd -= DT;
        k.cd <= 0.0
    }

    fn guest_winds(&mut self, i: usize, k: &mut Guest, act: Act, dir: Vec2) {
        (k.act, k.aim) = (act, dir);
        let h = &mut self.horde;
        (h.state[i], h.timer[i]) = (ST_WINDUP, timing(act).0);
        let (pos, kind) = (h.pos[i], h.kind[i]);
        self.events.push(Event::Windup { pos, kind });
    }

    /// Annonce puis coup : vrai a l'image ou il part. La visee suit le joueur, sauf au dernier quart de seconde.
    fn guest_swings(&mut self, i: usize, k: &mut Guest, dir: Vec2, every: f32) -> bool {
        let h = &mut self.horde;
        h.vel[i] = Vec2::ZERO;
        h.timer[i] -= DT;
        if h.state[i] == ST_WINDUP {
            if h.timer[i] > 0.25 {
                k.aim = dir;
            }
            h.face[i] = face_from(k.aim, h.face[i]);
            if h.timer[i] > 0.0 {
                return false;
            }
            (h.state[i], h.timer[i]) = (ST_ACT, timing(k.act).1);
            let pos = h.pos[i];
            self.events.push(Event::GuestStrike { pos, act: k.act });
            return true;
        }
        if h.timer[i] <= 0.0 {
            h.state[i] = ST_MOVE;
            k.rest = timing(k.act).2;
            k.cd = (every - k.rest).max(0.2);
            k.count += 1;
            k.side = if self.rng.chance(0.4) { -k.side } else { k.side };
        }
        false
    }

    pub(crate) fn sword_duel(&mut self, i: usize, k: &mut Guest, pp: Vec2, first: bool) {
        let big = size(k.who);
        let every = self.guest_def.every * if first { 1.0 } else { 0.8 } / self.mods.boss_tempo.max(0.1);
        let x = self.horde.pos[i];
        let (dir, dist) = ((pp - x).normalize_or(Vec2::Y), (pp - x).length());
        if self.horde.state[i] == ST_MOVE {
            self.guest_walks(i, k, pp, 30.0 * big, if first { 1.0 } else { 1.2 });
            if self.guest_ready(i, k) {
                // deuxieme phase : un tourbillon toutes les deux attaques
                if !first && k.count.is_multiple_of(2) && dist < 150.0 {
                    self.guest_winds(i, k, Act::Spin, dir);
                } else if dist < SLASH * big {
                    self.guest_winds(i, k, Act::Slash, dir);
                } else if dist < 190.0 {
                    self.guest_winds(i, k, Act::Lunge, dir);
                }
            }
            return;
        }
        let go = self.guest_swings(i, k, dir, every);
        if self.horde.state[i] != ST_ACT {
            return;
        }
        let (damage, aim) = (self.guest_def.damage * self.horde.power[i], k.aim);
        let front = move |p: Vec2| (p - x).length() < 14.0 * big || (p - x).length() < SLASH * big && (p - x).normalize_or_zero().dot(aim) > 0.4;
        match k.act {
            Act::Slash if go => self.guest_strike(damage, front),
            Act::Lunge => {
                self.horde.vel[i] = aim * LEAP * big.sqrt() / timing(Act::Lunge).1;
                self.guest_strike(damage, move |p| (p - x).length() < 24.0 * big);
                if self.horde.timer[i] <= DT * 2.0 {
                    self.guest_strike(damage, front);
                }
            }
            Act::Spin => {
                self.horde.vel[i] = dir * 95.0;
                self.guest_strike(damage * 1.25, move |p| (p - x).length() < SPIN * big);
            }
            _ => {}
        }
    }

    pub(crate) fn zelda_fights(&mut self, i: usize, k: &mut Guest, pp: Vec2, first: bool) {
        let every = self.guest_def.every / self.mods.boss_tempo.max(0.1);
        let x = self.horde.pos[i];
        let (dir, dist) = ((pp - x).normalize_or(Vec2::Y), (pp - x).length());
        if self.horde.state[i] == ST_MOVE {
            self.guest_walks(i, k, pp, 96.0, if first { 1.0 } else { 1.15 });
            if self.guest_ready(i, k) {
                if dist < 48.0 {
                    self.guest_winds(i, k, Act::Thrust, dir);
                } else if dist < 240.0 {
                    self.guest_winds(i, k, Act::Fire, dir);
                }
            }
            return;
        }
        if !self.guest_swings(i, k, dir, every) {
            return;
        }
        let (damage, aim) = (self.guest_def.damage * self.horde.power[i], k.aim);
        if k.act == Act::Thrust {
            self.guest_strike(damage, move |p| {
                let along = (p - x).dot(aim);
                along > -8.0 && along < THRUST.0 && (p - x).perp_dot(aim).abs() < THRUST.1 + 4.0
            });
            return;
        }
        // un feu sur le joueur ; en deuxieme phase, deux de plus : devant lui, et de l'autre cote
        let from = x - Vec2::new(0.0, 18.0) + aim * 12.0;
        let ahead = self.player.vel.normalize_or_zero() * 58.0;
        let spots = [pp, pp + ahead + dir.perp() * k.side * 34.0, pp - ahead - dir.perp() * k.side * 50.0];
        for (j, to) in spots.into_iter().enumerate().take(if first { 1 } else { 3 }) {
            self.blazes.push(Blaze { from, to, age: j as f32 * -0.28, damage });
        }
    }

    pub(crate) fn update_blazes(&mut self) {
        let mut burst = Vec::new();
        for b in &mut self.blazes {
            let before = b.age;
            b.age += DT;
            if before < FLIGHT && b.age >= FLIGHT {
                burst.push((b.to, b.damage));
            }
        }
        self.blazes.retain(|b| b.age < FLIGHT + BURST);
        for (pos, damage) in burst {
            self.events.push(Event::BlazeBurst { pos });
            self.guest_strike(damage, |p| (p - pos).length() < BLAST);
        }
    }
}
