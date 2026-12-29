//! Les armes du joueur : declenchement selon la famille, projectiles, zones au sol,
//! orbites, explosions. Toutes les touches passent par `World::strike`.
use crate::defs::{Stat, StatusDef, WeaponKind};
use crate::grid::BODY;
use crate::horde::{HitBy, SLOT_MISC, SLOT_ZONE};
use crate::pickups::PickupKind;
use crate::probe::{self, Shape, Touch};
use crate::world::{Event, PlayerInput, Swing, World, DT};
use glam::Vec2;
use std::f32::consts::{FRAC_PI_4, PI, TAU};

/// Trajectoire d'un projectile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjKind {
    /// Ligne droite (fleches, boules de feu, faisceaux).
    Straight,
    /// Aller puis retour vers le joueur.
    Boomerang,
    /// Lancer en cloche, puis meche, puis explosion.
    Lob,
    /// Bloc pose au sol (Somaria) : blesse au contact puis eclate en rayons.
    Block,
    /// Poursuit l'ennemi le plus proche en zigzaguant (abeilles) ; `flight` = vitesse.
    Homing,
    /// Tornade : erre lentement en ondulant, traverse tout (Ocarina) ; `flight` = phase de l'ondulation.
    Tornado,
    /// Oiseau de la Flute : ligne droite d'un bord de l'ecran a l'autre, traverse tout ; `blast` = soin de
    /// la petite fee qu'il lache en passant a hauteur du joueur (0 = aucune).
    Bird,
}

/// Grand Envol : une petite fee au plus toutes les `FAIRY_EVERY` s, qui rend `FAIRY_HEAL` pv (un coeur),
/// lachee seulement si le joueur est blesse.
pub const FAIRY_EVERY: f32 = 25.0;
pub const FAIRY_HEAL: f32 = 10.0;

/// Volee (`WeaponDef::fan`) : nombre de projectiles qui remplit son ouverture. Graine : rayon de contact.
const FAN_FULL: usize = 5;
const SEED_RADIUS: f32 = 4.0;
/// Hauteur d'un projectile, d'une fee ou d'un ennemi au-dessus du sol : dessines a mi-corps, ils se touchent aux pieds, 6 px plus
/// bas. 1.5.1 : le depart (8 px) et la visee (4 px) s'alignent dessus ; avant, tout touchait plus loin en haut qu'en bas.
const LIFT: Vec2 = Vec2::new(0.0, 6.0);
/// Abeille : part de sa vitesse qui la rapproche vraiment de sa cible, zigzag compris.
const BEE_WAY: f32 = 0.8;
/// Aucun ennemi (`Projectile::seen`).
const NOBODY: u32 = u32::MAX;
/// Rebond : cote des cases ou l'on compte les ennemis groupes, et part de la course qui sert a choisir (la cible bouge).
const GROUP: f32 = 32.0;
const BOUNCE_WAY: f32 = 0.9;

#[derive(Clone, Copy, Debug)]
pub struct Projectile {
    pub pos: Vec2,
    pub prev: Vec2,
    pub vel: Vec2,
    pub kind: ProjKind,
    pub weapon: u16,
    /// Emplacement de degats (intervalle entre deux touches), et numero du projectile dans son arme (`HitBy::Shot`).
    pub slot: u8,
    pub key: u8,
    pub damage: f32,
    pub crit: (f32, f32),
    pub knockback: f32,
    pub interval: f32,
    /// Rayon de touche.
    pub radius: f32,
    /// Touches restantes (u32::MAX = illimite).
    pub pierce: u32,
    /// Projectile droit qui traverse : les derniers ennemis touches (`Horde::uid`). Un eclat lent ne les touche pas deux fois.
    pub seen: [u32; 4],
    /// Rebonds restants, et l'ennemi vise par le rebond en cours (`Horde::uid`) : il passe au-dessus des autres.
    pub bounces: u8,
    pub prey: u32,
    /// Vie (s) : trajet, aller du boomerang, meche de la bombe.
    pub life: f32,
    pub age: f32,
    /// Angle d'affichage.
    pub rot: f32,
    /// Hauteur (bombes) et duree du vol.
    pub z: f32,
    pub flight: f32,
    pub start: Vec2,
    pub target: Vec2,
    /// Rayon d'explosion (bombes).
    pub blast: f32,
    pub returning: bool,
    /// Faisceau d'epee (sprite propre).
    pub beam: bool,
    pub dead: bool,
}

/// Zone au sol : flammes persistantes, colonnes de feu (avec delai et frappe initiale).
#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub pos: Vec2,
    pub radius: f32,
    /// Duree apres activation.
    pub life: f32,
    pub age: f32,
    pub delay: f32,
    pub dps: f32,
    /// Degats a l'activation (colonnes).
    pub blast: f32,
    pub knockback: f32,
    pub weapon: u16,
    pub slot: u8,
    /// Coup critique de l'arme (chance, multiplicateur) a l'activation.
    pub crit: (f32, f32),
    /// Numero de la colonne (`HitBy::Shot`).
    pub key: u8,
    pub status: Option<StatusDef>,
    pub fired: bool,
    /// Colonne (Bombos) plutot que flamme au sol.
    pub pillar: bool,
}

/// Projectile ennemi (pierre, fleche, lance, bombe).
#[derive(Clone, Copy, Debug, Default)]
pub struct EnemyShot {
    pub pos: Vec2,
    pub prev: Vec2,
    pub vel: Vec2,
    pub damage: f32,
    pub radius: f32,
    pub life: f32,
    pub age: f32,
    /// Index dans `World::shot_sprites`.
    pub sprite: u16,
    /// Lance en cloche : hauteur, duree du vol, cible, explosion.
    pub lob: bool,
    pub z: f32,
    pub flight: f32,
    pub start: Vec2,
    pub target: Vec2,
    pub dead: bool,
    /// 1.4.1 : tombe du ciel sur `target` (glace) ; eclair (dessine, sans image).
    pub fall: bool,
    pub bolt: bool,
    /// 1.4.1 : demi-tour a cet age (trident) ; 0 : jamais.
    pub turn: f32,
    /// 1.4.1 : eclate en ce nombre de petits tirs a la fin de son vol.
    pub split: u8,
    /// 1.4.1 : tire par un boss (mi-parcours ou final) : les tirs des personnages ne le detruisent pas.
    pub boss: bool,
    /// 1.5.2 : magie de Kammy (`kammy`) : laisse un cercle au sol ; virage vers le joueur (radians par seconde).
    pub magic: bool,
    pub homing: f32,
}

/// 1.4.1 : duree de chute d'un tir qui tombe du ciel (temps pour s'ecarter de son ombre).
pub const FALL_TIME: f32 = 0.9;
/// Rayon du bloc de Somaria sans bonus.
const SOMARIA_BLOCK: f32 = 9.0;
/// Vol d'un tir qui eclate, avant d'eclater.
pub const SPLIT_TIME: f32 = 0.85;

/// Angle (radians) d'un vecteur.
#[inline]
fn ang(v: Vec2) -> f32 {
    libm::atan2f(v.y, v.x)
}

impl World {
    /// Les `n` ennemis les plus proches de `from` a moins de `range` (du plus proche au plus loin).
    pub(crate) fn nearest_enemies(&self, from: Vec2, range: f32, n: usize) -> Vec<usize> {
        self.nearest(from, range, n, false)
    }

    /// Comme `nearest_enemies`, mais un boss a portee passe en tete (armes a cible unique : sans cela,
    /// la horde autour du boss prenait presque tous leurs coups).
    fn nearest_boss_first(&self, from: Vec2, range: f32, n: usize) -> Vec<usize> {
        self.nearest(from, range, n, true)
    }

    fn nearest(&self, from: Vec2, range: f32, n: usize, boss_first: bool) -> Vec<usize> {
        let mut best: Vec<(f32, usize)> = Vec::with_capacity(n + 1);
        let r2 = range * range;
        let horde = &self.horde;
        let enemies = &self.content.enemies;
        self.grid.query(from, range, |i| {
            if horde.hp[i] <= 0.0 {
                return;
            }
            let mut d = (horde.pos[i] - from).length_squared();
            // 1.5.1 : un corps large est a portee des que son bord l'est ; mesuree au centre, l'epee ne partait qu'avec Link
            // deja dans le boss
            if horde.radius[i] > BODY {
                d = (d.sqrt() - horde.radius[i] + BODY).max(0.0).powi(2);
            }
            if d > r2 {
                return;
            }
            let d = if boss_first && enemies[horde.kind[i] as usize].boss { -1.0 } else { d };
            if best.len() < n || d < best[best.len() - 1].0 {
                let at = best.partition_point(|b| b.0 < d);
                best.insert(at, (d, i));
                if best.len() > n {
                    best.pop();
                }
            }
        });
        best.into_iter().map(|b| b.1).collect()
    }

    /// Ennemis a moins de `range` du joueur, `n` au hasard.
    fn random_enemies(&mut self, range: f32, n: usize) -> Vec<usize> {
        let pp = self.player.pos;
        let r2 = range * range;
        let mut all = Vec::new();
        let horde = &self.horde;
        self.grid.query(pp, range, |i| {
            if horde.hp[i] > 0.0 && (horde.pos[i] - pp).length_squared() < r2 {
                all.push(i);
            }
        });
        let mut out = Vec::new();
        while out.len() < n && !all.is_empty() {
            let k = self.rng.below(all.len() as u32) as usize;
            out.push(all.swap_remove(k));
        }
        out
    }

    /// Tous les ennemis a moins de `r` d'un point.
    fn enemies_in(&self, at: Vec2, r: f32) -> Vec<usize> {
        let mut out = Vec::new();
        let horde = &self.horde;
        self.grid.query(at, r + BODY, |i| {
            if horde.hp[i] > 0.0 && (horde.pos[i] - at).length() < r + horde.radius[i] {
                out.push(i);
            }
        });
        out
    }

    /// Ennemis dans un disque frappe par cette arme.
    fn struck(&self, weapon: u16, at: Vec2, r: f32, touch: Touch) -> Vec<usize> {
        probe::seen(Shape { weapon, at, r, arc: None, touch });
        self.enemies_in(at, r)
    }

    pub(crate) fn update_weapons(&mut self, input: &PlayerInput) {
        // a terre, ou en plein choix (coop) : aucune attaque, orbites rangees
        if !self.player.alive || self.player.choosing() {
            self.player.swing = None;
            self.weapons.iter_mut().for_each(|w| w.active = 0.0);
            return;
        }
        self.update_swing();
        self.update_jump();
        for slot in 0..self.weapons.len() {
            let w = self.weapons[slot];
            let kind = self.content.weapons[w.id as usize].kind;
            if kind == WeaponKind::Orbit {
                let ws = &mut self.weapons[slot];
                ws.phase = (ws.phase + w.stats.speed * DT) % TAU;
                ws.active = (ws.active - DT).max(0.0);
            }
            if kind == WeaponKind::Flyby {
                // phase = secondes avant la prochaine petite fee
                self.weapons[slot].phase = (self.weapons[slot].phase - DT).max(0.0);
            }
            self.weapons[slot].cd -= DT;
            if self.weapons[slot].cd > 0.0 {
                continue;
            }
            let fired = match kind {
                WeaponKind::Swing => self.try_swing(slot, input),
                WeaponKind::Projectile => self.fire_projectiles(slot),
                WeaponKind::Boomerang => self.fire_boomerangs(slot),
                WeaponKind::Lob => self.fire_bombs(slot),
                WeaponKind::Slam => self.fire_slam(slot),
                WeaponKind::Orbit => {
                    self.weapons[slot].active = w.stats.duration;
                    true
                }
                WeaponKind::Pillars => self.fire_pillars(slot),
                WeaponKind::Aura => self.fire_aura(slot),
                WeaponKind::Somaria => self.fire_somaria(slot),
                WeaponKind::Bees => self.fire_bees(slot),
                WeaponKind::Jump => self.fire_jump(slot),
                WeaponKind::Tornado => self.fire_tornadoes(slot),
                WeaponKind::Flyby => self.fire_flyby(slot),
            };
            if fired {
                self.weapons[slot].cd = w.stats.cooldown;
                if kind != WeaponKind::Swing {
                    self.events.push(Event::Fire { pos: self.player.pos, weapon: w.id });
                }
            }
        }
        self.update_orbits();
    }

    /// Epee : choisit la direction (cible automatique ou visee) et lance le coup.
    fn try_swing(&mut self, slot: usize, input: &PlayerInput) -> bool {
        if self.player.swing.is_some() {
            return false;
        }
        let w = self.weapons[slot];
        let def = &self.content.weapons[w.id as usize];
        let p = &self.player;
        let dir = if p.auto_attack {
            let range = def.range.max(w.stats.area);
            // 1.5.2 : Kammy en vol est hors de portee des epees
            let near = self.nearest_boss_first(p.pos, range, 2);
            near.iter().find(|&&i| !self.aloft(i)).map(|&i| self.horde.pos[i] - p.pos)
        } else if input.attack {
            Some(input.aim.filter(|a| a.length_squared() > 0.01).unwrap_or(p.facing))
        } else {
            None
        };
        let Some(dir) = dir else { return false };
        let dir = if dir.length_squared() > 1e-6 { dir.normalize() } else { self.player.facing };
        self.player.swing_queue = w.stats.amount.saturating_sub(1);
        // 1.5.1 : une attaque sur deux part de l'autre cote (avec un coup devant et un derriere, c'etait toujours le meme)
        let sign = self.player.swing_sign;
        self.player.swing_sign = -sign;
        self.start_swing(slot, ang(dir), sign);
        true
    }

    fn start_swing(&mut self, slot: usize, angle: f32, sign: f32) {
        let w = self.weapons[slot];
        let def = &self.content.weapons[w.id as usize];
        let dir = Vec2::from_angle(angle);
        // 1.5.0 : la Duree prolonge le faisceau, pas le geste, et la suite de coups tient dans la recharge
        let dur = (w.stats.duration / self.player.stats.duration.max(0.1)).min(w.stats.cooldown / w.stats.amount.max(1) as f32);
        let p = &mut self.player;
        p.facing = dir;
        p.face = crate::horde::face_from(dir, p.face);
        p.swing = Some(Swing {
            id: p.next_swing,
            slot: slot as u8,
            weapon: w.id,
            t: 0.0,
            dur: dur.max(0.06),
            dir: angle,
            arc: def.arc.to_radians(),
            radius: w.stats.area,
            sign,
            hits: 0,
        });
        p.next_swing = p.next_swing.wrapping_add(1);
        let pos = p.pos;
        self.events.push(Event::Swing { pos, angle, weapon: w.id });
        // faisceau de l'Epee de legende
        if let Some(b) = def.beam.clone() {
            let speed = b.speed * self.player.stats.speed;
            self.projectiles.push(Projectile {
                pos: pos - LIFT + dir * 10.0,
                prev: pos - LIFT,
                vel: dir * speed,
                kind: ProjKind::Straight,
                weapon: w.id,
                slot: SLOT_MISC as u8,
                key: self.player.next_swing as u8,
                damage: w.stats.damage * b.damage,
                crit: (w.stats.crit_chance, w.stats.crit_mult),
                knockback: w.stats.knockback * 0.5,
                interval: 0.25,
                radius: 9.0 * self.player.stats.area,
                pierce: u32::MAX,
                seen: [NOBODY; 4],
                bounces: 0,
                prey: NOBODY,
                life: b.life * self.player.stats.duration,
                age: 0.0,
                rot: angle,
                z: 0.0,
                flight: 0.0,
                start: pos,
                target: pos,
                blast: 0.0,
                returning: false,
                beam: true,
                dead: false,
            });
        }
    }

    /// Progression du coup d'epee : balayage et touches.
    fn update_swing(&mut self) {
        let Some(mut sw) = self.player.swing else { return };
        sw.t += DT;
        let slot = sw.slot as usize;
        let Some(w) = self.weapons.get(slot).copied() else {
            self.player.swing = None;
            return;
        };
        let part = |to: f32| {
            let (a, b) = (sw.angle_at(0.0), sw.angle_at(to));
            (a.min(b) - 0.2, a.max(b) + 0.2)
        };
        let (done, whole) = (part(sw.t), part(sw.dur));
        let pp = self.player.pos;
        probe::seen(Shape { weapon: w.id, at: pp, r: sw.radius, arc: Some(done), touch: Touch::Contact });
        let reach = sw.radius + BODY;
        // (distance, ennemi, deja atteint par la lame) dans tout l'arc du coup
        let mut cands: Vec<(f32, usize, bool)> = Vec::new();
        {
            let horde = &self.horde;
            self.grid.query(pp, reach, |i| {
                if horde.hp[i] <= 0.0 {
                    return;
                }
                let d = horde.pos[i] - pp;
                let dist = d.length();
                if dist > sw.radius + horde.radius[i] {
                    return;
                }
                let close = dist < 9.0;
                let mut rel = ang(d) - sw.dir;
                while rel > PI {
                    rel -= TAU;
                }
                while rel < -PI {
                    rel += TAU;
                }
                let aa = sw.dir + rel;
                let within = |(lo, hi): (f32, f32)| close || (lo..=hi).contains(&aa);
                if within(whole) {
                    cands.push((dist, i, within(done)));
                }
            });
        }
        let max_hits = if w.stats.pierce == 0 { u32::MAX } else { w.stats.pierce };
        // le boss puis les plus proches : la limite de cibles protege le devant de Link. 1.5.1 : choisis dans tout l'arc ; au fil de
        // la lame, la limite s'epuisait du cote ou le coup commence
        cands.retain(|c| !self.had_blow(c.1, slot, sw.id as u8) && !self.aloft(c.1));
        let enemies = &self.content.enemies;
        let horde = &self.horde;
        cands.sort_by_key(|&(d, i, _)| (!enemies[horde.kind[i] as usize].boss, (d * 16.0) as u32));
        cands.truncate((max_hits - sw.hits) as usize);
        let interval = sw.dur + 0.02;
        for (_, i, _) in cands.into_iter().filter(|c| c.2) {
            let d = self.horde.pos[i] - pp;
            let dir = if d.length_squared() > 1e-6 { d.normalize() } else { Vec2::from_angle(sw.dir) };
            let status = self.content.weapons[w.id as usize].status;
            if self.strike(i, slot, w.id, w.stats.damage, (w.stats.crit_chance, w.stats.crit_mult), dir, w.stats.knockback, interval, status, HitBy::Blow(sw.id as u8)) {
                sw.hits += 1;
            }
        }
        if sw.t >= sw.dur {
            self.player.swing = None;
            if self.player.swing_queue > 0 {
                self.player.swing_queue -= 1;
                // coup suivant : derriere Link
                self.start_swing(slot, sw.dir + PI, -sw.sign);
            }
        } else {
            self.player.swing = Some(sw);
        }
    }

    fn base_projectile(&mut self, slot: usize, pos: Vec2, vel: Vec2, kind: ProjKind) -> Projectile {
        let key = self.weapons[slot].shots;
        self.weapons[slot].shots = key.wrapping_add(1);
        let w = self.weapons[slot];
        Projectile {
            pos,
            prev: pos,
            vel,
            kind,
            weapon: w.id,
            slot: slot as u8,
            key,
            damage: w.stats.damage,
            crit: (w.stats.crit_chance, w.stats.crit_mult),
            knockback: w.stats.knockback,
            interval: w.stats.hit_interval,
            radius: w.stats.area,
            pierce: if w.stats.pierce == 0 { u32::MAX } else { w.stats.pierce },
            seen: [NOBODY; 4],
            bounces: 0,
            prey: NOBODY,
            life: w.stats.duration,
            age: 0.0,
            rot: ang(vel),
            z: 0.0,
            flight: 0.0,
            start: pos,
            target: pos,
            blast: 0.0,
            returning: false,
            beam: false,
            dead: false,
        }
    }

    /// Arcs, lance-pierre (`fan`) : toute la volee vers la cible la plus proche. Baguettes : un projectile par cible
    /// proche, les surplus en eventail.
    fn fire_projectiles(&mut self, slot: usize) -> bool {
        let w = self.weapons[slot];
        let def = &self.content.weapons[w.id as usize];
        let (range, spread) = (def.range, def.arc.to_radians());
        let origin = self.player.pos - LIFT;
        let n = w.stats.amount.max(1) as usize;
        let (fan, burst, bounce) = (def.fan, def.burst, def.bounce);
        // volee : le plus proche, meme avec un boss (toute partie au boss, elle laisserait la horde au contact)
        let targets = if fan { self.nearest_enemies(self.player.pos, range, 1) } else { self.nearest_boss_first(self.player.pos, range, n) };
        let Some(&first) = targets.first() else { return false };
        let base_dir = (self.horde.pos[first] - self.player.pos).normalize_or(self.player.facing);
        // cinq projectiles remplissent l'ouverture, les suivants se serrent
        let step = spread / (n.max(FAN_FULL) - 1) as f32;
        // 1.5.1 : en nombre pair, le projectile de trop change de cote a chaque volee (l'Arc d'argent en tirait toujours deux a gauche
        // et un a droite)
        let first_side = if (w.shots as usize / n).is_multiple_of(2) { -1.0 } else { 1.0 };
        for k in 0..n {
            // le premier droit sur la cible, les autres de part et d'autre
            let side = if k % 2 == 0 { -first_side } else { first_side };
            let dir = fan.then(|| Vec2::from_angle(ang(base_dir) + side * k.div_ceil(2) as f32 * step));
            let dir = dir.unwrap_or_else(|| match targets.get(k) {
                Some(&i) => (self.horde.pos[i] - self.player.pos).normalize_or(base_dir),
                None => Vec2::from_angle(ang(base_dir) + side * k.div_ceil(2) as f32 * spread.max(0.15)),
            });
            let mut p = self.base_projectile(slot, origin + dir * 6.0, dir * w.stats.speed, ProjKind::Straight);
            if burst {
                (p.radius, p.blast) = (SEED_RADIUS, p.radius);
                p.bounces = bounce;
            }
            self.projectiles.push(p);
        }
        true
    }

    /// Boomerangs : vers les ennemis proches (ou devant), retour au joueur. Boomerang (`forward`) : les
    /// siens partent dans la direction de marche, en eventail ; les bonus de quantite du joueur gardent
    /// leur cible.
    fn fire_boomerangs(&mut self, slot: usize) -> bool {
        let w = self.weapons[slot];
        let def = &self.content.weapons[w.id as usize];
        let (range, forward, spread) = (def.range, def.forward, def.arc.to_radians());
        let n = w.stats.amount.max(1) as usize;
        // 1.5.1 : pas de lancer sur un ennemi hors d'atteinte (aller : 0,8 x vitesse x duree), la recharge etait perdue
        let range = range.min(0.8 * w.stats.speed * w.stats.duration + w.stats.area + 8.0);
        let own = if forward { n.saturating_sub(self.player.stats.amount as usize).max(1) } else { 0 };
        let targets = self.nearest_enemies(self.player.pos, range, (n - own).max(1));
        if targets.is_empty() {
            return false;
        }
        let origin = self.player.pos - LIFT;
        let p = &self.player;
        let ahead = if p.vel.length_squared() > 1.0 { p.vel.normalize() } else { p.facing };
        let chain = self.content.weapons[w.id as usize].chain;
        for k in 0..n {
            let dir = if k < own {
                Vec2::from_angle(ang(ahead) + (k as f32 - (own as f32 - 1.0) * 0.5) * spread)
            } else {
                match targets.get(k - own) {
                    Some(&i) => (self.horde.pos[i] - self.player.pos).normalize_or(self.player.facing),
                    None => Vec2::from_angle(ang(self.player.facing) + k as f32 * TAU / n as f32),
                }
            };
            let mut p = self.base_projectile(slot, origin, dir * w.stats.speed, ProjKind::Boomerang);
            // 1.5.1 : un boomerang passe son premier pas dans la main : il touche tout ce qui colle le joueur, derriere lui aussi
            p.age = if chain { 0.0 } else { -DT };
            self.projectiles.push(p);
        }
        true
    }

    /// Bombes : lancees en cloche sur des ennemis proches.
    fn fire_bombs(&mut self, slot: usize) -> bool {
        let w = self.weapons[slot];
        let range = self.content.weapons[w.id as usize].range;
        let n = w.stats.amount.max(1) as usize;
        let targets = self.random_enemies(range, n);
        if targets.is_empty() {
            return false;
        }
        let origin = self.player.pos;
        for k in 0..n {
            let target = match targets.get(k) {
                Some(&i) => self.horde.pos[i] + self.rng.dir() * self.rng.range(0.0, 10.0),
                None => origin + self.rng.dir() * self.rng.range(30.0, range * 0.6),
            };
            let flight = 0.42 + self.rng.range(0.0, 0.12);
            let mut p = self.base_projectile(slot, origin - Vec2::new(0.0, 4.0), (target - origin) / flight, ProjKind::Lob);
            p.flight = flight;
            p.start = origin;
            p.target = target;
            p.blast = w.stats.area;
            p.radius = 0.0;
            p.interval = 0.05;
            p.rot = 0.0;
            self.projectiles.push(p);
        }
        true
    }

    /// Marteau, Quake : frappe autour du joueur (si un ennemi est a portee).
    fn fire_slam(&mut self, slot: usize) -> bool {
        let w = self.weapons[slot];
        let pp = self.player.pos;
        let r = w.stats.area;
        let hit = self.enemies_in(pp, r);
        if hit.is_empty() {
            return false;
        }
        self.slam_at(slot, pp, hit);
        true
    }

    /// Frappe au sol : degats pleins au centre, 60 % au bord ; flammes au sol si l'arme en laisse (Feu de Din).
    fn slam_at(&mut self, slot: usize, pp: Vec2, hit: Vec<usize>) {
        let w = self.weapons[slot];
        let r = w.stats.area;
        let (status, zone) = {
            let def = &self.content.weapons[w.id as usize];
            (def.status, def.zone)
        };
        // au plus 8 flammes par frappe (la foule en laisserait des dizaines). 1.5.1 : reparties ; les huit premieres de la grille
        // tombaient toutes en haut
        let every = hit.len().div_ceil(8).max(1);
        probe::seen(Shape { weapon: w.id, at: pp, r, arc: None, touch: Touch::Blow });
        for (n, i) in hit.into_iter().enumerate() {
            let d = self.horde.pos[i] - pp;
            let dir = d.normalize_or(Vec2::Y);
            let f = 1.0 - 0.4 * (d.length() / r).min(1.0);
            if self.strike(i, slot, w.id, w.stats.damage * f, (w.stats.crit_chance, w.stats.crit_mult), dir, w.stats.knockback * f, 0.1, status, HitBy::Weapon) {
                if let Some(z) = zone.filter(|_| n.is_multiple_of(every)) {
                    self.add_flame(self.horde.pos[i], z.radius, z.time, z.dps, w.id);
                }
            }
        }
        self.events.push(Event::Slam { pos: pp, radius: r, weapon: w.id });
    }

    /// Plume de Roc : saute (invincible) quand un ennemi est proche.
    fn fire_jump(&mut self, slot: usize) -> bool {
        if self.player.jump > 0.0 {
            return false;
        }
        let w = self.weapons[slot];
        let range = self.content.weapons[w.id as usize].range;
        if self.nearest_enemies(self.player.pos, range, 1).is_empty() {
            return false;
        }
        let dur = w.stats.duration.max(0.2);
        let p = &mut self.player;
        p.jump = dur;
        p.jump_dur = dur;
        p.jump_slot = slot as u8;
        p.invuln = p.invuln.max(dur + 0.05);
        true
    }

    /// Saut en cours : a l'atterrissage, onde de choc autour du joueur.
    fn update_jump(&mut self) {
        if self.player.jump <= 0.0 {
            return;
        }
        self.player.jump -= DT;
        if self.player.jump > 0.0 {
            return;
        }
        self.player.jump = 0.0;
        let slot = self.player.jump_slot as usize;
        if slot >= self.weapons.len() || self.content.weapons[self.weapons[slot].id as usize].kind != WeaponKind::Jump {
            return;
        }
        let pp = self.player.pos;
        let hit = self.enemies_in(pp, self.weapons[slot].stats.area);
        self.slam_at(slot, pp, hit);
    }

    /// Ocarina : tornades lancees vers des ennemis a l'ecran, qui errent ensuite.
    fn fire_tornadoes(&mut self, slot: usize) -> bool {
        let w = self.weapons[slot];
        let range = self.content.weapons[w.id as usize].range;
        let n = w.stats.amount.max(1) as usize;
        let targets = self.random_enemies(range, n);
        if targets.is_empty() {
            return false;
        }
        let origin = self.player.pos - LIFT;
        for k in 0..n {
            let dir = match targets.get(k) {
                Some(&i) => (self.horde.pos[i] - self.player.pos).normalize_or(self.player.facing),
                None => self.rng.dir(),
            };
            let mut p = self.base_projectile(slot, origin + dir * 8.0, dir * w.stats.speed, ProjKind::Tornado);
            p.pierce = u32::MAX;
            p.flight = self.rng.f() * TAU;
            p.rot = 0.0;
            self.projectiles.push(p);
        }
        true
    }

    /// Flute : l'oiseau entre par un bord de l'ecran sur la ligne d'un ennemi et le traverse en entier.
    /// Plusieurs oiseaux : un ennemi chacun ; fusion (`fan`) : tous ensemble en eventail (`arc` degres
    /// d'ecart) autour du meme ennemi, celui du milieu lache une petite fee si le joueur est blesse.
    fn fire_flyby(&mut self, slot: usize) -> bool {
        let w = self.weapons[slot];
        let def = &self.content.weapons[w.id as usize];
        let (range, fan, arc) = (def.range, def.fan, def.arc.to_radians());
        let n = w.stats.amount.max(1) as usize;
        // beaucoup d'oiseaux (bonus +1) : l'eventail se resserre, les plus ecartes restent a 45 degres
        // (un oiseau presque vertical partirait de tres loin et volerait des secondes hors de l'ecran)
        let spread = arc.min(FRAC_PI_4 / ((n - 1) as f32 * 0.5).max(1.0));
        let targets = self.random_enemies(range, if fan { 1 } else { n });
        if targets.is_empty() {
            return false;
        }
        let side = if self.rng.f() < 0.5 { -1.0 } else { 1.0 };
        let half = self.view_half.x + 24.0;
        let (px, hurt) = (self.player.pos.x, self.player.hp < self.player.max_hp);
        for k in 0..n {
            // centre de touche (pos + 6) sur les pieds de l'ennemi vise
            // plus d'oiseaux que d'ennemis (boss seul) : les autres volent a cote
            let wing = if fan { 0.0 } else { (k / targets.len()) as f32 * 7.0 * if k % 2 == 0 { 1.0 } else { -1.0 } };
            let t = self.horde.pos[targets[if fan { 0 } else { k % targets.len() }]] - Vec2::new(0.0, 6.0 + wing);
            let a = if fan { (k as f32 - (n - 1) as f32 * 0.5) * spread } else { 0.0 };
            let dir = Vec2::from_angle(a).rotate(Vec2::new(side, 0.0));
            let start = t - dir * ((t.x - (px - side * half)) / dir.x);
            let mut p = self.base_projectile(slot, start, dir * w.stats.speed, ProjKind::Bird);
            p.pierce = u32::MAX;
            p.life = 2.0 * half / dir.x.abs() / w.stats.speed.max(1.0);
            if fan && k == n / 2 && hurt && self.weapons[slot].phase <= 0.0 {
                p.blast = FAIRY_HEAL;
                self.weapons[slot].phase = FAIRY_EVERY;
            }
            self.projectiles.push(p);
        }
        true
    }

    /// Bombos : colonnes de feu sur des ennemis a l'ecran, en cascade.
    fn fire_pillars(&mut self, slot: usize) -> bool {
        let w = self.weapons[slot];
        let def = &self.content.weapons[w.id as usize];
        let (range, status, zone) = (def.range, def.status, def.zone);
        let n = w.stats.amount.max(1) as usize;
        let targets = self.random_enemies(range, n);
        if targets.is_empty() {
            return false;
        }
        for k in 0..n {
            // moins d'ennemis que de colonnes (boss seul) : les autres tombent tout pres
            let near = if k < targets.len() { Vec2::ZERO } else { self.rng.dir() * self.rng.range(4.0, 12.0) };
            let pos = self.horde.pos[targets[k % targets.len()]] + near;
            self.zones.push(Zone {
                pos,
                radius: w.stats.area,
                life: zone.map(|z| z.time).unwrap_or(0.6) * self.player.stats.duration,
                age: 0.0,
                delay: 0.07 * k as f32,
                dps: zone.map(|z| z.dps).unwrap_or(0.0) * self.player.stats.might * (1.0 + w.boost.damage),
                blast: w.stats.damage,
                knockback: w.stats.knockback,
                weapon: w.id,
                slot: slot as u8,
                crit: (w.stats.crit_chance, w.stats.crit_mult),
                key: k as u8,
                status,
                fired: false,
                pillar: true,
            });
        }
        true
    }

    /// Poudre magique : blesse tout ce qui est dans le nuage autour du joueur.
    fn fire_aura(&mut self, slot: usize) -> bool {
        let w = self.weapons[slot];
        let pp = self.player.pos;
        let status = self.content.weapons[w.id as usize].status;
        // 1.5.0 : la recharge fait le rythme ; un delai de touche plus long qu'elle perdait un coup sur deux
        let interval = w.stats.hit_interval.min(w.stats.cooldown * 0.9);
        for i in self.struck(w.id, pp, w.stats.area, Touch::Blow) {
            let dir = (self.horde.pos[i] - pp).normalize_or(Vec2::Y);
            // 1.5.1 : un boss n'est ni repousse ni etourdi par une jarre (ni par un nuage) ; degats et brulure restent
            let boss = self.content.enemies[self.horde.kind[i] as usize].boss;
            let (knock, status) = if boss { (0.0, status.filter(|s| matches!(s, StatusDef::Burn { .. }))) } else { (w.stats.knockback, status) };
            self.strike(i, slot, w.id, w.stats.damage, (w.stats.crit_chance, w.stats.crit_mult), dir, knock, interval, status, HitBy::Weapon);
        }
        true
    }

    /// Canne de Somaria : pose des blocs sur des ennemis proches.
    fn fire_somaria(&mut self, slot: usize) -> bool {
        let w = self.weapons[slot];
        let range = self.content.weapons[w.id as usize].range;
        let n = w.stats.amount.max(1) as usize;
        let targets = self.random_enemies(range, n);
        if targets.is_empty() {
            return false;
        }
        for k in 0..n {
            let at = match targets.get(k) {
                Some(&i) => self.horde.pos[i],
                None => self.player.pos + self.rng.dir() * self.rng.range(30.0, 70.0),
            };
            // le point de touche est 6 px sous la position : le bloc couvre l'ennemi
            let mut p = self.base_projectile(slot, at - LIFT, Vec2::ZERO, ProjKind::Block);
            p.rot = 0.0;
            // 1.5.1 : la zone d'une carte de champion compte aussi
            p.radius = SOMARIA_BLOCK * (self.player.stats.area * (1.0 + w.boost.area)).sqrt();
            self.projectiles.push(p);
        }
        true
    }

    /// Le bloc eclate : rayons dans toutes les directions.
    fn somaria_burst(&mut self, p: &Projectile) {
        let def = &self.content.weapons[p.weapon as usize];
        let Some(b) = def.beam.clone() else { return };
        let n = def.rays.max(1);
        let st = self.player.stats;
        // zone de l'arme a la pose du bloc
        let area = (p.radius / SOMARIA_BLOCK) * (p.radius / SOMARIA_BLOCK);
        for k in 0..n {
            let a = k as f32 * TAU / n as f32;
            let dir = Vec2::from_angle(a);
            self.projectiles.push(Projectile {
                pos: p.pos + dir * 4.0,
                prev: p.pos,
                vel: dir * b.speed * (1.0 + (st.speed - 1.0) * def.share(Stat::Speed)),
                kind: ProjKind::Straight,
                weapon: p.weapon,
                slot: p.slot,
                key: p.key,
                damage: p.damage * b.damage,
                crit: p.crit,
                knockback: p.knockback * 0.6,
                interval: 0.3,
                radius: 7.0 * area,
                pierce: u32::MAX,
                seen: [NOBODY; 4],
                bounces: 0,
                prey: NOBODY,
                life: b.life * st.duration,
                age: 0.0,
                rot: a,
                z: 0.0,
                flight: 0.0,
                start: p.pos,
                target: p.pos,
                blast: 0.0,
                returning: false,
                beam: true,
                dead: false,
            });
        }
        self.events.push(Event::Burst { pos: p.pos, weapon: p.weapon });
    }

    /// Abeilles : s'envolent autour du joueur puis piquent les ennemis.
    fn fire_bees(&mut self, slot: usize) -> bool {
        let w = self.weapons[slot];
        let range = self.content.weapons[w.id as usize].range;
        if self.nearest_enemies(self.player.pos, range, 1).is_empty() && self.bars_in_view().is_empty() {
            return false;
        }
        let origin = self.player.pos - LIFT;
        for _ in 0..w.stats.amount.max(1) {
            let dir = self.rng.dir();
            let mut p = self.base_projectile(slot, origin + dir * 4.0, dir * w.stats.speed * 0.7, ProjKind::Homing);
            p.flight = w.stats.speed;
            // phase du zigzag
            p.target = Vec2::new(self.rng.f() * TAU, 0.0);
            self.projectiles.push(p);
        }
        true
    }


    fn update_orbits(&mut self) {
        for slot in 0..self.weapons.len() {
            let w = self.weapons[slot];
            let def = &self.content.weapons[w.id as usize];
            if def.kind != WeaponKind::Orbit || w.active <= 0.0 {
                continue;
            }
            let status = def.status;
            let center = self.player.pos;
            let pts = w.orbit_points(center, w.phase);
            let hit_r = w.orb_radius(self.player.stats.area);
            for (k, pt) in pts.into_iter().enumerate() {
                for i in self.struck(w.id, pt, hit_r, Touch::Contact) {
                    let dir = (self.horde.pos[i] - center).normalize_or(Vec2::Y);
                    self.strike(i, slot, w.id, w.stats.damage, (w.stats.crit_chance, w.stats.crit_mult), dir, w.stats.knockback, w.stats.hit_interval, status, HitBy::Shot(k as u8));
                }
            }
        }
    }

    pub(crate) fn update_projectiles(&mut self) {
        let mut list = std::mem::take(&mut self.projectiles);
        let pp = self.player.pos - LIFT;
        let bars = if list.iter().any(|p| p.kind == ProjKind::Homing) { self.bars_in_view() } else { Vec::new() };
        for p in list.iter_mut() {
            p.prev = p.pos;
            p.age += DT;
            // abeille partie vers un ennemi a barre de vie
            let mut hunting = false;
            match p.kind {
                ProjKind::Straight => {
                    if p.prey != NOBODY {
                        let h = &self.horde;
                        match (0..h.len()).find(|&i| h.uid[i] == p.prey && h.hp[i] > 0.0 && h.z[i] >= 0.0) {
                            Some(i) => {
                                p.vel = (h.pos[i] - LIFT - p.pos).normalize_or(p.vel.normalize_or(Vec2::X)) * p.vel.length();
                                p.rot = ang(p.vel);
                            }
                            // vaincu entre-temps : la graine continue tout droit, sur le premier venu
                            None => p.prey = NOBODY,
                        }
                    }
                    p.pos += p.vel * DT;
                    if p.age >= p.life {
                        p.dead = true;
                        self.projectile_end(p);
                    }
                }
                ProjKind::Boomerang => {
                    let def = &self.content.weapons[p.weapon as usize];
                    p.rot += def.spin * DT;
                    if !p.returning {
                        // ralentit jusqu'a l'arret, puis revient
                        let u = (p.age / p.life.max(0.05)).min(1.0);
                        if p.age > 0.0 {
                            p.pos += p.vel * (1.0 - u) * 1.6 * DT;
                        }
                        if u >= 1.0 {
                            p.returning = true;
                            p.age = 0.0;
                        }
                    } else {
                        let to = pp - p.pos;
                        let d = to.length();
                        let sp = p.vel.length() * (0.6 + p.age * 2.5).min(1.6);
                        // 1.5.1 : jamais plus loin que le joueur (tres rapide, il passait d'un cote a l'autre 4 s)
                        p.pos += to / d.max(0.001) * (sp * DT).min(d);
                        if d < 8.0 || p.age > 4.0 {
                            p.dead = true;
                        }
                    }
                }
                ProjKind::Lob => {
                    if p.age < p.flight {
                        let u = p.age / p.flight;
                        p.pos = p.start.lerp(p.target, u) - Vec2::new(0.0, 4.0);
                        p.z = 4.0 * u * (1.0 - u) * 36.0;
                    } else {
                        p.z = 0.0;
                        p.pos = p.target;
                        if p.age >= p.flight + p.life {
                            p.dead = true;
                            let (pos, r, dmg, kb, w, slot) = (p.pos, p.blast, p.damage, p.knockback, p.weapon, p.slot);
                            self.explode(pos, r, dmg, kb, w, slot as usize, p.crit, HitBy::Shot(p.key));
                        }
                    }
                    continue;
                }
                ProjKind::Block => {
                    if p.age >= p.life {
                        p.dead = true;
                        self.somaria_burst(p);
                    }
                }
                ProjKind::Tornado => {
                    // ondule autour de sa direction et tourne sur elle-meme
                    let a = libm::sinf(p.age * 1.7 + p.flight) * 1.4 * DT;
                    p.vel = Vec2::from_angle(ang(p.vel) + a) * p.vel.length();
                    p.pos += p.vel * DT;
                    p.rot += 9.0 * DT;
                    if p.age >= p.life {
                        p.dead = true;
                    }
                }
                ProjKind::Bird => {
                    p.pos += p.vel * DT;
                    let px = self.player.pos.x;
                    if p.blast > 0.0 && (p.prev.x - px) * (p.pos.x - px) <= 0.0 {
                        let pos = p.pos + LIFT;
                        self.pickups.spawn(PickupKind::Fairy, p.blast as u32, pos, Vec2::ZERO, 50.0);
                        p.blast = 0.0;
                    }
                    if p.age >= p.life {
                        p.dead = true;
                    }
                }
                ProjKind::Homing => {
                    // 1.5.1 : la plus proche de ses pieds a elle ; vue de 6 px plus haut, elle remontait toujours vers le haut de la horde
                    let from = p.pos + LIFT;
                    // 1.5.1 : d'abord un ennemi a barre de vie visible qu'elle peut atteindre avant de tomber (les boss avant les autres) ;
                    // elle passe au-dessus de la horde sans y perdre ses piqures. Sinon, l'ennemi le plus proche
                    let h = &self.horde;
                    let reach = p.flight * (p.life - p.age) * BEE_WAY;
                    let rank = |i: usize| (!self.content.enemies[h.kind[i] as usize].boss, (h.pos[i] - from).length() - h.radius[i]);
                    let prey = bars.iter().map(|&i| (rank(i), i)).filter(|&((_, d), i)| h.hp[i] > 0.0 && d <= reach);
                    let prey = prey.min_by(|(a, _), (b, _)| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))).map(|(_, i)| i);
                    hunting = prey.is_some();
                    let near = prey.or_else(|| self.nearest_enemies(from, 150.0, 1).first().copied());
                    let fwd = p.vel.normalize_or(Vec2::X);
                    let want = match near {
                        Some(i) => (self.horde.pos[i] - LIFT - p.pos).normalize_or(fwd),
                        None => fwd,
                    };
                    let wob = Vec2::from_angle(ang(want) + libm::sinf(p.age * 9.0 + p.target.x) * 0.8);
                    p.vel += (wob * p.flight - p.vel) * (6.0 * DT);
                    p.pos += p.vel * DT;
                    p.rot = ang(p.vel);
                    if p.age >= p.life {
                        p.dead = true;
                    }
                }
            }
            if p.dead || p.radius <= 0.0 {
                continue;
            }
            if p.kind == ProjKind::Straight && !p.beam && self.content.weapons[p.weapon as usize].parry {
                for s in self.shots.iter_mut().filter(|s| !s.lob && !s.dead && !s.boss) {
                    if (s.pos - p.pos).length() < s.radius + p.radius + 3.0 {
                        s.dead = true;
                        self.events.push(Event::ShotParried { pos: s.pos });
                    }
                }
            }
            // touches
            let pos = p.pos + LIFT;
            let mut hits = self.struck(p.weapon, pos, p.radius, Touch::Contact);
            if hunting {
                hits.retain(|&i| self.has_bar(i));
            }
            // 1.5.1 : le plus proche d'abord ; dans l'ordre de la grille, une fleche prenait l'ennemi du haut, puis de gauche
            if p.pierce != u32::MAX {
                let at = &self.horde.pos;
                hits.sort_by(|&a, &b| at[a].distance_squared(pos).total_cmp(&at[b].distance_squared(pos)));
            }
            // graine, eclat du blizzard : eclate sur le premier ennemi touche (lui compris), au lieu de traverser
            if p.kind == ProjKind::Straight && p.blast > 0.0 {
                let uid = &self.horde.uid;
                hits.retain(|&i| if p.prey == NOBODY { uid[i] != p.seen[0] } else { uid[i] == p.prey });
                if let Some(&first) = hits.first() {
                    p.dead = true;
                    let at = p.pos + LIFT;
                    let status = self.content.weapons[p.weapon as usize].status;
                    for i in self.struck(p.weapon, at, p.blast, Touch::Blow) {
                        let dir = (self.horde.pos[i] - at).normalize_or(Vec2::Y);
                        self.strike(i, p.slot as usize, p.weapon, p.damage, p.crit, dir, p.knockback, p.interval, status, HitBy::Shot(p.key));
                    }
                    self.events.push(Event::Pop { pos: at, radius: p.blast, weapon: p.weapon });
                    self.bounce(p, self.horde.uid[first]);
                }
                continue;
            }
            let (status, zone) = {
                let def = &self.content.weapons[p.weapon as usize];
                (if p.beam { None } else { def.status }, if p.beam { None } else { def.zone })
            };
            let through = p.kind == ProjKind::Straight && p.pierce != u32::MAX;
            for i in hits {
                let uid = self.horde.uid[i];
                if through && p.seen.contains(&uid) {
                    continue;
                }
                let part = if p.seen[0] == NOBODY { 1.0 } else { self.content.weapons[p.weapon as usize].pierced };
                let dir = p.vel.normalize_or(Vec2::Y);
                if self.strike(i, p.slot as usize, p.weapon, p.damage * part, p.crit, dir, p.knockback, p.interval, status, HitBy::Shot(p.key)) {
                    if let Some(z) = zone {
                        self.add_flame(self.horde.pos[i], z.radius, z.time, z.dps, p.weapon);
                    }
                    if through {
                        p.seen.rotate_right(1);
                        p.seen[0] = uid;
                    }
                    if p.pierce != u32::MAX {
                        p.pierce = p.pierce.saturating_sub(1);
                        if p.pierce == 0 {
                            p.dead = true;
                            break;
                        }
                    }
                }
            }
        }
        list.retain(|p| !p.dead);
        self.shots.retain(|s| !s.dead);
        // projectiles tires pendant la mise a jour (rayons de Somaria) + liste traitee
        list.append(&mut self.projectiles);
        self.projectiles = list;
    }

    /// Graine qui vient d'eclater sur `hit` : elle repart vers un autre ennemi visible a sa portee. Toujours un ennemi a barre de vie
    /// s'il y en a un (les boss avant les autres, puis le plus proche) ; sinon le plus gros groupe, chaque graine sur un des siens.
    fn bounce(&self, p: &mut Projectile, hit: u32) {
        if p.bounces == 0 {
            return;
        }
        let from = p.pos + LIFT;
        let reach = p.vel.length() * p.life * BOUNCE_WAY;
        let (h, me) = (&self.horde, self.player.pos);
        let half = (reach / GROUP) as i32 + 1;
        let side = 2 * half + 1;
        let mut near: Vec<(i32, usize)> = Vec::new();
        let mut bar: Option<((bool, f32), usize)> = None;
        self.grid.query(from, reach, |i| {
            let d = (h.pos[i] - from).length() - h.radius[i];
            let seen = (h.pos[i] - me).abs().cmple(self.view_half + Vec2::splat(h.radius[i])).all();
            if h.hp[i] <= 0.0 || h.z[i] < 0.0 || h.uid[i] == hit || d > reach || !seen {
                return;
            }
            if self.has_bar(i) {
                let rank = (!self.content.enemies[h.kind[i] as usize].boss, d);
                if bar.is_none_or(|(b, _)| rank < b) {
                    bar = Some((rank, i));
                }
            }
            let c = ((h.pos[i] - from) / GROUP + 0.5).floor().as_ivec2().clamp(glam::IVec2::splat(-half), glam::IVec2::splat(half)) + half;
            near.push((c.y * side + c.x, i));
        });
        let prey = bar.map(|(_, i)| i).or_else(|| {
            let mut cells = vec![0u32; (side * side) as usize];
            near.iter().for_each(|&(c, _)| cells[c as usize] += 1);
            // a egalite, la case la plus proche
            let gap = |c: i32| (c % side - half).pow(2) + (c / side - half).pow(2);
            let best = near.iter().map(|&(c, _)| c).min_by_key(|&c| (u32::MAX - cells[c as usize], gap(c), c))?;
            let group: Vec<usize> = near.iter().filter(|n| n.0 == best).map(|n| n.1).collect();
            Some(group[p.key as usize % group.len()])
        });
        let Some(i) = prey else { return };
        p.vel = (h.pos[i] - from).normalize_or(Vec2::Y) * p.vel.length();
        p.rot = ang(p.vel);
        p.prey = h.uid[i];
        p.seen[0] = hit;
        p.bounces -= 1;
        // une autre touche que la premiere, pour l'ennemi que les deux eclats atteignent
        p.key ^= 16;
        p.age = 0.0;
        p.dead = false;
    }

    /// Fin de course d'un projectile droit (boule de feu : laisse une flamme).
    fn projectile_end(&mut self, p: &Projectile) {
        if p.beam {
            return;
        }
        if let Some(z) = self.content.weapons[p.weapon as usize].zone {
            self.add_flame(p.pos + LIFT, z.radius, z.time * 0.6, z.dps, p.weapon);
        }
    }

    fn add_flame(&mut self, pos: Vec2, radius: f32, time: f32, dps: f32, weapon: u16) {
        if self.zones.len() >= 160 {
            return;
        }
        let st = self.player.stats;
        let boost = self.weapons.iter().find(|w| w.id == weapon).map_or(0.0, |w| w.boost.damage);
        self.zones.push(Zone {
            pos,
            radius: radius * st.area,
            life: time * st.duration,
            age: 0.0,
            delay: 0.0,
            dps: dps * st.might * (1.0 + boost),
            blast: 0.0,
            knockback: 0.0,
            weapon,
            slot: SLOT_ZONE as u8,
            crit: (0.0, 1.0),
            key: 0,
            status: None,
            fired: true,
            pillar: false,
        });
    }

    /// Explosion : degats et recul dans un rayon.
    #[allow(clippy::too_many_arguments)]
    fn explode(&mut self, pos: Vec2, r: f32, dmg: f32, kb: f32, weapon: u16, slot: usize, crit: (f32, f32), by: HitBy) {
        let status = self.content.weapons[weapon as usize].status;
        for i in self.struck(weapon, pos, r, Touch::Blow) {
            let d = self.horde.pos[i] - pos;
            let dir = d.normalize_or(Vec2::Y);
            let f = 1.0 - 0.35 * (d.length() / r).min(1.0);
            self.strike(i, slot, weapon, dmg * f, crit, dir, kb * f, 0.05, status, by);
        }
        self.events.push(Event::Explosion { pos, radius: r, weapon });
    }

    pub(crate) fn update_zones(&mut self) {
        let mut zones = std::mem::take(&mut self.zones);
        let tick_burn = self.ticks.is_multiple_of(probe::BURN);
        for z in zones.iter_mut() {
            z.age += DT;
            if !z.fired && z.age >= z.delay {
                z.fired = true;
                if z.blast > 0.0 {
                    for i in self.struck(z.weapon, z.pos, z.radius, Touch::Blow) {
                        let dir = (self.horde.pos[i] - z.pos).normalize_or(Vec2::Y);
                        self.strike(i, z.slot as usize, z.weapon, z.blast, z.crit, dir, z.knockback, 0.3, z.status, HitBy::Shot(z.key));
                    }
                    self.events.push(Event::Pillar { pos: z.pos, radius: z.radius, weapon: z.weapon });
                }
            }
            if z.fired && z.dps > 0.0 && tick_burn {
                for i in self.struck(z.weapon, z.pos, z.radius * 0.8, Touch::Burn) {
                    self.strike(i, SLOT_ZONE, z.weapon, z.dps * 0.25, (0.0, 1.0), Vec2::ZERO, 0.0, 0.24, None, HitBy::Weapon);
                }
            }
        }
        zones.retain(|z| z.age < z.delay + z.life);
        zones.append(&mut self.zones);
        self.zones = zones;
    }

    /// Effets d'etat : brulure et spores (degats echelonnes), gel et etourdissement (minuteries).
    pub(crate) fn update_statuses(&mut self) {
        let t = self.ticks;
        for i in 0..self.horde.len() {
            let h = &mut self.horde;
            h.freeze[i] = (h.freeze[i] - DT).max(0.0);
            h.stun[i] = (h.stun[i] - DT).max(0.0);
            h.cc_lock[i] = (h.cc_lock[i] - DT).max(0.0);
            let half = (t + h.uid[i] as u64).is_multiple_of(30);
            let (left, dps) = h.spore[i];
            if left > 0.0 {
                h.spore[i].0 = left - DT;
                if half {
                    self.damage_enemy(i, dps * 0.5, false, Vec2::ZERO, 0.0, crate::spores::SOURCE);
                }
            }
            let h = &mut self.horde;
            if h.burn[i] > 0.0 {
                h.burn[i] -= DT;
                if half && h.hp[i] > 0.0 {
                    let dmg = h.burn_dps[i] * 0.5;
                    if h.burn[i] <= 0.0 {
                        h.burn_dps[i] = 0.0;
                    }
                    let (hp, by) = (h.hp[i], h.burn_by[i]);
                    self.damage_enemy(i, dmg, false, Vec2::ZERO, 0.0, u16::MAX);
                    self.credit(by, hp - self.horde.hp[i].max(0.0));
                }
            }
        }
    }
}
