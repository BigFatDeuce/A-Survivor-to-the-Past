//! 1.5.2 : le Guardian Stalker de la Pyramide (`guest`) : immobile la ou il apparait. Son laser se voit venir : un trait suit le
//! joueur, se fige, puis le rayon part. Deuxieme phase : trois rayons, en eventail puis coup sur coup. Le toucher aux pattes
//! compte : son rayon (enemies.ron) les couvre.
use crate::guest::{Act, Guest};
use crate::horde::{face_from, ST_MOVE, ST_WINDUP};
use crate::world::{Event, World, DT};
use glam::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct Beam {
    /// Au sol, sous son oeil ; le trait se dessine `EYE` plus haut.
    pub from: Vec2,
    pub dir: Vec2,
    /// Negatif : pas encore commence.
    pub age: f32,
    /// Ecart avec le joueur (radians).
    pub spread: f32,
    pub damage: f32,
}

/// Le trait suit le joueur, puis se fige, puis le rayon reste (s).
pub const AIM: f32 = 0.9;
pub const LOCK: f32 = 0.45;
pub const FIRE: f32 = 0.35;
/// Longueur et demi-largeur du rayon : il tire de tres loin, bien au-dela de l'ecran.
pub const LENGTH: f32 = 1200.0;
pub const WIDTH: f32 = 8.0;
/// Hauteur de l'oeil au-dessus du sol, et du corps du joueur vise.
pub const EYE: f32 = 37.0;

impl World {
    pub(crate) fn guardian_fights(&mut self, i: usize, k: &mut Guest, pp: Vec2, first: bool) {
        let x = self.horde.pos[i];
        // sa tete se tourne vers le joueur
        let to = (pp - x).normalize_or(Vec2::Y);
        let turn = k.aim.angle_to(to).clamp(-3.2 * DT, 3.2 * DT);
        k.aim = Vec2::new(libm::cosf(turn), libm::sinf(turn)).rotate(k.aim).normalize_or(Vec2::Y);
        self.horde.vel[i] = Vec2::ZERO;
        self.horde.face[i] = face_from(k.aim, self.horde.face[i]);
        if !self.beams.is_empty() {
            return;
        }
        (self.horde.state[i], k.act) = (ST_MOVE, Act::None);
        k.cd -= DT;
        if k.cd > 0.0 {
            return;
        }
        k.cd = (self.guest_def.every - AIM - LOCK - FIRE).max(0.3) / self.mods.boss_tempo.max(0.1);
        k.count += 1;
        k.act = Act::Laser;
        self.horde.state[i] = ST_WINDUP;
        let damage = self.guest_def.damage * self.horde.power[i];
        let shots: &[(f32, f32)] = if first {
            &[(0.0, 0.0)]
        } else if k.count.is_multiple_of(2) {
            &[(0.0, -0.3), (0.0, 0.0), (0.0, 0.3)]
        } else {
            &[(0.0, 0.0), (0.55, 0.0), (1.1, 0.0)]
        };
        for &(late, spread) in shots {
            self.beams.push(Beam { from: x, dir: to, age: -late, spread, damage });
        }
        let kind = self.horde.kind[i];
        self.events.push(Event::Windup { pos: x, kind });
    }

    pub(crate) fn update_beams(&mut self) {
        if self.beams.is_empty() {
            return;
        }
        let heroes = self.heroes();
        let mut fired = Vec::new();
        for b in &mut self.beams {
            let before = b.age;
            b.age += DT;
            if b.age < AIM {
                // l'oeil est en l'air, le joueur au sol : le trait va de l'un au corps de l'autre
                let near = heroes.iter().filter(|h| h.2).map(|h| h.1).min_by(|p, q| (*p - b.from).length_squared().total_cmp(&(*q - b.from).length_squared()));
                if let Some(p) = near {
                    let to = (p - Vec2::new(0.0, 8.0) - (b.from - Vec2::new(0.0, EYE))).normalize_or(Vec2::Y);
                    b.dir = Vec2::new(libm::cosf(b.spread), libm::sinf(b.spread)).rotate(to);
                }
            }
            if b.age >= AIM + LOCK {
                fired.push((*b, before < AIM + LOCK));
            }
        }
        self.beams.retain(|b| b.age < AIM + LOCK + FIRE);
        for (b, now) in fired {
            if now {
                self.events.push(Event::BeamFired { pos: b.from, dir: b.dir });
            }
            // le rayon passe a hauteur du corps
            let eye = b.from - Vec2::new(0.0, EYE);
            self.guest_strike(b.damage, move |p| {
                let d = p - Vec2::new(0.0, 8.0) - eye;
                (0.0..LENGTH).contains(&d.dot(b.dir)) && d.perp_dot(b.dir).abs() < WIDTH + 5.0
            });
        }
    }
}
