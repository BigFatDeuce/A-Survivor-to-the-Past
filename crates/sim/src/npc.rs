//! PNJ de passage (0.6.3). La diseuse de bonne aventure remplace le grand coffre du boss final ; la
//! sorciere (achetee a la Grande Fee) passe une fois par partie, entre la 2e et la 5e minute, et
//! repart au bout de 30 s ; le marchand (1.3.0) attend au depart de chaque partie, 15 s au plus, et echange
//! l'arme de depart. Morshu (Master Quest) passe a 7:00 pile tant qu'aucun mini-boss ne vient. Les toucher ouvre leur menu (le jeu se met en pause : le chrono aussi).
use crate::pickups::PickupKind;
use crate::world::{Event, World, DT};
use glam::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcKind {
    Fortune,
    Witch,
    /// 1.3.0 : vend une autre arme de depart, au debut de la partie seulement.
    Merchant,
    /// 1.7.0 : Master Quest : donne un objet du decor au choix parmi trois, qui dure `World::GIFT_TIME`.
    Morshu,
}

#[derive(Clone, Copy, Debug)]
pub struct Npc {
    pub kind: NpcKind,
    pub pos: Vec2,
    /// Temps depuis l'arrivee, et duree de la visite (infinie pour la diseuse).
    pub t: f32,
    pub life: f32,
    /// Joueur au contact a l'image precedente : il faut s'eloigner pour la rouvrir.
    near: bool,
}

pub const WITCH_LIFE: f32 = 30.0;
pub const MORSHU_LIFE: f32 = 30.0;
/// Ce que Morshu peut proposer : les objets du decor dont l'effet a une duree.
pub const MORSHU_GOODS: [PickupKind; 7] =
    [PickupKind::Magnet, PickupKind::Medallion, PickupKind::Star, PickupKind::Hammer, PickupKind::Arrows, PickupKind::Shield, PickupKind::Puff];
pub const MERCHANT_LIFE: f32 = 15.0;
/// Arrivee de la sorciere : entre 2 et 3 minutes de partie.
pub const WITCH_WINDOW: (f32, f32) = (120.0, 180.0);
const TOUCH: f32 = 16.0;

impl World {
    pub fn add_npc(&mut self, kind: NpcKind, at: Vec2) {
        let at = crate::props::resolve(&self.map.props, self.prop_seed, at, 12.0, Vec2::ZERO, 1.0);
        let life = match kind {
            NpcKind::Witch => WITCH_LIFE,
            NpcKind::Merchant => MERCHANT_LIFE,
            NpcKind::Morshu => MORSHU_LIFE,
            NpcKind::Fortune => f32::INFINITY,
        };
        self.npcs.push(Npc { kind, pos: at, t: 0.0, life, near: false });
        self.events.push(Event::NpcArrived { kind, pos: at });
    }

    /// Le PNJ s'en va (fin de visite, achat fait, jeux termines).
    pub fn remove_npc(&mut self, kind: NpcKind) {
        if let Some(i) = self.npcs.iter().position(|n| n.kind == kind) {
            let pos = self.npcs.remove(i).pos;
            self.events.push(Event::NpcLeft { kind, pos });
        }
    }

    /// Objet `k` choisi chez Morshu : il agit aussitot, et Morshu s'en va.
    pub fn morshu_gives(&mut self, k: usize) {
        if let Some(&kind) = self.morshu_offer.get(k) {
            self.take_up(kind, 0, self.player.pos, true);
        }
        self.morshu_offer.clear();
        self.remove_npc(NpcKind::Morshu);
    }

    pub(crate) fn update_npcs(&mut self) {
        if self.witch_at.is_some_and(|t| self.time >= t) && self.player.alive && self.boss_uid.is_none() {
            self.witch_at = None;
            let at = self.player.pos + self.rng.dir() * self.rng.range(70.0, 100.0);
            self.add_npc(NpcKind::Witch, at);
        }
        // un peu plus loin que la sorciere : la fleche y mene ; toujours a son heure, meme pendant un boss
        if self.morshu_at.is_some_and(|t| self.time >= t) && self.player.alive {
            self.morshu_at = None;
            if self.time < self.content.rules.guests.leave {
                let mut left = MORSHU_GOODS.to_vec();
                self.morshu_offer = (0..3).map(|_| left.swap_remove(self.rng.below(left.len() as u32) as usize)).collect();
                let at = self.player.pos + self.rng.dir() * self.rng.range(130.0, 180.0);
                self.add_npc(NpcKind::Morshu, at);
            }
        }
        let me = self.player.pos;
        let mut gone = Vec::new();
        for n in &mut self.npcs {
            n.t += DT;
            if n.t >= n.life {
                gone.push(n.kind);
                continue;
            }
            let inside = (n.pos - me).length() < TOUCH;
            if inside && !n.near && n.t > 0.6 {
                self.events.push(Event::NpcMet { kind: n.kind });
            }
            n.near = inside;
        }
        for k in gone {
            self.remove_npc(k);
        }
    }
}
