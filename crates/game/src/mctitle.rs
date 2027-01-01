//! 1.6.0 : ecran titre de The Minish Cap, ouvert par la carte The Minish Cap du menu Jouer. L'image se referme sur Ezlo, le heros descend dans la
//! lumiere d'une souche magique en rapetissant, un eclat blanc, puis l'epee et le logo arrivent et « PLAY » mene au choix du
//! personnage. Images : `research/tools/mc_title.py`.
use crate::cave::iris;
use crate::fortune::ring;
use crate::hud::{mid_y, text, GOLD};
use crate::visuals::Vis;
use assetkit::meta::Font;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use std::f32::consts::{PI, TAU};

/// Etapes (s) : image refermee sur le bouton, heros pose sur la feuille, eclat blanc (la musique part), epee, logo, « PLAY ».
pub const IRIS: f32 = 0.6;
const LANDED: f32 = 2.35;
pub const FLASH: f32 = 2.75;
pub const SWORD: f32 = 3.25;
pub const LOGO: f32 = 3.65;
const PLAY: f32 = 4.15;
/// Tout est en place.
pub const DONE: f32 = 4.6;
/// Choix : « PLAY », « Retour ».
pub const BACK: usize = 1;

/// Pieces dans l'ecran d'origine (400 x 240) : coin, taille.
const FULL: Vec2 = Vec2::new(400.0, 240.0);
const SWORD_AT: (Vec2, Vec2) = (Vec2::new(104.0, 63.0), Vec2::new(191.0, 98.0));
const LOGO_AT: (Vec2, Vec2) = (Vec2::new(114.0, 47.0), Vec2::new(167.0, 88.0));
const PLAY_SIZE: Vec2 = Vec2::new(84.0, 26.0);
/// Milieu du logo et de l'epee ; milieu de « PLAY », a la place du copyright.
const LOGO_MID: Vec2 = Vec2::new(200.0, 104.0);
const PLAY_MID: Vec2 = Vec2::new(200.0, 192.0);
/// Souche : taille de l'image, ou le heros se pose (sur la grande feuille).
const STUMP: Vec2 = Vec2::new(240.0, 320.0);
const LEAF: Vec2 = Vec2::new(134.0, 176.0);
const SUN: Color = [1.0, 1.0, 0.75, 1.0];
const LEAF_GREEN: Color = [0.45, 1.0, 0.5, 1.0];

pub struct McTitle {
    bg: [AnimId; 2],
    sword: AnimId,
    logo: AnimId,
    play: AnimId,
    stump: AnimId,
}

impl McTitle {
    pub fn new(ctx: &Ctx) -> McTitle {
        let a = |n: &str| ctx.atlas.get(&format!("mc_title_{n}"), "0");
        McTitle { bg: [a("dark"), a("bright")], sword: a("sword"), logo: a("logo"), play: a("play"), stump: a("portal") }
    }
}

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

struct Layout {
    /// Decor : echelle, coin.
    k: f32,
    at: Vec2,
    /// Logo et bouton : echelle, milieu de chacun.
    s: f32,
    logo: Vec2,
    play: Vec2,
}

fn layout(view: Vec2) -> Layout {
    let k = (view.x / FULL.x).max(view.y / FULL.y);
    let at = ((view - FULL * k) * 0.5).round();
    // ecran etroit ou tres large : le logo et le bouton gardent leur place et tiennent en entier
    let s = k.min((view.x - 24.0) / SWORD_AT.1.x).min(view.y / 215.0);
    let y = |v: f32| view.y * 0.5 + (v - FULL.y * 0.5) * s;
    Layout { k, at, s, logo: Vec2::new(view.x * 0.5, y(LOGO_MID.y)).round(), play: Vec2::new(view.x * 0.5, y(PLAY_MID.y)).round() }
}

/// « PLAY », puis « Retour » en bas a gauche.
pub fn rects(view: Vec2, font: &Font, back: &str) -> [(Vec2, Vec2); 2] {
    let l = layout(view);
    let play = (PLAY_SIZE * l.s + Vec2::new(16.0, 10.0)).round();
    let size = Vec2::new(font.measure(back) as f32 + 16.0, 20.0);
    [((l.play - play * 0.5).round(), play), (Vec2::new(10.0, view.y - size.y - 8.0).round(), size)]
}

pub fn input(nav: &crate::menus::NavIn, rects: &[(Vec2, Vec2); 2], sel: &mut usize) -> (Option<usize>, bool) {
    let before = *sel;
    let under = |p: Vec2| rects.iter().position(|(a, s)| p.cmpge(*a).all() && p.cmplt(*a + *s).all());
    if nav.left || nav.down {
        *sel = BACK;
    }
    if nav.right || nav.up {
        *sel = 0;
    }
    if let Some(k) = nav.hover.and_then(under) {
        *sel = k;
    }
    let pick = if nav.back {
        Some(BACK)
    } else if nav.click {
        under(nav.mouse)
    } else {
        nav.confirm.then_some(*sel)
    };
    if let Some(k) = pick {
        *sel = k;
    }
    (pick, *sel != before && pick.is_none())
}

/// Un morceau de l'ecran d'origine, pose par son coin.
fn piece(list: &mut DrawList, ctx: &Ctx, anim: AnimId, at: Vec2, size: Vec2, k: f32, p: &Params) {
    list.frame(ctx.atlas.frame(anim, 0.0), at + Vec2::new((size.x * 0.5).floor(), size.y - 1.0) * k, &p.scale(Vec2::splat(k)));
}

/// Decor du generique : la foret de l'ecran titre, de la nuit (`dawn` 0) au jour (1), quand le soleil perce.
pub fn draw_forest(list: &mut DrawList, ctx: &Ctx, v: &McTitle, dawn: f32) {
    let l = layout(ctx.view);
    // assez sombre pour que les noms se lisent, meme au lever du jour
    let c = |a: f32, b: f32| a + (b - a) * dawn;
    let tint = [c(0.10, 0.46), c(0.14, 0.50), c(0.24, 0.46), 1.0];
    piece(list, ctx, v.bg[0], l.at, FULL, l.k, &Params::default().color(tint));
    piece(list, ctx, v.bg[1], l.at, FULL, l.k, &Params::default().color([tint[0], tint[1], tint[2], ramp(dawn, 0.3, 1.0)]));
}

/// Fond des menus du DLC (personnages, stages) : la foret en plein jour, immobile, assombrie pour les textes.
pub fn draw_still(list: &mut DrawList, ctx: &Ctx, v: &McTitle) {
    list.set(Space::Ui, Blend::Alpha);
    draw_forest(list, ctx, v, 1.0);
}

/// Fin de l'ecran titre du jeu : l'image se referme sur la carte The Minish Cap.
pub fn draw_leave(list: &mut DrawList, vis: &Vis, view: Vec2, (p, s): (Vec2, Vec2), t: f32) {
    let u = ramp(t, 0.08, IRIS);
    list.set(Space::Ui, Blend::Alpha);
    // un temps d'arret autour d'Ezlo avant de se fermer
    let r = if u < 0.75 { (1.0 - u / 0.75).powi(2) * view.length() + 44.0 } else { 44.0 * (1.0 - (u - 0.75) / 0.25) };
    iris(list, vis, view, p + s * 0.5, r);
}

/// La souche : la vue suit le heros qui tombe doucement dans la lumiere, de plus en plus petit.
fn draw_stump(list: &mut DrawList, ctx: &Ctx, v: &McTitle, vis: &Vis, t: f32) {
    let view = ctx.view;
    let u = ramp(t, IRIS, LANDED);
    let k = (view.x / STUMP.x).max(view.y / 200.0);
    let half = view.y * 0.5 / k;
    let ease = u * u * (3.0 - 2.0 * u);
    let mid = half + (LEAF.y + 6.0 - half).max(0.0).min(STUMP.y - 2.0 * half) * ease;
    let org = view * 0.5 - Vec2::new(STUMP.x * 0.5, mid) * k;
    let at = |p: Vec2| org + p * k;
    list.set(Space::Ui, Blend::Alpha);
    piece(list, ctx, v.stump, org.round(), STUMP, k, &Params::default());
    let rt = t;
    let glow = ramp(t, LANDED, FLASH);
    crate::flourish::motes(list, ctx, at(Vec2::new(80.0, 10.0)), Vec2::new(80.0, 170.0) * k, rt + 7.0, 40, -26.0 * k, 0.9, |j| if j % 3 == 0 { LEAF_GREEN } else { SUN });
    // le cercle s'allume quand il se pose
    if glow > 0.0 {
        for j in 0..3 {
            let q = ramp(glow, j as f32 * 0.2, j as f32 * 0.2 + 0.6);
            if q > 0.0 && q < 1.0 {
                ring(list, vis, at(LEAF), (10.0 + 90.0 * q) * k, with_alpha(LEAF_GREEN, 0.9 * (1.0 - q)));
            }
        }
    }
    list.set(Space::Ui, Blend::Alpha);
    // le heros : il tourne sur lui-meme, se balance comme une feuille et rapetisse
    let fall = 1.0 - (1.0 - u) * (1.0 - u);
    let sway = (u * TAU * 1.25).sin() * 16.0 * (1.0 - u);
    let feet = at(Vec2::new(120.0 + (LEAF.x - 120.0) * u + sway, 36.0 + (LEAF.y - 36.0) * fall));
    let size = k * (1.9 - 1.45 * ease);
    const TURN: [u8; 4] = [sim::horde::FACE_DOWN, sim::horde::FACE_LEFT, sim::horde::FACE_UP, sim::horde::FACE_RIGHT];
    let (anim, flip) = vis.player.pick(if u < 1.0 { TURN[(u * 11.0) as usize % 4] } else { sim::horde::FACE_DOWN }, false);
    list.frame(ctx.atlas.frame(vis.shadow, 0.0), at(LEAF), &Params::default().scale(Vec2::splat(size)).color([1.0, 1.0, 1.0, 0.5 * ramp(u, 0.6, 1.0)]));
    let tilt = (u * TAU * 1.25).cos() * 0.22 * (1.0 - u);
    list.frame(ctx.atlas.frame(anim, 0.0), feet, &Params::default().scale(Vec2::splat(size)).rot(tilt).flip(flip).flash([1.0, 1.0, 0.85], 0.7 * glow));
    if t < IRIS + 0.45 {
        iris(list, vis, view, feet - Vec2::new(0.0, 8.0 * size), ramp(t, IRIS, IRIS + 0.45).powi(2) * view.length());
    }
    list.rect(&vis.white, Vec2::ZERO, view, with_alpha(WHITE, glow * glow));
}

/// `t` : depuis le bouton ; `sel` : choix ; `back` : « Retour ».
pub fn draw(list: &mut DrawList, ctx: &Ctx, v: &McTitle, vis: &Vis, back: &str, sel: usize, t: f32) {
    if t < FLASH {
        return draw_stump(list, ctx, v, vis, t);
    }
    let view = ctx.view;
    let white = &vis.white;
    let l = layout(view);
    let rt = ctx.real_time as f32;
    list.set(Space::Ui, Blend::Alpha);
    // les rayons du soleil passent et reviennent, comme derriere des nuages
    piece(list, ctx, v.bg[0], l.at, FULL, l.k, &Params::default());
    piece(list, ctx, v.bg[1], l.at, FULL, l.k, &Params::default().color([1.0, 1.0, 1.0, 0.62 + 0.38 * (rt * 0.8).sin()]));
    crate::flourish::motes(list, ctx, Vec2::ZERO, view, rt, 26, 10.0, 0.7, |_| SUN);
    list.set(Space::Ui, Blend::Alpha);
    let bob = if t >= DONE { ((rt * 1.3).sin() * 1.5).round() } else { 0.0 };
    let place = |(p, _): (Vec2, Vec2)| (l.logo + (p - LOGO_MID) * l.s + Vec2::new(0.0, bob)).round();
    // l'epee file le long de sa lame, puis tremble un instant
    let u = ramp(t, SWORD, SWORD + 0.28);
    if u > 0.0 {
        let far = (1.0 - u).powi(2) * view.x;
        let hit = ramp(t, SWORD + 0.28, SWORD + 0.6);
        let shake = if hit > 0.0 && hit < 1.0 { (t * 90.0).sin() * 3.0 * (1.0 - hit) } else { 0.0 };
        let p = place(SWORD_AT) + Vec2::new(-far, far * 0.5 + shake).round();
        piece(list, ctx, v.sword, p, SWORD_AT.1, l.s, &Params::default().flash([1.0, 1.0, 1.0], if hit > 0.0 { 0.8 * (1.0 - hit) } else { 0.0 }));
    }
    let u = ramp(t, LOGO, LOGO + 0.35);
    if u > 0.0 {
        let p = Params::default().color([1.0, 1.0, 1.0, u]).flash([1.0, 1.0, 1.0], 1.0 - ramp(t, LOGO + 0.1, LOGO + 0.5));
        piece(list, ctx, v.logo, place(LOGO_AT), LOGO_AT.1, l.s, &p);
    }
    if t >= DONE {
        // un eclat court sur la lame, du logo a la pointe
        let c = (rt % 4.0) / 0.5;
        if c < 1.0 {
            let tip = place(SWORD_AT) + Vec2::new(152.0 + 34.0 * c, 21.0 - 16.0 * c) * l.s;
            crate::title::sparkle(list, white, tip, (c * PI).sin());
        }
    }
    // « PLAY »
    let u = ramp(t, PLAY, DONE);
    if u > 0.0 {
        let pop = 1.0 + 0.35 * (u * PI).sin() * (1.0 - u) + if sel != BACK { 0.03 * (rt * 3.0).sin() } else { 0.0 };
        let s = l.s * pop * u.sqrt();
        let p = (l.play - PLAY_SIZE * 0.5 * s).round();
        if sel != BACK && t >= DONE {
            let edge = Params::default().flash([1.0, 0.85, 0.2], 1.0).color([1.0, 1.0, 1.0, 0.65 + 0.35 * (rt * 4.0).sin()]);
            for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                piece(list, ctx, v.play, p + d * 2.0, PLAY_SIZE, s, &edge);
            }
        }
        // un reflet passe de temps en temps
        let shine = 0.35 * (((rt % 2.4) / 0.5).min(1.0) * PI).sin().max(0.0);
        piece(list, ctx, v.play, p, PLAY_SIZE, s, &Params::default().flash([1.0, 1.0, 1.0], shine.max(1.0 - u)));
    }
    if t >= DONE {
        let font = ctx.atlas.font("main");
        let [play, (p, s)] = rects(view, font, back);
        list.probe_panel(play.0, play.1, "bouton PLAY");
        list.rect(white, p, s, [0.0, 0.05, 0.08, 0.6]);
        text(list, font, back, Vec2::new(p.x + s.x * 0.5, mid_y(font, p.y, s.y, 1.0)), 1.0, if sel == BACK { GOLD } else { WHITE }, Align::Center);
        if sel == BACK {
            crate::hub::focus_frame(list, ctx, p, s);
        }
    }
    let w = 1.0 - ramp(t, FLASH, FLASH + 0.6);
    if w > 0.0 {
        list.rect(white, Vec2::ZERO, view, with_alpha(WHITE, w));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menus::NavIn;

    /// Logo, « PLAY » et « Retour » tiennent dans l'ecran, sans se toucher, du telephone debout a l'ecran tres large.
    #[test]
    fn everything_fits_and_nothing_overlaps() {
        for (x, y) in [(640.0, 360.0), (480.0, 270.0), (480.0, 360.0), (360.0, 640.0), (270.0, 480.0), (840.0, 360.0), (960.0, 540.0), (1280.0, 360.0)] {
            let view = Vec2::new(x, y);
            let l = layout(view);
            let (a, b) = (l.logo + (SWORD_AT.0 - LOGO_MID) * l.s, l.logo + (SWORD_AT.0 + SWORD_AT.1 - LOGO_MID) * l.s);
            let top = l.logo.y + (LOGO_AT.0.y - LOGO_MID.y) * l.s;
            let play = PLAY_SIZE * l.s * 1.05;
            assert!(a.x >= 4.0 && b.x <= x - 4.0 && top >= 4.0, "{view} : logo {a} {b} {top}");
            assert!(l.play.y - play.y * 0.5 > b.y && l.play.y + play.y * 0.5 < y - 2.0, "{view} : PLAY");
        }
    }

    #[test]
    fn buttons_answer() {
        let r = [(Vec2::new(100.0, 100.0), Vec2::new(80.0, 30.0)), (Vec2::new(10.0, 200.0), Vec2::new(50.0, 20.0))];
        let mut sel = 0;
        assert_eq!(input(&NavIn { confirm: true, ..Default::default() }, &r, &mut sel), (Some(0), false));
        assert_eq!(input(&NavIn { down: true, ..Default::default() }, &r, &mut sel), (None, true));
        assert_eq!(input(&NavIn { confirm: true, ..Default::default() }, &r, &mut sel).0, Some(BACK));
        assert_eq!(input(&NavIn { click: true, mouse: Vec2::new(140.0, 110.0), ..Default::default() }, &r, &mut sel).0, Some(0));
        assert_eq!(input(&NavIn { click: true, mouse: Vec2::new(300.0, 5.0), ..Default::default() }, &r, &mut sel).0, None);
        assert_eq!(input(&NavIn { back: true, ..Default::default() }, &r, &mut sel).0, Some(BACK));
    }
}
