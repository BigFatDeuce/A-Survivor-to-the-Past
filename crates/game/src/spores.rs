//! 1.5.1 : spores du Puffshroom : une brume de gros pixels au sol, faite de petites boules qui tournent (gris clair, violet, vert).
//! Elle est peinte d'un seul tenant : aussi transparente la ou le heros repasse dix fois. Regles : `sim::spores`.
use assetkit::meta::Frame;
use engine::draw::{rgb, with_alpha, Color};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::spores::Spore;
use std::f32::consts::TAU;

/// Couleur de l'objet, de sa barre de temps et de ce qu'il touche.
pub const COLOR: Color = [0.62, 0.36, 0.9, 1.0];
/// Gris clair, violet, vert : le fond d'une boule, son bord eclaire (en haut a gauche) et son bord dans l'ombre.
/// Le violet se perd vite dans l'herbe : un peu moins transparent.
const FILL: [Color; 3] = [with_alpha(rgb(208, 208, 230), 0.36), with_alpha(rgb(184, 74, 240), 0.46), with_alpha(rgb(134, 214, 70), 0.38)];
const RIM: [Color; 3] = [with_alpha(rgb(246, 246, 255), 0.55), with_alpha(rgb(222, 164, 255), 0.6), with_alpha(rgb(204, 250, 146), 0.55)];
const SHADE: [Color; 3] = [with_alpha(rgb(142, 142, 180), 0.45), with_alpha(rgb(112, 38, 172), 0.52), with_alpha(rgb(66, 140, 46), 0.45)];
/// Petits points qui tournent au-dessus d'un ennemi aveugle.
pub const DIZZY: [Color; 2] = [rgb(222, 164, 255), rgb(204, 250, 146)];
/// Couleur de la `k`-ieme bouffee qui jaillit du champignon.
pub fn puff_color(k: usize) -> Color {
    with_alpha(RIM[k % 3], 0.85)
}

/// Une bouffee se referme pendant ce temps-la (s).
const FADE: f32 = 0.6;

/// Hasard fixe d'une bouffee : la meme image d'un instant a l'autre.
fn dice(s: &Spore, k: usize) -> f32 {
    ((s.pos.x * 12.9898 + s.pos.y * 78.233 + k as f32 * 37.719).sin() * 43758.547).rem_euclid(1.0)
}

/// Boules d'une bouffee : centre, rayon et couleur. Le nuage en a une couronne et un coeur, qui tournent en sens contraires.
fn balls(s: &Spore, left: f32, rt: f32, mut f: impl FnMut(Vec2, f32, usize)) {
    let r = s.reach() * (0.55 + 0.45 * left);
    // chacune respire a son rythme
    let breath = |k: usize| 1.0 + 0.06 * (rt * 2.2 + dice(s, k) * TAU).sin();
    if s.rank > 0 {
        return f(s.pos, r * breath(0), s.rank as usize % 3);
    }
    for (n, far, size, spin) in [(9, 0.66, 0.34, 0.3), (3, 0.26, 0.4, -0.45)] {
        for j in 0..n {
            let ang = (j as f32 / n as f32 + dice(s, n)) * TAU + rt * spin;
            f(s.pos + Vec2::from_angle(ang) * r * far, r * size * breath(n + j), j % 3);
        }
    }
}

/// Toutes les bouffees a l'ecran (`lo` a `hi`), sous les personnages. `lite` : pixels deux fois plus gros (mode performances).
pub fn draw(list: &mut DrawList, white: &Frame, spores: &[Spore], (lo, hi): (Vec2, Vec2), rt: f32, lite: bool) {
    let seen: Vec<&Spore> = spores.iter().filter(|s| s.pos.cmpge(lo - s.radius).all() && s.pos.cmple(hi + s.radius).all()).collect();
    if seen.is_empty() {
        return;
    }
    list.set(Space::World, Blend::Alpha);
    mist(list, white, &seen, (lo, hi), rt, if lite { 4.0 } else { 2.0 });
    // quelques spores montent en se balancant
    for s in seen {
        let left = ((s.life - s.age) / FADE).min(1.0);
        for k in 0..if s.rank == 0 { 14 } else { 2 } {
            let u = (rt * 0.45 + dice(s, 40 + k)).fract();
            let from = Vec2::from_angle(dice(s, 60 + k) * TAU) * s.reach() * dice(s, 80 + k).sqrt() * 0.9;
            let q = s.pos + from + Vec2::new((rt * 3.0 + k as f32 * 1.7).sin() * 3.0, -18.0 * u);
            let a = 0.9 * (u * std::f32::consts::PI).sin() * left;
            list.rect(white, q.round(), Vec2::splat(if u < 0.6 { 2.0 } else { 1.0 }), with_alpha(DIZZY[k % 2], a));
        }
    }
}

/// La brume, en pixels de `px` de cote : chacun n'est peint qu'une fois.
fn mist(list: &mut DrawList, white: &Frame, seen: &[&Spore], (lo, hi): (Vec2, Vec2), rt: f32, px: f32) {
    let (mut a, mut b) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
    for s in seen {
        (a, b) = (a.min(s.pos - s.radius * 1.1), b.max(s.pos + s.radius * 1.1));
    }
    let (a, b) = ((a.max(lo) / px).floor(), (b.min(hi) / px).ceil());
    let (w, h) = ((b.x - a.x).max(0.0) as usize, (b.y - a.y).max(0.0) as usize);
    // par pixel : profondeur dans la boule la plus proche, couleur et eclairage, opacite (sur 4)
    let mut mist = vec![(0.0f32, 0u8, 0u8); w * h];
    for s in seen {
        let left = ((s.life - s.age) / FADE).min(1.0);
        let solid = (left * 4.0).ceil() as u8;
        balls(s, left, rt, |c, r, col| {
            let (c, r) = (c / px - a, r / px);
            let (y0, y1) = ((c.y - r).floor().max(0.0) as usize, ((c.y + r).ceil().max(0.0) as usize).min(h));
            for y in y0..y1 {
                let dy = (y as f32 + 0.5 - c.y) / r;
                let half = (1.0 - dy * dy).max(0.0).sqrt() * r;
                let (x0, x1) = ((c.x - half).round().max(0.0) as usize, ((c.x + half).round().max(0.0) as usize).min(w));
                for (x, m) in mist[y * w..(y + 1) * w].iter_mut().enumerate().take(x1).skip(x0) {
                    let dx = (x as f32 + 0.5 - c.x) / r;
                    let deep = (1.0 - dx * dx - dy * dy).max(0.01) * left;
                    if deep > m.0 {
                        let edge = deep < 0.24 * left;
                        let look = if !edge { 0 } else if dx * 0.6 + dy * 0.8 < 0.25 { 3 } else { 6 };
                        *m = (deep, look + col as u8, solid);
                    }
                }
            }
        });
    }
    for (y, row) in mist.chunks_exact(w.max(1)).enumerate() {
        let mut x = 0;
        while x < w {
            let (_, col, solid) = row[x];
            let n = row[x..].iter().take_while(|m| (m.1, m.2) == (col, solid)).count();
            if solid > 0 {
                let c = [FILL, RIM, SHADE][col as usize / 3][col as usize % 3];
                let at = (a + Vec2::new(x as f32, y as f32)) * px;
                list.rect(white, at, Vec2::new(n as f32 * px, px), with_alpha(c, solid as f32 * 0.25));
            }
            x += n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::spores::{CLOUD, PUFF, TRAIL_LIFE};

    /// Un heros qui tourne sur lui-meme : la brume ne couvre jamais deux fois le meme pixel (sinon elle cacherait le jeu), reste
    /// dans l'ecran, et ne coute presque rien.
    #[test]
    fn mist_paints_each_pixel_once() {
        let mut spores = vec![Spore { pos: Vec2::ZERO, radius: CLOUD, age: 2.0, life: 5.0, dps: 0.0, slot: 0, rank: 0 }];
        for k in 1..25 {
            let pos = Vec2::from_angle(k as f32 * 0.45) * 40.0 + Vec2::new(k as f32 * 6.0, 0.0);
            spores.push(Spore { pos, radius: PUFF, age: TRAIL_LIFE * (1.0 - k as f32 / 25.0), life: TRAIL_LIFE, dps: 0.0, slot: 0, rank: k });
        }
        let white = Frame { x: 0, y: 0, w: 1, h: 1, px: 0, py: 0 };
        let view = (Vec2::new(-60.0, -180.0), Vec2::new(580.0, 180.0));
        let all: Vec<&Spore> = spores.iter().collect();
        for px in [2, 4] {
            let mut list = DrawList::default();
            let t0 = std::time::Instant::now();
            for _ in 0..100 {
                list.clear();
                mist(&mut list, &white, &all, view, 3.7, px as f32);
            }
            println!("pixels de {px} : {} rectangles, {:.0} us", list.instances.len(), t0.elapsed().as_secs_f32() * 1e4);
            assert!((100..2500).contains(&list.instances.len()));
            let mut painted = std::collections::HashSet::new();
            for b in &list.instances {
                assert!(b.pos[0] >= view.0.x - 4.0 && b.pos[1] >= view.0.y - 4.0 && b.scale[1] == px as f32 && b.color[3] <= 0.6);
                for x in 0..b.scale[0] as i32 / px {
                    assert!(painted.insert((b.pos[0] as i32 + x * px, b.pos[1] as i32)), "pixel peint deux fois en {:?}", b.pos);
                }
            }
        }
    }
}
