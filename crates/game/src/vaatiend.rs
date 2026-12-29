//! 1.6.0 : mort de Vaati, dernier boss des stages du DLC (la scene de Ganon, `ending`, racontee a la facon de The Minish Cap) : ses
//! vents se dechainent, les quatre elements fondent sur lui, un eclat blanc, puis le vitrail du heros se recompose eclat par eclat.
//! Le generique qui suit a sa foret (`mctitle`) et les dessins de celui du jeu. Images : `research/tools/mc_title.py`.
use crate::ending::{blast_offset, smooth};
use crate::flourish;
use crate::hud::{text, title_scale, GOLD};
use crate::lang::Lang;
use crate::worldrec::hash;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use std::f32::consts::TAU;

/// Duree (s) ; les elements le touchent ; le vitrail est entier.
pub const LONG: f32 = 7.8;
pub const STRUCK: f32 = 3.4;
const WHOLE: f32 = 4.95;
/// Le jingle commence ici : son deuxieme accent (1,45 s) tombe quand le vitrail est entier.
pub const JINGLE: f32 = WHOLE - 1.45;
/// Le vitrail et le noir s'effacent.
pub const LEAVE: f32 = 7.0;

/// Milieu et bas de chaque eclat du vitrail, depuis son milieu (`gen_minish.py` les affiche).
#[rustfmt::skip]
const GLASS: [(f32, f32); 34] = [
    (90.0, 40.0), (4.0, 61.0), (96.0, 61.0), (-89.0, 61.0), (20.0, 13.0), (-25.0, -10.0), (61.0, 35.0), (-67.0, 29.0), (9.0, -12.0), (84.0, -6.0),
    (-2.0, -30.0), (59.0, -22.0), (-25.0, 61.0), (41.0, -7.0), (-1.0, 22.0), (-58.0, -15.0), (41.0, 46.0), (-27.0, 17.0), (-56.0, 61.0), (-30.0, -36.0),
    (-77.0, 43.0), (72.0, 61.0), (39.0, 61.0), (29.0, -31.0), (12.0, 44.0), (39.0, 20.0), (-47.0, 54.0), (88.0, 18.0), (63.0, 5.0), (-99.0, 47.0),
    (-77.0, 4.0), (-23.0, 42.0), (-96.0, 9.0), (-52.0, 18.0),
];
const WINDOW: Vec2 = Vec2::new(216.0, 122.0);

const VIOLET: Color = rgb(170, 90, 255);
/// Terre, feu, eau, vent.
const ELEMENTS: [Color; 4] = [rgb(90, 230, 90), rgb(255, 120, 50), rgb(90, 190, 255), rgb(200, 120, 255)];

/// Sons : (instant, son, volume, hauteur).
pub const SFX: [(f32, &str, f32, f32); 21] = [
    (0.02, "quake", 1.0, 1.0),
    (0.1, "cave_rise", 0.9, 0.8),
    (0.5, "explosion", 0.8, 1.0),
    (0.95, "explosion", 0.8, 0.85),
    (1.2, "guest_turn", 0.8, 0.9),
    (1.45, "guest_turn", 0.8, 1.0),
    (1.7, "guest_turn", 0.8, 1.12),
    (1.95, "guest_turn", 0.8, 1.25),
    (2.1, "roll_charge", 0.9, 1.0),
    (2.3, "explosion", 0.8, 1.1),
    (2.6, "roll_energy", 0.9, 1.2),
    (2.9, "cave_rise", 0.9, 1.2),
    (STRUCK, "screen_clear", 1.0, 0.8),
    (STRUCK, "boss_die", 1.0, 0.6),
    (STRUCK, "evo_merge", 1.0, 1.0),
    (3.7, "swap_tink", 0.6, 0.9),
    (4.0, "swap_tink", 0.6, 1.05),
    (4.25, "swap_tink", 0.6, 1.2),
    (4.5, "swap_tink", 0.6, 1.35),
    (WHOLE, "evolution", 1.0, 1.0),
    (LEAVE, "victory", 0.7, 1.0),
];

pub struct VaatiEnd {
    glass: Vec<AnimId>,
    elements: [AnimId; 4],
    keese: Option<AnimId>,
}

impl VaatiEnd {
    pub fn new(ctx: &Ctx) -> VaatiEnd {
        let a = &ctx.atlas;
        VaatiEnd {
            glass: (0..GLASS.len()).map(|k| a.get("mc_glass", &k.to_string())).collect(),
            elements: ["0", "1", "2", "3"].map(|k| a.get("mc_element", k)),
            keese: a.find("mc_keese", "fly"),
        }
    }
}

/// `at` : Vaati, en pixels d'interface ; `t` : depuis sa mort.
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, v: &VaatiEnd, at: Vec2, t: f32) {
    let (view, white) = (ctx.view, &ctx.atlas.white);
    list.set(Space::Ui, Blend::Alpha);
    if t < STRUCK {
        storm(list, ctx, v, at, t);
    } else {
        window(list, ctx, lang, v, t);
    }
    let a = (1.0 - smooth(0.0, 0.25, t)).max(smooth(STRUCK - 0.2, STRUCK, t) * (1.0 - smooth(STRUCK + 0.1, STRUCK + 0.8, t)));
    if a > 0.0 {
        list.set(Space::Ui, Blend::Alpha);
        list.rect(white, Vec2::ZERO, view, with_alpha(WHITE, a));
    }
}

/// Vents violets, explosions, chauves-souris qui fuient, et les elements qui tournent autour de lui, de plus en plus pres.
fn storm(list: &mut DrawList, ctx: &Ctx, v: &VaatiEnd, at: Vec2, t: f32) {
    let view = ctx.view;
    let grow = smooth(0.2, STRUCK, t);
    let fade = smooth(0.05, 0.4, t);
    list.rect(&ctx.atlas.white, Vec2::ZERO, view, [0.10, 0.02, 0.20, 0.62 * smooth(0.0, 1.0, t)]);
    let wind = |k: u32| [VIOLET, rgb(110, 50, 200), rgb(240, 190, 255)][k as usize % 3];
    flourish::halo(list, ctx, at, Vec2::new(50.0 + view.x * 0.4 * grow, 40.0 + view.y * 0.45 * grow), VIOLET, (0.3 + 0.35 * grow) * fade);
    flourish::arcs(list, ctx, at, 12.0, 50.0 + view.x * 0.3 * grow, t + 3.0, 8 + (30.0 * grow) as u32, fade, wind);
    flourish::fling(list, ctx, at, t, 110, Vec2::new(420.0, 320.0), 5, fade, wind);
    flourish::sprinkle(list, ctx, "fx_explosion", at - Vec2::new(70.0, 62.0), Vec2::new(140.0, 104.0), t, 6 + (8.0 * grow) as u32, 1.0 + (grow * 1.4).floor(), fade);
    // tourbillon : des trainees de vent qui s'enroulent autour de lui
    list.set(Space::Ui, Blend::Add);
    for k in 0..26u32 {
        let r = |j: u32| hash(k * 29 + j + 900);
        let (far, w) = (24.0 + 150.0 * r(0) * (0.4 + 0.6 * grow), (1.6 + 2.2 * r(1)) * (1.0 + grow));
        for g in 0..16 {
            let an = r(2) * TAU + (t - g as f32 * 0.02) * w;
            let p = at + Vec2::new(an.cos() * far, an.sin() * far * 0.42 + (r(3) - 0.5) * 90.0);
            crate::menus::spark(list, &ctx.atlas.white, p, if g < 5 { 2.0 } else { 1.0 }, with_alpha(wind(k), 0.7 * fade * (1.0 - g as f32 / 16.0)));
        }
    }
    list.set(Space::Ui, Blend::Alpha);
    if let Some(b) = v.keese {
        for k in 0..12u32 {
            let r = |j: u32| hash(k * 41 + j + 7);
            let age = t - 0.4 - 2.0 * r(0);
            if age > 0.0 {
                let p = at + Vec2::from_angle(r(1) * TAU) * Vec2::new(1.0, 0.7) * (60.0 + 90.0 * r(2)) * age + Vec2::new(0.0, (age * (5.0 + 3.0 * r(3))).sin() * 10.0);
                list.frame(ctx.atlas.frame(b, age + r(4)), p.round(), &Params::default().scale(Vec2::splat(if k % 3 == 0 { 2.0 } else { 1.0 })).color([1.0, 1.0, 1.0, (age * 4.0).min(1.0)]));
            }
        }
    }
    for (k, (&anim, &col)) in v.elements.iter().zip(&ELEMENTS).enumerate() {
        let from = 1.2 + 0.25 * k as f32;
        let u = ((t - from) / (STRUCK - from)).clamp(0.0, 1.0);
        if u <= 0.0 {
            continue;
        }
        // chacun vient d'un coin, puis tourne autour de lui de plus en plus vite
        let path = |u: f32| {
            let corner = Vec2::new(if k % 3 == 0 { -20.0 } else { view.x + 20.0 }, if k < 2 { -20.0 } else { view.y + 20.0 });
            let an = k as f32 * TAU / 4.0 - 2.4 + 9.0 * u * u;
            let ring = at + Vec2::from_angle(an) * Vec2::new(1.0, 0.75) * 128.0 * (1.0 - u.powi(3));
            corner.lerp(ring, smooth(0.0, 0.4, u))
        };
        list.set(Space::Ui, Blend::Add);
        for g in 1..22 {
            let q = path((u - g as f32 * 0.012).max(0.0));
            crate::menus::spark(list, &ctx.atlas.white, q, if g < 8 { 4.0 } else { 2.0 }, with_alpha(col, 0.6 * (1.0 - g as f32 / 22.0)));
        }
        let p = path(u);
        flourish::halo(list, ctx, p, Vec2::splat(34.0), col, 0.5);
        list.set(Space::Ui, Blend::Alpha);
        list.frame(ctx.atlas.frame(anim, 0.0), (p + Vec2::new(0.0, 16.0)).round(), &Params::default().scale(Vec2::splat(2.0)).flash([1.0, 1.0, 1.0], u.powi(4)));
    }
}

/// Le vitrail : ses eclats arrivent de partout, il brille, puis le vent les emporte.
fn window(list: &mut DrawList, ctx: &Ctx, lang: &Lang, v: &VaatiEnd, t: f32) {
    let (view, main) = (ctx.view, ctx.atlas.font("main"));
    let out = smooth(LEAVE, LONG, t);
    list.rect(&ctx.atlas.white, Vec2::ZERO, view, [0.02, 0.015, 0.09, 0.93 * (1.0 - out)]);
    let k = ((view.x - 20.0) / WINDOW.x).min((view.y - 60.0) / WINDOW.y).floor().clamp(1.0, 2.0);
    let mid = Vec2::new((view.x * 0.5).round(), (view.y * 0.5 - 26.0).round());
    let whole = smooth(WHOLE - 0.2, WHOLE + 0.3, t) * (1.0 - out);
    // la lumiere du dehors
    flourish::halo(list, ctx, mid, WINDOW * k * 0.74, rgb(120, 200, 255), 0.16 + 0.42 * whole);
    flourish::motes(list, ctx, Vec2::ZERO, view, t + 4.0, 60, -14.0, 0.8 * (1.0 - out), |j| ELEMENTS[j as usize % 4]);
    list.set(Space::Ui, Blend::Alpha);
    // un reflet traverse le vitrail une fois entier
    let sweep = -WINDOW.x * 0.7 + (t - WHOLE - 0.1) * 330.0;
    for (j, (&anim, &(x, y))) in v.glass.iter().zip(&GLASS).enumerate() {
        let r = |i: u32| hash(j as u32 * 61 + i + 300);
        let start = STRUCK + 0.1 + 0.85 * r(0);
        let u = ((t - start) / 0.6).clamp(0.0, 1.0);
        if u <= 0.0 {
            continue;
        }
        let e = (1.0 - u).powi(3);
        let away = Vec2::from_angle(r(1) * TAU) * Vec2::new(1.0, 0.7) * (view.x * 0.35 + 160.0 * r(2)) * e;
        // le vent l'emporte vers le haut
        let g = ((t - LEAVE - 0.25 * r(3)) / 0.55).clamp(0.0, 1.0);
        let gone = Vec2::new((r(4) - 0.3) * 260.0, -90.0 - 150.0 * r(5)) * g * g;
        let turn = (r(6) - 0.5) * 7.0 * e + (r(6) - 0.5) * 3.0 * g;
        let set = 1.0 - ((t - start - 0.6) / 0.25).clamp(0.0, 1.0);
        let gleam = (1.0 - ((x * 0.8 + y * 0.35 - sweep) / 26.0).abs()).max(0.0);
        let shine = if u < 1.0 { 0.35 } else { (0.8 * set).max(0.7 * gleam) };
        let p = Params::default().scale(Vec2::splat(k)).rot(turn).color([1.0, 1.0, 1.0, (u * 3.0).min(1.0) * (1.0 - g)]).flash([1.0, 1.0, 1.0], shine);
        list.frame(ctx.atlas.frame(anim, 0.0), (mid + Vec2::new(x, y) * k + away + gone - Vec2::new(0.0, k)).round(), &p);
    }
    // une gerbe de lumiere quand le dernier eclat se pose
    flourish::fling(list, ctx, mid, t - WHOLE, 90, Vec2::new(520.0, 260.0), 12, 1.0 - out, |j| if j % 3 == 0 { WHITE } else { ELEMENTS[j as usize % 4] });
    let a = smooth(WHOLE, WHOLE + 0.35, t) * (1.0 - smooth(LEAVE, LEAVE + 0.4, t));
    if a > 0.0 {
        let s = lang.get("ending.vaati_down");
        let y = (mid.y + WINDOW.y * 0.5 * k + 14.0).round();
        text(list, main, s, Vec2::new(mid.x, y), title_scale(main, s, view.x, 3.0), with_alpha(GOLD, a), Align::Center);
    }
}

/// Explosion numero `k` autour de lui (monde), jusqu'a l'arrivee des elements.
pub fn blast(k: u32) -> (Vec2, Color) {
    (blast_offset(k), if k.is_multiple_of(2) { VIOLET } else { WHITE })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque son existe et tombe pendant la scene ; le vitrail est entier avant son titre, sur chaque ecran.
    #[test]
    fn scene_is_complete() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let audio = std::fs::read_to_string(root.join("data/audio.ron")).unwrap();
        for (at, s, ..) in SFX {
            assert!(audio.contains(&format!("\"{s}\":")) && at < LONG, "{s}");
        }
        for m in ["mc_element", "mc_credits", "mc_title"] {
            assert!(audio.contains(&format!("\"{m}\": (file:")) && root.join(format!("assets/audio/music/{m}.ogg")).exists(), "{m}");
        }
        assert!((0..GLASS.len() as u32).all(|j| STRUCK + 0.1 + 0.85 * hash(j * 61 + 300) + 0.6 <= WHOLE + 0.01));
        let sprites = std::fs::read_to_string(root.join("data/sprites/v160_minish.ron")).unwrap();
        let glass = sprites.split("\"mc_glass\": {").nth(1).unwrap().split("},").next().unwrap();
        assert_eq!(glass.matches("frames:").count(), GLASS.len());
    }
}
