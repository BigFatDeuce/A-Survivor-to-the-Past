//! Caverne du Mad Batter (1.5.0, benediction de la Grande Fee) : une fois par partie, son entree s'ouvre pres du
//! joueur. Il y tombe : la partie se fige pendant la visite, l'horloge aussi. Au fond, un Chain Chomp prend peur
//! et laisse un halo de lumiere : un bonus pour le reste de la partie ; puis le heros est aspire et retombe la ou il
//! etait, dans un choc qui blesse tout l'ecran. Entree ignoree : elle se referme et le Chain Chomp en sort ; vaincu, il
//! donne le meme bonus. Ce bonus vient de la graine seule : le meme pour tous au defi du jour. Solo seulement, comme les
//! autres visites. Dans les stages du DLC, une trappe mene a la crypte ou dort un Eyegore ; dans l'arbre Mojo, un puits
//! mene au repaire d'un Like Like : memes regles, autre salle.
use crate::defs::{Den, Stat};
use crate::pickups::PickupKind;
use crate::horde::{face_from, FACE_UP};
use crate::rng::Rng;
use crate::world::{Event, PlayerInput, World, DT};
use glam::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaveStep {
    /// Entree ouverte sur le stage ; la partie continue.
    Open,
    /// Le heros tombe dans le trou (a partir d'ici, la partie est figee).
    Fall,
    /// Il marche dans la salle ; le Chain Chomp s'agite sur sa dalle.
    Room,
    /// Le Chain Chomp prend peur et disparait.
    Scare,
    /// Un halo de lumiere monte a sa place : marcher dessus.
    Light,
    /// Le bonus est donne ; son message s'affiche.
    Gift,
    /// Le heros est aspire par le haut...
    Rise,
    /// ... et retombe la ou il etait.
    Land,
}

impl CaveStep {
    /// Duree (s) des etapes minutees ; `Room` et `Light` attendent le joueur, au plus ce temps.
    pub fn time(self) -> f32 {
        match self {
            CaveStep::Open => f32::INFINITY,
            CaveStep::Fall => 0.9,
            CaveStep::Room => 20.0,
            CaveStep::Scare => 1.1,
            CaveStep::Light => 10.0,
            CaveStep::Gift => 3.2,
            CaveStep::Rise => 1.3,
            CaveStep::Land => 0.6,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Cave {
    /// Entree, sur le stage.
    pub pos: Vec2,
    pub step: CaveStep,
    /// Temps dans l'etape.
    pub t: f32,
    /// Heros dans la salle (pixels depuis son coin haut gauche) et son animation.
    pub hero: Vec2,
    pub prev: Vec2,
    pub face: u8,
    pub walk_t: f32,
    pub moving: bool,
    pub gift: Option<(Stat, f32)>,
    pub place: &'static Place,
}

/// Une salle, en pixels du dessin.
#[derive(Debug)]
pub struct Place {
    pub size: Vec2,
    /// Hauteur du dessin mise au milieu de l'ecran.
    pub mid: f32,
    /// Ou le heros apparait, dalle du monstre.
    pub door: Vec2,
    pub slab: Vec2,
    /// Sol ou marcher (pieds du heros), en rectangles qui se touchent.
    floor: &'static [(Vec2, Vec2)],
    pub den: Den,
}

/// Caverne du Mad Batter : la salle, puis l'allee dallee entre les colonnes.
static BATTER: Place = Place {
    size: Vec2::new(160.0, 208.0),
    mid: 104.0,
    door: Vec2::new(80.0, 150.0),
    slab: Vec2::new(80.0, 95.0),
    floor: &[(Vec2::new(62.0, 106.0), Vec2::new(98.0, 150.0)), (Vec2::new(70.0, 88.0), Vec2::new(90.0, 106.0))],
    den: Den::Batter,
};
/// Crypte de l'Eyegore : l'escalier, la salle entre ses quatre statues, puis ses cotes.
static CRYPT: Place = Place {
    size: Vec2::new(240.0, 160.0),
    mid: 80.0,
    door: Vec2::new(120.0, 138.0),
    slab: Vec2::new(120.0, 82.0),
    floor: &[
        (Vec2::new(113.0, 126.0), Vec2::new(127.0, 140.0)),
        (Vec2::new(56.0, 52.0), Vec2::new(184.0, 126.0)),
        (Vec2::new(40.0, 56.0), Vec2::new(200.0, 98.0)),
    ],
    den: Den::Crypt,
};
/// Repaire du Like Like : le heros arrive sur le socle qui luit ; il dort au milieu des dalles.
static NEST: Place = Place {
    size: Vec2::new(240.0, 240.0),
    mid: 116.0,
    door: Vec2::new(120.0, 198.0),
    slab: Vec2::new(120.0, 94.0),
    floor: &[(Vec2::new(114.0, 184.0), Vec2::new(126.0, 200.0)), (Vec2::new(54.0, 62.0), Vec2::new(186.0, 184.0))],
    den: Den::Nest,
};

/// Salle d'un stage.
pub fn place(den: Den) -> &'static Place {
    match den {
        Den::Batter => &BATTER,
        Den::Crypt => &CRYPT,
        Den::Nest => &NEST,
    }
}

/// Le heros fait peur au Chain Chomp a cette distance, et prend le halo a celle-ci.
const SCARE: f32 = 30.0;
const TAKE: f32 = 9.0;
/// Le heros apparait en fondu avant de pouvoir marcher.
pub const FADE_IN: f32 = 0.5;
/// Rayon du trou (tout son dessin, large de 30 pixels : marcher sur son bord suffit), et etourdissement de l'atterrissage (s ; rayon et degats : rules.ron, cave.land).
const HOLE: f32 = 18.0;
pub const LAND_STUN: f32 = 1.5;
/// Hasard propre a la caverne, tire de la graine de la partie.
const SALT: u64 = 0xca7e_c40b;
/// Marteau ramasse : part de la vie enlevee, etourdissement.
const HAMMER: (f32, f32) = (0.5, 2.0);

impl Place {
    fn on_floor(&self, p: Vec2) -> bool {
        self.floor.iter().any(|(a, b)| p.cmpge(*a).all() && p.cmple(*b).all())
    }
}

impl World {
    /// Secondes avant la fermeture de la caverne (Boss Rush : comptees dans son etape).
    pub fn cave_left(&self) -> f32 {
        let r = &self.content.rules.cave;
        r.close - self.clock(r.open, |k| k == 3)
    }

    /// La partie est figee par la visite de la caverne.
    pub fn in_cave(&self) -> bool {
        self.cave.is_some_and(|c| c.step != CaveStep::Open)
    }

    /// Position du Chain Chomp sorti de la caverne (pour la fleche).
    pub fn chomp_pos(&self) -> Option<Vec2> {
        let k = self.chomp_kind?;
        (self.horde.alive[k as usize] > 0).then(|| (0..self.horde.len()).find(|&i| self.horde.kind[i] == k).map(|i| self.horde.pos[i]))?
    }

    /// Direction a suivre pour visiter la caverne (essais, demonstration).
    pub fn cave_guide(&self) -> Option<Vec2> {
        let c = self.cave.as_ref()?;
        let to = if self.in_cave() { c.place.slab - c.hero } else { c.pos - self.player.pos };
        Some(if to.length() < 1.0 { to } else { to.normalize_or_zero() })
    }

    /// Bonus de la caverne : il ne depend que de la graine, jamais de ce que le joueur a fait avant. Au defi du jour, tout
    /// le monde a le meme.
    pub fn cave_gift(&self) -> Option<(Stat, f32)> {
        let gifts = &self.content.rules.cave.gifts;
        (!gifts.is_empty()).then(|| gifts[Rng::new(self.prop_seed as u64 ^ SALT).below(gifts.len() as u32) as usize])
    }

    /// Ouverture, entree du joueur et fermeture (partie en cours).
    pub(crate) fn update_cave(&mut self) {
        let r = &self.content.rules.cave;
        let (open, close, hp) = (r.open, r.close, r.hp);
        // Boss Rush : a la 4e etape
        let now = self.clock(open, |k| k == 3);
        match self.cave.as_mut() {
            None if self.mods.cave && !self.cave_done && now >= open => {
                self.cave_done = true;
                if now < close && self.player.alive {
                    let at = self.player.pos + self.rng.dir() * self.rng.range(90.0, 130.0);
                    let pos = crate::props::resolve(&self.map.props, self.prop_seed, at, 22.0, Vec2::ZERO, 1.0);
                    let place = place(self.map.den());
                    self.cave = Some(Cave { pos, step: CaveStep::Open, t: 0.0, hero: place.door, prev: place.door, face: FACE_UP, walk_t: 0.0, moving: false, gift: None, place });
                    self.events.push(Event::CaveOpened { pos });
                }
            }
            Some(c) if c.step == CaveStep::Open => {
                c.t += DT;
                let pos = c.pos;
                if now >= close {
                    self.cave = None;
                    self.events.push(Event::CaveClosed { pos });
                    if let Some(k) = self.chomp_kind {
                        let i = self.spawn_enemy(k, pos);
                        self.toughen_encounter(i, hp);
                    }
                } else if c.t > 0.6 && self.player.alive && self.player.jump <= 0.0 && (self.player.pos - pos).length() < HOLE {
                    self.cave_step(CaveStep::Fall);
                    self.still();
                }
            }
            _ => {}
        }
    }

    /// Tout s'arrete net : l'affichage ne balance plus entre deux positions.
    fn still(&mut self) {
        self.player.vel = Vec2::ZERO;
        self.player.moving = false;
        self.player.prev = self.player.pos;
        self.horde.prev.copy_from_slice(&self.horde.pos);
        self.pickups.prev.copy_from_slice(&self.pickups.pos);
        self.shots.iter_mut().for_each(|s| s.prev = s.pos);
        self.projectiles.iter_mut().for_each(|p| p.prev = p.pos);
    }

    fn cave_step(&mut self, step: CaveStep) {
        if let Some(c) = self.cave.as_mut() {
            (c.step, c.t) = (step, 0.0);
            self.events.push(Event::CaveStep { step, pos: c.pos });
        }
    }

    /// Un pas de la visite : seule la salle vit. Renvoie faux quand la partie suit son cours.
    pub(crate) fn tick_cave(&mut self, input: &PlayerInput) -> bool {
        if !self.in_cave() {
            return false;
        }
        let speed = self.player.speed.clamp(70.0, 120.0);
        let Some(c) = self.cave.as_mut() else { return false };
        c.t += DT;
        c.prev = c.hero;
        c.moving = false;
        let over = c.t >= c.step.time();
        if matches!(c.step, CaveStep::Room | CaveStep::Light) && c.t > if c.step == CaveStep::Room { FADE_IN } else { 0.0 } {
            let mv = input.move_dir.clamp_length_max(1.0);
            if mv.length_squared() > 0.01 {
                // un axe apres l'autre : on glisse le long des murs
                for d in [Vec2::new(mv.x, 0.0), Vec2::new(0.0, mv.y)] {
                    let to = c.hero + d * speed * DT;
                    if c.place.on_floor(to) {
                        c.hero = to;
                    }
                }
                c.moving = true;
                c.walk_t += DT;
                c.face = face_from(mv, c.face);
            }
        }
        if !c.moving {
            c.walk_t = 0.0;
        }
        let (step, gap) = (c.step, (c.hero - c.place.slab).length());
        let t = c.t;
        match step {
            CaveStep::Open => {}
            CaveStep::Fall if over => self.cave_step(CaveStep::Room),
            CaveStep::Room if over || gap < SCARE => self.cave_step(CaveStep::Scare),
            CaveStep::Scare if over => self.cave_step(CaveStep::Light),
            CaveStep::Light if over || (gap < TAKE && t > 0.4) => {
                let gift = self.cave_gift();
                if let Some(c) = self.cave.as_mut() {
                    c.gift = gift;
                }
                self.add_run_stats(gift.as_slice());
                self.cave_step(CaveStep::Gift);
            }
            CaveStep::Gift if over => self.cave_step(CaveStep::Rise),
            CaveStep::Rise if over => self.cave_step(CaveStep::Land),
            CaveStep::Land if over => self.land(),
            _ => {}
        }
        true
    }

    /// Retour sur le stage : le choc blesse, repousse et etourdit tout ce qui est a l'ecran, puis la partie reprend.
    fn land(&mut self) {
        self.cave = None;
        let at = self.player.pos;
        let (radius, damage) = self.content.rules.cave.land;
        self.player.invuln = self.player.invuln.max(LAND_STUN);
        self.events.push(Event::CaveLanded { pos: at, radius });
        self.stun_around(at, radius, LAND_STUN);
        self.shock(at, radius, damage, 320.0);
    }

    /// Etourdit tous les ennemis autour de `at` (les boss : quatre fois moins longtemps).
    fn stun_around(&mut self, at: Vec2, radius: f32, secs: f32) {
        for i in 0..self.horde.len() {
            if self.horde.hp[i] > 0.0 && (self.horde.pos[i] - at).length() < radius {
                let boss = self.steadfast(i);
                self.horde.stun[i] = self.horde.stun[i].max(if boss { secs * 0.25 } else { secs });
            }
        }
    }

    /// Degats a tous les ennemis autour de `at`, repousses vers l'exterieur.
    fn shock(&mut self, at: Vec2, radius: f32, damage: f32, knock: f32) {
        for i in 0..self.horde.len() {
            let d = self.horde.pos[i] - at;
            if self.horde.hp[i] > 0.0 && d.length() < radius + self.horde.radius[i] {
                self.damage_enemy(i, damage, false, d.normalize_or_zero(), knock, u16::MAX);
            }
        }
    }

    /// Chain Chomp vaincu : le bonus de la caverne, un filet, des coeurs et une explosion.
    pub(crate) fn chomp_defeated(&mut self, pos: Vec2) {
        let r = &self.content.rules.cave;
        let ((radius, damage), hearts) = (r.blast, r.hearts);
        let gift = self.cave_gift();
        self.add_run_stats(gift.as_slice());
        self.events.push(Event::ChompBlast { pos, radius, gift });
        for k in 0..hearts {
            let a = (k as f32 + self.rng.f() * 0.6) / hearts as f32 * std::f32::consts::TAU;
            let v = Vec2::from_angle(a) * self.rng.range(70.0, 120.0);
            self.pickups.spawn(PickupKind::Heart, 1, pos, v, self.rng.range(90.0, 130.0));
        }
        self.pickups.spawn(PickupKind::Magnet, 0, pos, Vec2::ZERO, 120.0);
        self.shock(pos, radius, damage, 260.0);
    }

    /// Filet, fleche de glace ou marteau, a chances egales.
    pub(crate) fn random_gift(&mut self) -> PickupKind {
        [PickupKind::Magnet, PickupKind::Medallion, PickupKind::Hammer][self.rng.below(3) as usize]
    }

    /// Marteau ramasse : les ennemis ordinaires a l'ecran perdent la moitie de leur vie et restent etourdis. Rien pour les
    /// boss, les elites, les champions et les visiteurs (voleur, Bob-omb, Chain Chomp, Hyu).
    pub(crate) fn hammer_blow(&mut self, gift: bool) {
        let (share, secs) = if gift { (HAMMER.0, World::GIFT_TIME) } else { HAMMER };
        let at = self.player.pos;
        self.events.push(Event::HammerBlow { pos: at });
        for i in 0..self.horde.len() {
            let d = self.horde.pos[i] - at;
            let k = self.horde.kind[i];
            let common = !self.horde.elite[i] && !self.content.enemies[k as usize].boss && !self.is_visitor(k);
            if common && self.horde.hp[i] > 0.0 && d.abs().cmple(self.view_half).all() {
                self.horde.stun[i] = self.horde.stun[i].max(secs);
                self.damage_enemy(i, self.horde.max_hp[i] * share, false, d.normalize_or_zero(), 0.0, u16::MAX);
            }
        }
    }
}
