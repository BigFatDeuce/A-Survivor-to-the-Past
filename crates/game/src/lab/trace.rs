//! Mouchard d'une partie : ce que fait le joueur (deplacements, distances, prises de risque), ce qu'il trouve et d'ou
//! cela vient. Le meme code lit les robots du labo et, copie dans une ancienne version, les replays de vrais joueurs :
//! les deux se comparent chiffre a chiffre. N'utilise que l'etat public du monde, ne change jamais rien.
use serde::{Deserialize, Serialize};
use sim::glam::Vec2;
use sim::{Event, World, DT};

/// Pas entre deux releves de position (0,1 s).
const EVERY: u32 = 6;
/// Tranches de 5 s : ligne droite ou sur-place.
const STRAIGHT: usize = 50;
pub const KINDS: usize = sim::pickups::PickupKind::Puff as usize + 1;
/// Bilan d'une partie. Les rythmes sont par minute de partie.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Trace {
    pub map: String,
    pub character: String,
    pub secs: f32,
    pub won: bool,
    /// Distance parcourue (px/min), part du temps en mouvement, avance nette sur 5 s / chemin parcouru (1 = tout droit),
    /// changements de direction de plus de 35 degres.
    pub path: f32,
    pub moving: f32,
    pub straight: f32,
    pub turns: f32,
    pub dashes: f32,
    /// Distance de l'ennemi le plus proche : 10 %, moitie et 90 % du temps (px, centre a centre).
    pub near: [f32; 3],
    /// Ennemis a moins de 60 et de 120 px, en moyenne ; ennemis en vie.
    pub crowd: [f32; 2],
    pub horde: f32,
    /// Distance du boss, moitie du temps (0 : aucun boss).
    pub boss_gap: f32,
    /// Coups recus, degats subis, vie moyenne (part du maximum), chutes.
    pub hurts: f32,
    pub taken: f32,
    pub health: f32,
    pub falls: u32,
    pub kills: f32,
    /// Decor casse par minute, et pour 1000 px parcourus rapporte a la densite du stage (cases cassables par px carre) :
    /// largeur moyenne (px) que le joueur « balaie » en marchant.
    pub broken: f32,
    pub sweep: f32,
    pub luck: f32,
    /// Objets laisses, par source (`SOURCES`) puis par sorte (`PickupKind`), et objets ramasses : nombre dans la partie.
    pub dropped: [[u32; KINDS]; 3],
    pub picked: [u32; KINDS],
    /// Valeur en rubis laissee par source, et ramassee.
    pub value: [u32; 3],
    pub gained: u32,
    /// Instants (s) ou un objet special est ramasse.
    pub special_at: Vec<f32>,
    /// Niveau, ennemis vaincus et chutes a la fin de chaque minute.
    pub level: Vec<u32>,
    pub kills_at: Vec<u32>,
    pub falls_at: Vec<u32>,
    /// Ce que chaque arme portee a fait.
    pub weapons: Vec<Used>,
    pub bosses: Vec<Fight>,
    /// 1.5.2 : mini-boss : arrivee, changement de phase, fin (s) ; vaincu ; vaincu a temps ; coups recus par le joueur pendant ce temps.
    pub guest: Option<GuestFight>,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct GuestFight {
    pub at: f32,
    pub fell: f32,
    pub end: f32,
    pub dead: bool,
    pub in_time: bool,
    pub stung: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Used {
    pub id: String,
    pub level: u32,
    pub secs: f32,
    pub damage: f64,
    /// Degats au boss seulement.
    pub boss: f64,
}

/// Combat de boss : duree (jusqu'a sa mort ou la fin de la partie), coups et degats recus.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Fight {
    pub id: String,
    pub last: bool,
    pub at: f32,
    pub secs: f32,
    pub dead: bool,
    pub hurts: u32,
    pub taken: f64,
}

pub struct Meter {
    t: Trace,
    t0: f32,
    ticks: u32,
    path: f64,
    moved: u32,
    dir: Vec2,
    turns: u32,
    dashes: u32,
    near: Vec<f32>,
    crowd: [u64; 2],
    horde: u64,
    boss: Vec<f32>,
    hurts: u32,
    taken: f64,
    health: f64,
    luck: f64,
    broken: u32,
    trail: Vec<Vec2>,
    straight: (f64, u32),
    kills0: u32,
    /// Decor casse et ennemis vaincus au pas d'avant : un objet peut n'apparaitre dans la liste qu'au pas suivant.
    last_props: Vec<Vec2>,
    last_kills: Vec<Vec2>,
    used: Vec<Used>,
}

impl Meter {
    pub fn new(w: &World) -> Meter {
        Meter {
            t: Trace { map: w.map_id.clone(), ..Default::default() },
            t0: w.time,
            ticks: 0,
            path: 0.0,
            moved: 0,
            dir: Vec2::ZERO,
            turns: 0,
            dashes: 0,
            near: vec![],
            crowd: [0; 2],
            horde: 0,
            boss: vec![],
            hurts: 0,
            taken: 0.0,
            health: 0.0,
            luck: 0.0,
            broken: 0,
            trail: vec![],
            straight: (0.0, 0),
            kills0: w.player.kills,
            last_props: vec![],
            last_kills: vec![],
            used: vec![Used::default(); w.content.weapons.len()],
        }
    }

    /// A appeler apres chaque pas, avant de vider `w.events`. `from` : premier evenement du pas.
    pub fn tick(&mut self, w: &World, from: usize) {
        if w.in_cave() {
            return;
        }
        self.ticks += 1;
        let p = &w.player;
        let step = p.pos - p.prev;
        // une teleportation (caverne, porte) n'est pas un trajet
        let len = if step.length() < 40.0 { step.length() } else { 0.0 };
        self.path += len as f64;
        self.moved += (len > 0.2) as u32;
        self.health += (p.hp / p.max_hp) as f64;
        self.luck += p.stats.luck as f64;
        let (mut props, mut kills) = (vec![], vec![]);
        for e in &w.events[from.min(w.events.len())..] {
            match *e {
                Event::PropBroken { pos, .. } => props.push(pos),
                Event::EnemyKilled { pos, .. } => kills.push(pos),
                Event::PlayerHurt { damage, .. } | Event::Stung { damage, .. } => {
                    if let Some(k) = self.t.guest.as_mut().filter(|k| k.end <= 0.0) {
                        k.stung += 1;
                    }
                    self.hurts += 1;
                    self.taken += damage as f64;
                    if let Some(f) = self.t.bosses.last_mut().filter(|f| !f.dead) {
                        f.hurts += 1;
                        f.taken += damage as f64;
                    }
                }
                Event::EnemyHit { damage, weapon, kind, .. } => {
                    if let Some(u) = self.used.get_mut(weapon as usize) {
                        u.damage += damage as f64;
                        if w.content.enemies[kind as usize].boss {
                            u.boss += damage as f64;
                        }
                    }
                }
                Event::BossSpawned { kind, last, .. } => {
                    self.t.bosses.push(Fight { id: w.content.enemy_ids[kind as usize].clone(), last, at: w.time, ..Default::default() });
                }
                Event::BossDied { kind, .. } => {
                    let id = &w.content.enemy_ids[kind as usize];
                    if let Some(f) = self.t.bosses.iter_mut().find(|f| !f.dead && f.id == *id) {
                        (f.dead, f.secs) = (true, w.time - f.at);
                    }
                }
                Event::GuestSpawned { .. } => self.t.guest = Some(GuestFight { at: w.time, ..Default::default() }),
                Event::GuestTurned { .. } | Event::GuestLeft { .. } | Event::GuestDefeated { .. } => {
                    if let Some(k) = self.t.guest.as_mut() {
                        match *e {
                            Event::GuestTurned { .. } => k.fell = w.time,
                            Event::GuestDefeated { in_time, .. } => (k.end, k.dead, k.in_time) = (w.time, true, in_time),
                            _ => k.end = w.time,
                        }
                    }
                }
                Event::Dash { .. } => self.dashes += 1,
                Event::Pickup { kind, value, .. } => {
                    self.t.picked[kind as usize] += 1;
                    if kind.is_rupee() {
                        self.t.gained += value;
                    }
                    if kind.is_special() {
                        self.t.special_at.push(w.time);
                    }
                }
                Event::Victory { .. } => self.t.won = true,
                _ => {}
            }
        }
        self.broken += props.len() as u32;
        for s in &w.weapons {
            let u = &mut self.used[s.id as usize];
            u.secs += DT;
            u.level = s.level;
        }
        // objets qui viennent d'apparaitre : leur age vaut un pas, une seule fois
        let pk = &w.pickups;
        let by = |list: &[Vec2], old: &[Vec2], at: Vec2, r: f32| list.iter().chain(old).any(|&q| (q - at).length_squared() < r * r);
        for i in 0..pk.len() {
            if pk.age[i] <= 0.0 || pk.age[i] > DT * 1.5 {
                continue;
            }
            let src = if by(&props, &self.last_props, pk.pos[i], 8.0) {
                0
            } else if by(&kills, &self.last_kills, pk.pos[i], 24.0) {
                1
            } else {
                2
            };
            self.t.dropped[src][pk.kind[i] as usize] += 1;
            if pk.kind[i].is_rupee() {
                self.t.value[src] += pk.value[i];
            }
        }
        (self.last_props, self.last_kills) = (props, kills);
        if self.ticks.is_multiple_of(EVERY) {
            self.sample(w);
        }
        let min = ((w.time - self.t0) / 60.0) as usize;
        while self.t.level.len() < min {
            self.t.level.push(p.level);
            self.t.kills_at.push(p.kills - self.kills0);
            self.t.falls_at.push(p.falls);
        }
    }

    fn sample(&mut self, w: &World) {
        let p = &w.player;
        let h = &w.horde;
        let (mut near, mut boss) = (f32::MAX, f32::MAX);
        for i in 0..h.len() {
            let l = (h.pos[i] - p.pos).length();
            near = near.min(l);
            self.crowd[0] += (l < 60.0) as u64;
            self.crowd[1] += (l < 120.0) as u64;
            if w.content.enemies[h.kind[i] as usize].boss {
                boss = boss.min(l);
            }
        }
        self.horde += h.len() as u64;
        if near < f32::MAX {
            self.near.push(near);
        }
        if boss < f32::MAX {
            self.boss.push(boss);
        }
        self.trail.push(p.pos);
        let n = self.trail.len();
        if n >= 2 {
            let d = self.trail[n - 1] - self.trail[n - 2];
            if d.length() > 2.0 && d.length() < 200.0 {
                let d = d.normalize();
                if self.dir != Vec2::ZERO && self.dir.dot(d) < 0.819 {
                    self.turns += 1;
                }
                self.dir = d;
            }
        }
        if n > STRAIGHT {
            let run: f32 = self.trail.windows(2).map(|s| (s[1] - s[0]).length()).sum();
            let net = (self.trail[n - 1] - self.trail[0]).length();
            if run > 100.0 && run < 4000.0 {
                self.straight.0 += (net / run) as f64;
                self.straight.1 += 1;
            }
            self.trail.clear();
        }
    }

    pub fn finish(mut self, w: &World) -> Trace {
        let n = self.ticks.max(1) as f32;
        let min = (n * DT / 60.0).max(1e-3);
        let quant = |v: &mut Vec<f32>, q: f32| {
            v.sort_by(f32::total_cmp);
            v.get(((v.len() as f32 * q) as usize).min(v.len().saturating_sub(1))).copied().unwrap_or(0.0)
        };
        let samples = (self.ticks / EVERY).max(1) as f32;
        let t = &mut self.t;
        t.secs = n * DT;
        t.won |= w.won;
        t.path = self.path as f32 / min;
        t.moving = self.moved as f32 / n;
        t.straight = (self.straight.0 / self.straight.1.max(1) as f64) as f32;
        t.turns = self.turns as f32 / min;
        t.dashes = self.dashes as f32 / min;
        t.near = [0.1, 0.5, 0.9].map(|q| quant(&mut self.near, q));
        t.crowd = self.crowd.map(|c| c as f32 / samples);
        t.horde = self.horde as f32 / samples;
        t.boss_gap = quant(&mut self.boss, 0.5);
        t.hurts = self.hurts as f32 / min;
        t.taken = self.taken as f32 / min;
        t.health = self.health as f32 / n;
        t.falls = w.player.falls;
        t.kills = (w.player.kills - self.kills0) as f32 / min;
        t.broken = self.broken as f32 / min;
        t.luck = self.luck as f32 / n;
        let per_px = breakable_density(w) / (sim::props::CELL * sim::props::CELL);
        for f in t.bosses.iter_mut().filter(|f| !f.dead) {
            f.secs = w.time - f.at;
        }
        t.weapons = std::mem::take(&mut self.used).into_iter().enumerate().filter(|(_, u)| u.secs > 0.0).map(|(k, u)| Used { id: w.content.weapon_ids[k].clone(), ..u }).collect();
        t.sweep = if per_px > 0.0 && self.path > 0.0 { self.broken as f32 / (self.path as f32 * per_px) } else { 0.0 };
        self.t
    }
}

/// Chance qu'une case du stage porte un element cassable.
pub fn breakable_density(w: &World) -> f32 {
    w.map.props.iter().filter(|p| p.breakable).map(|p| p.density).sum()
}
