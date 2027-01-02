//! 1.5.2 : mini-boss de passage, un par stage (`MapDef::guest`) sauf au Boss Rush. Il arrive a 7:00 (apres la mort du boss de
//! mi-parcours s'il est encore la ; jamais apres 8:00) et reste jusqu'a 8:30. A la moitie de sa vie, il change de phase : ni touchable ni dangereux
//! pendant ce temps-la. Vaincu : une etoile, des points et les rubis de la potion de la sorciere. Les armes le blessent comme un
//! boss (`WeaponDef::boss`). Combats : `kammy`, `duel` (Shadow Link, Shadow Zelda, Gay Link, Keaton, Darknut), `guardian`.
use crate::horde::ST_MOVE;
use crate::kammy::{ALOFT, DROP, MOUNT, SOAR};
use crate::pickups::PickupKind;
use crate::world::{Event, World, DT};
use glam::Vec2;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub enum Who {
    #[default]
    Kammy,
    Link,
    Zelda,
    Guardian,
    GayLink,
    /// 1.6.0 (DLC) : le Keaton argente, une attaque de plus que `Link` ; le commandant Darknut.
    Fox,
    Darknut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Sort de l'ombre (Kammy arrive en volant : pas de cette phase).
    Arrive,
    First,
    /// Passe d'une phase a l'autre (Kammy : tombe de son balai).
    Switch,
    Second,
    Leave,
}

/// Attaque en cours ou en preparation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Act {
    #[default]
    None,
    Slash,
    Lunge,
    Spin,
    Fire,
    Thrust,
    Laser,
    /// Commandant Darknut : lame en tourbillon ; trois coups de suite.
    Drill,
    Combo,
    /// Keaton argente : lames de vent.
    Gale,
}

#[derive(Clone, Copy, Debug)]
pub struct Guest {
    pub who: Who,
    /// Identifiant stable dans la horde.
    pub uid: u32,
    pub phase: Phase,
    /// Temps depuis le debut de la phase.
    pub t: f32,
    /// Kammy etait a pied au moment de partir.
    pub walked: bool,
    pub act: Act,
    /// Direction de l'attaque (Gardien : de son oeil).
    pub aim: Vec2,
    /// Secondes avant la prochaine attaque ; il souffle apres un gros coup.
    pub(crate) cd: f32,
    pub rest: f32,
    /// Sens de sa ronde, et nombre d'attaques.
    pub(crate) side: f32,
    pub(crate) count: u32,
}

/// Duree de l'arrivee et du depart (hors Kammy).
pub const RISE: f32 = 1.0;
pub const FADE_OUT: f32 = 1.2;

impl Who {
    /// Duree du changement de phase.
    pub fn switch(self) -> f32 {
        match self {
            Who::Kammy | Who::GayLink => 2.0,
            Who::Link | Who::Fox => 1.8,
            Who::Zelda | Who::Darknut => 2.2,
            Who::Guardian => 2.4,
        }
    }
}

impl World {
    pub fn guest_index(&self) -> Option<usize> {
        let uid = self.guest?.uid;
        self.horde.uid.iter().position(|&u| u == uid)
    }

    /// Position au sol du mini-boss (fleche, voile).
    pub fn guest_pos(&self) -> Option<Vec2> {
        self.guest_index().map(|i| self.horde.pos[i])
    }

    /// Ou le dessiner entre deux pas (`alpha`), hauteur comprise.
    pub fn guest_seen(&self, alpha: f32) -> Option<Vec2> {
        self.guest_index().map(|i| self.horde.prev[i].lerp(self.horde.pos[i], alpha) - Vec2::new(0.0, self.horde.z[i]))
    }

    /// Le mini-boss, si l'ennemi `i` est lui.
    pub fn guest_of(&self, i: usize) -> Option<Guest> {
        self.guest.filter(|k| self.horde.uid.get(i) == Some(&k.uid))
    }

    /// Un mini-boss viendra encore dans cette partie (la sorciere le dit : le vaincre rembourse sa potion).
    pub fn guest_ahead(&self) -> bool {
        self.guest_kind.is_some() && !self.guest_done && self.map.rush.is_empty() && self.time < self.content.rules.guests.last
    }

    /// Secondes avant son depart.
    pub fn guest_left(&self) -> f32 {
        self.content.rules.guests.leave - self.time
    }

    /// En vol (Kammy) : les epees passent dessous.
    pub(crate) fn aloft(&self, i: usize) -> bool {
        self.guest_of(i).is_some_and(|k| k.who == Who::Kammy && k.phase == Phase::First)
    }

    /// Il arrive, change de phase ou s'en va : rien ne le touche, et il ne blesse personne.
    pub(crate) fn guest_safe(&self, i: usize) -> bool {
        self.guest_of(i).is_some_and(|k| !matches!(k.phase, Phase::First | Phase::Second))
    }

    /// Les armes le visent et le touchent avant la foule : un boss ; 1.5.5 : un mini-boss aussi, quand il peut etre blesse.
    pub(crate) fn comes_first(&self, i: usize) -> bool {
        self.steadfast(i) && !self.guest_safe(i)
    }

    /// Vie apres un coup : la premiere phase s'arrete a la moitie.
    pub(crate) fn guest_floor(&mut self, i: usize, hp: f32) -> f32 {
        let half = self.horde.max_hp[i] * 0.5;
        if hp > half || self.guest_of(i).is_none_or(|k| k.phase != Phase::First) {
            return hp;
        }
        if let Some(k) = self.guest.as_mut() {
            (k.phase, k.t, k.act, k.rest) = (Phase::Switch, 0.0, Act::None, 0.0);
        }
        self.guest_calm(i);
        // les sorts en l'air disparaissent avec la phase ; ceux de Kammy restent (ils sont deja lances)
        self.shots.retain(|s| !s.wind);
        self.blazes.clear();
        self.beams.clear();
        let pos = self.horde.pos[i];
        self.events.push(Event::GuestTurned { pos });
        half
    }

    /// Plus rien ne le gene ni ne le pousse.
    fn guest_calm(&mut self, i: usize) {
        let h = &mut self.horde;
        (h.freeze[i], h.stun[i], h.burn[i], h.spore[i].0, h.cc_lock[i]) = (0.0, 0.0, 0.0, 0.0, 0.0);
        h.knock[i] = Vec2::ZERO;
        h.vel[i] = Vec2::ZERO;
        h.state[i] = ST_MOVE;
    }

    /// Coup d'un mini-boss sur chaque joueur touche (`hit` : ses pieds).
    pub(crate) fn guest_strike(&mut self, damage: f32, hit: impl Fn(Vec2) -> bool) {
        for (slot, pos, alive) in self.heroes() {
            if alive && hit(pos) {
                self.front(slot);
                self.hurt_player(damage);
            }
        }
        self.front(0);
    }

    pub(crate) fn update_guest(&mut self) {
        self.update_hexes();
        self.update_blazes();
        self.update_beams();
        let Some(mut k) = self.guest else {
            self.guest_comes();
            return;
        };
        let Some(i) = self.guest_index() else {
            self.guest = None;
            return;
        };
        k.t += DT;
        let x = self.horde.pos[i];
        let Some(pp) = self.heroes().into_iter().filter(|h| h.2).map(|h| h.1).min_by(|a, b| (*a - x).length_squared().total_cmp(&(*b - x).length_squared())) else {
            self.horde.vel[i] = Vec2::ZERO;
            return;
        };
        if self.time >= self.content.rules.guests.leave && matches!(k.phase, Phase::First | Phase::Second) {
            k = Guest { walked: k.phase == Phase::Second, phase: Phase::Leave, t: 0.0, act: Act::None, ..k };
            self.guest = Some(k);
            self.guest_calm(i);
            self.dispel();
            self.events.push(Event::GuestLeft { pos: x });
        }
        match k.phase {
            Phase::Arrive => {
                self.guest_calm(i);
                if k.t >= RISE {
                    (k.phase, k.t) = (Phase::First, 0.0);
                }
            }
            Phase::Switch => {
                self.guest_calm(i);
                if k.who == Who::Kammy {
                    let u = (k.t / DROP).min(1.0);
                    self.horde.z[i] = ALOFT * (1.0 - u * u);
                }
                if k.t >= k.who.switch() {
                    k = Guest { phase: Phase::Second, t: 0.0, cd: if k.who == Who::Kammy { self.guest_def.every } else { 0.5 }, ..k };
                }
            }
            Phase::Leave => {
                self.guest_calm(i);
                let mut end = FADE_OUT;
                if k.who == Who::Kammy {
                    let mount = if k.walked { MOUNT } else { 0.0 };
                    let u = (k.t - mount).max(0.0) / SOAR;
                    self.horde.z[i] = if k.walked { 0.0 } else { ALOFT } + 170.0 * u * u;
                    self.horde.vel[i] = Vec2::new(if x.x < pp.x { -1.0 } else { 1.0 } * 170.0 * u, 0.0);
                    end = mount + SOAR;
                }
                if k.t >= end {
                    self.horde.remove(i);
                    self.guest = None;
                    return;
                }
            }
            Phase::First | Phase::Second => {
                let first = k.phase == Phase::First;
                if k.who == Who::Kammy {
                    self.horde.z[i] = if first { ALOFT + libm::sinf(self.time * 3.4) * 3.0 } else { 0.0 };
                }
                if !self.horde.held(i) {
                    match k.who {
                        Who::Kammy => self.kammy_fights(i, &mut k, pp, first),
                        Who::Link | Who::GayLink | Who::Fox => self.sword_duel(i, &mut k, pp, first),
                        Who::Zelda => self.zelda_fights(i, &mut k, pp, first),
                        Who::Darknut => self.darknut_fights(i, &mut k, pp, first),
                        Who::Guardian => self.guardian_fights(i, &mut k, pp, first),
                    }
                }
            }
        }
        self.guest = Some(k);
    }

    /// Ses sorts en vol et au sol disparaissent.
    fn dispel(&mut self) {
        self.shots.retain(|s| !s.magic && !s.wind);
        self.blazes.clear();
        self.beams.clear();
        let life = self.content.rules.kammy.zone.1;
        for h in &mut self.hexes {
            h.age = h.age.max(life - 0.3);
        }
    }

    /// Vie du mini-boss du stage (rien : pas de mini-boss ici).
    pub fn guest_life(&self) -> Option<f32> {
        self.guest_kind?;
        let boss = self.map.boss.as_ref()?;
        let full = boss.hp.or_else(|| self.content.enemy_index(&boss.enemy).map(|k| self.content.enemies[k as usize].hp))?;
        Some(full * self.guest_def.hp * self.mods.boss_hp * self.mods.enemy_hp)
    }

    fn guest_comes(&mut self) {
        let r = &self.content.rules.guests;
        let due = (r.at..r.last).contains(&self.time) && self.map.rush.is_empty();
        let Some(kind) = self.guest_kind.filter(|_| due && !self.guest_done && self.spawning && self.boss_uid.is_none() && self.any_alive()) else { return };
        self.guest_done = true;
        let who = self.guest_def.who;
        let pos = if who == Who::Kammy {
            self.offscreen_point(None)
        } else {
            // a l'ecran, plutot sur le cote
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            self.player.pos + Vec2::new(side * self.rng.range(120.0, 150.0), self.rng.range(-50.0, 50.0))
        };
        let i = self.spawn_enemy(kind, pos);
        // sa vie : une part de celle du boss de mi-parcours, qui monte de stage en stage (difficulte et coop comprises)
        if let Some(hp) = self.guest_life() {
            self.horde.hp[i] = hp;
        }
        self.horde.max_hp[i] = self.horde.hp[i];
        self.seat_guest(i, who);
        self.events.push(Event::GuestSpawned { pos });
    }

    fn seat_guest(&mut self, i: usize, who: Who) {
        let kammy = who == Who::Kammy;
        self.horde.z[i] = if kammy { ALOFT } else { 0.0 };
        let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        let phase = if kammy { Phase::First } else { Phase::Arrive };
        self.guest = Some(Guest { who, uid: self.horde.uid[i], phase, t: 0.0, walked: false, act: Act::None, aim: Vec2::Y, cd: if kammy { 1.8 } else { 0.7 }, rest: 0.0, side, count: 0 });
    }

    /// Banc d'essai du labo : le mini-boss `id` se bat deja, a cote du heros. Faux : `id` n'en est pas un.
    pub fn duel_guest(&mut self, id: &str, i: usize) -> bool {
        let Some(def) = self.content.rules.guests.list.get(id).cloned() else { return false };
        (self.guest_kind, self.guest_done) = (Some(self.horde.kind[i]), true);
        let who = def.who;
        self.guest_def = def;
        self.seat_guest(i, who);
        if let Some(k) = self.guest.as_mut() {
            k.phase = Phase::First;
        }
        true
    }

    /// Vaincu : l'etoile, les points (`guest_won`) et, a chacun, le prix de sa potion.
    pub(crate) fn guest_defeated(&mut self, pos: Vec2) {
        self.guest = None;
        self.dispel();
        for _ in 0..6 {
            let v = self.rng.dir() * self.rng.range(40.0, 100.0);
            self.pickups.spawn(PickupKind::RupeeBlue, 5, pos, v, self.rng.range(80.0, 130.0));
        }
        let mut refund = 0;
        self.guest_won = true;
        self.pickups.spawn(PickupKind::Star, 0, pos, Vec2::ZERO, 130.0);
        for p in std::iter::once(&mut self.player).chain(self.others.iter_mut().map(|h| &mut h.player)) {
            p.rupees += p.potion;
            refund += std::mem::take(&mut p.potion);
        }
        self.events.push(Event::GuestDefeated { pos, refund });
    }
}
