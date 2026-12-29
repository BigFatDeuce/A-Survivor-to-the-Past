//! Banc d'essai : une panoplie (armes, niveaux, objets, bonus, maximums) dans une situation, et son compteur de degats.
//! Un seul code pour tout le labo : le vrai jeu a l'ecran (`live`), les mesures demandees par la page (un fil du navigateur)
//! et les grands tableaux (`dps`, sur tous les coeurs). La simulation etant la meme partout, les chiffres aussi.
use super::pilots::{Kind, Pilot, Skill};
use serde::Deserialize;
use serde_json::{json, Value};
use sim::defs::{Content, Stat};
use sim::glam::Vec2;
use sim::grid::BODY;
use sim::mods::RunMods;
use sim::probe::{self, Shape, Touch};
use sim::upgrades::{Offer, WeaponBoost};
use sim::{Event, PlayerInput, World, DT};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scene {
    /// Une cible immobile, a la distance et dans la direction choisies.
    Target,
    /// Ennemis immobiles, en quadrillage tout autour du heros.
    Grid,
    /// Foule qui poursuit le heros et ne meurt jamais : l'arme ne manque pas de cibles.
    Crowd,
    /// Un boss, seul : sa vraie facon de se battre, une vie sans fin.
    Boss,
    /// Le meme boss, et une foule.
    BossCrowd,
    /// La vraie horde d'un stage a cet instant : elle arrive, meurt et revient comme en jeu.
    Stage,
    /// Foule qui arrive de tous les cotes, tombe et revient ; le heros, au milieu, ne craint rien (videos du site : make_clips.py).
    Around,
}

impl Scene {
    /// Cibles remises a leur place a chaque pas.
    fn still(self) -> bool {
        matches!(self, Scene::Target | Scene::Grid)
    }

    /// Temps joue avant de compter (s) : la foule arrive au contact.
    fn warmup(self) -> f32 {
        match self {
            Scene::Target | Scene::Grid => 0.0,
            Scene::Crowd | Scene::Boss | Scene::BossCrowd => 4.0,
            Scene::Stage => 15.0,
            Scene::Around => 6.0,
        }
    }
}

/// Qui dirige le heros.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    /// Un joueur expert simule (immobile devant des cibles immobiles).
    Robot,
    Still,
    Circle,
    /// Le visiteur du labo, au clavier ou a la manette.
    Me,
}

/// Tout ce qui se choisit sur la page du labo.
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Setup {
    /// Armes et niveaux (0 : le dernier). La premiere est celle qu'on etudie.
    pub weapons: Vec<(String, u32)>,
    /// Objets et niveaux (0 : le dernier).
    pub items: Vec<(String, u32)>,
    /// Bonus en plus (0.2 = +20 %) : personnage, boutique, reliques, ou au choix.
    pub stats: Vec<(Stat, f32)>,
    /// Carte de champion de la premiere arme.
    pub card: WeaponBoost,
    /// Les bonus s'arretent a leur maximum, comme en jeu.
    pub caps: bool,
    pub scene: Scene,
    pub who: Who,
    pub boss: String,
    /// Stage de la foule, et instant (s).
    pub map: String,
    pub at: f32,
    /// Ennemis de la foule.
    pub crowd: u32,
    /// Vie des ennemis (scene `Stage`).
    pub enemy_hp: f32,
    /// Ennemi des scenes immobiles.
    pub foe: String,
    /// Cible immobile : distance (px, de centre a centre), direction (degres, 0 : a droite), et le boss a la place de l'ennemi.
    pub distance: f32,
    pub angle: f32,
    pub big: bool,
    /// Distance tenue avec un boss (0 : la meilleure pour l'arme).
    pub near: f32,
    pub seed: u64,
    /// Reglages a l'essai sur la premiere arme : multiplicateurs, sauf `amount` et `pierce` (en plus).
    pub tweak: Vec<(String, f32)>,
}

impl Default for Setup {
    fn default() -> Self {
        Setup {
            weapons: vec![("hammer".into(), 1)],
            items: vec![],
            stats: vec![],
            card: WeaponBoost::default(),
            caps: true,
            scene: Scene::Grid,
            who: Who::Robot,
            boss: "ganon".into(),
            map: "swamp".into(),
            at: 330.0,
            crowd: 120,
            enemy_hp: 1.0,
            foe: "buzz_blob".into(),
            distance: 60.0,
            angle: 0.0,
            big: false,
            near: 0.0,
            seed: 1,
            tweak: vec![],
        }
    }
}

impl Setup {
    /// Une arme seule, a ce niveau (0 : le dernier).
    pub fn of(weapon: &str, level: u32, scene: Scene) -> Setup {
        Setup { weapons: vec![(weapon.into(), level)], scene, ..Default::default() }
    }

    /// Le contenu du jeu, avec les reglages a l'essai.
    fn content(&self, c: &Content) -> Content {
        let mut c = c.clone();
        if !self.caps {
            c.rules.caps.clear();
        }
        if let Some(k) = self.weapons.first().and_then(|w| c.weapon_index(&w.0)) {
            let d = &mut c.weapons[k as usize];
            for (what, v) in &self.tweak {
                match what.as_str() {
                    "damage" => {
                        d.base.damage *= v;
                        for m in d.levels.iter_mut().flatten() {
                            if let sim::defs::Mod::Damage(x) = m {
                                *x *= v;
                            }
                        }
                    }
                    "cooldown" => d.base.cooldown *= v,
                    "area" => d.base.area *= v,
                    "speed" => d.base.speed *= v,
                    "duration" => d.base.duration *= v,
                    "boss" => d.boss *= v,
                    "amount" => d.base.amount = (d.base.amount as f32 + v).max(1.0) as u32,
                    "pierce" => d.base.pierce = (d.base.pierce as f32 + v).max(0.0) as u32,
                    _ => {}
                }
            }
        }
        c
    }

    /// Le heros equipe, seul sur le stage.
    pub fn world(&self, c: &Content, shot_hit: &[f32]) -> World {
        let map = if c.maps.contains_key(&self.map) { self.map.as_str() } else { "hyrule_field" };
        let mut w = World::new(self.content(c), "link", map, self.seed);
        w.shot_hit = shot_hit.to_vec();
        // Link sans ses caracteristiques : la page ajoute celles du personnage choisi
        w.set_mods(RunMods { own_stats: Some(vec![]), stats: self.stats.clone(), enemy_hp: self.enemy_hp, ..Default::default() });
        w.weapons.clear();
        w.spawning = false;
        for (id, level) in &self.weapons {
            let Some(k) = w.content.weapon_index(id) else { continue };
            let top = w.content.weapons[k as usize].max_level();
            w.add_weapon(k);
            (1..if *level == 0 { top } else { *level.min(&top) }).for_each(|_| w.apply_offer(Offer::UpgradeWeapon(k)));
        }
        for (id, level) in &self.items {
            let Some(p) = w.content.passive_index(id) else { continue };
            let top = w.content.passives[p as usize].max_level();
            w.apply_offer(Offer::NewPassive(p));
            (1..if *level == 0 { top } else { *level.min(&top) }).for_each(|_| w.apply_offer(Offer::UpgradePassive(p)));
        }
        if !w.weapons.is_empty() {
            w.boost_weapon(0, self.card);
        }
        w.recompute_stats();
        (w.player.base_hp, w.player.max_hp, w.player.hp) = (1e9, 1e9, 1e9);
        w.player.facing = Vec2::from_angle(self.angle.to_radians());
        w
    }
}

/// Degats d'une arme (`u16::MAX` : les brulures).
#[derive(Clone, Debug)]
pub struct Row {
    pub weapon: u16,
    pub dmg: f64,
    pub boss: f64,
    pub hits: u32,
    pub crits: u32,
    pub best: f32,
}

/// Largeur d'une tranche de distance (px).
const SLICE: f32 = 8.0;

/// Compteur de degats.
#[derive(Clone, Debug, Default)]
pub struct Meter {
    pub secs: f32,
    pub rows: Vec<Row>,
    /// Degats de chaque seconde : (en tout, au boss).
    pub each: Vec<[f32; 2]>,
    pub kills: u32,
    pub hurts: u32,
    pub taken: f32,
    pub rupees: u32,
    /// Touches selon la distance entre le heros et l'ennemi.
    far: Vec<u32>,
    /// Pas ou l'arme a touche quelqu'un.
    volleys: u32,
    /// Ennemis proches, et ceux d'entre eux qui sont geles ou etourdis (un releve tous les 12 pas).
    near: u32,
    held: u32,
}

impl Meter {
    fn read(&mut self, w: &World, events: &[Event]) {
        let sec = self.secs as usize;
        self.secs += DT;
        if self.each.len() <= sec {
            self.each.resize(sec + 1, [0.0; 2]);
        }
        let mut any = false;
        for e in events {
            match *e {
                Event::EnemyHit { damage, pos, kind, crit, weapon, .. } => {
                    let boss = if w.content.enemies[kind as usize].boss || Some(kind) == w.guest_kind { damage } else { 0.0 };
                    let k = self.rows.iter().position(|r| r.weapon == weapon).unwrap_or_else(|| {
                        self.rows.push(Row { weapon, dmg: 0.0, boss: 0.0, hits: 0, crits: 0, best: 0.0 });
                        self.rows.len() - 1
                    });
                    let r = &mut self.rows[k];
                    r.dmg += damage as f64;
                    r.boss += boss as f64;
                    r.hits += 1;
                    r.crits += crit as u32;
                    r.best = r.best.max(damage);
                    self.each[sec][0] += damage;
                    self.each[sec][1] += boss;
                    let far = ((pos - w.player.pos).length() / SLICE) as usize;
                    if self.far.len() <= far {
                        self.far.resize(far + 1, 0);
                    }
                    self.far[far] += 1;
                    any = true;
                }
                Event::EnemyKilled { .. } => self.kills += 1,
                Event::PlayerHurt { damage, .. } | Event::Stung { damage, .. } => {
                    self.hurts += 1;
                    self.taken += damage;
                }
                Event::Pickup { value, kind, .. } if kind.is_rupee() => self.rupees += value,
                _ => {}
            }
        }
        self.volleys += any as u32;
        if w.ticks.is_multiple_of(12) {
            for i in 0..w.horde.len() {
                if (w.horde.pos[i] - w.player.pos).length_squared() < 120.0 * 120.0 {
                    self.near += 1;
                    self.held += w.horde.held(i) as u32;
                }
            }
        }
    }

    /// Distance que cette part des touches ne depasse pas (px).
    fn reach(&self, part: f32) -> f32 {
        let all: u32 = self.far.iter().sum();
        let mut left = (all as f32 * part) as u32;
        for (k, &n) in self.far.iter().enumerate() {
            if left <= n {
                return if all == 0 { 0.0 } else { (k as f32 + left as f32 / n.max(1) as f32) * SLICE };
            }
            left -= n;
        }
        0.0
    }

    pub fn dps(&self) -> f64 {
        self.rows.iter().map(|r| r.dmg).sum::<f64>() / self.secs.max(DT) as f64
    }

    pub fn boss_dps(&self) -> f64 {
        self.rows.iter().map(|r| r.boss).sum::<f64>() / self.secs.max(DT) as f64
    }

    /// Valeurs de `METRICS`, dans l'ordre.
    pub fn values(&self) -> [f64; METRICS.len()] {
        let t = self.secs.max(DT) as f64;
        let sum = |f: fn(&Row) -> u32| self.rows.iter().map(f).sum::<u32>() as f64;
        let hits = sum(|r| r.hits);
        [
            self.dps(),
            self.boss_dps(),
            hits / t,
            sum(|r| r.crits) / hits.max(1.0),
            hits / self.volleys.max(1) as f64,
            self.reach(0.95) as f64,
            self.held as f64 / self.near.max(1) as f64,
            self.kills as f64 / t * 60.0,
            self.hurts as f64 / t * 60.0,
            self.taken as f64 / t * 60.0,
            self.rupees as f64 / t * 60.0,
        ]
    }

    pub fn report(&self, w: &World) -> Value {
        let t = self.secs.max(DT) as f64;
        let mut out: serde_json::Map<String, Value> = METRICS.iter().zip(self.values()).map(|(k, v)| (k.to_string(), json!(v))).collect();
        out.insert("secs".into(), json!(self.secs));
        out.insert("each".into(), json!(self.each));
        out.insert(
            "rows".into(),
            json!(self
                .rows
                .iter()
                .map(|r| json!({
                    "weapon": w.content.weapon_ids.get(r.weapon as usize).map_or("burn", |s| s.as_str()),
                    "dps": r.dmg / t, "boss": r.boss / t, "hits": r.hits as f64 / t, "crit": r.crits as f64 / r.hits.max(1) as f64,
                    "mean": r.dmg / r.hits.max(1) as f64, "best": r.best,
                }))
                .collect::<Vec<_>>()),
        );
        Value::Object(out)
    }
}

/// `dps` : degats par seconde en tout ; `boss` : au boss ; `hits` : touches/s ; `crit` : part de coups critiques ; `volley` :
/// ennemis touches a chaque pas ou l'arme touche ; `reach` : distance de 95 % des touches (px) ; `held` : part du temps ou un
/// ennemi proche est fige ; par minute : `kills`, ennemis vaincus, `hurts` et `taken`, coups et degats recus, `rupees`.
pub const METRICS: [&str; 11] = ["dps", "boss", "hits", "crit", "volley", "reach", "held", "kills", "hurts", "taken", "rupees"];

/// Zone couverte autour du heros, par cases de `CELL` px.
pub const CELL: f32 = 4.0;
pub const SIDE: usize = 160;

#[derive(Clone, Debug)]
pub struct Field {
    /// Pas ou une forme a couvert chaque case.
    pub cells: Vec<u16>,
    /// Bord le plus lointain d'une forme (px).
    pub edge: f32,
    /// Plus grand coup (onde, explosion, nuage) et plus grand contact (projectile, lame) : rayons.
    pub blow: f32,
    pub contact: f32,
}

impl Default for Field {
    fn default() -> Self {
        Field { cells: vec![0; SIDE * SIDE], edge: 0.0, blow: 0.0, contact: 0.0 }
    }
}

/// Ecart d'angle ramene entre -pi et pi.
pub fn turn(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

/// Ce point est-il dans la forme ?
pub fn inside(s: &Shape, p: Vec2) -> bool {
    let d = p - s.at;
    d.length_squared() <= s.r * s.r
        && s.arc.is_none_or(|(a, b)| {
            let mid = (a + b) * 0.5;
            turn(d.y.atan2(d.x) - mid).abs() <= (b - a) * 0.5
        })
}

impl Field {
    pub fn mark(&mut self, hero: Vec2, s: &Shape) {
        self.edge = self.edge.max((s.at - hero).length() + s.r);
        match s.touch {
            Touch::Blow => self.blow = self.blow.max(s.r),
            Touch::Contact => self.contact = self.contact.max(s.r),
            Touch::Burn => {}
        }
        let half = SIDE as f32 * CELL * 0.5;
        let at = s.at - hero + Vec2::splat(half);
        let cell = |v: f32| (v / CELL).floor().clamp(0.0, SIDE as f32 - 1.0) as usize;
        for y in cell(at.y - s.r)..=cell(at.y + s.r) {
            for x in cell(at.x - s.r)..=cell(at.x + s.r) {
                let p = hero + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * CELL - Vec2::splat(half);
                if inside(s, p) {
                    let c = &mut self.cells[y * SIDE + x];
                    *c = c.saturating_add(1);
                }
            }
        }
    }

    /// Surface couverte, en cases du sol (16 x 16 px).
    pub fn tiles(&self) -> f32 {
        self.cells.iter().filter(|&&c| c > 0).count() as f32 * (CELL * CELL) / 256.0
    }

    pub fn report(&self) -> Value {
        json!({ "tiles": self.tiles(), "edge": self.edge, "blow": self.blow, "contact": self.contact })
    }

    /// Palier de chaque case, de 0 (jamais couverte) a 4 (la ou l'arme passe le plus).
    #[cfg(feature = "banc")]
    pub fn steps(&self) -> impl Fn(u16) -> u8 {
        let top = self.cells.iter().copied().max().unwrap_or(0).max(1) as f32;
        move |c| if c == 0 { 0 } else { ((c as f32 / top).sqrt() * 4.0).ceil().max(1.0) as u8 }
    }
}

/// Un banc en cours. Le monde est a part : le jeu peut le montrer a l'ecran.
pub struct Bench {
    scene: Scene,
    who: Who,
    /// Scene `Around` : ennemis presents, instant de leurs vagues, ennemis deja venus.
    around: (u32, f32, u32),
    /// Place des cibles immobiles.
    home: Vec<Vec2>,
    pilot: Pilot,
    t: u32,
    pub meter: Meter,
    /// Formes testees au dernier pas (feature `banc`).
    pub shapes: Vec<Shape>,
    pub field: Option<Field>,
}

impl Bench {
    /// `field` : releve aussi la zone couverte.
    pub fn new(c: &Content, shot_hit: &[f32], s: &Setup, field: bool) -> (World, Bench) {
        let mut w = s.world(c, shot_hit);
        let pp = w.player.pos;
        let way = w.player.facing;
        let mut skill = Kind::Expert.skill();
        w.player.god = s.scene.still() || s.scene == Scene::Around;
        if !matches!(s.scene, Scene::Stage | Scene::Around) {
            // rien a casser ni a ramasser : seulement l'arme et ses cibles
            w.map.props.clear();
        }
        match s.scene {
            Scene::Target => {
                dummy(&mut w, if s.big { &s.boss } else { &s.foe }, pp + way * s.distance);
            }
            Scene::Grid => {
                for (x, y) in (-8..=8).flat_map(|y| (-13..=13).map(move |x| (x, y))).filter(|&p| p != (0, 0)) {
                    dummy(&mut w, &s.foe, pp + Vec2::new(x as f32, y as f32) * GRID);
                }
            }
            Scene::Crowd => {
                crowd(&mut w, s.crowd, s.at);
                // cette foule ne se vide pas : il s'y faufile de plus pres que dans une partie. Regle sur les parties de vrais
                // joueurs : le banc classe les armes comme elles (accord affiche par la page)
                skill = Skill { margin: 10.0, fear: 0.5, ..skill };
            }
            Scene::Boss | Scene::BossCrowd => {
                if s.scene == Scene::BossCrowd {
                    crowd(&mut w, s.crowd, s.at);
                }
                let i = dummy(&mut w, &s.boss, pp + way * 130.0);
                let uid = w.horde.uid[i];
                // 1.5.2 : un mini-boss a ses propres combats (sim/guest.rs)
                if !w.duel_guest(&s.boss, i) {
                    w.boss_uid = Some(uid);
                }
                // un boss de fin de stage est plus rapide que les autres
                if c.maps.values().any(|m| m.final_boss.as_ref().is_some_and(|b| b.enemy == s.boss)) {
                    w.final_uid = Some(uid);
                }
                // le robot se tient la ou l'arme touche encore ; un boss est a portee des que son corps l'est
                let near = if s.near > 0.0 { s.near } else { comfort(c, shot_hit, s) };
                skill = Skill { boss: skill.boss.min(near + (w.horde.radius[i] - BODY).max(0.0)), ..skill };
            }
            Scene::Stage => {
                w.spawning = true;
                w.skip_to(s.at);
            }
            Scene::Around => (0..s.crowd).for_each(|j| arrive(&mut w, s.at, j, 0.5 + 0.8 * (j as f32 * 0.755).fract())),
        }
        let home = if s.scene.still() { w.horde.pos.clone() } else { vec![] };
        let pilot = Pilot::with(Kind::Expert, skill, s.seed);
        let mut b = Bench { scene: s.scene, who: s.who, around: (s.crowd, s.at, s.crowd), home, pilot, t: 0, meter: Meter::default(), shapes: vec![], field: field.then(Field::default) };
        probe::record(field);
        b.run(&mut w, s.scene.warmup());
        // films du site (`site_sync.py`) : la vraie vie d'un mini-boss, reglee par `enemy_hp`, pour montrer aussi ses attaques d'apres la mi-vie
        if s.enemy_hp != 1.0 {
            if let (Some(i), Some(hp)) = (w.guest_index(), w.guest_life()) {
                (w.horde.hp[i], w.horde.max_hp[i]) = (hp, hp);
            }
        }
        b.meter = Meter::default();
        b.field = field.then(Field::default);
        (w, b)
    }

    /// Un pas : `input` remplace le robot. Rend les evenements du pas.
    pub fn tick(&mut self, w: &mut World, input: Option<PlayerInput>) -> Vec<Event> {
        self.t += 1;
        let go = |move_dir| PlayerInput { move_dir, ..Default::default() };
        let input = input.unwrap_or_else(|| match (self.scene.still(), self.who) {
            (true, _) => PlayerInput { aim: Some(w.player.facing), ..Default::default() },
            (_, Who::Still) => go(Vec2::ZERO),
            (_, Who::Circle) => go(Vec2::from_angle(self.t as f32 * 0.02)),
            _ => self.pilot.input(w),
        });
        let g = &w.content.rules.guests;
        if w.guest.is_some() && !(g.at..g.leave - 1.0).contains(&w.time) {
            // il ne s'en va jamais : son compte a rebours reprend
            w.time = g.at;
        }
        w.tick(&input);
        let (n, at, came) = &mut self.around;
        while self.scene == Scene::Around && w.horde.pos.len() < *n as usize {
            arrive(w, *at, *came, 1.0);
            *came += 1;
        }
        let events = std::mem::take(&mut w.events);
        self.meter.read(w, &events);
        probe::take(&mut self.shapes);
        if let Some(f) = &mut self.field {
            self.shapes.iter().for_each(|s| f.mark(w.player.pos, s));
        }
        for (i, &p) in self.home.iter().enumerate() {
            (w.horde.pos[i], w.horde.prev[i], w.horde.knock[i]) = (p, p, Vec2::ZERO);
        }
        // l'arme telle quelle : aucun niveau, coffre ni objet ramasse ne compte
        w.pending_levels = 0;
        w.pending_chests.clear();
        w.pending_rewards = 0;
        w.player.star = 0.0;
        w.player.rapid = w.player.rapid.min(DT);
        events
    }

    /// Joue `secs` secondes de plus, sans image.
    pub fn run(&mut self, w: &mut World, secs: f32) {
        for _ in 0..(secs / DT).round() as u32 {
            self.tick(w, None);
        }
    }

    pub fn report(&self, w: &World) -> Value {
        let mut v = self.meter.report(w);
        if let (Some(f), Some(o)) = (&self.field, v.as_object_mut()) {
            o.insert("zone".into(), f.report());
        }
        v
    }
}

/// Pas du quadrillage (px).
pub const GRID: f32 = 24.0;

/// Un ennemi qui ne meurt jamais.
fn dummy(w: &mut World, kind: &str, at: Vec2) -> usize {
    let kind = w.content.enemy_index(kind).or_else(|| w.content.enemy_index("soldier_green")).expect("ennemi");
    let i = w.spawn_enemy(kind, at);
    (w.horde.hp[i], w.horde.max_hp[i]) = (1e9, 1e9);
    // deja la : pas d'apparition en fondu
    w.horde.born[i] = 0;
    i
}

/// Une sorte d'ennemi, dans les proportions des vagues du stage a cet instant (`u` : de 0 a 1).
fn one_of(w: &World, u: f32, at: f32) -> String {
    let waves: Vec<(&str, f32)> = w.map.waves.iter().filter(|v| v.from <= at && at < v.to).map(|v| (v.enemy.as_str(), (v.rate.0 + v.rate.1) * 0.5)).collect();
    let mut u = u * waves.iter().map(|v| v.1).sum::<f32>();
    let kind = waves.iter().find(|v| {
        u -= v.1;
        u < 0.0
    });
    kind.map_or("soldier_green", |v| v.0).into()
}

/// `n` ennemis tout autour.
fn crowd(w: &mut World, n: u32, at: f32) {
    let pp = w.player.pos;
    for j in 0..n {
        let r = 70.0 + 190.0 * ((j as f32 + 0.5) / n as f32).sqrt();
        dummy(w, &one_of(w, (j as f32 * 0.618_034).fract(), at), pp + Vec2::from_angle(j as f32 * 2.399_963) * r);
    }
}

/// Un ennemi de plus, qui arrive par le bord de l'image (`far` = 1).
fn arrive(w: &mut World, at: f32, j: u32, far: f32) {
    if let Some(kind) = w.content.enemy_index(&one_of(w, (j as f32 * 0.754_878).fract(), at)) {
        w.spawn_enemy(kind, w.player.pos + Vec2::from_angle(j as f32 * 2.399_963) * Vec2::new(290.0, 175.0) * far);
    }
}

/// Distance ou se tient un joueur qui connait son arme : la plus lointaine ou elle donne encore 70 % de son mieux.
pub fn comfort(c: &Content, shot_hit: &[f32], s: &Setup) -> f32 {
    const AT: [f32; 6] = [12.0, 24.0, 36.0, 48.0, 64.0, 80.0];
    let got = AT.map(|distance| {
        let s = Setup { scene: Scene::Target, big: false, distance, ..s.clone() };
        let (mut w, mut b) = Bench::new(c, shot_hit, &s, false);
        b.run(&mut w, 8.0);
        b.meter.dps()
    });
    let best = got.iter().copied().fold(0.0, f64::max);
    AT[(0..AT.len()).rev().find(|&k| got[k] >= best * 0.7).unwrap_or(0)]
}

/// Mesure d'une panoplie : `secs` secondes, moyenne de `seeds` parties. Une cible a la distance 0 : a la meilleure pour l'arme.
pub fn measure(c: &Content, shot_hit: &[f32], s: &Setup, secs: f32, seeds: u64, field: bool) -> Value {
    let mut s = s.clone();
    let duel = matches!(s.scene, Scene::Boss | Scene::BossCrowd) && s.near <= 0.0;
    if duel || (s.scene == Scene::Target && s.distance <= 0.0) {
        s.near = comfort(c, shot_hit, &s);
        s.distance = if duel { s.distance } else { s.near };
    }
    let first = s.seed;
    let runs: Vec<Value> = (0..seeds.max(1))
        .map(|k| {
            s.seed = first + k;
            let (mut w, mut b) = Bench::new(c, shot_hit, &s, field);
            b.run(&mut w, secs);
            b.report(&w)
        })
        .collect();
    let mean = METRICS.iter().map(|m| (m.to_string(), json!(runs.iter().filter_map(|r| r[*m].as_f64()).sum::<f64>() / runs.len() as f64)));
    let mut out: serde_json::Map<String, Value> = mean.collect();
    // d'une partie a l'autre : de quoi dire si un ecart compte
    out.insert("runs".into(), json!(runs.iter().map(|r| json!([r["dps"], r["boss"]])).collect::<Vec<_>>()));
    out.insert("near".into(), json!(s.near));
    for k in ["secs", "each", "rows", "zone"] {
        out.insert(k.into(), runs[0][k].clone());
    }
    Value::Object(out)
}

/// Terrain couvert en `secs` secondes, ennemis immobiles tout autour : le releve, et le palier de chaque case, un chiffre par case.
#[cfg(feature = "banc")]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub fn ground(c: &Content, shot_hit: &[f32], s: &Setup, secs: f32) -> Value {
    let (mut w, mut b) = Bench::new(c, shot_hit, &Setup { scene: Scene::Grid, ..s.clone() }, true);
    b.run(&mut w, secs);
    let f = b.field.unwrap_or_default();
    let step = f.steps();
    let mut out = f.report();
    out["side"] = json!(SIDE);
    out["cell"] = json!(CELL);
    out["cells"] = json!(f.cells.iter().map(|&c| (b'0' + step(c)) as char).collect::<String>());
    out
}

/// Distances (px) de la courbe de portee : ennemi colle au heros, puis jusqu'au bout de l'ecran.
pub const SPOTS: [f32; 12] = [9.0, 16.0, 24.0, 32.0, 45.0, 60.0, 80.0, 105.0, 130.0, 160.0, 190.0, 220.0];

/// Degats par seconde sur une cible immobile seule, a chaque distance (moyenne de `ways` directions).
pub fn distances(c: &Content, shot_hit: &[f32], s: &Setup, ways: u32) -> Vec<f64> {
    SPOTS
        .iter()
        .map(|&distance| {
            let one = |a: u32| {
                let angle = 360.0 * a as f32 / ways as f32;
                let (mut w, mut b) = Bench::new(c, shot_hit, &Setup { scene: Scene::Target, distance, angle, seed: s.seed + a as u64, ..s.clone() }, false);
                // le heros regarde a droite : certaines armes partent devant lui
                w.player.facing = Vec2::X;
                b.run(&mut w, 10.0);
                b.meter.dps()
            };
            (0..ways).map(one).sum::<f64>() / ways as f64
        })
        .collect()
}

pub const STATS: [Stat; Stat::COUNT] = [
    Stat::Might,
    Stat::Area,
    Stat::Cooldown,
    Stat::Amount,
    Stat::Duration,
    Stat::Speed,
    Stat::MoveSpeed,
    Stat::MaxHp,
    Stat::Armor,
    Stat::Magnet,
    Stat::DashCooldown,
    Stat::Regen,
    Stat::Luck,
    Stat::Growth,
];

/// Caracteristiques des armes et bonus du heros, tels que la partie les utilise.
#[cfg(feature = "banc")]
pub fn sheet(w: &World) -> Value {
    let b = w.bonus();
    let arms = w.weapons.iter().map(|s| {
        let a = &s.stats;
        json!({
            "id": w.content.weapon_ids[s.id as usize], "level": s.level, "damage": a.damage, "cooldown": a.cooldown, "amount": a.amount, "area": a.area,
            "speed": a.speed, "duration": a.duration, "pierce": a.pierce, "knockback": a.knockback, "crit": a.crit_chance, "crit_mult": a.crit_mult,
            "interval": a.hit_interval, "boss": w.content.weapons[s.id as usize].boss, "pierced": w.content.weapons[s.id as usize].pierced,
            "bounce": w.content.weapons[s.id as usize].bounce,
        })
    });
    json!({
        "arms": arms.collect::<Vec<_>>(),
        // (nom, somme de tous les bonus, ce qui compte vraiment)
        "bonus": STATS.map(|s| json!([format!("{s:?}"), b.get(s), w.content.rules.capped(s, b.get(s))])),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content() -> Content {
        super::super::lite(&crate::content::load_content(&crate::lab::run::repo()), &["link"])
    }

    /// Le compteur lit ce qu'on change : +50 % de degats, au maximum ou pas.
    #[test]
    fn the_meter_reads_a_known_change() {
        let c = content();
        let dps = |scene, might: f32, caps| {
            let s = Setup { stats: vec![(Stat::Might, might)], caps, ..Setup::of("bow", 1, scene) };
            measure(&c, &[], &s, 20.0, 1, false)["dps"].as_f64().unwrap()
        };
        let base = 1.0 + c.rules.damage_bonus as f64;
        let max = c.rules.cap(Stat::Might).unwrap() as f64;
        for scene in [Scene::Target, Scene::Grid] {
            let none = dps(scene, 0.0, true);
            assert!(none > 0.0);
            assert!((dps(scene, 0.5, true) / none - (base + 0.5) / base).abs() < 0.02, "{scene:?}");
            // au-dela du maximum : rien de plus, sauf quand les maximums sont leves
            assert!((dps(scene, 1.0, true) / none - (base + max) / base).abs() < 0.02, "{scene:?}");
            assert!((dps(scene, 1.0, false) / none - (base + 1.0) / base).abs() < 0.02, "{scene:?}");
        }
    }

    /// Toutes les armes touchent un ennemi immobile colle au heros (sur leur anneau pour les armes en orbite, creuses au milieu), d'ou
    /// qu'il vienne, a chaque niveau, et un boss.
    #[test]
    fn every_weapon_hits() {
        let c = content();
        let cells: Vec<(usize, u32)> = (0..c.weapons.len()).flat_map(|k| (1..=c.weapons[k].max_level()).map(move |l| (k, l))).collect();
        let bad: Vec<String> = crate::lab::run::par(&cells, |&(k, l)| {
            let id = &c.weapon_ids[k];
            let mut bad = vec![];
            let distance = if c.weapons[k].kind == sim::defs::WeaponKind::Orbit { 30.0 } else { 10.0 };
            for a in 0..8 {
                let s = Setup { distance, angle: a as f32 * 45.0, ..Setup::of(id, l, Scene::Target) };
                if measure(&c, &[], &s, 12.0, 1, false)["dps"].as_f64().unwrap() <= 0.0 {
                    bad.push(format!("{id} niveau {l} : rien a {} degres", s.angle));
                }
            }
            if measure(&c, &[], &Setup::of(id, l, Scene::Boss), 40.0, 1, false)["boss"].as_f64().unwrap() <= 0.0 {
                bad.push(format!("{id} niveau {l} : rien au boss"));
            }
            bad
        })
        .concat();
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Chaque mini-boss se bat : il blesse un heros immobile, et ses degats comptent comme ceux d'un boss.
    #[test]
    fn guests_fight_on_the_bench() {
        let c = content();
        for id in c.rules.guests.list.keys() {
            let s = Setup { boss: id.clone(), who: Who::Still, at: 560.0, ..Setup::of("bow", 1, Scene::Boss) };
            let r = measure(&c, &[], &s, 40.0, 1, false);
            assert!(r["hurts"].as_f64().unwrap() > 0.0 && r["boss"].as_f64().unwrap() > 0.0, "{id} : {r}");
        }
    }

    /// L'arc d'un coup d'epee, une tranche a cheval sur pi, un disque.
    #[test]
    fn shapes_know_what_they_cover() {
        let s = |arc| Shape { weapon: 0, at: Vec2::ZERO, r: 10.0, arc, touch: Touch::Contact };
        assert!(inside(&s(None), Vec2::new(-9.0, 0.0)) && !inside(&s(None), Vec2::new(-11.0, 0.0)));
        let back = s(Some((PI - 0.5, PI + 0.5)));
        assert!(inside(&back, Vec2::new(-9.0, 1.0)) && inside(&back, Vec2::new(-9.0, -1.0)) && !inside(&back, Vec2::new(9.0, 0.0)));
        let mut f = Field::default();
        f.mark(Vec2::ZERO, &Shape { r: 40.0, ..s(None) });
        assert!((f.tiles() - PI * 1600.0 / 256.0).abs() < 0.6, "{}", f.tiles());
    }
}
