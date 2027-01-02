//! 1.5.4 : effets des grandes scenes (recompenses, coffres, fusions, voyante, prestige...), a la place des rayons qui tournaient en
//! etoile. Rien n'est regulier : chaque grain a sa trajectoire, sa vitesse et son moment, tires au hasard, et change a chaque passage.
use crate::menus::spark;
use crate::worldrec::hash;
use engine::app::Ctx;
use engine::draw::{with_alpha, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use std::f32::consts::{PI, TAU};

/// Tirage `j` du grain `k` a son passage numero `turn`.
fn roll(k: u32, turn: u32, j: u32) -> f32 {
    hash(k.wrapping_mul(977) ^ turn.wrapping_mul(40_503).wrapping_add(j.wrapping_mul(7_919)))
}

/// Vie du grain `k` : (numero du passage, avancement 0 a 1, duree) ; None avant sa premiere naissance.
fn life(t: f32, k: u32, short: f32, long: f32) -> Option<(u32, f32, f32)> {
    let period = short + (long - short) * hash(k * 13 + 5);
    let u = t / period - hash(k * 13 + 6);
    (u >= 0.0).then(|| (u as u32, u.fract(), period))
}

/// Halo rond et doux, additif.
pub fn halo(list: &mut DrawList, ctx: &Ctx, c: Vec2, r: Vec2, col: Color, a: f32) {
    list.set(Space::Ui, Blend::Add);
    let rings = (r.y / 3.0).clamp(12.0, 40.0) as i32;
    for k in 0..rings {
        // les cercles du bord sont presque transparents : la lumiere s'eteint en douceur, aucun contour visible
        let al = a * (k + 1) as f32 * 2.0 / (rings * (rings + 1)) as f32;
        let r = r * (1.0 - (k as f32 / rings as f32).powf(0.7));
        let rows = (r.y as i32).max(4);
        for j in 0..rows {
            let v = (j as f32 + 0.5) / rows as f32 * 2.0 - 1.0;
            let w = r.x * (1.0 - v * v).sqrt();
            let (y0, y1) = ((c.y + r.y * (j as f32 / rows as f32 * 2.0 - 1.0)).round(), (c.y + r.y * ((j + 1) as f32 / rows as f32 * 2.0 - 1.0)).round());
            list.rect(&ctx.atlas.white, Vec2::new((c.x - w).round(), y0), Vec2::new((2.0 * w).round(), y1 - y0), with_alpha(col, al));
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Gerbe de poussiere jetee de `from` : chaque grain part quand il veut, vers le haut, retombe et laisse une courte trainee.
/// `throw` : vitesse la plus forte (de cote, vers le haut), en pixels par seconde.
#[allow(clippy::too_many_arguments)]
pub fn fling(list: &mut DrawList, ctx: &Ctx, from: Vec2, t: f32, n: u32, throw: Vec2, seed: u32, a: f32, color: impl Fn(u32) -> Color) {
    list.set(Space::Ui, Blend::Add);
    for k in 0..n {
        let r = |j: u32| roll(k, seed, j);
        let (age, long) = (t - 0.45 * r(0) * r(1), 0.6 + 1.1 * r(2));
        if age <= 0.0 || age >= long {
            continue;
        }
        // de cote : plutot au milieu, quelques-uns tres loin
        let v = Vec2::new((r(3) + r(4) - 1.0) * throw.x, -throw.y * (0.25 + 0.75 * r(5)));
        for g in 0..4 {
            let s = age - g as f32 * 0.022;
            if s > 0.0 {
                let p = from + v * s + Vec2::new((s * 7.0 + r(6) * TAU).sin() * 4.0, 210.0 * s * s);
                spark(list, &ctx.atlas.white, p, if g == 0 { 3.0 } else { 2.0 }, with_alpha(color(k), a * (1.0 - age / long) * (1.0 - 0.27 * g as f32)));
            }
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Lueurs qui flottent chacune a leur gre dans le rectangle (`p`, `s`) : `rise` : vitesse vers le haut (negative : elles tombent).
#[allow(clippy::too_many_arguments)]
pub fn motes(list: &mut DrawList, ctx: &Ctx, p: Vec2, s: Vec2, t: f32, n: u32, rise: f32, a: f32, color: impl Fn(u32) -> Color) {
    list.set(Space::Ui, Blend::Add);
    for k in 0..n {
        let Some((turn, u, long)) = life(t, k, 1.8, 5.0) else { continue };
        let r = |j: u32| roll(k, turn, j);
        let sway = (t * (0.6 + 1.6 * r(2)) + r(3) * TAU).sin() * (4.0 + 16.0 * r(4)) + (t * 2.7 + r(5) * TAU).sin() * 3.0;
        let at = p + Vec2::new(r(0) * s.x + sway, r(1) * s.y - rise * (0.4 + 0.9 * r(6)) * u * long);
        let al = (u * PI).sin() * (0.55 + 0.45 * (t * (3.0 + 5.0 * r(7))).sin()) * a;
        let size = if k % 6 == 0 { 3.0 } else if k % 2 == 0 { 2.0 } else { 1.0 };
        if size > 2.0 {
            spark(list, &ctx.atlas.white, at, size + 4.0, with_alpha(color(k), 0.16 * al));
        }
        spark(list, &ctx.atlas.white, at, size, with_alpha(color(k), al));
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Lueurs attirees par `c` : chacune arrive d'ou elle veut (jusqu'a `reach`), tourne plus ou moins, dans un sens ou dans l'autre.
#[allow(clippy::too_many_arguments)]
pub fn comets(list: &mut DrawList, ctx: &Ctx, c: Vec2, reach: f32, t: f32, n: u32, a: f32, color: impl Fn(u32) -> Color) {
    list.set(Space::Ui, Blend::Add);
    for k in 0..n {
        let Some((turn, u, _)) = life(t, k, 0.7, 2.4) else { continue };
        let r = |j: u32| roll(k, turn, j);
        let (far, an, bend) = (reach * (0.25 + 0.75 * r(0)), r(1) * TAU, (r(2) - 0.5) * 5.0);
        for g in 0..7 {
            let e = u - g as f32 * 0.016;
            if e <= 0.0 {
                break;
            }
            let d = far * (1.0 - e * e) * Vec2::from_angle(an + bend * e) * Vec2::new(1.0, 0.72);
            let al = a * (e * 4.0).min(1.0) * ((1.0 - u) * 12.0).min(1.0) * (1.0 - g as f32 * 0.14);
            spark(list, &ctx.atlas.white, c + d, if g < 2 && k % 3 == 0 { 3.0 } else if g < 4 { 2.0 } else { 1.0 }, with_alpha(color(k), al));
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Etoiles filantes : rares, chacune sa pente, sa longueur et sa vitesse, au-dessus de `foot`.
pub fn meteors(list: &mut DrawList, ctx: &Ctx, foot: f32, t: f32, n: u32, a: f32, color: impl Fn(u32) -> Color) {
    let view = ctx.view;
    list.set(Space::Ui, Blend::Add);
    for k in 0..n {
        let Some((turn, u, long)) = life(t, k + 200, 1.6, 4.2) else { continue };
        let r = |j: u32| roll(k, turn, j);
        let (age, last) = (u * long, 0.5 + 0.6 * r(0));
        if age > last {
            continue;
        }
        let way = Vec2::new(if r(1) < 0.7 { -1.0 } else { 1.0 }, 0.35 + 0.45 * r(2)) * (170.0 + 190.0 * r(3));
        let from = Vec2::new((0.1 + 0.9 * r(4)) * view.x, foot * 0.55 * r(5));
        for g in 0..18 {
            let s = age - g as f32 * 0.011;
            if s > 0.0 {
                let al = a * (age / last * PI).sin() * (1.0 - g as f32 / 18.0);
                spark(list, &ctx.atlas.white, from + way * s, if g == 0 { 3.0 } else if g < 7 { 2.0 } else { 1.0 }, with_alpha(color(k), al));
            }
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Oiseaux de l'ocarina qui traversent le ciel, chacun a sa hauteur et a son allure, entre `y0` et `y1`.
pub fn birds(list: &mut DrawList, ctx: &Ctx, y0: f32, y1: f32, t: f32, n: u32, a: f32) {
    let Some(f) = ctx.atlas.find("fx_flute_bird", "0") else { return };
    let span = ctx.view.x + 80.0;
    for k in 0..n {
        let r = |j: u32| hash(k * 37 + j + 70);
        let x = -40.0 - (k as f32 + 0.8 * r(0)) / n as f32 * 0.7 * span + t * (38.0 + 46.0 * r(1));
        if x < -40.0 {
            continue;
        }
        let y = y0 + r(2) * (y1 - y0) + (t * (0.8 + r(3)) + r(4) * TAU).sin() * 9.0;
        let at = Vec2::new((x + 40.0).rem_euclid(span) - 40.0, y);
        list.frame(ctx.atlas.frame(f, t * (0.7 + 0.6 * r(5)) + r(6)), at.round(), &Params::default().color([1.0, 1.0, 1.0, a]));
    }
}

/// Petits eclairs qui claquent autour de `c`, entre les rayons `r0` et `r1` : chacun son trajet brise, et ce n'est jamais le meme.
#[allow(clippy::too_many_arguments)]
pub fn arcs(list: &mut DrawList, ctx: &Ctx, c: Vec2, r0: f32, r1: f32, t: f32, n: u32, a: f32, color: impl Fn(u32) -> Color) {
    list.set(Space::Ui, Blend::Add);
    for k in 0..n {
        let Some((turn, u, long)) = life(t, k + 310, 0.16, 0.75) else { continue };
        if u * long > 0.13 {
            continue;
        }
        let r = |j: u32| roll(k, turn, j);
        let (mut an, far) = (r(0) * TAU, r0 + (r1 - r0) * (0.3 + 0.7 * r(1)));
        let mut p = c + Vec2::from_angle(an) * r0;
        let steps = ((far - r0) / 7.0).ceil().max(2.0) as u32;
        for s in 0..steps {
            an += (r(10 + s) - 0.5) * 1.5;
            let q = p + Vec2::from_angle(an) * 7.0;
            for g in 0..4 {
                spark(list, &ctx.atlas.white, p.lerp(q, g as f32 / 4.0), if s * 2 < steps { 2.0 } else { 1.0 }, with_alpha(color(k), a * (1.0 - 0.6 * s as f32 / steps as f32)));
            }
            p = q;
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Un dessin du jeu seme au hasard dans le rectangle : il apparait, joue son animation et renait ailleurs.
#[allow(clippy::too_many_arguments)]
pub fn sprinkle(list: &mut DrawList, ctx: &Ctx, sprite: &str, p: Vec2, s: Vec2, t: f32, n: u32, sc: f32, a: f32) {
    let Some(f) = ctx.atlas.find(sprite, "0") else { return };
    for k in 0..n {
        let Some((turn, u, long)) = life(t, k + 40, 0.8, 2.2) else { continue };
        if u * long < 0.7 {
            let at = p + Vec2::new(roll(k, turn, 0) * s.x, roll(k, turn, 1) * s.y);
            list.frame(ctx.atlas.frame(f, u * long), at.round(), &Params::default().scale(Vec2::splat(sc)).color(with_alpha(WHITE, a)));
        }
    }
}

/// Un dessin du jeu qui tombe comme une feuille (`speed` > 0) ou s'envole (`speed` < 0), sur toute la largeur, jusqu'a `foot`.
#[allow(clippy::too_many_arguments)]
pub fn fall(list: &mut DrawList, ctx: &Ctx, sprite: &str, foot: f32, t: f32, n: u32, speed: f32, sc: f32, a: f32) {
    let Some(f) = ctx.atlas.find(sprite, "0") else { return };
    let tall = foot + 30.0;
    for k in 0..n {
        let Some((turn, u, _)) = life(t, k + 90, 0.6 * tall / speed.abs(), 1.5 * tall / speed.abs()) else { continue };
        let r = |j: u32| roll(k, turn, j);
        let y = if speed > 0.0 { -16.0 + tall * u } else { foot - tall * u };
        let x = r(0) * ctx.view.x + (t * (0.7 + 1.1 * r(1)) + r(2) * TAU).sin() * (10.0 + 22.0 * r(3));
        let tilt = (t * (0.9 + r(4)) + r(5) * TAU).sin() * 0.5;
        let al = a * (u * 8.0).min(1.0) * ((1.0 - u) * 6.0).min(1.0);
        let sc = if r(6) < 0.3 { sc } else { (sc - 1.0).max(1.0) };
        list.frame(ctx.atlas.frame(f, t + r(1)), Vec2::new(x, y).round(), &Params::default().scale(Vec2::splat(sc)).rot(tilt).color([1.0, 1.0, 1.0, al]));
    }
}

/// Bouquet d'artifice en saule : des brins inegaux qui s'ouvrent puis retombent. Depuis `age` s (0 a `WILLOW`).
pub const WILLOW: f32 = 1.9;
pub fn willow(list: &mut DrawList, ctx: &Ctx, c: Vec2, seed: u32, age: f32, color: impl Fn(u32) -> Color) {
    list.set(Space::Ui, Blend::Add);
    for k in 0..26u32 {
        let r = |j: u32| roll(k, seed + 900, j);
        let long = WILLOW * (0.55 + 0.45 * r(0));
        let v = Vec2::from_angle(r(1) * TAU) * (18.0 + 74.0 * r(2)) - Vec2::new(0.0, 16.0);
        for g in 0..6 {
            let s = age - g as f32 * 0.05;
            if s > 0.0 && age < long {
                // vite freine, puis la chute
                let p = c + v * (1.0 - (-2.6 * s).exp()) + Vec2::new(0.0, 19.0 * s * s);
                spark(list, &ctx.atlas.white, p, if g == 0 { 3.0 } else { 2.0 }, with_alpha(color(k), (1.0 - age / long) * (1.0 - g as f32 * 0.16)));
            }
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}
