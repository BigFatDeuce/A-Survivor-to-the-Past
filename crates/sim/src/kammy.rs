//! 1.5.2 : Kammy Koopa (Mario), a chaque partie sauf au Boss Rush. Elle arrive a 7:00 sur son balai (apres la mort du boss de
//! mi-parcours s'il est encore la ; jamais apres 8:00) et tourne autour du joueur, hors d'atteinte des epees. Sa magie laisse
//! un cercle qui blesse au sol. A la moitie de sa vie, elle tombe : ni touchable ni dangereuse le temps de se relever, puis
//! elle se bat a pied, deux fois plus lente, avec trois sorts en eventail. Vaincue avant 8:00 : une etoile, des points et les
//! rubis de la potion de la sorciere ; apres, quelques rubis bleus seulement. Elle s'envole a 8:30.
use crate::arsenal::EnemyShot;
use crate::horde::{face_from, ST_ACT, ST_MOVE, ST_WINDUP};
use crate::pickups::PickupKind;
use crate::world::{Event, World, DT};
use glam::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KammyPhase {
    /// Sur son balai.
    Fly,
    /// Tombe du balai, puis au sol.
    Fall,
    /// A pied.
    Walk,
    /// Remonte sur son balai (si elle etait a pied) et s'en va.
    Leave,
}

#[derive(Clone, Copy, Debug)]
pub struct Kammy {
    /// Identifiant stable dans la horde.
    pub uid: u32,
    pub phase: KammyPhase,
    /// Temps depuis le debut de la phase.
    pub t: f32,
    /// Elle etait a pied au moment de partir.
    pub walked: bool,
    /// Secondes avant le prochain sort.
    cd: f32,
    /// Sens de sa ronde.
    side: f32,
}

/// Cercle de magie au sol.
#[derive(Clone, Copy, Debug)]
pub struct Hex {
    pub pos: Vec2,
    pub age: f32,
    pub damage: f32,
}

/// Hauteur de vol, chute (s), temps total avant de se relever, annonce d'un sort et geste qui le lance.
pub const ALOFT: f32 = 16.0;
pub const DROP: f32 = 0.55;
pub const DOWN: f32 = 2.0;
const WINDUP: f32 = 0.7;
const CAST: f32 = 0.35;
/// Depart : temps pour enfourcher le balai, puis pour disparaitre en l'air.
pub const MOUNT: f32 = 0.8;
pub const SOAR: f32 = 1.2;
/// Distance gardee avec le joueur, sur le balai puis a pied.
const KEEP: (f32, f32) = (104.0, 78.0);

impl World {
    fn kammy_index(&self) -> Option<usize> {
        let uid = self.kammy?.uid;
        self.horde.uid.iter().position(|&u| u == uid)
    }

    /// Position de Kammy (fleche, musique, voile).
    pub fn kammy_pos(&self) -> Option<Vec2> {
        self.kammy_index().map(|i| self.horde.pos[i])
    }

    /// Ou la dessiner entre deux pas (`alpha`), hauteur comprise.
    pub fn kammy_seen(&self, alpha: f32) -> Option<Vec2> {
        self.kammy_index().map(|i| self.horde.prev[i].lerp(self.horde.pos[i], alpha) - Vec2::new(0.0, self.horde.z[i]))
    }

    /// Phase de Kammy, si l'ennemi `i` est elle.
    pub fn kammy_phase(&self, i: usize) -> Option<Kammy> {
        self.kammy.filter(|k| self.horde.uid.get(i) == Some(&k.uid))
    }

    /// Secondes qui restent pour ses recompenses (negatif : trop tard), et avant son depart.
    pub fn kammy_left(&self) -> (f32, f32) {
        let r = &self.content.rules.kammy;
        (r.bonus - self.time, r.leave - self.time)
    }

    /// En vol : les epees passent dessous.
    pub(crate) fn aloft(&self, i: usize) -> bool {
        self.kammy_phase(i).is_some_and(|k| k.phase == KammyPhase::Fly)
    }

    /// Elle tombe ou s'en va : rien ne la touche, et elle ne blesse personne.
    pub(crate) fn kammy_safe(&self, i: usize) -> bool {
        self.kammy_phase(i).is_some_and(|k| matches!(k.phase, KammyPhase::Fall | KammyPhase::Leave))
    }

    /// Vie apres un coup : en vol, elle s'arrete a la moitie et Kammy tombe.
    pub(crate) fn kammy_floor(&mut self, i: usize, hp: f32) -> f32 {
        let half = self.horde.max_hp[i] * 0.5;
        if hp > half || !self.aloft(i) {
            return hp;
        }
        if let Some(k) = self.kammy.as_mut() {
            (k.phase, k.t) = (KammyPhase::Fall, 0.0);
        }
        self.kammy_calm(i);
        let pos = self.horde.pos[i];
        self.events.push(Event::KammyFell { pos });
        half
    }

    /// Plus rien ne la gene ni ne la pousse.
    fn kammy_calm(&mut self, i: usize) {
        let h = &mut self.horde;
        (h.freeze[i], h.stun[i], h.burn[i], h.spore[i].0, h.cc_lock[i]) = (0.0, 0.0, 0.0, 0.0, 0.0);
        h.knock[i] = Vec2::ZERO;
        h.vel[i] = Vec2::ZERO;
        h.state[i] = ST_MOVE;
    }

    pub(crate) fn update_kammy(&mut self) {
        self.update_hexes();
        let r = self.content.rules.kammy.clone();
        let Some(mut k) = self.kammy else {
            self.kammy_comes();
            return;
        };
        let Some(i) = self.kammy_index() else {
            self.kammy = None;
            return;
        };
        k.t += DT;
        let x = self.horde.pos[i];
        let Some(pp) = self.heroes().into_iter().filter(|h| h.2).map(|h| h.1).min_by(|a, b| (*a - x).length_squared().total_cmp(&(*b - x).length_squared())) else {
            self.horde.vel[i] = Vec2::ZERO;
            return;
        };
        if self.time >= r.leave && matches!(k.phase, KammyPhase::Fly | KammyPhase::Walk) {
            k = Kammy { walked: k.phase == KammyPhase::Walk, phase: KammyPhase::Leave, t: 0.0, ..k };
            self.kammy = Some(k);
            self.kammy_calm(i);
            self.dispel();
            self.events.push(Event::KammyLeft { pos: x });
        }
        match k.phase {
            KammyPhase::Fall => {
                self.kammy = Some(k);
                self.kammy_calm(i);
                let u = (k.t / DROP).min(1.0);
                self.horde.z[i] = ALOFT * (1.0 - u * u);
                if k.t >= DOWN {
                    self.kammy = Some(Kammy { phase: KammyPhase::Walk, t: 0.0, cd: r.every, ..k });
                }
            }
            KammyPhase::Leave => {
                self.kammy = Some(k);
                self.kammy_calm(i);
                let u = (k.t - if k.walked { MOUNT } else { 0.0 }).max(0.0) / SOAR;
                let from = if k.walked { 0.0 } else { ALOFT };
                self.horde.z[i] = from + 170.0 * u * u;
                let away = if x.x < pp.x { -1.0 } else { 1.0 };
                self.horde.vel[i] = Vec2::new(away * 170.0 * u, 0.0);
                if u >= 1.0 {
                    self.horde.remove(i);
                    self.kammy = None;
                }
            }
            KammyPhase::Fly | KammyPhase::Walk => {
                let fly = k.phase == KammyPhase::Fly;
                self.horde.z[i] = if fly { ALOFT + libm::sinf(self.time * 3.4) * 3.0 } else { 0.0 };
                if !self.horde.held(i) {
                    self.kammy_fights(i, &mut k, pp, fly);
                }
                self.kammy = Some(k);
            }
        }
    }

    fn kammy_fights(&mut self, i: usize, k: &mut Kammy, pp: Vec2, fly: bool) {
        let r = &self.content.rules.kammy;
        // a pied : deux fois moins vite, et deux fois plus de temps entre deux sorts
        let slow = if fly { 1.0 } else { 0.5 };
        let every = r.every / slow / self.mods.boss_tempo.max(0.1);
        let keep = if fly { KEEP.0 } else { KEEP.1 };
        let x = self.horde.pos[i];
        let (dir, dist) = ((pp - x).normalize_or(Vec2::Y), (pp - x).length());
        let pull = ((dist - keep) / 40.0).clamp(-1.0, 1.0);
        let catch = if fly && dist > 230.0 { 2.4 } else { 1.0 };
        let busy = self.horde.state[i] != ST_MOVE;
        let speed = self.content.enemies[self.horde.kind[i] as usize].speed * slow * catch * if busy { 0.3 } else { 1.0 };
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
                damage: r.damage * self.horde.power[i],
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
        let share = r.zone.2 / r.damage.max(0.1);
        self.hexes.push(Hex { pos, age: 0.0, damage: damage * share });
        self.events.push(Event::HexOpened { pos, radius: self.content.rules.kammy.zone.0 });
    }

    /// Cercles au sol : un degat toutes les demi-secondes a ceux qui y restent, sans invulnerabilite en retour.
    fn update_hexes(&mut self) {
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

    /// Ses sorts en vol et au sol disparaissent.
    fn dispel(&mut self) {
        self.shots.retain(|s| !s.magic);
        let life = self.content.rules.kammy.zone.1;
        for h in &mut self.hexes {
            h.age = h.age.max(life - 0.3);
        }
    }

    fn kammy_comes(&mut self) {
        let r = &self.content.rules.kammy;
        let due = (r.at..r.bonus).contains(&self.time) && self.map.rush.is_empty();
        let hp = r.hp;
        let Some(kind) = self.kammy_kind.filter(|_| due && !self.kammy_done && self.spawning && self.boss_uid.is_none() && self.any_alive()) else { return };
        self.kammy_done = true;
        let pos = self.offscreen_point(None);
        let i = self.spawn_enemy(kind, pos);
        // sa vie : `hp` fois celle du plus robuste des chevaliers d'elite du stage au meme instant
        let base = self.content.enemies[kind as usize].hp;
        let best = self.map.elites.iter().filter_map(|e| self.content.enemy_index(&e.enemy)).map(|k| self.content.enemies[k as usize].hp).fold(0.0, f32::max);
        let best = if best > 0.0 { best } else { base };
        self.horde.hp[i] *= hp * self.content.rules.elite_hp * best / base.max(0.1);
        self.horde.max_hp[i] = self.horde.hp[i];
        self.horde.z[i] = ALOFT;
        let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        self.kammy = Some(Kammy { uid: self.horde.uid[i], phase: KammyPhase::Fly, t: 0.0, walked: false, cd: 1.8, side });
        self.events.push(Event::KammySpawned { pos });
    }

    /// Vaincue. A temps : l'etoile, les points (`kammy_won`) et, a chacun, le prix de sa potion.
    pub(crate) fn kammy_defeated(&mut self, pos: Vec2) {
        self.kammy = None;
        self.dispel();
        for _ in 0..6 {
            let v = self.rng.dir() * self.rng.range(40.0, 100.0);
            self.pickups.spawn(PickupKind::RupeeBlue, 5, pos, v, self.rng.range(80.0, 130.0));
        }
        let in_time = self.kammy_left().0 > 0.0;
        let mut refund = 0;
        if in_time {
            self.kammy_won = true;
            self.pickups.spawn(PickupKind::Star, 0, pos, Vec2::ZERO, 130.0);
            for p in std::iter::once(&mut self.player).chain(self.others.iter_mut().map(|h| &mut h.player)) {
                p.rupees += p.potion;
                refund += std::mem::take(&mut p.potion);
            }
        }
        self.events.push(Event::KammyDefeated { pos, in_time, refund });
    }
}
