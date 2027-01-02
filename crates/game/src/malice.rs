//! 1.5.3 : le Fleau (quatrieme prestige, cache) : lune de sang, braises qui montent, fumee noire bordee de rouge qui
//! s'enroule autour du logo ou de la Triforce, et matiere noire aux yeux jaunes qui gagne le sol. Tout est dessine en
//! rectangles, sans etat : l'image se deduit du temps.
use crate::menus::spark;
use crate::worldrec::hash;
use assetkit::meta::Frame;
use engine::draw::{with_alpha, Color};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use std::f32::consts::{PI, TAU};

/// Lueur, sang et noir de la matiere, en lumiere lineaire.
pub const GLOW: Color = [1.0, 0.045, 0.075, 1.0];
pub const BLOOD: Color = [0.36, 0.006, 0.018, 1.0];
const CORE: Color = [0.016, 0.001, 0.007, 1.0];
/// Pointe claire des braises.
const HOT: Color = [1.0, 0.30, 0.10, 1.0];

/// Braises qui montent en flottant (les soirs de lune de sang) ; `n` pour une vue de 640 x 360.
pub fn embers(list: &mut DrawList, white: &Frame, view: Vec2, t: f32, n: u32, a: f32) {
    let n = (n as f32 * view.x * view.y / 230_400.0) as u32;
    list.set(Space::Ui, Blend::Add);
    for k in 0..n {
        let r = |j: u32| hash(k * 7 + j);
        let ph = (t * (0.05 + 0.09 * r(0)) + r(1)).fract();
        let x = r(2) * view.x + (t * (0.5 + r(3)) + k as f32).sin() * (6.0 + 10.0 * r(4));
        let flick = 0.65 + 0.35 * (t * (4.0 + 5.0 * r(5)) + k as f32).sin();
        let al = (ph * PI).sin() * flick * a;
        let p = Vec2::new(x, (1.04 - 1.1 * ph) * view.y);
        let size = if k % 5 == 0 { 3.0 } else if k % 2 == 0 { 2.0 } else { 1.0 };
        if size > 1.0 {
            spark(list, white, p, size + 4.0, with_alpha(GLOW, 0.10 * al));
        }
        spark(list, white, p, size, with_alpha(if k % 3 == 0 { HOT } else { GLOW }, 0.85 * al));
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Lune de sang : disque rouge tachete et son halo ; `r` : rayon en pixels d'ecran, `px` : taille d'un pixel du dessin.
pub fn moon(list: &mut DrawList, white: &Frame, c: Vec2, r: f32, px: f32, a: f32) {
    let c = c.round();
    let mut disc = |r: f32, col: Color| {
        let rows = (r / px).round() as i32;
        for y in -rows..rows {
            let h = y as f32 + 0.5;
            let half = ((rows * rows) as f32 - h * h).max(0.0).sqrt().round() * px;
            // lignes jointives meme quand un pixel du dessin n'est pas entier
            let (y0, y1) = ((y as f32 * px).round(), ((y + 1) as f32 * px).round());
            list.rect(white, c + Vec2::new(-half.round(), y0), Vec2::new(2.0 * half.round(), y1 - y0), col);
        }
    };
    for k in (1..=5).rev() {
        disc(r + k as f32 * k as f32 * 1.4 * px, [0.5, 0.01, 0.02, 0.07 * a]);
    }
    disc(r, [0.20, 0.006, 0.012, a]);
    disc(r - 2.0 * px, [0.29, 0.010, 0.016, a]);
    // mers sombres
    for (x, y, s) in [(-0.38, -0.30, 0.26), (0.26, -0.42, 0.17), (0.34, 0.16, 0.30), (-0.20, 0.38, 0.20), (-0.58, 0.14, 0.12), (0.02, 0.0, 0.11)] {
        let rows = (r * s / px).round() as i32;
        for j in -rows..rows {
            let h = j as f32 + 0.5;
            let half = ((rows * rows) as f32 - h * h).max(0.0).sqrt().round() * px;
            let p = (c + Vec2::new(x, y) * r / px).round();
            let (y0, y1) = ((j as f32 * px).round(), ((j + 1) as f32 * px).round());
            let at = c + ((p - c) * px).round() + Vec2::new(-half.round(), y0);
            list.rect(white, at, Vec2::new(2.0 * half.round(), y1 - y0), [0.15, 0.004, 0.009, 0.8 * a]);
        }
    }
}

/// Fumee du Fleau : trois langues noires bordees de rouge montent en s'enroulant autour de `c`. `k` : taille d'un pixel du
/// decor, `size` : demi-hauteur (en ces pixels), `front` : moitie qui passe devant, `grow` : 0 a 1, elles poussent d'en bas.
#[allow(clippy::too_many_arguments)]
pub fn swirl(list: &mut DrawList, white: &Frame, c: Vec2, k: f32, size: f32, t: f32, front: bool, grow: f32) {
    const ARMS: usize = 3;
    const N: usize = 120;
    list.set(Space::Ui, Blend::Alpha);
    // chaque point : place, taille, profondeur
    let blob = |arm: usize, i: usize| -> (Vec2, f32, f32) {
        let s = i as f32 / N as f32;
        let an = arm as f32 / ARMS as f32 * TAU + s * 6.4 - t * 0.9;
        let r = size * (0.58 + 0.20 * (s * PI).sin()) + 2.5 * (t * 1.7 + s * 9.0 + arm as f32).sin();
        let y = size * (0.98 - 2.0 * s) + an.sin() * size * 0.20;
        // epaisse au milieu, effilee aux deux bouts, avec des bourrelets
        let w = (s * PI).sin().powf(0.6) * size * 0.034 * (1.0 + 0.4 * (s * 40.0 - t * 5.0 + arm as f32 * 2.0).sin()) + 0.5;
        (Vec2::new(an.cos() * r, y), w, an.sin())
    };
    let shade = if front { 1.0 } else { 0.55 };
    for (pad, col) in [(3.0, [GLOW[0] * 0.5, GLOW[1], GLOW[2], 0.12]), (1.0, [0.62 * shade, 0.010, 0.03, 1.0]), (0.0, CORE)] {
        for arm in 0..ARMS {
            for i in 0..N {
                let (p, w, z) = blob(arm, i);
                if (z >= 0.0) != front || i as f32 / N as f32 > grow {
                    continue;
                }
                let side = ((w + pad) * 2.0).round().max(1.0);
                let at = c + (p - Vec2::splat(side * 0.5)).round() * k;
                list.rect(white, at, Vec2::splat(side * k), col);
            }
        }
    }
    // braises prises dans la fumee
    list.set(Space::Ui, Blend::Add);
    for arm in 0..ARMS {
        for j in 0..6 {
            let i = ((t * 0.13 + j as f32 / 6.0 + arm as f32 * 0.07).fract() * N as f32) as usize;
            let (p, _, z) = blob(arm, i);
            if (z >= 0.0) == front && i as f32 / N as f32 <= grow {
                list.rect(white, c + p.round() * k, Vec2::splat(k), with_alpha(HOT, 0.9 * shade));
            }
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Matiere noire qui gagne le bas de l'ecran, sur `h` pixels : bord rouge qui ondule, bulles, et des yeux jaunes qui s'ouvrent.
pub fn ooze(list: &mut DrawList, white: &Frame, view: Vec2, t: f32, h: f32) {
    if h <= 0.0 {
        return;
    }
    list.set(Space::Ui, Blend::Alpha);
    let top = |x: f32| {
        let w = (x * 0.045 + t * 0.8).sin() * 4.0 + (x * 0.11 - t * 1.3).sin() * 2.5 + (x * 0.021 + t * 0.35).sin() * 5.0;
        (view.y - h + w * (h / 24.0).min(1.0)).round()
    };
    let cols = (view.x / 2.0).ceil() as i32;
    for i in 0..cols {
        let x = i as f32 * 2.0;
        let y = top(x);
        list.rect(white, Vec2::new(x, y - 3.0), Vec2::new(2.0, 3.0), with_alpha(GLOW, 0.16));
        list.rect(white, Vec2::new(x, y), Vec2::new(2.0, 2.0), GLOW);
        list.rect(white, Vec2::new(x, y + 2.0), Vec2::new(2.0, 3.0), BLOOD);
        list.rect(white, Vec2::new(x, y + 5.0), Vec2::new(2.0, (view.y - y - 5.0).max(0.0)), CORE);
    }
    // veines qui battent
    for k in 0..(view.x / 9.0) as u32 {
        let x = hash(k * 3 + 400) * view.x;
        let y = top(x) + 8.0 + hash(k * 3 + 401) * (h - 8.0).max(1.0);
        let w = 3.0 + (hash(k * 3 + 402) * 9.0).round();
        list.rect(white, Vec2::new(x, y).round(), Vec2::new(w, 1.0), with_alpha(BLOOD, 0.45 + 0.4 * (t * 2.0 + k as f32).sin()));
    }
    // yeux : ils s'ouvrent, regardent, clignent
    for k in 0..(view.x / 130.0).round() as u32 {
        let x = ((k as f32 + 0.25 + 0.5 * hash(k + 610)) / (view.x / 130.0).round() * view.x).round();
        // jamais sous « Continuer »
        if (x - view.x * 0.5).abs() < 60.0 {
            continue;
        }
        eye(list, white, Vec2::new(x, (top(x) + 13.0).round()), t + hash(k + 640) * 6.0, (h / 24.0).min(1.0));
    }
}

/// OEil de 11 x 7 pixels ; `open` : 0 (ferme) a 1.
fn eye(list: &mut DrawList, white: &Frame, c: Vec2, t: f32, open: f32) {
    let u = t.rem_euclid(5.2);
    let lid = open * (u / 0.25).min((5.2 - u) / 0.2).clamp(0.0, 1.0);
    let half = (3.0 * lid).round() as i32;
    let look = ((t * 0.7).sin() * 2.0).round();
    for y in -half..=half {
        let w = [5.0, 5.0, 4.0, 2.0][y.unsigned_abs() as usize];
        list.rect(white, c + Vec2::new(-w - 1.0, y as f32), Vec2::new(2.0 * w + 3.0, 1.0), GLOW);
        list.rect(white, c + Vec2::new(-w, y as f32), Vec2::new(2.0 * w + 1.0, 1.0), [1.0, 0.50, 0.03, 1.0]);
        let p = if y.abs() > 2 { 0.0 } else { 1.0 };
        list.rect(white, c + Vec2::new(look - p, y as f32), Vec2::new(2.0 * p + 1.0, 1.0), CORE);
    }
}
