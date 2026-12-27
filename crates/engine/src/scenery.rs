//! 1.5.3 : paysage anime des contours de l'ecran (formats plus etroits que l'ecran) : la vallee du site, son chateau et son lac,
//! du matin a la nuit. Peint a 360 points de haut sur toute la largeur de l'ecran, l'image de jeu en cache le milieu :
//! ce qui compte est place au centre de chaque bande. Tout se deduit du temps, sans etat ; aucun lien avec la partie.
use crate::draw::{Color, Params};
use crate::gfx::{Blend, DrawList, Space};
use assetkit::meta::{Anim, Frame};
use glam::Vec2;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// Hauteur du paysage (points).
pub const H: f32 = 360.0;
/// Largeur des couches de `scenery.png` : au-dela, elles continuent en miroir.
const LAYER: f32 = 800.0;
const HORIZON: f32 = 216.0;
const LAND: f32 = 252.0;
const LAKE: usize = 66;
/// Une journee (s) : aube, plein jour, crepuscule, nuit ; chacune se fond dans la suivante pendant `FADE`.
const DAY: f32 = 600.0;
const STARTS: [f32; 4] = [0.0, 150.0, 320.0, 420.0];
const FADE: f32 = 45.0;
const SKIES: [&str; 4] = ["sky_dawn", "sky_day", "sky_dusk", "sky_night"];
/// Lumiere de chaque moment sur le decor, et couleur du halo de l'astre.
const LIGHT: [[f32; 3]; 4] = [[1.0, 1.0, 1.0], [1.0, 1.06, 1.08], [0.82, 0.52, 0.62], [0.1, 0.15, 0.4]];
const HALO: [[f32; 3]; 4] = [[1.0, 0.8, 0.45], [1.0, 0.95, 0.75], [1.0, 0.45, 0.25], [0.35, 0.4, 0.6]];

#[derive(serde::Deserialize)]
pub struct Sheet {
    /// Haut de la prairie, tous les 8 points.
    curve: Vec<i16>,
    sprites: HashMap<String, Anim>,
}

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca77);
    h ^= h >> 15;
    h = h.wrapping_mul(0xc2b2_ae3d);
    ((h ^ (h >> 13)) & 0xffff) as f32 / 65536.0
}

fn mix(a: [f32; 3], b: [f32; 3], u: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}

fn tint(c: [f32; 3], a: f32) -> Color {
    [c[0], c[1], c[2], a]
}

/// Moment de la journee : (moment, suivant, part du suivant).
fn moment(day: f32) -> (usize, usize, f32) {
    let k = STARTS.iter().rposition(|&s| day >= s).unwrap_or(0);
    let end = STARTS.get(k + 1).copied().unwrap_or(DAY);
    (k, (k + 1) % 4, ((day - (end - FADE)) / FADE).clamp(0.0, 1.0))
}

struct Painter<'a> {
    s: &'a Sheet,
    l: &'a mut DrawList,
    /// Largeur de l'ecran et d'une bande (points).
    w: f32,
    bar: f32,
    t: f32,
    light: [f32; 3],
    white: Frame,
}

impl Painter<'_> {
    fn blend(&mut self, b: Blend) {
        self.l.set(Space::Ui, b);
    }

    /// Entre `a` et `b`, quelque chose se voit-il (hors du milieu, cache par le jeu) ?
    fn seen(&self, a: f32, b: f32) -> bool {
        b > 0.0 && a < self.w && (a < self.bar + 2.0 || b > self.w - self.bar - 2.0)
    }

    fn put(&mut self, f: &Frame, at: Vec2, flip: bool, c: Color) {
        let (l, r) = (at.x - f.px as f32, at.x - f.px as f32 + f.w as f32);
        let (l, r) = if flip { (2.0 * at.x - r, 2.0 * at.x - l) } else { (l, r) };
        if c[3] > 0.004 && self.seen(l, r) {
            self.l.frame(f, at.round(), &Params::default().flip(flip).color(c));
        }
    }

    fn sprite(&mut self, name: &str, at: Vec2, flip: bool, c: Color) {
        if let Some(a) = self.s.sprites.get(name) {
            let f = *a.frame_at(self.t);
            self.put(&f, at, flip, c);
        }
    }

    fn dot(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        if self.seen(x, x + w) {
            let white = self.white;
            self.l.rect(&white, Vec2::new(x, y).round(), Vec2::new(w, h), c);
        }
    }

    /// Couche large, repetee en miroir ; `row` : une seule de ses lignes (reflet), posee en `y`.
    fn layer(&mut self, name: &str, y: f32, dx: f32, row: Option<i32>, c: Color) {
        let Some(mut f) = self.s.sprites.get(name).map(|a| a.frames[0]) else { return };
        if let Some(r) = row {
            let r = r + f.py as i32;
            if r < 0 || r >= f.h as i32 {
                return;
            }
            (f.y, f.h, f.py) = (f.y + r as u16, 1, 0);
        }
        let x0 = ((self.w - LAYER) * 0.5).round() + dx;
        let n = (x0.max(0.0) / LAYER).ceil() as i32;
        for k in -n..=n {
            let flip = k % 2 != 0;
            self.put(&f, Vec2::new(x0 + (k + flip as i32) as f32 * LAYER, y), flip, c);
        }
    }

    /// Motif pose a un endroit, entier ou une ligne de lui.
    fn part(&mut self, name: &str, at: Vec2, row: Option<(i32, f32)>, c: Color) {
        let Some(mut f) = self.s.sprites.get(name).map(|a| a.frames[0]) else { return };
        let mut at = at;
        if let Some((r, y)) = row {
            let r = r - at.y as i32 + f.py as i32;
            if r < 0 || r >= f.h as i32 {
                return;
            }
            (f.y, f.h, f.py) = (f.y + r as u16, 1, 0);
            at.y = y;
        }
        self.put(&f, at, false, c);
    }

    fn sky(&mut self, name: &str, row: Option<(i32, f32)>, a: f32) {
        let Some(mut f) = self.s.sprites.get(name).map(|a| a.frames[0]) else { return };
        match row {
            // reflet : une ligne etiree sur toute la largeur
            Some((r, y)) => {
                (f.y, f.h) = (f.y + r.clamp(0, f.h as i32 - 1) as u16, 1);
                self.l.frame(&f, Vec2::new(0.0, y), &Params::default().scale(Vec2::new(self.w / f.w as f32, 1.0)).color([1.0, 1.0, 1.0, a]));
            }
            None => {
                for k in 0..(self.w / f.w as f32).ceil() as u32 {
                    self.put(&f, Vec2::new((k * f.w as u32) as f32, 0.0), false, [1.0, 1.0, 1.0, a]);
                }
            }
        }
    }

    /// Hauteur du haut de la prairie en `x`.
    fn ground(&self, x: f32) -> f32 {
        let u = (x - (self.w - LAYER) * 0.5).rem_euclid(LAYER * 2.0);
        let u = if u >= LAYER { LAYER * 2.0 - 1.0 - u } else { u };
        LAND + self.s.curve.get(u as usize / 8).copied().unwrap_or(20) as f32
    }
}

/// Peint le paysage : `w` points de large, `bar` : largeur d'une bande de cote, `t` : temps (s).
pub fn paint(sheet: &Sheet, list: &mut DrawList, w: f32, bar: f32, t: f32) {
    list.clear();
    let Some(white) = sheet.sprites.get("white").map(|a| Frame { px: 0, py: 0, ..a.frames[0] }) else { return };
    let day = (t + 40.0).rem_euclid(DAY);
    let (now, next, u) = moment(day);
    let light = mix(LIGHT[now], LIGHT[next], u);
    let halo = mix(HALO[now], HALO[next], u);
    let of = |k: usize| if now == k { 1.0 - u } else { 0.0 } + if next == k { u } else { 0.0 };
    let (dusk, night) = (of(2), of(3));
    let left = bar * 0.5;
    let mut p = Painter { s: sheet, l: list, w, bar, t, light, white };
    let c = tint(p.light, 1.0);
    p.blend(Blend::Alpha);

    // ciel, etoiles, astre
    p.sky(SKIES[now], None, 1.0);
    p.sky(SKIES[next], None, u);
    if night > 0.0 {
        for i in 0..(w / 5.0) as u32 {
            let a = 0.55 + 0.45 * (t * (0.6 + hash(i, 1)) + hash(i, 2) * TAU).sin();
            let big = hash(i, 5) > 0.93;
            let (x, y) = (hash(i, 3) * w, hash(i, 4).powf(1.4) * 170.0);
            p.dot(x, y, 1.0, 1.0, [0.8, 0.85, 1.0, a * night]);
            if big {
                p.dot(x - 1.0, y, 3.0, 1.0, [0.6, 0.7, 1.0, a * night * 0.5]);
                p.dot(x, y - 1.0, 1.0, 3.0, [0.6, 0.7, 1.0, a * night * 0.5]);
            }
        }
        // etoile filante, une bande puis l'autre
        let (n, s) = ((t / 11.0) as u32, t % 11.0);
        if s < 0.7 {
            let x = if n.is_multiple_of(2) { 0.0 } else { w - bar } + bar * (0.35 + 0.6 * hash(n, 9)) - s * 90.0;
            let y = 14.0 + hash(n, 8) * 40.0 + s * 45.0;
            for k in 0..16 {
                p.dot(x + k as f32 * 2.0, y - k as f32, 2.0, 1.0, [0.9, 0.95, 1.0, night * (1.0 - k as f32 / 16.0) * (1.0 - s / 0.7)]);
            }
        }
    }
    let arc = |from: f32, to: f32| ((day - from).rem_euclid(DAY)) / (to - from);
    let (sun, moon) = (arc(-30.0, 385.0), arc(400.0, 588.0));
    let (orb, f) = if sun < 1.0 { ("sun", sun) } else { ("moon", moon.min(1.0)) };
    // le soleil se leve derriere le chateau, puis passe d'un bord a l'autre de la bande
    let at = Vec2::new(bar * (0.74 - 0.4 * f), HORIZON - 18.0 - (f * PI).sin() * 172.0).round();
    let orb_c = if orb == "sun" { tint(mix(halo, [1.0, 0.98, 0.9], 0.7), 1.0) } else { [1.0; 4] };
    p.blend(Blend::Add);
    p.sprite("halo", at - Vec2::splat(58.0), false, tint(halo, 0.75 + 0.12 * (t * 0.8).sin()));
    p.blend(Blend::Alpha);
    p.sprite(orb, at - Vec2::splat(19.0), false, orb_c);

    // nuages, montagnes, colline du chateau, foret du bord du lac
    let clouds = |p: &mut Painter, kind: &str, n: u32, (y0, y1): (f32, f32), v: f32| {
        // les memes formes, assez souvent pour que chaque bande en ait
        let many = (w / 90.0).ceil() as u32 + 1;
        for i in 0..many {
            let span = many as f32 * 90.0;
            let x = (i as f32 * 90.0 + hash(i, 21) * 50.0 + t * v).rem_euclid(span) - 90.0;
            let y = y0 + hash(i, 22) * (y1 - y0);
            p.sprite(&format!("{kind}{}", i % n), Vec2::new(x, y), false, tint(mix(p.light, [1.0; 3], 0.25 - 0.2 * night), 0.94));
        }
    };
    clouds(&mut p, "cloud_a", 4, (8.0, 74.0), 2.2);
    p.layer("far", 0.0, 0.0, None, c);
    clouds(&mut p, "cloud_b", 5, (92.0, 132.0), 1.3);
    p.layer("mid", 0.0, 0.0, None, c);
    let hill = Vec2::new(left - 95.0, HORIZON - 50.0).round();
    let castle = Vec2::new(left - 43.0, HORIZON - 106.0).round();
    p.part("hill", hill, None, c);
    p.part("castle", castle, None, c);
    let lit = (night + dusk * 0.8).min(1.0);
    p.part("windows", castle, None, [1.0, 0.85, 0.45, lit]);
    for (i, (x, y, col)) in [(43.0, 6.0, [0.9, 0.16, 0.16]), (10.0, 21.0, [1.0, 0.65, 0.12]), (76.0, 23.0, [1.0, 0.65, 0.12])].into_iter().enumerate() {
        let k = mix([0.25; 3], [1.0; 3], light[1].min(1.0));
        let col = [col[0] * k[0], col[1] * k[1], col[2] * k[2]];
        p.dot(castle.x + x, castle.y + y - 6.0, 1.0, 6.0, tint([0.1 * k[0], 0.08 * k[0], 0.2 * k[0]], 1.0));
        for q in 0..5 {
            let wave = ((t * 4.0 - q as f32 * 0.9 + i as f32).sin() * 0.8).round();
            p.dot(castle.x + x + 1.0 + q as f32, castle.y + y - 6.0 + wave, 1.0, if q > 3 { 2.0 } else { 3.0 }, tint(col, 1.0));
        }
    }

    // le lac : reflet, ligne par ligne, de tout ce qui precede
    for y in 0..LAKE {
        let k = y as f32 / 86.0;
        let dx = ((y as f32 * 0.55 - t * 2.1).sin() * (0.4 + k * 1.3) + (y as f32 * 0.21 + t).sin() * k * 2.0).round();
        let r = HORIZON as i32 - 1 - (y as f32 * 1.12).round() as i32;
        let at_y = HORIZON + y as f32;
        let row = Some((r, at_y));
        p.sky(SKIES[now], row, 1.0);
        p.sky(SKIES[next], row, u);
        p.part(orb, at - Vec2::splat(19.0) + Vec2::new(dx, 0.0), row, orb_c);
        p.layer("far", at_y, dx, Some(r), c);
        p.layer("mid", at_y, dx, Some(r), c);
        p.part("hill", hill + Vec2::new(dx, 0.0), row, c);
        p.part("castle", castle + Vec2::new(dx, 0.0), row, c);
        p.part("windows", castle + Vec2::new(dx, 0.0), row, [1.0, 0.85, 0.45, lit]);
        p.layer("trees", at_y, dx, Some(r - (HORIZON as i32 - 30)), c);
    }
    p.dot(0.0, HORIZON, w, LAKE as f32, tint([0.07 * light[0], 0.125 * light[1], 0.45 * light[2].max(0.3)], 0.34));
    p.blend(Blend::Add);
    for y in (1..LAKE).step_by(2) {
        // trainee de lumiere sous l'astre
        let (k, yf) = (y as f32 / 86.0, y as f32);
        let a = (t * 2.4 + yf * 1.7).sin();
        if a > -0.55 {
            let seg = 5.0 + k * 26.0;
            p.dot(at.x - seg * (0.5 + a * 0.2) + (yf * 3.1 + t).sin() * 3.0, HORIZON + yf, (seg * (0.6 + a * 0.4)).round(), 1.0, tint(halo, if a > 0.5 { 0.8 } else { 0.45 }));
        }
    }
    for i in 0..(w / 16.0) as u32 {
        let a = (t * 1.3 + i as f32 * 2.2).sin();
        if a > 0.2 {
            p.dot(hash(i, 31) * w + a * 3.0, HORIZON + 3.0 + hash(i, 32) * (LAKE as f32 - 8.0), (3.0 + a * 5.0).round(), 1.0, tint(light, 0.3));
        }
    }
    p.blend(Blend::Alpha);
    p.layer("trees", HORIZON - 30.0, 0.0, None, c);
    p.dot(0.0, HORIZON, w, 1.0, tint([0.01 * light[0], 0.06 * light[1], 0.09 * light[2]], 1.0));

    // un oiseau de la flute traverse le ciel, passe derriere le jeu et ressort de l'autre cote
    let by_day = 1.0 - night;
    let bx = (t * 26.0) % (w + 420.0) - 60.0;
    p.sprite("bird", Vec2::new(bx, 74.0 + (t * 0.7).sin() * 9.0), false, tint(light, by_day));

    // prairie
    p.layer("land", LAND, 0.0, None, c);
    let trunk_x = w - (bar * 0.2).clamp(10.0, 60.0);
    let ruin_x = (w - bar * 0.62).min(trunk_x - 34.0).max(w - bar + 24.0);
    let tree = Vec2::new(trunk_x - 97.0, p.ground(trunk_x) - 188.0 + 14.0).round();
    p.part("trunk", tree, None, c);
    p.part("crown", tree + Vec2::new(((t * 0.6).sin() * 1.2).round(), 0.0), None, c);
    let foot = 304.0;
    p.part("ruin", Vec2::new(ruin_x - 21.0, foot - 33.0).round(), None, c);
    // l'epee de legende, plantee dans la pierre du milieu
    let sword = Vec2::new(ruin_x - 2.0, foot - 25.0).round();
    if let Some(f) = sheet.sprites.get("sword").map(|a| a.frames[0]) {
        // l'icone a la pointe en haut
        p.l.frame(&f, sword, &Params::default().scale(Vec2::new(1.0, -1.0)).color(tint(mix(light, [1.0; 3], 0.35), 1.0)));
    }
    let gleam = (t * 0.5).fract();
    if gleam < 0.12 {
        let y = sword.y - 7.0 + gleam / 0.12 * 11.0;
        p.dot(sword.x - 1.0, y, 3.0, 1.0, [1.0, 1.0, 1.0, 0.9]);
    }
    // herbes et fleurs que le vent couche
    let flowers = [[1.0, 1.0, 1.0], [1.0, 0.67, 0.82], [1.0, 0.75, 0.19], [0.58, 0.46, 1.0]];
    for i in 0..(w / 5.0) as u32 {
        let (x, d) = (hash(i, 41) * w, hash(i, 42).powf(0.8));
        if !p.seen(x - 3.0, x + 5.0) {
            continue;
        }
        let y = (p.ground(x) + 4.0 + d * 80.0).round();
        let h = 3.0 + (d * 4.0).floor();
        let sway = ((t * 1.7 + x * 0.06 + hash(i, 43)).sin() * (1.0 + d)).round();
        let g = |c: [f32; 3]| tint([c[0] * light[0], c[1] * light[1], c[2] * light[2]], 1.0);
        let (dark, bright) = if d > 0.5 { ([0.012, 0.1, 0.042], [0.08, 0.45, 0.1]) } else { ([0.028, 0.25, 0.07], [0.36, 0.79, 0.19]) };
        let x = x.round();
        p.dot(x, y - h, 1.0, h, g(dark));
        p.dot(x + 2.0, y - h + 2.0, 1.0, h - 2.0, g(dark));
        p.dot(x + 1.0, y - h + 1.0, 1.0, h - 1.0, g(bright));
        p.dot(x + 1.0 + (sway * 0.5).round(), y - h - 1.0, 1.0, 2.0, g(bright));
        if hash(i, 44) < 0.42 {
            let (hx, hy, col) = (x + 1.0 + sway, y - h - 3.0, g(flowers[i as usize % 4]));
            p.dot(hx - 1.0, hy, 3.0, 1.0, col);
            p.dot(hx, hy - 1.0, 1.0, 3.0, col);
            p.dot(hx, hy, 1.0, 1.0, g([0.87, 0.43, 0.03]));
        }
    }

    // Link et Zelda regardent le lac ; une cocotte se promene, et dort ailleurs la nuit
    let who = tint(mix(light, [1.0; 3], 0.12), 1.0);
    let shade = [0.0, 0.0, 0.0, 0.3];
    let feet = 314.0;
    for (name, x) in [("link", left - 9.0), ("zelda", left + 9.0)] {
        p.dot(x - 6.0, feet - 1.0, 12.0, 3.0, shade);
        p.dot(x - 4.0, feet - 2.0, 8.0, 5.0, shade);
        p.sprite(name, Vec2::new(x, feet), false, who);
    }
    let q = t % 24.0;
    let (step, back, walk) = match q {
        q if q < 7.0 => (q / 7.0, false, true),
        q if q < 12.0 => (1.0, false, false),
        q if q < 19.0 => (1.0 - (q - 12.0) / 7.0, true, true),
        _ => (0.0, true, false),
    };
    let hen = Vec2::new(left + (step - 0.5) * bar.min(120.0) * 0.6, 341.0).round();
    p.dot(hen.x - 5.0, hen.y - 1.0, 10.0, 2.0, tint([0.0; 3], 0.3 * by_day));
    p.sprite(if walk { "cucco_walk" } else { "cucco" }, hen, back, tint(light, by_day));

    // petales du grand arbre
    for i in 0..26 {
        let life = (t / (9.0 + hash(i, 51) * 8.0) + hash(i, 52)).fract();
        let x = trunk_x + 60.0 - hash(i, 53) * 110.0 - life * 90.0 + (t * 1.4 + hash(i, 54) * TAU).sin() * 7.0;
        let y = tree.y + 40.0 + hash(i, 55) * 50.0 + life * 190.0;
        let col = mix([1.0, 0.45, 0.66], [1.0, 0.87, 0.92], hash(i, 56));
        let fade = (life * 8.0).min((1.0 - life) * 6.0).min(1.0);
        let turn = (t * 4.0 + i as f32).sin() > 0.0;
        p.dot(x, y, if turn { 2.0 } else { 1.0 }, 1.0, tint([col[0] * light[0], col[1] * light[1], col[2] * light[2]], fade));
    }

    // le soir : lucioles sur la prairie, fees autour de l'epee
    let eve = (night + dusk * 0.5).min(1.0);
    if eve > 0.0 {
        p.blend(Blend::Add);
        for i in 0..(w / 22.0) as u32 {
            let (a, b) = (hash(i, 61) * TAU, hash(i, 62));
            let x = hash(i, 63) * w + (t * 0.31 + a).sin() * 14.0 + (t * 0.83 + a * 3.0).sin() * 4.0;
            let y = 262.0 + b * 84.0 + (t * 0.47 + a * 2.0).cos() * 9.0;
            let on = ((t * (0.7 + b * 0.5) + a).sin() * 1.6).clamp(0.0, 1.0) * eve;
            p.sprite("glow", Vec2::new(x - 18.0, y - 18.0), false, [0.5, 0.8, 0.12, 0.3 * on]);
            p.dot(x, y, 1.0, 1.0, [1.0, 1.0, 0.5, on]);
        }
        for i in 0..2 {
            let a = t * 0.55 + i as f32 * PI;
            let f = Vec2::new(ruin_x + a.cos() * 25.0, foot - 46.0 + (t * 0.9 + i as f32 * 2.0).sin() * 9.0);
            p.sprite("glow", f - Vec2::splat(18.0), false, [0.7, 0.5, 0.9, 0.5 * eve]);
        }
        p.blend(Blend::Alpha);
        for i in 0..2 {
            let a = t * 0.55 + i as f32 * PI;
            let f = Vec2::new(ruin_x + a.cos() * 25.0, foot - 46.0 + (t * 0.9 + i as f32 * 2.0).sin() * 9.0);
            p.sprite("fairy", f, a.sin() > 0.0, [1.0, 1.0, 1.0, eve]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La journee s'enchaine sans saut, et rien n'est peint pour rien derriere le jeu.
    #[test]
    fn day_flows() {
        let mut last = None;
        for i in 0..DAY as usize * 4 {
            let (a, b, u) = moment(i as f32 / 4.0);
            let l = mix(LIGHT[a], LIGHT[b], u);
            if let Some(p) = last.replace(l) {
                assert!((0..3).all(|k| (l[k] - p[k]).abs() < 0.02), "saut a {} s", i / 4);
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let sheet: Sheet = ron::from_str(&std::fs::read_to_string(root.join("assets/gen/scenery.ron")).unwrap()).unwrap();
        let mut l = DrawList::default();
        for (w, bar) in [(640.0, 80.0), (860.0, 110.0), (860.0, 190.0), (1280.0, 400.0), (2048.0, 700.0)] {
            for t in [0.0, 200.0, 330.0, 450.0, 590.0] {
                paint(&sheet, &mut l, w, bar, t);
                assert!((300..6000).contains(&l.instances.len()), "{w} : {} images", l.instances.len());
            }
        }
    }
}
