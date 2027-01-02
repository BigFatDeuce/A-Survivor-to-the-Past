//! Joueurs simules du labo.
//!
//! - `Human` : voit seulement l'ecran, decide plusieurs fois par seconde (pas a chaque image), anticipe ennemis et tirs,
//!   garde son elan, va chercher rubis et objets quand la voie est sure, tourne autour des boss. Trois niveaux de jeu ;
//!   `Expert` est regle sur les replays du classement (`lab habits` compare les chiffres un a un).
//! - les autres ne jouent pas : chacun pousse une seule idee a fond, pour faire sortir bugs et failles.
use sim::glam::Vec2;
use sim::pickups::PickupKind;
use sim::rng::Rng;
use sim::upgrades::Offer;
use sim::{PlayerInput, World, DT};
use std::f32::consts::TAU;

/// Reglages d'un joueur humain simule.
#[derive(Clone, Copy, Debug)]
pub struct Skill {
    /// Pas entre deux decisions.
    pub react: u32,
    /// Marge gardee avec les ennemis (px, bord a bord) et poids du danger.
    pub margin: f32,
    pub fear: f32,
    /// Attrait des objets au sol, elan (garder la meme direction), hesitation (hasard ajoute a chaque direction).
    pub greed: f32,
    pub inertia: f32,
    pub noise: f32,
    /// Chance de dasher quand un choc arrive.
    pub dash: f32,
    /// Distance tenue avec un boss.
    pub boss: f32,
    /// Part de choix de niveau reflechis (viser ses fusions) ; le reste au hasard.
    pub smart: f32,
    /// Part des ennemis et des tirs qu'il ne remarque pas a chaque decision.
    pub blind: f32,
    /// Attrait des buissons a casser, et des ennemis trop loin pour ses armes (chasse).
    pub bush: f32,
    pub hunt: f32,
    /// Dashs de voyage (chance a chaque decision), et pauses.
    pub roam: f32,
    pub idle: f32,
}

pub const EXPERT: Skill = Skill { react: 9, margin: 26.0, fear: 0.9, greed: 0.9, inertia: 0.55, noise: 0.25, dash: 0.35, boss: 80.0, smart: 1.0, blind: 0.35, bush: 0.5, hunt: 0.5, roam: 0.015, idle: 0.05 };
pub const MEDIUM: Skill = Skill { react: 15, margin: 23.0, inertia: 0.5, noise: 0.4, dash: 0.2, boss: 90.0, smart: 0.7, blind: 0.4, ..EXPERT };
pub const NOVICE: Skill = Skill { react: 24, margin: 20.0, greed: 0.7, inertia: 0.45, noise: 0.7, dash: 0.1, boss: 110.0, smart: 0.3, blind: 0.5, ..EXPERT };

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Expert,
    Medium,
    Novice,
    /// Immobile.
    Still,
    /// Toujours tout droit : seme la horde.
    Line,
    /// Petit cercle, sans regarder.
    Circle,
    /// Direction au hasard a chaque image.
    Jitter,
    /// Fonce sur l'ennemi le plus proche.
    Hug,
    /// Va de buisson en buisson.
    Breaker,
    /// Dashe des que possible, tout droit.
    Dasher,
    /// Fuit tous les objets au sol.
    Ascetic,
    /// Commandes absurdes : tout a la fois, bascules, vitesses hors bornes.
    Fuzz,
}

pub const HUMANS: [Kind; 3] = [Kind::Expert, Kind::Medium, Kind::Novice];
pub const ODD: [Kind; 9] = [Kind::Still, Kind::Line, Kind::Circle, Kind::Jitter, Kind::Hug, Kind::Breaker, Kind::Dasher, Kind::Ascetic, Kind::Fuzz];

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Expert => "expert",
            Kind::Medium => "moyen",
            Kind::Novice => "debutant",
            Kind::Still => "immobile",
            Kind::Line => "tout_droit",
            Kind::Circle => "cercle",
            Kind::Jitter => "tremble",
            Kind::Hug => "colle",
            Kind::Breaker => "casseur",
            Kind::Dasher => "dasheur",
            Kind::Ascetic => "ascete",
            Kind::Fuzz => "absurde",
        }
    }

    pub fn skill(self) -> Skill {
        match self {
            Kind::Medium => MEDIUM,
            Kind::Novice => NOVICE,
            _ => EXPERT,
        }
    }
}

pub struct Pilot {
    pub kind: Kind,
    pub skill: Skill,
    rng: Rng,
    dir: Vec2,
    wait: u32,
    t: u32,
    dash: bool,
    /// Armes et objets vises (tout ce qui mene a l'equipement d'un record) ; vide : comme d'habitude.
    pub want: Vec<String>,
}

const DIRS: usize = 16;
/// Instants (s) ou un joueur imagine sa position.
const AHEAD: [f32; 4] = [0.12, 0.3, 0.55, 0.9];

impl Pilot {
    pub fn new(kind: Kind, seed: u64) -> Pilot {
        Pilot::with(kind, kind.skill(), seed)
    }

    pub fn with(kind: Kind, skill: Skill, seed: u64) -> Pilot {
        let mut rng = Rng::new(seed ^ 0x9d1e_77a5);
        let dir = rng.dir();
        let mut skill = skill;
        // reglage a la main (`LAB_SKILL=margin=20,blind=0.4`) : pour caler les robots sur de vrais joueurs
        if let Ok(v) = std::env::var("LAB_SKILL") {
            for (k, x) in v.split(',').filter_map(|p| p.split_once('=')) {
                let x: f32 = x.parse().unwrap();
                match k {
                    "react" => skill.react = x as u32,
                    "margin" => skill.margin = x,
                    "fear" => skill.fear = x,
                    "greed" => skill.greed = x,
                    "inertia" => skill.inertia = x,
                    "noise" => skill.noise = x,
                    "dash" => skill.dash = x,
                    "boss" => skill.boss = x,
                    "blind" => skill.blind = x,
                    "bush" => skill.bush = x,
                    "hunt" => skill.hunt = x,
                    "roam" => skill.roam = x,
                    "idle" => skill.idle = x,
                    _ => panic!("reglage inconnu : {k}"),
                }
            }
        }
        Pilot { kind, skill, rng, dir, wait: 0, t: 0, dash: false, want: vec![] }
    }

    pub fn input(&mut self, w: &World) -> PlayerInput {
        self.t += 1;
        // dans la caverne du Mad Batter, tout le monde suit le chemin (la partie attend)
        if w.in_cave() {
            return PlayerInput { move_dir: w.cave_guide().unwrap_or_default(), ..Default::default() };
        }
        let go = |move_dir: Vec2| PlayerInput { move_dir, ..Default::default() };
        match self.kind {
            Kind::Expert | Kind::Medium | Kind::Novice => self.human(w, 1.0),
            Kind::Ascetic => self.human(w, -1.0),
            Kind::Still => go(Vec2::ZERO),
            Kind::Line => go(Vec2::from_angle(0.3)),
            Kind::Circle => go(Vec2::from_angle(self.t as f32 * 0.05)),
            Kind::Jitter => go(self.rng.dir()),
            Kind::Dasher => PlayerInput { move_dir: self.dir, dash: true, ..Default::default() },
            Kind::Hug => go(nearest(w).map_or(self.dir, |at| (at - w.player.pos).normalize_or_zero())),
            Kind::Breaker => {
                if self.wait == 0 {
                    self.wait = 20;
                    self.dir = bush(w, 400.0).map_or(self.dir, |at| (at - w.player.pos).normalize_or_zero());
                }
                self.wait -= 1;
                go(self.dir)
            }
            Kind::Fuzz => {
                let a = self.rng.below(12);
                let dir = match a {
                    0 => Vec2::ZERO,
                    1 => self.rng.dir() * 50.0,
                    2 => Vec2::new(1e-9, -1e-9),
                    _ => self.rng.dir() * self.rng.f(),
                };
                PlayerInput { move_dir: dir, aim: (a > 6).then(|| self.rng.dir() * self.rng.f()), attack: a.is_multiple_of(2), dash: a.is_multiple_of(3), toggle_auto: a == 11 }
            }
        }
    }

    /// `loot` : 1 va vers les objets, -1 les evite.
    fn human(&mut self, w: &World, loot: f32) -> PlayerInput {
        if self.wait > 0 {
            self.wait -= 1;
            return PlayerInput { move_dir: self.dir, dash: std::mem::take(&mut self.dash), ..Default::default() };
        }
        let s = self.skill;
        // temps de reaction irregulier
        self.wait = s.react * 3 / 4 + self.rng.below(s.react / 2 + 1);
        let p = &w.player;
        let pp = p.pos;
        let seen = w.view_half + Vec2::splat(12.0);
        let on_screen = |at: Vec2| (at - pp).abs().cmple(seen).all();
        // ce qui peut toucher : (position, vitesse, rayon, poids)
        let mut foes: Vec<(Vec2, Vec2, f32, f32)> = Vec::with_capacity(64);
        let mut mass = Vec2::ZERO;
        let h = &w.horde;
        // boss, ou mini-boss de 7:00
        let guest = w.guest_index();
        let foe = w.boss_index().or(guest);
        let mut prey = (f32::MAX, Vec2::ZERO);
        for i in 0..h.len() {
            let d = h.pos[i] - pp;
            let l2 = d.length_squared();
            if l2 < prey.0 && h.hp[i] > 0.0 && h.z[i] >= 0.0 {
                prey = (l2, d);
            }
            if h.hp[i] <= 0.0 || h.z[i] < 0.0 || l2 > 200.0 * 200.0 || !on_screen(h.pos[i]) {
                continue;
            }
            mass -= d / l2.max(400.0) * 20.0;
            let boss = w.content.enemies[h.kind[i] as usize].boss || guest == Some(i);
            if (l2 < 130.0 * 130.0 || boss) && !self.rng.chance(s.blind) {
                let vel = if h.held(i) { Vec2::ZERO } else { ((h.pos[i] - h.prev[i]) / DT).clamp_length_max(220.0) };
                foes.push((h.pos[i], vel, h.radius[i], if boss { 1.6 } else { 1.0 }));
            }
        }
        for q in &w.shots {
            if (q.pos - pp).length_squared() < 170.0 * 170.0 && !self.rng.chance(s.blind) {
                foes.push((q.pos, (q.pos - q.prev) / DT, q.radius, 1.3));
            }
        }
        // intouchable (etoile, bouclier) : on en profite
        let brave = p.star > 0.5 || p.guard > 0.5;
        let fear = if brave { 0.05 } else { s.fear * if p.hp < p.max_hp * 0.35 { 1.5 } else { 1.0 } };
        // attrait : somme des objets visibles, chacun d'autant plus fort qu'il est pres
        let mut pull = Vec2::ZERO;
        for i in 0..w.pickups.len() {
            let at = w.pickups.pos[i];
            if w.pickups.pull[i] >= 0.0 || !on_screen(at) {
                continue;
            }
            let worth = match w.pickups.kind[i] {
                PickupKind::RupeeGreen => 1.0,
                PickupKind::RupeeBlue => 2.0,
                PickupKind::RupeeRed => 5.0,
                PickupKind::Heart => 1.0 + 14.0 * (1.0 - p.hp / p.max_hp),
                PickupKind::Chest | PickupKind::BigChest => 25.0,
                _ => 18.0,
            };
            let d = at - pp;
            let l = d.length().max(1.0);
            pull += d / l * worth / (l + 25.0) * 20.0;
        }
        let mut want = pull.clamp_length_max(1.0) * s.greed * loot + mass.clamp_length_max(1.0) * 0.35 * fear;
        // rien de pressant : casser un buisson proche, aller au contact d'ennemis trop loin pour ses armes
        if loot > 0.0 {
            if let Some(at) = bush(w, 170.0) {
                want += (at - pp).normalize_or_zero() * s.bush;
            }
            let gap = prey.0.sqrt();
            if gap < 600.0 && foe.is_none() {
                want += prey.1.normalize_or_zero() * s.hunt * ((gap - 70.0) / 60.0).clamp(0.0, 1.0);
            }
        }
        // arme lancee devant soi (boomerang) : on se tourne vers l'ennemi le plus proche au moment ou elle part
        let gap = prey.0.sqrt();
        if loot > 0.0 && (30.0..180.0).contains(&gap) && w.weapons.iter().any(|q| q.cd < 0.3 && w.content.weapons[q.id as usize].forward) {
            want += prey.1 / gap * 1.5;
        }
        if let Some(b) = foe {
            let to = h.pos[b] - pp;
            want += to.normalize_or_zero() * ((to.length() - s.boss) / 40.0).clamp(-1.0, 1.0) * 0.8;
        }
        // le portail de fin, puis une rencontre visible
        if let Some(at) = w.portal {
            want = (at - pp).normalize_or_zero() * 2.0;
        }
        let (mut best, mut top, mut clash) = (self.dir, f32::MIN, 0.0);
        for k in 0..=DIRS {
            let d = if k == DIRS { Vec2::ZERO } else { Vec2::from_angle(k as f32 / DIRS as f32 * TAU) };
            let (mut risk, mut hit) = (0.0f32, 0.0f32);
            for &(at, vel, r, weight) in &foes {
                for (j, &t) in AHEAD.iter().enumerate() {
                    let gap = (pp + d * p.speed * t - at - vel * t).length() - r - p.radius;
                    if gap < s.margin {
                        let x = 1.0 - gap.max(0.0) / s.margin;
                        let bad = weight * (x * x + if gap < 0.0 { 1.5 } else { 0.0 }) / (1.0 + j as f32 * 0.7);
                        risk += bad;
                        hit = hit.max(if gap < 2.0 && j < 2 { 1.0 } else { 0.0 });
                    }
                }
            }
            let stay = if k == DIRS { 0.45 } else { 0.0 };
            let score = -risk * fear + d.dot(want) + d.dot(self.dir) * s.inertia - stay + self.rng.f() * s.noise;
            if score > top {
                (best, top, clash) = (d, score, hit);
            }
        }
        self.dir = if clash == 0.0 && self.rng.chance(s.idle) { Vec2::ZERO } else { best };
        self.dash = p.dash_cd <= 0.0 && self.rng.chance(if clash > 0.0 && !brave { s.dash } else { s.roam });
        PlayerInput { move_dir: self.dir, dash: self.dash, ..Default::default() }
    }

    /// Choix d'un niveau : reflechi (fusions) ou au hasard.
    pub fn pick(&mut self, w: &World, offers: &[Offer]) -> Offer {
        if !self.want.is_empty() {
            let has = |ids: &[String], k: u16| self.want.contains(&ids[k as usize]);
            let (arms, items) = (&w.content.weapon_ids, &w.content.passive_ids);
            return offers
                .iter()
                .copied()
                .max_by_key(|&o| match o {
                    Offer::Evolve(_) => 2000,
                    Offer::NewWeapon(k) | Offer::UpgradeWeapon(k) if has(arms, k) => 1000 + wish(w, o),
                    Offer::NewPassive(k) | Offer::UpgradePassive(k) if has(items, k) => 1000 + wish(w, o),
                    Offer::NewWeapon(_) | Offer::NewPassive(_) => 0,
                    _ => wish(w, o),
                })
                .unwrap();
        }
        if HUMANS.contains(&self.kind) && self.rng.chance(self.skill.smart) {
            offers.iter().copied().max_by_key(|&o| wish(w, o)).unwrap()
        } else {
            offers[self.rng.below(offers.len() as u32) as usize]
        }
    }

    pub fn rng(&mut self) -> &mut Rng {
        &mut self.rng
    }
}

/// Note d'un choix pour un joueur qui vise ses fusions : fusion, arme bientot au maximum, objet partenaire
/// d'une arme possedee, puis le reste.
pub fn wish(w: &World, o: Offer) -> u32 {
    let partner = |id: u16| w.weapons.iter().any(|s| w.recipes_of(s.id).iter().any(|e| w.content.passive_index(&e.passive) == Some(id)));
    match o {
        Offer::Evolve(_) => 100,
        Offer::UpgradeWeapon(id) => 20 + w.weapon_level(id).unwrap_or(0) * 5,
        Offer::NewPassive(id) if partner(id) => 30,
        Offer::NewWeapon(_) => if w.weapons.len() < 3 { 28 } else { 12 },
        Offer::UpgradePassive(id) if partner(id) => 22 + w.passive_level(id).unwrap_or(0) * 5,
        Offer::UpgradePassive(_) => 10,
        _ => 5,
    }
}

fn nearest(w: &World) -> Option<Vec2> {
    let pp = w.player.pos;
    w.horde.pos.iter().copied().min_by(|a, b| (*a - pp).length_squared().total_cmp(&(*b - pp).length_squared()))
}

/// Element cassable encore debout le plus proche.
fn bush(w: &World, r: f32) -> Option<Vec2> {
    let pp = w.player.pos;
    let mut best: Option<(f32, Vec2)> = None;
    let r = Vec2::splat(r);
    sim::props::for_each(&w.map.props, w.prop_seed, pp - r, pp + r, |q| {
        let cell = ((q.pos.x / sim::props::CELL).floor() as i32, (q.pos.y / sim::props::CELL).floor() as i32);
        let d = (q.pos - pp).length_squared();
        if w.map.props[q.kind as usize].breakable && !w.broken.contains(&cell) && best.is_none_or(|b| d < b.0) {
            best = Some((d, q.pos));
        }
    });
    best.map(|b| b.1)
}
