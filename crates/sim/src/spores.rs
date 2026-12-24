//! 1.5.1 : spores du Puffshroom (objet du decor) : un nuage la ou il est ramasse, puis une trainee derriere le heros. Les ennemis
//! qui s'y trouvent sont empoisonnes, ralentis et a moitie aveugles : un de leurs coups sur deux passe a cote.
use crate::grid::BODY;
use crate::world::{Event, World, DT};
use glam::Vec2;

/// Rayon du nuage : celui du marteau de depart. La trainee est deux fois moins large : des bouffees de rayon `PUFF`, semees tour a
/// tour a gauche et a droite du heros.
pub const CLOUD: f32 = 44.0;
pub const TRAIL: f32 = CLOUD * 0.5;
pub const PUFF: f32 = 13.0;
/// Une bouffee de la trainee reste au sol ce temps-la (s) ; distance parcourue entre deux, et attente quand le heros s'arrete.
pub const TRAIL_LIFE: f32 = 3.0;
const STEP: f32 = 12.0;
const REST: f32 = 0.6;
/// Degats par seconde en debut de partie ; ils grandissent avec la vie des ennemis (`World::spawn_enemy`).
const DPS: f32 = 10.0;
/// Vitesse d'un ennemi dans les spores ; les boss y resistent mieux.
pub const SLOW: f32 = 0.5;
pub const BOSS_SLOW: f32 = 0.75;
/// L'effet dure encore un instant a la sortie ; il est renouvele tous les `EVERY` pas.
const HOLD: f32 = 0.2;
const EVERY: u64 = 6;
/// Source des degats (`Event::EnemyHit`), a part des brulures.
pub const SOURCE: u16 = u16::MAX - 1;

/// Une bouffee de spores posee au sol.
#[derive(Clone, Copy, Debug)]
pub struct Spore {
    pub pos: Vec2,
    pub radius: f32,
    pub age: f32,
    pub life: f32,
    pub dps: f32,
    /// Joueur qui l'a semee, et rang dans sa trainee (0 : le nuage).
    pub slot: u8,
    pub rank: u32,
}

impl Spore {
    /// Rayon du moment : la bouffee s'ouvre en un quart de seconde.
    pub fn reach(&self) -> f32 {
        let u = (self.age / 0.25).min(1.0);
        self.radius * u * (2.0 - u)
    }
}

impl World {
    /// Puffshroom ramasse par le joueur au premier plan.
    pub(crate) fn open_spores(&mut self, pos: Vec2) {
        self.player.spores = Self::POWER_TIME;
        self.player.sown = self.player.pos;
        self.puff(pos, CLOUD, Self::POWER_TIME, 0);
    }

    fn puff(&mut self, pos: Vec2, radius: f32, life: f32, rank: u32) {
        let grow = 1.0 + self.time / 60.0 * self.content.rules.hp_growth;
        let dps = DPS * grow * self.mods.enemy_hp * self.map.enemy_hp * self.player.stats.might;
        self.spores.push(Spore { pos, radius, age: 0.0, life, dps, slot: self.player.slot, rank });
    }

    /// Trainee du joueur au premier plan.
    pub(crate) fn sow_spores(&mut self) {
        let p = &self.player;
        if p.spores <= 0.0 || !p.alive {
            return;
        }
        let (rank, age) = self.spores.iter().rev().find(|s| s.slot == p.slot).map_or((1, 0.0), |s| (s.rank + 1, s.age));
        let gone = p.pos - p.sown;
        // en marche : a gauche, puis a droite du chemin ; a l'arret : tout autour de lui
        let side = if gone.length() >= STEP {
            gone.normalize().perp() * if rank.is_multiple_of(2) { 1.0 } else { -1.0 }
        } else if age > REST {
            Vec2::from_angle(rank as f32 * 2.4)
        } else {
            return;
        };
        let at = p.pos + side * (TRAIL - PUFF);
        self.player.sown = self.player.pos;
        self.puff(at, PUFF, TRAIL_LIFE, rank);
    }

    /// Les bouffees vieillissent ; ce qui se trouve dedans en subit l'effet (`Horde::spore`).
    pub(crate) fn update_spores(&mut self) {
        for s in &mut self.spores {
            s.age += DT;
        }
        self.spores.retain(|s| s.age < s.life);
        if !self.ticks.is_multiple_of(EVERY) {
            return;
        }
        let h = &mut self.horde;
        for s in &self.spores {
            let r = s.reach();
            self.grid.query(s.pos, r + BODY, |i| {
                if h.pos[i].distance(s.pos) < r + h.radius[i] * 0.5 {
                    let (left, dps) = h.spore[i];
                    h.spore[i] = (HOLD, if left > 0.0 { dps.max(s.dps) } else { s.dps });
                }
            });
        }
    }

    /// Coups d'ennemis dans les spores : un sur deux passe a cote, et laisse le meme repit qu'un coup recu.
    pub(crate) fn half_blind(&mut self, slot: u8) -> bool {
        if self.rng.chance(0.5) {
            return false;
        }
        self.front(slot);
        self.player.invuln = self.player.invuln.max(self.content.rules.hurt_iframes);
        self.events.push(Event::Missed { pos: self.player.pos, slot });
        true
    }
}
