//! 1.5.0 : Hyu (A Link to the Past, Monde des Tenebres), a chaque partie, seul ou a plusieurs. Il arrive a 8:30, hors de
//! l'ecran, et trottine vers le joueur. Des qu'il est a une demi-largeur d'ecran, il laisse tomber un objet (filet, fleche de
//! glace ou marteau). Vaincu avant 9:00, il laisse un Puffshroom et des rubis rouges (1.5.2 ; avant : une etoile) ; sinon il s'en va. Boss Rush : il vient trois fois et reste
//! jusqu'a ce qu'on le batte.
use crate::pickups::PickupKind;
use crate::world::{Event, World};
use glam::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct Hyu {
    /// Identifiant stable dans la horde.
    pub uid: u32,
    /// Objet deja laisse.
    pub gave: bool,
}

impl World {
    /// Position de Hyu (pour la fleche).
    pub fn hyu_pos(&self) -> Option<Vec2> {
        let uid = self.hyu?.uid;
        self.horde.uid.iter().position(|&u| u == uid).map(|i| self.horde.pos[i])
    }

    /// Secondes avant son depart ; None : il ne part pas (Boss Rush).
    pub fn hyu_left(&self) -> Option<f32> {
        self.map.rush.is_empty().then_some(self.content.rules.hyu.leave - self.time)
    }

    pub(crate) fn update_hyu(&mut self) {
        let r = &self.content.rules.hyu;
        let (at, hp) = (r.at, r.hp);
        let gone = self.hyu_left().is_some_and(|t| t <= 0.0);
        if let Some(h) = self.hyu {
            let Some(i) = self.horde.uid.iter().position(|&u| u == h.uid) else {
                self.hyu = None;
                return;
            };
            let pos = self.horde.pos[i];
            if gone {
                self.horde.remove(i);
                self.hyu = None;
                self.events.push(Event::HyuLeft { pos });
            } else if !h.gave {
                let near = self.heroes().into_iter().filter(|p| p.2).map(|p| p.1).min_by(|a, b| (*a - pos).length().total_cmp(&(*b - pos).length()));
                if let Some(to) = near.map(|p| p - pos).filter(|d| d.length() < self.view_half.x) {
                    self.hyu = Some(Hyu { gave: true, ..h });
                    self.hyu_gift(pos, to.normalize_or_zero() * 45.0);
                }
            }
            return;
        }
        let Some(kind) = self.hyu_kind.filter(|_| !self.hyu_done && self.clock(at, |_| true) >= at) else { return };
        self.hyu_done = true;
        if !gone {
            let pos = self.offscreen_point(None);
            let i = self.spawn_enemy(kind, pos);
            self.toughen_encounter(i, hp);
            self.hyu = Some(Hyu { uid: self.horde.uid[i], gave: false });
            self.events.push(Event::HyuSpawned { pos });
        }
    }

    fn hyu_gift(&mut self, pos: Vec2, vel: Vec2) {
        let gift = self.random_gift();
        self.pickups.spawn(gift, 0, pos, vel, 120.0);
        self.events.push(Event::HyuGift { pos });
    }

    /// Hyu vaincu : un Puffshroom et des rubis rouges a chaque joueur (et son objet, s'il n'a pas eu le temps de le laisser).
    pub(crate) fn hyu_defeated(&mut self, pos: Vec2) {
        if self.hyu.take().is_some_and(|h| !h.gave) {
            let v = self.rng.dir() * 45.0;
            self.hyu_gift(pos, v);
        }
        self.pickups.spawn(PickupKind::Puff, 0, pos, Vec2::ZERO, 130.0);
        let r = &self.content.rules.hyu;
        let red = if self.map.rush.is_empty() { r.red * if self.map.dlc > 0 { self.map.dlc + 3 } else { self.map.order }.clamp(1, 10) } else { r.rush_red };
        for p in std::iter::once(&mut self.player).chain(self.others.iter_mut().map(|h| &mut h.player)) {
            p.red += red;
        }
        self.events.push(Event::HyuDefeated { pos, red });
    }
}
