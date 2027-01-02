//! 1.5.2 : Kammy Koopa (Mario) : tourne autour du joueur sur son balai, hors d'atteinte des epees. Sa magie laisse un cercle qui
//! blesse au sol. A la moitie de sa vie, elle tombe et se bat a pied : deux fois plus lente, trois sorts en eventail.
//! Arrivee, recompenses et depart : `guest`.
use crate::arsenal::EnemyShot;
use crate::guest::Guest;
use crate::horde::{face_from, ST_ACT, ST_MOVE, ST_WINDUP};
use crate::world::{Event, World, DT};
use glam::Vec2;

/// Cercle de magie au sol.
#[derive(Clone, Copy, Debug)]
pub struct Hex {
    pub pos: Vec2,
    pub age: f32,
    pub damage: f32,
}

/// Hauteur de vol, chute (s), annonce d'un sort et geste qui le lance.
pub const ALOFT: f32 = 16.0;
pub const DROP: f32 = 0.55;
const WINDUP: f32 = 0.7;
const CAST: f32 = 0.35;
/// Depart : temps pour enfourcher le balai, puis pour disparaitre en l'air.
pub const MOUNT: f32 = 0.8;
pub const SOAR: f32 = 1.2;
/// Distance gardee avec le joueur, sur le balai puis a pied.
const KEEP: (f32, f32) = (104.0, 78.0);

impl World {
    pub(crate) fn kammy_fights(&mut self, i: usize, k: &mut Guest, pp: Vec2, fly: bool) {
        // a pied : deux fois moins vite, et deux fois plus de temps entre deux sorts
        let slow = if fly { 1.0 } else { 0.5 };
        let every = self.guest_def.every / slow / self.mods.boss_tempo.max(0.1);
        let keep = if fly { KEEP.0 } else { KEEP.1 };
        let x = self.horde.pos[i];
        let (dir, dist) = ((pp - x).normalize_or(Vec2::Y), (pp - x).length());
        let pull = ((dist - keep) / 40.0).clamp(-1.0, 1.0);
        let catch = if fly && dist > 230.0 { 2.4 } else { 1.0 };
        let busy = self.horde.state[i] != ST_MOVE;
        let speed = self.content.enemies[self.horde.kind[i] as usize].speed * slow * catch * if busy { 0.0 } else { 1.0 };
        self.horde.vel[i] = (dir * pull + dir.perp() * k.side * (1.0 - pull.abs() * 0.7)).normalize_or_zero() * speed;
        let h = &mut self.horde;
        if busy {
            h.timer[i] -= DT;
            h.face[i] = face_from(dir, h.face[i]);
            if h.timer[i] > 0.0 {
                return;
            }
            if h.state[i] == ST_WINDUP {
                (h.state[i], h.timer[i]) = (ST_ACT, CAST);
                self.kammy_casts(i, dir, if fly { 1 } else { 3 });
            } else {
                h.state[i] = ST_MOVE;
                k.cd = (every - WINDUP - CAST).max(0.5);
                k.side = if self.rng.chance(0.4) { -k.side } else { k.side };
            }
            return;
        }
        k.cd -= DT;
        if k.cd <= 0.0 && dist < 250.0 {
            (h.state[i], h.timer[i]) = (ST_WINDUP, WINDUP);
            let kind = h.kind[i];
            self.events.push(Event::Windup { pos: x, kind });
        }
    }

    /// Les formes tournantes : une seule, qui suit un peu le joueur, ou trois en eventail.
    fn kammy_casts(&mut self, i: usize, dir: Vec2, count: u32) {
        let r = &self.content.rules.kammy;
        let speed = r.speed * self.content.rules.shot_speed;
        let from = self.horde.pos[i] - Vec2::new(0.0, 6.0) + dir * 12.0;
        for j in 0..count {
            let a = (j as f32 - (count - 1) as f32 * 0.5) * r.fan.to_radians();
            self.shots.push(EnemyShot {
                pos: from,
                prev: from,
                vel: Vec2::from_angle(a).rotate(dir) * speed,
                damage: self.guest_def.damage * self.horde.power[i],
                radius: 8.0,
                life: r.life,
                start: from,
                target: from,
                boss: true,
                magic: true,
                homing: if count == 1 { r.homing } else { 0.0 },
                ..Default::default()
            });
        }
        let pos = self.horde.pos[i];
        self.events.push(Event::KammyCast { pos });
    }

    /// Un sort touche ou arrive au bout de sa course : il laisse un cercle au sol.
    pub(crate) fn open_hex(&mut self, pos: Vec2, damage: f32) {
        let r = &self.content.rules.kammy;
        let share = r.zone.2 / self.guest_def.damage.max(0.1);
        self.hexes.push(Hex { pos, age: 0.0, damage: damage * share });
        self.events.push(Event::HexOpened { pos, radius: self.content.rules.kammy.zone.0 });
    }

    /// Cercles au sol : un degat toutes les demi-secondes a ceux qui y restent, sans invulnerabilite en retour.
    pub(crate) fn update_hexes(&mut self) {
        if self.hexes.is_empty() {
            return;
        }
        let (radius, life, _) = self.content.rules.kammy.zone;
        for h in &mut self.hexes {
            h.age += DT;
        }
        self.hexes.retain(|h| h.age < life);
        if !self.ticks.is_multiple_of(30) {
            return;
        }
        for (slot, pos, alive) in self.heroes() {
            let hit = self.hexes.iter().filter(|h| h.age > 0.25 && (h.pos - pos).length() < radius).map(|h| h.damage).fold(0.0, f32::max);
            if alive && hit > 0.0 {
                self.front(slot);
                self.sting_player(hit);
            }
        }
        self.front(0);
    }
}
