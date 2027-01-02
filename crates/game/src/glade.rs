//! Clairiere de l'arbre Mojo (Master Quest) : le heros s'y promene entre deux stages, l'arbre lui parle, lui laisse choisir ses
//! reliques, fusionne une arme, puis ouvre sa bouche : le passage vers le stage suivant. Mort : tout est gris ; dans le
//! halo rouge, le sol s'ouvre sous le heros, qui retombe au menu. Ici le lieu, son dessin et ses effets ; ce qu'on y fait est dans `game/quest_run.rs`.
use crate::cave::iris;
use crate::fairy_tip::Talk;
use crate::hud::{frame_rect, text, wrap, GOLD, LINE};
use crate::lang::Lang;
use crate::menus::NavIn;
use crate::meta::{relic_fx, relic_tier, Meta};
use crate::profile::Profile;
use crate::quest::{Run, Totals};
use crate::visuals::Vis;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::horde::{FACE_DOWN, FACE_LEFT, FACE_RIGHT, FACE_UP};

/// Les positions partent du pied de l'arbre, au milieu de sa bouche. Lisiere : une ellipse.
const RING: Vec2 = Vec2::new(0.0, 17.0);
const REACH: Vec2 = Vec2::new(212.0, 128.0);
/// Ce que montre l'ecran de reference (640 x 360) ; plus petit, la camera suit le heros sans en sortir.
const MID: Vec2 = Vec2::new(0.0, -18.0);
const SHOWN: Vec2 = Vec2::new(640.0, 360.0);
/// Au-dessus de la fenetre de texte : on voit le heros pendant que l'arbre parle.
const START: Vec2 = Vec2::new(0.0, 58.0);
/// Halo rouge de la fin.
pub const WAY_OUT: Vec2 = Vec2::new(104.0, 50.0);
const SPEED: f32 = 78.0;
const LIGHT: Color = rgb(255, 240, 170);
const RED: Color = rgb(255, 50, 44);

/// Arrivee, entree dans la bouche, depart par le halo rouge : durees (s).
pub const ARRIVE: f32 = 1.5;
pub const ENTER: f32 = 1.5;
pub const LEAVE: f32 = 1.9;
/// Stage gagne : la lumiere emporte le heros.
pub const TAKEN: f32 = 1.7;

const FLOWERS: [(&str, f32, f32); 8] = [
    ("mc_flowers_pink", -130.0, 42.0),
    ("mc_flowers_white", -105.0, 60.0),
    ("mc_flowers_blue", 130.0, 45.0),
    ("mc_flowers_white", 105.0, 84.0),
    ("mc_flowers_pink", -190.0, 37.0),
    ("mc_flowers_blue", 195.0, 34.0),
    ("mc_flowers_pink", 80.0, 112.0),
    ("mc_flowers_white", -75.0, 118.0),
];
const STUMPS: [Vec2; 2] = [Vec2::new(-155.0, 7.0), Vec2::new(155.0, 7.0)];
const BUSHES: [Vec2; 6] = [Vec2::new(-180.0, -48.0), Vec2::new(-165.0, -33.0), Vec2::new(180.0, -48.0), Vec2::new(165.0, -33.0), Vec2::new(-118.0, 100.0), Vec2::new(122.0, 100.0)];

#[derive(Clone, Debug)]
pub enum Step {
    /// Le heros descend dans sa lumiere, l'image s'ouvre.
    Arrive(f32),
    Walk,
    Talk { talk: Talk, page: usize, t: f32, ask: Option<usize> },
    Relics { sel: usize, warn: Option<&'static str> },
    Fuse { options: Vec<(usize, u16)>, sel: usize, t: f32 },
    Gift { offers: Vec<(sim::defs::Stat, f32)>, sel: usize, t: f32 },
    /// Ce que la quete a donne (heros mort).
    Stats(f32),
    /// « Sauvegarder et quitter ? »
    Quit { sel: usize },
    Enter(f32),
    Leave(f32),
}

pub struct Glade {
    pub hero: Vec2,
    pub face: u8,
    walk: f32,
    moving: bool,
    pub step: Step,
    /// Bouche ouverte depuis (s) : le passage est pret.
    pub open: Option<f32>,
    pub dead: bool,
    /// Halo rouge present depuis (s).
    pub gate: Option<f32>,
    /// Stage d'ou il revient, deja nomme dans la langue du joueur ; rubis rouges de la victoire.
    pub from: String,
    pub prize: u64,
    /// Score du premier stage, quand il en revient.
    pub score: Option<String>,
    /// Reliques et trophees que le stage vient de donner.
    pub news: Vec<String>,
    /// Attaque ou dash tenus a l'image precedente : un appui parle une seule fois.
    pub held: bool,
}

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// Dans le tronc et ses racines (sauf l'entree de la bouche ouverte), une souche, un buisson, ou la foret.
fn blocked(p: Vec2, open: bool) -> bool {
    if ((p - RING) / REACH).length_squared() > 1.0 {
        return true;
    }
    if p.y < 5.0 && p.y > -70.0 && p.x.abs() < 88.0 && !(open && p.x.abs() < 15.0) {
        return true;
    }
    let near = |c: &Vec2, r: Vec2| (p.x - c.x).abs() < r.x && p.y > c.y - r.y && p.y < c.y + 4.0;
    STUMPS.iter().any(|c| near(c, Vec2::new(18.0, 12.0))) || BUSHES.iter().any(|c| near(c, Vec2::new(14.0, 9.0)))
}

impl Glade {
    pub fn new(dead: bool, open: bool) -> Glade {
        Glade { hero: START, face: FACE_UP, walk: 0.0, moving: false, step: Step::Arrive(0.0), open: open.then_some(10.0), dead, gate: None, from: String::new(), prize: 0, score: None, news: Vec::new(), held: false }
    }

    /// Le heros marche ; vrai quand il entre dans la bouche ou dans le halo rouge.
    pub fn walk(&mut self, mv: Vec2, dt: f32) -> bool {
        self.moving = mv.length_squared() > 0.01;
        if !self.moving {
            return false;
        }
        self.walk += dt;
        self.face = if mv.y.abs() >= mv.x.abs() {
            if mv.y > 0.0 { FACE_DOWN } else { FACE_UP }
        } else if mv.x < 0.0 {
            FACE_LEFT
        } else {
            FACE_RIGHT
        };
        let open = self.open.is_some();
        let d = mv.clamp_length_max(1.0) * SPEED * dt;
        for d in [Vec2::new(d.x, 0.0), Vec2::new(0.0, d.y)] {
            if !blocked(self.hero + d, open) {
                self.hero += d;
            }
        }
        (open && self.hero.y < 2.0 && self.hero.x.abs() < 16.0) || (self.gate.is_some_and(|t| t > 0.6) && (self.hero - WAY_OUT).length() < 13.0)
    }

    /// Devant l'arbre : assez pres pour lui parler.
    pub fn near_tree(&self) -> bool {
        self.hero.x.abs() < 70.0 && self.hero.y < 46.0
    }

    /// Vrai a l'image ou l'appui commence (`held` suit aussi les images sans appui).
    pub fn press(&mut self, act: bool) -> bool {
        let was = std::mem::replace(&mut self.held, act);
        act && !was
    }

    pub fn stop(&mut self) {
        self.moving = false;
    }

    fn camera(&self, view: Vec2) -> Vec2 {
        let room = ((SHOWN - view) * 0.5).max(Vec2::ZERO);
        (MID + (self.hero - MID).clamp(-room, room)).round()
    }

    /// Position a l'ecran d'un point de la clairiere.
    fn at(&self, view: Vec2, p: Vec2) -> Vec2 {
        ((view * 0.5).round() + p - self.camera(view)).round()
    }
}

/// Colonne de lumiere posee sur `foot` ; `a` : force, `wide` : largeur.
fn column(list: &mut DrawList, vis: &Vis, foot: Vec2, rt: f32, a: f32, wide: f32, col: Color) {
    if a <= 0.0 {
        return;
    }
    let pulse = 0.5 + 0.5 * (rt * 5.0).sin();
    list.set(Space::Ui, Blend::Add);
    for (r, k) in [(18.0, 0.14), (12.0, 0.2), (7.0, 0.28)] {
        let r = r * wide * (0.94 + 0.06 * pulse);
        let n = (r * 0.45).ceil() as i32;
        for dy in -n..=n {
            let hw = (r * (1.0 - (dy as f32 / (r * 0.45)).powi(2)).max(0.0).sqrt()).round();
            list.rect(&vis.white, Vec2::new(foot.x - hw, foot.y + dy as f32), Vec2::new(hw * 2.0, 1.0), with_alpha(col, k * a));
        }
    }
    for (w, k) in [(26.0, 0.07), (17.0, 0.1), (9.0, 0.14)] {
        let w = (w * wide).round();
        list.rect(&vis.white, Vec2::new((foot.x - w * 0.5).round(), 0.0), Vec2::new(w, foot.y), with_alpha(col, (k + 0.03 * pulse) * a));
    }
    for i in 0..22u32 {
        let h = crate::fortune::h;
        let q = (rt * (0.4 + 0.5 * h(i)) + h(i + 20)).fract();
        let p = foot + Vec2::new((h(i + 60) - 0.5) * 24.0 * wide, -q * 110.0);
        list.rect(&vis.white, p.round(), Vec2::splat(if i % 3 == 0 { 2.0 } else { 1.0 }), with_alpha(col, 0.9 * (1.0 - q) * a));
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Le heros dans sa lumiere : il tourne de plus en plus vite et file vers le haut (`u` de 0 a 1), ou l'inverse.
fn beamed(list: &mut DrawList, ctx: &Ctx, vis: &Vis, foot: Vec2, u: f32, t: f32, sc: f32) {
    const TURN: [u8; 4] = [FACE_DOWN, FACE_LEFT, FACE_UP, FACE_RIGHT];
    let (anim, flip) = vis.player.pick(TURN[(t * (6.0 + 12.0 * u)) as usize % 4], false);
    let f = ctx.atlas.frame(anim, 0.0);
    let lift = 6.0 * ramp(u, 0.0, 0.4) + 230.0 * ramp(u, 0.35, 1.0).powi(3);
    let s = Vec2::new(1.0 - 0.45 * ramp(u, 0.4, 1.0), 1.0 + 1.1 * ramp(u, 0.4, 1.0)) * sc;
    list.frame(ctx.atlas.frame(vis.shadow, 0.0), foot, &Params::default().scale(Vec2::splat(sc)).color([1.0, 1.0, 1.0, 0.55 * (1.0 - u)]));
    list.frame(f, foot - Vec2::new(0.0, lift.round()), &Params::default().scale(s).flip(flip));
}

/// Stage gagne : par-dessus la partie, la lumiere emporte le heros (`foot` : ses pieds), puis l'image se referme sur lui.
pub fn draw_taken(list: &mut DrawList, ctx: &Ctx, vis: &Vis, foot: Vec2, t: f32, sc: f32) {
    list.set(Space::Ui, Blend::Alpha);
    column(list, vis, foot, ctx.real_time as f32, ramp(t, 0.0, 0.3), 1.0 + 0.8 * ramp(t, 0.3, 1.0), LIGHT);
    beamed(list, ctx, vis, foot, ramp(t, 0.2, 1.3), t, sc);
    let u = ramp(t, 1.0, TAKEN - 0.1);
    if u > 0.0 {
        iris(list, vis, ctx.view, foot - Vec2::new(0.0, 24.0), (1.0 - u) * ctx.view.length() * 0.6);
    }
}

/// La clairiere et le heros, sans les fenetres. `q` : la quete en cours (bandeau du haut) ; `aura` : celle du heros.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, vis: &Vis, lang: &Lang, g: &Glade, q: &Run, aura: Option<usize>) {
    let (view, atlas, rt) = (ctx.view, &ctx.atlas, ctx.real_time as f32);
    let main = atlas.font("main");
    let tint: Color = if g.dead { [0.40, 0.40, 0.47, 1.0] } else { WHITE };
    let at = |p: Vec2| g.at(view, p);
    list.set(Space::Ui, Blend::Alpha);

    // sol, a perte de vue
    let tiles = atlas.tiles("grass");
    let o = at(Vec2::ZERO);
    let (x0, y0) = ((-o.x / 16.0).floor() as i32, (-o.y / 16.0).floor() as i32);
    for ty in y0..=y0 + (view.y / 16.0) as i32 + 1 {
        for tx in x0..=x0 + (view.x / 16.0) as i32 + 1 {
            if let Some(f) = tiles.get(crate::stages::ground_index(tx, ty, tiles.len())) {
                list.frame(f, o + Vec2::new(tx as f32, ty as f32) * 16.0, &Params::default().color(tint));
            }
        }
    }
    let put = |list: &mut DrawList, name: &str, p: Vec2, t: f32, flip: bool, c: Color| {
        if let Some(a) = atlas.find(name, "0") {
            list.frame(atlas.frame(a, t), at(p), &Params::default().flip(flip).color(c));
        }
    };
    for (k, (n, x, y)) in FLOWERS.iter().enumerate() {
        put(list, n, Vec2::new(*x, *y), rt + k as f32 * 0.3, false, tint);
    }

    // tout ce qui tient debout, du fond vers l'avant
    enum What {
        Prop(&'static str),
        Tree,
        Animal(&'static str, bool, f32),
        Hero,
    }
    let mut all: Vec<(f32, Vec2, What)> = vec![(0.0, Vec2::ZERO, What::Tree), (g.hero.y, g.hero, What::Hero)];
    let h = crate::fortune::h;
    for row in -6i32..=8 {
        for col in -12i32..=12 {
            let n = ((row + 20) * 40 + col + 20) as u32;
            let p = Vec2::new(col as f32 * 46.0 + if row % 2 == 0 { 0.0 } else { 23.0 } + (h(n) - 0.5) * 9.0, row as f32 * 52.0 - 64.0 + (h(n + 977) - 0.5) * 9.0);
            let s = at(p);
            if ((p - RING) / Vec2::new(235.0, 150.0)).length_squared() > 1.0 && s.x > -40.0 && s.x < view.x + 40.0 && s.y > -4.0 && s.y < view.y + 80.0 {
                all.push((p.y, p, What::Prop("prop_tree")));
            }
        }
    }
    all.extend(STUMPS.iter().map(|&p| (p.y, p, What::Prop("prop_stump"))));
    all.extend(BUSHES.iter().map(|&p| (p.y, p, What::Prop("prop_bush"))));
    if !g.dead {
        // l'ecureuil et le lapin vont et viennent ; deux oiseaux sur les souches
        let stroll = |from: f32, span: f32, speed: f32, k: f32| {
            let c = (rt * speed / span + k).fract() * 2.0;
            let (u, back) = if c < 1.0 { (c, false) } else { (2.0 - c, true) };
            let u = (u * 1.7 - 0.35).clamp(0.0, 1.0);
            (from + span * u, back, if u > 0.0 && u < 1.0 { rt } else { 0.0 })
        };
        let (x, back, t) = stroll(-112.0, 52.0, 15.0, 0.1);
        all.push((72.0, Vec2::new(x, 72.0), What::Animal("glade_squirrel", !back, t)));
        let (x, back, t) = stroll(66.0, 56.0, 13.0, 0.6);
        all.push((70.0, Vec2::new(x, 70.0), What::Animal("glade_rabbit", !back, t)));
        all.push((STUMPS[0].y + 0.1, STUMPS[0] - Vec2::new(0.0, 11.0), What::Animal("glade_bird_blue", false, rt)));
        all.push((STUMPS[1].y + 0.1, STUMPS[1] - Vec2::new(0.0, 11.0), What::Animal("glade_bird_green", true, rt + 0.4)));
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let tree = if g.dead { "deku_tree_dead" } else { "deku_tree" };
    for (_, p, what) in all {
        match what {
            What::Prop(n) => put(list, n, p, 0.0, false, tint),
            What::Animal(n, flip, t) => {
                if !n.contains("bird") {
                    list.frame(atlas.frame(vis.shadow, 0.0), at(p), &Params::default().scale(Vec2::splat(0.7)).color([1.0, 1.0, 1.0, 0.5]));
                }
                put(list, n, p, t, flip, tint);
            }
            What::Tree => {
                list.frame(atlas.frame(vis.shadow, 0.0), at(Vec2::new(0.0, -4.0)), &Params::default().scale(Vec2::new(11.0, 5.0)).color([1.0, 1.0, 1.0, 0.5]));
                put(list, tree, Vec2::ZERO, 0.0, false, if g.dead { [0.72, 0.72, 0.78, 1.0] } else { WHITE });
                let talks = matches!(g.step, Step::Talk { page, t, .. } if t > if page == 0 { 0.9 } else { 0.0 } && (t * 5.0).fract() < 0.45 && t < 3.0);
                if let (true, Some(a)) = (g.open.is_some() || talks, atlas.find(tree, "open")) {
                    // elle s'ouvre du haut vers le bas ; quand il parle, a demi
                    let u = g.open.map_or(0.45, |t| ramp(t, 0.0, 0.5));
                    let foot = at(Vec2::ZERO) - Vec2::new(0.0, 5.0 * (1.0 - u) + 8.0 * (1.0 - u));
                    list.frame(atlas.frame(a, 0.0), foot, &Params::default().scale(Vec2::new(1.0, 0.55 + 0.45 * u)).color(if g.dead { [0.72, 0.72, 0.78, 1.0] } else { WHITE }));
                }
                if let Some(t) = g.open.filter(|_| !g.dead) {
                    // le passage luit
                    let a = ramp(t, 0.3, 0.9) * (0.75 + 0.25 * (rt * 2.6).sin());
                    list.set(Space::Ui, Blend::Add);
                    for (r, k) in [(12.0, 0.03), (8.0, 0.04), (4.0, 0.05)] {
                        crate::fortune::disc(list, vis, at(Vec2::new(0.0, -19.0)), r, with_alpha(rgb(150, 255, 150), k * a));
                    }
                    list.set(Space::Ui, Blend::Alpha);
                }
            }
            What::Hero => hero(list, ctx, vis, g, aura),
        }
    }

    list.set(Space::Ui, Blend::Add);
    if g.dead {
        // cendres
        crate::flourish::motes(list, ctx, Vec2::ZERO, view, rt, 26, -40.0, 0.28, |_| rgb(170, 170, 190));
    } else {
        crate::flourish::motes(list, ctx, Vec2::ZERO, view, rt * 0.6, 34, 46.0, 0.5, |k| if k % 3 == 0 { rgb(255, 240, 150) } else { rgb(170, 255, 160) });
        list.set(Space::Ui, Blend::Alpha);
        for (k, (x, y)) in [(-96.0, -34.0), (96.0, -46.0), (34.0, 58.0)].into_iter().enumerate() {
            let k = k as f32;
            put(list, "fairy", Vec2::new(x + (rt * 0.9 + k * 2.0).sin() * 12.0, y + (rt * 1.7 + k).sin() * 6.0), rt + k, false, [1.0, 1.0, 1.0, 0.95]);
        }
    }
    if let Some(t) = g.gate {
        // le halo glisse sous le heros et s'eteint avec lui
        let (foot, a) = if let Step::Leave(t) = g.step { (WAY_OUT.lerp(g.hero, ramp(t, 0.0, 0.25)), 1.0 - ramp(t, 0.1, 0.5)) } else { (WAY_OUT, 1.0) };
        column(list, vis, at(foot), rt, ramp(t, 0.0, 0.8) * a, 1.0, RED);
    }
    if let Step::Arrive(t) = g.step {
        column(list, vis, at(g.hero), rt, 1.0 - ramp(t, 1.0, ARRIVE), 1.0 + 0.5 * (1.0 - ramp(t, 0.0, 0.8)), if g.dead { rgb(190, 190, 215) } else { LIGHT });
    }

    // ou en est la quete, et ce qu'on peut faire ici (controle des ecrans : la foret n'est pas une image sous le texte)
    list.probe_layer();
    if matches!(g.step, Step::Walk) {
        let c = Vec2::new((view.x * 0.5).round(), 8.0);
        text(list, main, lang.get("ui.master_quest"), c, 1.0, GOLD, Align::Center);
        text(list, main, &wins_line(lang, q.wins), c + Vec2::new(0.0, LINE), 1.0, WHITE, Align::Center);
        if let Some(s) = &g.score {
            text(list, main, s, c + Vec2::new(0.0, 2.0 * LINE), 1.0, WHITE, Align::Center);
        }
        let first = 2 + g.score.is_some() as usize;
        for (k, s) in g.news.iter().flat_map(|s| crate::hud::wrap(main, s, view.x - 24.0, 1.0)).enumerate() {
            text(list, main, &s, c + Vec2::new(0.0, (first + k) as f32 * LINE), 1.0, rgb(150, 240, 150), Align::Center);
        }
        if g.near_tree() && g.gate.is_none() {
            let p = at(g.hero) - Vec2::new(0.0, 40.0);
            crate::hud::bubble(list, &vis.white, p, 1.0, 1.0);
        }
    }

    // ouverture et fermeture en cercle sur le heros
    let far = view.length() * 0.6;
    let (u, c) = match g.step {
        Step::Arrive(t) => (ramp(t, 0.1, 0.9), at(g.hero) - Vec2::new(0.0, 10.0)),
        Step::Enter(t) => (1.0 - ramp(t, 0.6, ENTER - 0.1), at(Vec2::new(0.0, -19.0))),
        Step::Leave(t) => (1.0 - ramp(t, 0.8, LEAVE - 0.15), at(g.hero) - Vec2::new(0.0, 4.0)),
        _ => (1.0, Vec2::ZERO),
    };
    if u < 1.0 {
        list.probe_layer();
        iris(list, vis, view, c, u * u * far);
    }
}

/// Halo rouge : le sol se fend sous le heros (`foot`), il sursaute puis tombe dedans en tournant.
fn fall(list: &mut DrawList, ctx: &Ctx, vis: &Vis, foot: Vec2, t: f32, face: u8) {
    let hole = foot - Vec2::new(0.0, 3.0);
    // une fente d'abord, puis le trou
    let (wide, tall) = (ramp(t, 0.0, 0.18), 0.12 + 0.88 * ramp(t, 0.15, 0.42));
    let shake = if t < 0.45 { (t * 60.0).sin().round() } else { 0.0 };
    if let Some(a) = ctx.atlas.find("glade_hole", "0") {
        // cale par le bas : son milieu sous les pieds du heros
        list.frame(ctx.atlas.frame(a, 0.0), hole + Vec2::new(shake, (16.0 * tall).round()), &Params::default().scale(Vec2::new(wide, tall)).color([0.45, 0.16, 0.18, 1.0]));
    }
    list.set(Space::Ui, Blend::Add);
    let a = ramp(t, 0.2, 0.5) * (1.0 - ramp(t, 1.0, 1.5));
    // etincelles aspirees par le trou
    for i in 0..14u32 {
        let h = crate::fortune::h;
        let k = (t * 1.1 + h(i)).fract();
        let q = hole + Vec2::from_angle(h(i + 40) * std::f32::consts::TAU + k * 2.5) * (1.0 - k) * 34.0;
        list.rect(&vis.white, q.round(), Vec2::splat(if k < 0.5 { 2.0 } else { 1.0 }), with_alpha(RED, 0.9 * k * a));
    }
    list.set(Space::Ui, Blend::Alpha);
    let (anim, flip) = vis.player.pick(face, false);
    let f = ctx.atlas.frame(anim, 0.0);
    let hop = (ramp(t, 0.3, 0.6) * std::f32::consts::PI).sin() * 12.0;
    let u = ramp(t, 0.6, 1.1);
    if u < 1.0 {
        // il tourne autour de son milieu, qui glisse vers celui du trou ; l'image se pose par les pieds
        let (turn, half) = (u * std::f32::consts::TAU, f.h as f32 * 0.5);
        let mid = (foot - Vec2::new(0.0, half + hop)).lerp(hole, u);
        let p = mid + Vec2::new(-turn.sin(), turn.cos()) * half * (1.0 - u);
        list.frame(f, p.round(), &Params::default().scale(Vec2::splat(1.0 - u)).rot(turn).flip(flip).color([1.0 - 0.5 * u, 1.0 - 0.6 * u, 1.0 - 0.6 * u, 1.0]));
    }
}

fn hero(list: &mut DrawList, ctx: &Ctx, vis: &Vis, g: &Glade, aura: Option<usize>) {
    let foot = g.at(ctx.view, g.hero);
    match g.step {
        Step::Arrive(t) => return beamed(list, ctx, vis, foot, 1.0 - ramp(t, 0.1, 1.1), t, 1.0),
        Step::Leave(t) => return fall(list, ctx, vis, foot, t, g.face),
        _ => {}
    }
    let (anim, flip) = vis.player.pick(g.face, g.moving);
    // dans la bouche : il s'enfonce dans le noir
    let (up, dim) = if let Step::Enter(t) = g.step { (16.0 * ramp(t, 0.0, 0.8), 1.0 - 0.85 * ramp(t, 0.3, 0.9)) } else { (0.0, 1.0) };
    let p = foot - Vec2::new(0.0, up.round());
    list.frame(ctx.atlas.frame(vis.shadow, 0.0), p, &Params::default().color([1.0, 1.0, 1.0, 0.55]));
    let f = ctx.atlas.frame(anim, g.walk);
    // l'aura s'eteint dans le noir de la bouche
    let halo = |list: &mut DrawList, front: bool| {
        if let Some(k) = aura.filter(|_| dim > 0.6) {
            crate::aura::draw_hero(list, Space::Ui, &vis.white, f, p, flip, k, ctx.real_time as f32, None, 1.0, front);
            list.set(Space::Ui, Blend::Alpha);
        }
    };
    halo(list, false);
    list.frame(f, p, &Params::default().flip(flip).color([dim, dim, dim, 1.0]));
    halo(list, true);
}

type Rect = (Vec2, Vec2);

fn inside(m: Vec2, (p, s): Rect) -> bool {
    m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y
}

/// Case de la rangee du dessous (ou du dessus), la plus proche en largeur.
fn next_row(cells: &[Rect], k: usize, down: bool) -> Option<usize> {
    let (p, s) = cells[k];
    let rows = cells.iter().map(|c| c.0.y).filter(|&y| if down { y > p.y } else { y < p.y });
    let y = if down { rows.reduce(f32::min) } else { rows.reduce(f32::max) }?;
    let far = |c: &Rect| (c.0.x + c.1.x * 0.5 - p.x - s.x * 0.5).abs();
    (0..cells.len()).filter(|&i| cells[i].0.y == y).min_by(|&a, &b| far(&cells[a]).total_cmp(&far(&cells[b])))
}

/// Cartes des fusions, toutes a l'ecran : deux par rangee (trois ou quatre s'il y en a beaucoup), la derniere rangee au milieu.
fn fuse_rects(view: Vec2, n: usize) -> Vec<Rect> {
    const GAP: f32 = 8.0;
    let top = 64.0;
    let room = view.y - top - 8.0;
    let most = (((view.x - 16.0 + GAP) / (148.0 + GAP)).floor() as usize).max(1);
    let fits = |cols: usize| n.div_ceil(cols) as f32 * (FUSE_H + GAP) - GAP <= room;
    let cols = (2..most.max(2)).find(|&c| n <= c * 3 && fits(c)).unwrap_or(most);
    let w = ((view.x - 16.0 + GAP) / cols as f32 - GAP).min(232.0).floor();
    let rows = n.div_ceil(cols);
    let y0 = top + ((room - rows as f32 * (FUSE_H + GAP) + GAP) * 0.4).max(0.0).round();
    (0..n)
        .map(|k| {
            let (row, col) = (k / cols, k % cols);
            let on = cols.min(n - row * cols) as f32;
            let x0 = ((view.x - on * (w + GAP) + GAP) * 0.5).round();
            (Vec2::new(x0 + col as f32 * (w + GAP), y0 + row as f32 * (FUSE_H + GAP)), Vec2::new(w, FUSE_H))
        })
        .collect()
}

const FUSE_H: f32 = 62.0;

/// Choix de la fusion aux fleches, a la souris ou au doigt ; la touche 1..9 choisit tout de suite. Sans delai : rien n'attaque ici.
pub fn fuse_input(nav: &NavIn, view: Vec2, n: usize, sel: &mut usize) -> (Option<usize>, bool) {
    if n == 0 {
        return (None, false);
    }
    let cells = fuse_rects(view, n);
    let before = *sel;
    let hit = |m: Vec2| cells.iter().position(|&c| inside(m, c));
    if nav.left {
        *sel = sel.saturating_sub(1);
    } else if nav.right {
        *sel = (*sel + 1).min(n - 1);
    } else if nav.up || nav.down {
        *sel = next_row(&cells, *sel, nav.down).unwrap_or(*sel);
    }
    if let Some(k) = nav.hover.and_then(hit) {
        *sel = k;
    }
    let pick = if nav.click { hit(nav.mouse) } else { nav.digit.filter(|&k| k < n).or(nav.confirm.then_some(*sel)) };
    if let Some(k) = pick {
        *sel = k;
    }
    (pick, pick.is_none() && *sel != before)
}

/// Une carte par fusion : l'arme obtenue et son nom, l'arme et l'objet qui la font.
#[allow(clippy::too_many_arguments)]
pub fn draw_fuse(list: &mut DrawList, ctx: &Ctx, world: &sim::world::World, vis: &Vis, lang: &Lang, options: &[(usize, u16)], sel: usize, t: f32) {
    let (view, atlas, white, c) = (ctx.view, &ctx.atlas, &ctx.atlas.white, &world.content);
    let main = atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    let a = ramp(t, 0.0, 0.2);
    list.rect(white, Vec2::ZERO, view, [0.03, 0.0, 0.05, 0.62 * a]);
    let cells = fuse_rects(view, options.len());
    let top = cells.first().map_or(64.0, |r| r.0.y);
    let mid = (view.x * 0.5).round();
    text(list, main, lang.get("ui.evolution"), Vec2::new(mid, top - 54.0), 2.0, with_alpha(rgb(255, 160, 255), a), Align::Center);
    text(list, main, lang.get("glade.fuse_sub"), Vec2::new(mid, top - 22.0), 1.0, with_alpha(rgb(210, 210, 235), a), Align::Center);
    let icon = |list: &mut DrawList, id: engine::assets::AnimId, c: Vec2, k: f32| {
        let f = atlas.frame(id, 0.0);
        let off = Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5) * k;
        list.frame(f, (c + off).round(), &Params::default().scale(Vec2::splat(k)).color([1.0, 1.0, 1.0, a]));
    };
    for (k, (&(slot, into), &(p, s))) in options.iter().zip(&cells).enumerate() {
        let Some(from) = world.weapons.get(slot).map(|w| w.id) else { continue };
        let into_id = &c.weapon_ids[into as usize];
        list.rect(white, p, s, [0.27, 0.10, 0.28, 0.95 * a]);
        frame_rect(list, white, p, s, with_alpha(rgb(255, 150, 245), 0.6 * a));
        list.probe_panel(p, s, "carte d'une fusion");
        if k == sel {
            crate::hub::focus_frame(list, ctx, p, s);
        }
        // l'arme obtenue, en grand
        let (b, side) = (p + Vec2::splat(8.0), s.y - 16.0);
        list.rect(white, b, Vec2::splat(side), [0.0, 0.0, 0.0, 0.35 * a]);
        frame_rect(list, white, b, Vec2::splat(side), with_alpha(rgb(255, 150, 245), 0.35 * a));
        icon(list, vis.weapons[into as usize].icon, b + Vec2::splat(side * 0.5), 2.0);
        let x = b.x + side + 7.0;
        let name = wrap(main, lang.get(&format!("weapon.{into_id}.name")), p.x + s.x - x - 4.0, 1.0);
        for (i, l) in name.iter().take(2).enumerate() {
            text(list, main, l, Vec2::new(x, p.y + if name.len() > 1 { 2.0 } else { 9.0 } + i as f32 * (LINE - 2.0)), 1.0, with_alpha(WHITE, a), Align::Left);
        }
        // ce qui la fait : l'arme et l'objet
        let y = p.y + s.y - 14.0;
        icon(list, vis.weapons[from as usize].icon, Vec2::new(x + 9.0, y), 1.0);
        let with = c.weapons[from as usize].recipes().find(|e| &e.into == into_id).and_then(|e| c.passive_index(&e.passive));
        if let Some(i) = with {
            for (o, z) in [(Vec2::new(0.0, 3.0), Vec2::new(7.0, 1.0)), (Vec2::new(3.0, 0.0), Vec2::new(1.0, 7.0))] {
                list.rect(white, Vec2::new(x + 22.0, y - 4.0) + o, z, with_alpha(GOLD, a));
            }
            icon(list, vis.passives[i as usize], Vec2::new(x + 42.0, y), 1.0);
        }
    }
}

pub fn wins_line(lang: &Lang, n: u32) -> String {
    lang.get(["glade.won_0", "glade.win", "glade.wins"][n.min(2) as usize]).replace("{n}", &n.to_string())
}

// ---------------------------------------------------------------------------------------------
// Choix des reliques, une seule fois avant la premiere partie

struct Board {
    pos: Vec2,
    size: Vec2,
    cells: Vec<Rect>,
    /// Une etiquette par rang de relique : hauteur de sa premiere rangee.
    ranks: [f32; 3],
    /// Nom de la relique visee ; tableau des statistiques, en jauges (sinon une ligne chacune) ; bouton « C'est mon choix ».
    card: f32,
    stats: Vec<Rect>,
    gauges: bool,
    go: Rect,
}

const LABEL: f32 = 74.0;
/// Caracteristiques montrees sous les reliques.
const STATS: usize = 14;

/// Reliques de chaque rang : legendaires, rares, communes.
fn ranks(meta: &Meta) -> [usize; 3] {
    std::array::from_fn(|t| meta.relics.iter().filter(|r| relic_tier(r) == t).count())
}

fn board(view: Vec2, ranks: [usize; 3]) -> Board {
    use crate::statview::CELL as GAUGE;
    let w = (view.x - 8.0).min(560.0);
    // cases les plus grandes possibles (au doigt), si les jauges tiennent toujours
    let grid = |cell: f32| {
        let cols = ((w - LABEL - 12.0) / (cell + 4.0)).floor().max(1.0) as usize;
        (cols, ranks.iter().map(|n| n.div_ceil(cols)).sum::<usize>())
    };
    let head_of = |cell: f32| 8.0 + 2.0 * LINE + grid(cell).1 as f32 * (cell + 4.0) + 2.0 + 2.0 * LINE + 4.0;
    let foot = 28.0;
    let split = |cell: Vec2| {
        let c = (((w - 8.0) / (cell.x + 4.0)).floor() as usize).clamp(1, 5);
        (c, STATS.div_ceil(c))
    };
    let (gc, gr) = split(GAUGE);
    let big = [32.0, 30.0, 28.0, 26.0, 24.0, 22.0].into_iter().find(|&c| grid(c).1 == grid(22.0).1 && head_of(c) + foot + gr as f32 * GAUGE.y <= view.y - 4.0);
    let (gauges, icon) = (big.is_some(), big.unwrap_or(22.0));
    let ((cols, _), head, step) = (grid(icon), head_of(icon), icon + 4.0);
    let (sc, sr, cell) = if gauges {
        (gc, gr, GAUGE)
    } else {
        let (c, r) = split(Vec2::new(138.0, LINE - 2.0));
        (c, r, Vec2::new(((w - 8.0) / c as f32).floor() - 8.0, LINE - 2.0))
    };
    let gap = if gauges { 4.0 } else { 8.0 };
    let h = head + sr as f32 * cell.y + foot;
    let pos = ((view - Vec2::new(w, h)) * 0.5).round().max(Vec2::ZERO);
    let mut y = pos.y + 6.0 + 2.0 * LINE;
    let (mut cells, mut tops) = (Vec::new(), [0.0; 3]);
    for (t, n) in ranks.into_iter().enumerate() {
        tops[t] = y;
        cells.extend((0..n).map(|k| (Vec2::new(pos.x + LABEL + 4.0 + (k % cols) as f32 * step, y + (k / cols) as f32 * step), Vec2::splat(icon))));
        y += n.div_ceil(cols) as f32 * step;
    }
    let sx = (pos.x + (w - sc as f32 * (cell.x + gap) + gap) * 0.5).round();
    let sy = pos.y + head;
    let stats = (0..STATS).map(|k| (Vec2::new(sx + (k / sr) as f32 * (cell.x + gap), sy + (k % sr) as f32 * cell.y), cell)).collect();
    Board { pos, size: Vec2::new(w, h), cells, ranks: tops, card: y + 1.0, stats, gauges, go: (Vec2::new(pos.x + (w * 0.5 - 80.0).round(), pos.y + h - 23.0), Vec2::new(160.0, 18.0)) }
}

pub enum Choice {
    None,
    Moved,
    Toggle(usize),
    Done,
}

/// Curseur des reliques : le nombre de reliques = sur le bouton.
pub fn relics_input(nav: &NavIn, view: Vec2, meta: &Meta, sel: &mut usize) -> Choice {
    let b = board(view, ranks(meta));
    let n = b.cells.len();
    let before = *sel;
    let hit = |m: Vec2| b.cells.iter().position(|&c| inside(m, c)).or_else(|| inside(m, b.go).then_some(n));
    if let Some(k) = nav.hover.and_then(hit) {
        *sel = k;
    }
    if *sel == n {
        if nav.up || nav.left {
            *sel = n - 1;
        } else if nav.down || nav.right {
            *sel = 0;
        }
    } else if nav.left || nav.right {
        *sel = if nav.left { (*sel + n) % (n + 1) } else { *sel + 1 };
    } else if nav.up || nav.down {
        *sel = next_row(&b.cells, *sel, nav.down).unwrap_or(n);
    }
    let pick = if nav.click { hit(nav.mouse) } else { nav.confirm.then_some(*sel) };
    match pick {
        Some(k) => {
            *sel = k;
            if k == n { Choice::Done } else { Choice::Toggle(k) }
        }
        None if *sel != before => Choice::Moved,
        None => Choice::None,
    }
}

/// `p` : le profil des regles (toutes les reliques a lui, celles choisies equipees) ; `now` : les bonus du heros avec elles, sans celle qu'il vise.
#[allow(clippy::too_many_arguments)]
pub fn draw_relics(list: &mut DrawList, ctx: &Ctx, lang: &Lang, meta: &Meta, p: &Profile, rules: &sim::defs::RulesDef, now: sim::upgrades::Bonus, sel: usize, warn: Option<&str>) {
    let (view, atlas, white) = (ctx.view, &ctx.atlas, &ctx.atlas.white);
    let main = atlas.font("main");
    let order = meta.relic_order();
    let b = board(view, ranks(meta));
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.03, 0.45]);
    list.rect(white, b.pos, b.size, [0.02, 0.05, 0.03, 0.96]);
    frame_rect(list, white, b.pos, b.size, GOLD);
    let mid = b.pos.x + (b.size.x * 0.5).round();
    let head = format!("{}  {} / {}", lang.get("glade.relics"), meta.active_relics(p).len(), meta.relic_slots(p));
    text(list, main, &head, Vec2::new(mid, b.pos.y + 4.0), 1.0, GOLD, Align::Center);
    let hint = warn.map_or(lang.get("glade.relics_once"), |w| lang.get(w));
    text(list, main, hint, Vec2::new(mid, b.pos.y + 3.0 + LINE), 1.0, if warn.is_some() { rgb(255, 130, 110) } else { [0.66, 0.72, 0.66, 1.0] }, Align::Center);
    for (t, &y) in b.ranks.iter().enumerate() {
        let label = lang.get(["ui.tier.0", "ui.tier.1", "ui.tier.2"][t]);
        text(list, main, label, Vec2::new(b.pos.x + LABEL - 2.0, crate::hud::mid_y(main, y, b.cells[0].1.y, 1.0)), 1.0, crate::shop::TIER_COLORS[t], Align::Right);
    }
    for (k, (&r, &(c, s))) in order.iter().zip(&b.cells).enumerate() {
        let rel = &meta.relics[r];
        let on = p.equipped.contains(&rel.id);
        list.rect(white, c, s, if on { [0.10, 0.36, 0.10, 1.0] } else { [0.03, 0.03, 0.06, 1.0] });
        frame_rect(list, white, c, s, with_alpha(crate::shop::TIER_COLORS[relic_tier(rel)], if on { 1.0 } else { 0.55 }));
        if k == sel {
            frame_rect(list, white, c, s, WHITE);
            frame_rect(list, white, c - Vec2::ONE, s + Vec2::splat(2.0), GOLD);
        }
        if let Some(a) = atlas.find(&rel.icon, "0") {
            let f = atlas.frame(a, 0.0);
            let off = Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5);
            list.frame(f, (c + s * 0.5 + off).round(), &Params::default());
        }
    }
    // ce que la relique visee ajoute
    let aimed = order.get(sel).map(|&r| &meta.relics[r]);
    if let Some(rel) = aimed {
        text(list, main, lang.get(&format!("relic.{}.name", rel.id)), Vec2::new(mid, b.card), 1.0, crate::shop::TIER_COLORS[relic_tier(rel)], Align::Center);
        let fx = relic_fx(lang, rel).join(", ");
        if let Some(l) = wrap(main, &fx, b.size.x - 12.0, 1.0).first() {
            text(list, main, l, Vec2::new(mid, b.card + LINE), 1.0, WHITE, Align::Center);
        }
    }
    let item = aimed.map_or(&[][..], |r| &r.stats[..]);
    let v = crate::statview::View { lang, rules, now, item };
    for (&stat, &(q, s)) in v.sides().concat().iter().zip(&b.stats) {
        if b.gauges {
            v.column(list, ctx, &[stat], q, 1.0);
        } else {
            v.line(list, ctx, stat, q, s.x);
        }
    }
    let on = sel == order.len();
    list.rect(white, b.go.0, b.go.1, if on { [0.16, 0.34, 0.12, 1.0] } else { [0.05, 0.10, 0.05, 1.0] });
    frame_rect(list, white, b.go.0, b.go.1, if on { GOLD } else { [0.4, 0.5, 0.4, 1.0] });
    text(list, main, lang.get("glade.relics_done"), Vec2::new(mid, crate::hud::mid_y(main, b.go.0.y, b.go.1.y, 1.0)), 1.0, if on { GOLD } else { WHITE }, Align::Center);
}

// ---------------------------------------------------------------------------------------------
// Bilan de la quete

/// Duree d'une quete : « 2:07:22 ».
pub fn long_time(s: f64) -> String {
    let s = s as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
}

/// Une ligne du bilan : etiquette, valeur.
fn stat_rows(lang: &Lang, q: &Run) -> Vec<(String, String)> {
    let n = |v: u64| crate::scores::fmt_score(v);
    let t: &Totals = &q.total;
    let l = |k: &str| lang.get(k).to_string();
    let per = if t.time > 0.0 { t.kills as f64 / (t.time / 60.0) } else { 0.0 };
    let mut v = vec![
        (l("glade.stat.wins"), n(q.wins as u64)),
        (l("glade.stat.time"), long_time(t.time)),
        (l("glade.stat.kills"), n(t.kills)),
        (l("glade.stat.pace"), n(per as u64)),
        (l("glade.stat.bosses"), n(t.bosses as u64)),
        (l("glade.stat.guests"), n(t.guests as u64)),
        (l("glade.stat.elites"), n(t.elites as u64)),
        (l("ui.parts_combo"), format!("x{:.2}", 1.0 + t.combo as f64 / 4.0 / t.kills.max(1) as f64)),
        (l("glade.stat.level"), n(t.level as u64)),
        (l("glade.stat.damage"), n(t.damage as u64)),
        (l("glade.stat.chests"), n(t.chests as u64)),
        (l("glade.stat.fusions"), n(t.fusions.len() as u64)),
        (l("glade.stat.gifts"), n(t.gifts as u64)),
        (l("glade.stat.rupees"), n(t.rupees)),
        (l("glade.stat.red"), n(t.red)),
    ];
    if let Some(s) = &t.fell {
        v.push((l("glade.stat.fell"), crate::stages::stage_name(lang, s)));
    }
    v
}

/// `gear` : icones des armes du heros.
pub fn draw_stats(list: &mut DrawList, ctx: &Ctx, lang: &Lang, q: &Run, hero: &str, gear: &[engine::assets::AnimId], t: f32) {
    let (view, white) = (ctx.view, &ctx.atlas.white);
    let main = ctx.atlas.font("main");
    let rows = stat_rows(lang, q);
    let cols = if view.x >= 470.0 { 2 } else { 1 };
    let per = rows.len().div_ceil(cols);
    let w = (view.x - 24.0).min(if cols == 2 { 500.0 } else { 300.0 });
    let h = 14.0 + LINE * 2.0 + per as f32 * (LINE + 2.0) + if gear.is_empty() { 0.0 } else { 24.0 } + LINE + 8.0;
    let pos = ((view - Vec2::new(w, h)) * 0.5).round();
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.03, 0.5]);
    list.rect(white, pos, Vec2::new(w, h), [0.03, 0.03, 0.05, 0.96]);
    frame_rect(list, white, pos, Vec2::new(w, h), rgb(190, 190, 210));
    let mid = pos.x + (w * 0.5).round();
    text(list, main, lang.get("ui.master_quest"), Vec2::new(mid, pos.y + 7.0), 1.0, GOLD, Align::Center);
    text(list, main, &format!("{hero} - {}", wins_line(lang, q.wins)), Vec2::new(mid, pos.y + 7.0 + LINE), 1.0, WHITE, Align::Center);
    let cw = (w / cols as f32).floor();
    for (k, (a, b)) in rows.iter().enumerate() {
        // les lignes arrivent l'une apres l'autre
        let f = ramp(t, 0.15 + k as f32 * 0.07, 0.3 + k as f32 * 0.07);
        let p = Vec2::new(pos.x + (k / per) as f32 * cw, pos.y + 14.0 + LINE * 2.0 + (k % per) as f32 * (LINE + 2.0));
        text(list, main, a, p + Vec2::new(12.0, 0.0), 1.0, with_alpha(rgb(190, 190, 214), f), Align::Left);
        text(list, main, b, p + Vec2::new(cw - 12.0, 0.0), 1.0, with_alpha(WHITE, f), Align::Right);
    }
    let y = pos.y + 16.0 + LINE * 2.0 + per as f32 * (LINE + 2.0);
    for (k, &a) in gear.iter().enumerate() {
        let f = ctx.atlas.frame(a, 0.0);
        let c = Vec2::new(mid + (k as f32 - (gear.len() as f32 - 1.0) * 0.5) * 24.0, y + 10.0);
        list.frame(f, (c + Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5)).round(), &Params::default());
    }
    if t > stats_ready(rows.len()) && (ctx.real_time as f32 * 1.6).fract() < 0.7 {
        text(list, main, lang.get("ui.continue"), Vec2::new(mid, pos.y + h - LINE - 3.0), 1.0, GOLD, Align::Center);
    }
}

fn stats_ready(n: usize) -> f32 {
    0.4 + n as f32 * 0.07
}

/// Tout le bilan est affiche.
pub fn stats_done(t: f32) -> bool {
    t > stats_ready(16)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWS: [(f32, f32); 6] = [(640.0, 360.0), (480.0, 270.0), (480.0, 360.0), (360.0, 640.0), (853.0, 360.0), (960.0, 540.0)];

    /// Ces cases tiennent dans `view` et ne se touchent pas.
    fn apart(view: Vec2, cells: &[Rect], what: &str) {
        for (i, a) in cells.iter().enumerate() {
            assert!(a.0.cmpge(Vec2::ZERO).all() && (a.0 + a.1).cmple(view).all(), "{what} {view} : {a:?}");
            for b in &cells[i + 1..] {
                assert!((a.0 + a.1).cmple(b.0).any() || (b.0 + b.1).cmple(a.0).any(), "{what} {view} : {a:?} {b:?}");
            }
        }
    }

    /// Aux fleches, tout s'atteint depuis la premiere case.
    fn reached(n: usize, press: impl Fn(&NavIn, &mut usize)) -> bool {
        let (mut seen, mut todo) = (vec![false; n], vec![0]);
        seen[0] = true;
        while let Some(k) = todo.pop() {
            for (left, right, up, down) in [(true, false, false, false), (false, true, false, false), (false, false, true, false), (false, false, false, true)] {
                let mut s = k;
                press(&NavIn { left, right, up, down, ..Default::default() }, &mut s);
                if !std::mem::replace(&mut seen[s], true) {
                    todo.push(s);
                }
            }
        }
        seen.iter().all(|&s| s)
    }

    /// De une a dix fusions : toutes a l'ecran, chacune s'atteint aux fleches et d'un clic.
    #[test]
    fn every_fusion_is_shown_and_reached() {
        for (x, y) in VIEWS {
            let view = Vec2::new(x, y);
            // petit ecran : jamais plus de neuf
            for n in 1..=if y < 300.0 { 9 } else { 10 } {
                let cells = fuse_rects(view, n);
                apart(view, &cells, "fusions");
                assert!(reached(n, |nav, s| { fuse_input(nav, view, n, s); }), "{view} {n}");
                for (k, c) in cells.iter().enumerate() {
                    assert_eq!(fuse_input(&NavIn { click: true, mouse: c.0 + c.1 * 0.5, ..Default::default() }, view, n, &mut 0).0, Some(k));
                }
            }
        }
        // cinq : deux, deux, puis une au milieu
        let five = fuse_rects(Vec2::new(640.0, 360.0), 5);
        assert!(five[1].0.y == five[0].0.y && five[3].0.y == five[2].0.y && five[4].0.x + five[4].1.x * 0.5 == 320.0);
    }

    /// Reliques (du plus haut rang au plus bas), statistiques et bouton : tout tient, tout s'atteint ; toutes se choisissent, meme
    /// pour un profil neuf.
    #[test]
    fn every_relic_is_shown_and_reached() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = Meta::load(&root);
        let n = meta.relics.len();
        let tiers: Vec<usize> = meta.relic_order().iter().map(|&k| relic_tier(&meta.relics[k])).collect();
        assert!(tiers.is_sorted());
        for (x, y) in VIEWS {
            let view = Vec2::new(x, y);
            let b = board(view, ranks(&meta));
            assert_eq!(b.cells.len(), n);
            apart(view, &b.cells.iter().chain(&b.stats).copied().chain([b.go]).collect::<Vec<_>>(), "reliques");
            assert!(b.card + 2.0 * LINE <= b.stats[0].0.y, "{view}");
            assert!(reached(n + 1, |nav, s| { relics_input(nav, view, &meta, s); }), "{view}");
        }
        for r in &meta.relics {
            let worn = crate::quest::rules(&meta, &Profile::default(), std::slice::from_ref(&r.id));
            assert_eq!(meta.active_relics(&worn).len(), 1, "{}", r.id);
        }
    }

    /// Un appui loin de l'arbre n'empeche pas le suivant ; un bouton garde enfonce ne compte qu'une fois.
    #[test]
    fn each_press_counts_once() {
        let mut g = Glade::new(false, false);
        assert_eq!([true, true, false, true, false, false, true].map(|a| g.press(a)), [true, false, false, true, false, false, true]);
    }

    /// L'arbre, sa bouche ouverte et le halo rouge s'atteignent ; fermee, la bouche arrete le heros ; il ne sort pas de la clairiere.
    #[test]
    fn the_glade_can_be_walked() {
        let go = |g: &mut Glade, to: Vec2| (0..2000).any(|_| { let d = to - g.hero; g.walk(d.normalize_or_zero(), 1.0 / 60.0) });
        let mut g = Glade::new(false, false);
        assert!(!go(&mut g, Vec2::new(0.0, -40.0)) && g.near_tree() && g.hero.y >= 5.0);
        g.open = Some(1.0);
        assert!(go(&mut g, Vec2::new(0.0, -40.0)), "bouche");
        let mut g = Glade::new(true, false);
        g.gate = Some(1.0);
        assert!(go(&mut g, WAY_OUT), "halo");
        for to in [Vec2::new(900.0, 30.0), Vec2::new(-900.0, 30.0), Vec2::new(0.0, 900.0), Vec2::new(300.0, -400.0)] {
            let mut g = Glade::new(false, false);
            go(&mut g, to);
            assert!(!blocked(g.hero, false) && ((g.hero - RING) / REACH).length_squared() <= 1.0);
        }
    }
}
