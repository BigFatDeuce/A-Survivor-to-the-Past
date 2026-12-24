//! Labo : chaque forme que la simulation compare vraiment aux ennemis, notee au moment ou elle le fait. Le banc d'essai dessine
//! ces formes-la, pas une copie des formules. Feature `probe`, jamais dans le jeu publie : sans elle, `seen` ne fait rien.
use glam::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    /// Contact a chaque pas : projectile, objet en orbite, lame de l'epee.
    Contact,
    /// Un seul coup : onde de choc, explosion, colonne, nuage.
    Blow,
    /// Flamme au sol : une touche tous les `BURN` pas.
    Burn,
}

/// Pas entre deux touches d'une flamme au sol.
pub const BURN: u64 = 15;

/// Un disque, ou une part de disque. Un ennemi est touche quand son corps (un disque a ses pieds) le recouvre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub weapon: u16,
    pub at: Vec2,
    pub r: f32,
    /// Part de disque : angles de debut et de fin (radians).
    pub arc: Option<(f32, f32)>,
    pub touch: Touch,
}

/// Les formes sont-elles notees dans ce programme ?
pub const ON: bool = cfg!(feature = "probe");

#[cfg(feature = "probe")]
mod log {
    use super::Shape;
    use std::cell::RefCell;

    thread_local!(static SEEN: RefCell<Option<Vec<Shape>>> = const { RefCell::new(None) });

    /// Commence a noter les formes de ce fil (ou arrete).
    pub fn record(on: bool) {
        SEEN.with_borrow_mut(|s| *s = on.then(Vec::new));
    }

    /// Formes notees depuis le dernier appel, dans `out` (vide d'abord).
    pub fn take(out: &mut Vec<Shape>) {
        out.clear();
        SEEN.with_borrow_mut(|s| {
            if let Some(s) = s {
                std::mem::swap(s, out);
            }
        });
    }

    pub(crate) fn seen(s: Shape) {
        SEEN.with_borrow_mut(|l| {
            if let Some(l) = l {
                l.push(s);
            }
        });
    }
}

#[cfg(not(feature = "probe"))]
mod log {
    use super::Shape;

    pub fn record(_on: bool) {}

    pub fn take(out: &mut Vec<Shape>) {
        out.clear();
    }

    #[inline(always)]
    pub(crate) fn seen(_s: Shape) {}
}

pub(crate) use log::seen;
pub use log::{record, take};
