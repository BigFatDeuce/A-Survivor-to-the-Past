//! 1.3.3 : recompenses du defi du jour, sur l'ecran titre. 1.5.4 : une ceremonie en plein ecran. Podium : le personnage du defi arrive
//! en courant, trois ennemis volants a ses trousses, saute sur sa marche ; la marche s'illumine (or, argent ou bronze selon la place),
//! le choc emporte les poursuivants et les rubis pleuvent. Participation : il s'avance devant un bassin, la Grande Fee en sort
//! et ses fees tournent autour de lui dans une neige de paillettes blanches.
use crate::flourish::{fall, fling, meteors, motes, sprinkle, willow, WILLOW};
use crate::hud::text;
use crate::scores::fmt_score;
use crate::worldrec::{confetti, hash};
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use std::f32::consts::{PI, TAU};

/// Duree d'affichage sans rien toucher (s).
pub const SHOW: f32 = 15.0;
/// Le personnage saute, puis atterrit sur sa marche ; ou la Grande Fee benit le joueur. Les rubis se comptent ensuite.
const JUMP: f32 = 1.55;
const LAND: f32 = 2.15;
const BLESS: f32 = 2.7;
const COUNT: f32 = 1.0;

pub struct Party {
    pub rupees: u64,
    /// Meilleure place des jours payes ; None : participation seulement.
    pub podium: Option<u32>,
    /// Personnage du defi : sa course (de profil, vers la droite), et de face ; ses trois poursuivants (de profil).
    pub runner: Option<(AnimId, bool)>,
    pub face: Option<AnimId>,
    pub chasers: Vec<(AnimId, bool)>,
    /// Graine des trajectoires (une scene differente a chaque fois).
    pub seed: u32,
}

/// Couleurs d'un metal : clair, plein, sombre ; ciel (haut, bas).
struct Metal {
    light: Color,
    main: Color,
    dark: Color,
    sky: [[f32; 3]; 2],
}

fn metal(rank: u32) -> Metal {
    match rank {
        1 => Metal { light: rgb(255, 248, 200), main: rgb(255, 212, 84), dark: rgb(166, 100, 20), sky: [[0.060, 0.022, 0.004], [0.560, 0.270, 0.022]] },
        2 => Metal { light: rgb(255, 255, 255), main: rgb(206, 216, 236), dark: rgb(104, 116, 146), sky: [[0.010, 0.014, 0.036], [0.170, 0.210, 0.320]] },
        _ => Metal { light: rgb(255, 218, 178), main: rgb(230, 148, 88), dark: rgb(126, 62, 30), sky: [[0.034, 0.010, 0.005], [0.310, 0.100, 0.034]] },
    }
}

impl Party {
    /// Le moment fort de la scene, puis la fin du compte.
    fn peak(&self) -> f32 {
        if self.podium.is_some() { LAND } else { BLESS }
    }

    /// Tout est montre : un appui ferme (avant, il amene ici).
    pub fn done(&self) -> f32 {
        self.peak() + 0.2 + COUNT
    }

    /// Fusees : une toutes les tant de secondes (l'or), moins pour l'argent, aucune pour le bronze.
    fn rockets(&self) -> f32 {
        match self.podium {
            Some(1) => 0.5,
            Some(2) => 1.2,
            _ => f32::INFINITY,
        }
    }

    /// Sons entre deux instants : (son, volume, hauteur).
    pub fn sounds(&self, t0: f32, t1: f32) -> Vec<(&'static str, f32, f32)> {
        let mut v: Vec<(f32, &'static str, f32, f32)> = match self.podium {
            Some(r) => vec![
                (0.25, "arrive_twinkle", 0.6, 1.0),
                (JUMP, "roc_feather", 0.9, 1.0),
                (LAND, "land", 1.0, 0.8),
                (LAND, "explosion", 0.4, 1.3),
                (LAND + 0.1, ["chest_fanfare", "fortune_win", "swap_get"][r.clamp(1, 3) as usize - 1], 1.0, 1.0),
            ],
            None => vec![
                (0.7, "arrive_fairy", 0.8, 1.0),
                (1.5, "offering_glow", 0.8, 1.0),
                (1.9, "offering_fairy", 0.8, 1.0),
                (BLESS, "arrive_twinkle", 0.9, 1.2),
                (BLESS + 0.1, "reward", 1.0, 1.0),
            ],
        };
        for k in 0..8 {
            v.push((self.peak() + 0.2 + COUNT * k as f32 / 8.0, "rupee", 0.5, 1.0 + 0.05 * k as f32));
        }
        if self.rockets().is_finite() {
            for n in 0..20 {
                v.push((LAND + 0.8 + n as f32 * self.rockets(), "explosion", 0.2 / (1.0 + n as f32 * 0.15), 1.2 + 0.4 * hash(n)));
            }
        }
        v.into_iter().filter(|s| t0 <= s.0 && s.0 < t1).map(|s| (s.1, s.2, s.3)).collect()
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Degrade vertical, du haut (`a`) a l'horizon (`b`, a la hauteur `end`).
fn sky(list: &mut DrawList, ctx: &Ctx, end: f32, [a, b]: [[f32; 3]; 2], fade: f32) {
    let view = ctx.view;
    let n = 24;
    for k in 0..n {
        let u = (k as f32 / (n - 1) as f32).powf(1.4);
        let (y0, y1) = ((end * k as f32 / n as f32).round(), (end * (k + 1) as f32 / n as f32).round());
        let c = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * u);
        list.rect(&ctx.atlas.white, Vec2::new(0.0, y0), Vec2::new(view.x, y1 - y0), [c[0], c[1], c[2], fade]);
    }
}

/// Halo rond et doux, additif.
fn halo(list: &mut DrawList, ctx: &Ctx, c: Vec2, r: Vec2, col: Color, a: f32) {
    list.set(Space::Ui, Blend::Add);
    let rings = (r.y / 4.0).clamp(6.0, 40.0) as i32;
    for k in 0..rings {
        let r = r * (1.0 - k as f32 / rings as f32);
        let rows = (r.y as i32).max(4);
        for j in 0..rows {
            let v = (j as f32 + 0.5) / rows as f32 * 2.0 - 1.0;
            let w = r.x * (1.0 - v * v).sqrt();
            let (y0, y1) = ((c.y + r.y * (j as f32 / rows as f32 * 2.0 - 1.0)).round(), (c.y + r.y * ((j + 1) as f32 / rows as f32 * 2.0 - 1.0)).round());
            list.rect(&ctx.atlas.white, Vec2::new((c.x - w).round(), y0), Vec2::new((2.0 * w).round(), y1 - y0), with_alpha(col, a / rings as f32));
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Le plus grand agrandissement entier (jusqu'a `most`) qui tient dans l'ecran.
fn fit(ctx: &Ctx, s: &str, most: f32) -> f32 {
    let w = ctx.atlas.font("main").measure(s) as f32;
    (1..=most as i32).rev().map(|k| k as f32).find(|k| w * k <= ctx.view.x - 28.0).unwrap_or(1.0)
}

/// Personnage pose sur `feet`, agrandi `sc` fois au plus (les grands restent sous 28 px d'origine).
fn hero(list: &mut DrawList, ctx: &Ctx, anim: AnimId, flip: bool, feet: Vec2, sc: f32, t: f32, a: f32) {
    let sc = sc * (28.0 / crate::chars::tallest(ctx.atlas.anim(anim))).min(1.0);
    list.frame(ctx.atlas.frame(anim, t), feet.round(), &Params::default().scale(Vec2::splat(sc)).flip(flip).color([1.0, 1.0, 1.0, a]));
}

fn put(list: &mut DrawList, ctx: &Ctx, sprite: &str, at: Vec2, sc: f32, t: f32, a: f32) {
    if let Some(f) = ctx.atlas.find(sprite, "0") {
        list.frame(ctx.atlas.frame(f, t), at.round(), &Params::default().scale(Vec2::splat(sc)).color([1.0, 1.0, 1.0, a]));
    }
}

fn shade(list: &mut DrawList, ctx: &Ctx, shadow: AnimId, at: Vec2, sc: f32, a: f32) {
    list.frame(ctx.atlas.frame(shadow, 0.0), at.round(), &Params::default().scale(Vec2::splat(sc)).color([1.0, 1.0, 1.0, 0.5 * a]));
}

/// Marche du podium, son numero sur la face ; `m` : en metal (celle du joueur), sinon en pierre sombre teintee.
fn step(list: &mut DrawList, ctx: &Ctx, p: Vec2, s: Vec2, num: u32, m: &Metal, lit: f32, fade: f32) {
    let white = &ctx.atlas.white;
    let dim = |c: Color, k: f32| [c[0] * k, c[1] * k, c[2] * k, fade];
    let mix = |c: Color, stone: f32| {
        let (a, b) = (dim(c, stone), dim(c, 1.0));
        [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * lit)
    };
    let cols = (s.x / 4.0) as i32;
    for k in 0..cols {
        // face arrondie : claire au tiers, sombre aux bords
        let u = (k as f32 + 0.5) / cols as f32;
        let l = (1.0 - ((u - 0.35).abs() * 1.7)).clamp(0.0, 1.0);
        let c = [0, 1, 2, 3].map(|i| m.dark[i] + (m.main[i] - m.dark[i]) * l);
        list.rect(white, p + Vec2::new(k as f32 * 4.0, 0.0), Vec2::new(4.0, s.y), mix(c, 0.22));
    }
    for k in 0..6 {
        let u = k as f32 / 6.0;
        list.rect(white, p + Vec2::new(0.0, s.y * u), Vec2::new(s.x, s.y / 6.0), [0.0, 0.0, 0.0, 0.42 * u * fade]);
    }
    // plateau
    list.rect(white, p - Vec2::new(3.0, 5.0), Vec2::new(s.x + 6.0, 5.0), mix(m.light, 0.16));
    list.rect(white, p - Vec2::new(3.0, 0.0), Vec2::new(s.x + 6.0, 2.0), mix(m.dark, 0.10));
    let main = ctx.atlas.font("main");
    let sc = if s.y > 50.0 { 3.0 } else { 2.0 };
    let y = crate::hud::mid_y(main, p.y + 3.0, s.y - 6.0, sc);
    text(list, main, &num.to_string(), Vec2::new(p.x + s.x * 0.5, y), sc, mix(m.light, 0.30), Align::Center);
}

/// Textes : titre, ligne de la place ou du remerciement, aide.
pub fn draw(list: &mut DrawList, ctx: &Ctx, rupee: AnimId, shadow: AnimId, p: &Party, texts: [&str; 3], t: f32) {
    let view = ctx.view;
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    let fade = (t / 0.3).min(1.0) * ((SHOW - t) / 0.4).clamp(0.0, 1.0);
    let cx = (view.x * 0.5).round();
    let ground = (view.y - 50.0).round();
    let since = t - p.peak();
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    let (hot, soft) = match p.podium {
        Some(r) => {
            let m = metal(r);
            draw_podium(list, ctx, shadow, p, r, &m, Vec2::new(cx, ground), t, fade);
            (m.main, m.light)
        }
        None => {
            draw_fairies(list, ctx, shadow, p, Vec2::new(cx, ground), t, fade);
            (WHITE, rgb(214, 232, 255))
        }
    };
    // titre, encadre de deux filets
    list.set(Space::Ui, Blend::Alpha);
    let tw = main.measure(texts[0]) as f32;
    text(list, main, texts[0], Vec2::new(cx, 8.0), 1.0, with_alpha(soft, fade), Align::Center);
    let arm = ((view.x - tw) * 0.5 - 24.0).min(120.0) * ease(t / 0.8);
    for side in [-1.0, 1.0] {
        let x = cx + side * (tw * 0.5 + 10.0);
        for k in 0..(arm / 4.0).max(0.0) as i32 {
            let u = k as f32 * 4.0;
            list.rect(white, Vec2::new(x + side * u - if side < 0.0 { 4.0 } else { 0.0 }, 15.0), Vec2::new(4.0, 1.0), with_alpha(hot, fade * (1.0 - u / arm)));
        }
    }
    // place ou remerciement : tombe en place au moment fort
    let a = (since / 0.2).clamp(0.0, 1.0) * fade;
    if a > 0.0 {
        let sc = fit(ctx, texts[1], 2.0);
        let y = 24.0 - 10.0 * (1.0 - ease(since / 0.25));
        text(list, main, texts[1], Vec2::new(cx, y.round()), sc, with_alpha(hot, a), Align::Center);
        // rubis gagnes, en grand, qui comptent de 0 au total
        let k = ((since - 0.2) / COUNT).clamp(0.0, 1.0);
        let shown = (p.rupees as f32 * (1.0 - (1.0 - k).powi(2))).round() as u64;
        let amount = format!("+{}", fmt_score(shown));
        let full = format!("+{}", fmt_score(p.rupees));
        let big = if view.y < 320.0 { 2.0 } else { fit(ctx, &full, 3.0) };
        let w = main.measure(&amount) as f32 * big;
        let ay = 24.0 + 16.0 * sc;
        let pulse = if k < 1.0 { 0.0 } else { (1.0 - (since - 0.2 - COUNT) / 0.3).clamp(0.0, 1.0) };
        for side in [-1.0, 1.0] {
            let at = Vec2::new(cx + side * (w * 0.5 + 8.0 * big), ay + 8.0 * big).round();
            list.frame(ctx.atlas.frame(rupee, 0.0), at, &Params::default().scale(Vec2::splat(big)).color([1.0, 1.0, 1.0, a]));
        }
        let c = [0, 1, 2, 3].map(|i| soft[i] + (1.0 - soft[i]) * pulse);
        text(list, main, &amount, Vec2::new(cx, crate::hud::mid_y(main, ay, 16.0 * big, big)), big, with_alpha(c, a), Align::Center);
        // poussiere de fee de part et d'autre du nombre, jamais dessus
        for side in [0.0, 1.0] {
            let x = if side == 0.0 { cx - w * 0.5 - 15.0 * big - 66.0 } else { cx + w * 0.5 + 15.0 * big + 6.0 };
            sprinkle(list, ctx, "fx_twinkle", Vec2::new(x, ay), Vec2::new(60.0, 14.0 * big), t + 7.3 * side, 4, 1.0, a);
        }
    }
    if t >= p.done() {
        let blink = 0.55 + 0.45 * (t * 3.0).sin().abs();
        text(list, main, texts[2], Vec2::new(cx, view.y - 16.0), 1.0, with_alpha(soft, fade * blink), Align::Center);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_podium(list: &mut DrawList, ctx: &Ctx, shadow: AnimId, p: &Party, rank: u32, m: &Metal, base: Vec2, t: f32, fade: f32) {
    let view = ctx.view;
    let white = &ctx.atlas.white;
    let since = t - LAND;
    let on = (since / 0.35).clamp(0.0, 1.0);
    sky(list, ctx, base.y, m.sky, fade);
    // marches : 2e a gauche, 1re au milieu, 3e a droite
    let tall = if view.y < 320.0 { 0.7 } else { 1.0 };
    let w = 84.0;
    let heights = [72.0, 52.0, 36.0].map(|h: f32| (h * tall).round());
    let mid = |r: u32| base.x + [0.0, -w, w][r.clamp(1, 3) as usize - 1];
    let mine = rank.clamp(1, 3);
    let top = Vec2::new(mid(mine), base.y - heights[mine as usize - 1] - 5.0);
    let sc = if view.y < 320.0 { 2.0 } else { 3.0 };
    let heart = top - Vec2::new(0.0, 13.0 * sc);
    if on > 0.0 {
        halo(list, ctx, heart, Vec2::new(view.x * 0.42, view.y * 0.46), m.main, 0.42 * on * fade);
    }
    // le decor de chaque metal : artifices en saule et cuccos en fete, eclats de glace et comete, braseros et braises
    match mine {
        1 => {
            for n in 0..24u32 {
                let age = since - 0.7 - n as f32 * p.rockets();
                if (0.0..WILLOW).contains(&age) {
                    let side = if n % 2 == 0 { 0.05 + hash(n * 7) * 0.25 } else { 0.70 + hash(n * 7) * 0.25 };
                    willow(list, ctx, Vec2::new(side * view.x, (0.26 + 0.28 * hash(n * 7 + 1)) * view.y), n + p.seed % 999, age, |k| with_alpha([m.main, m.light, WHITE][k as usize % 3], fade));
                }
            }
        }
        2 => {
            meteors(list, ctx, base.y, since, 7, fade, |k| if k % 3 == 0 { rgb(170, 205, 255) } else { WHITE });
            fall(list, ctx, "fx_ice_shatter", base.y, since, 22, 46.0, 2.0, 0.9 * fade);
            sprinkle(list, ctx, "fx_byrna", Vec2::new(0.0, view.y * 0.3), Vec2::new(view.x, base.y - view.y * 0.3), since, 16, 1.0, on * fade);
        }
        _ => {
            motes(list, ctx, Vec2::new(0.0, view.y * 0.35), Vec2::new(view.x, base.y - view.y * 0.3), t, 90, 34.0, (0.35 + 0.65 * on) * fade, |k| if k % 3 == 0 { m.light } else { rgb(255, 122, 40) });
        }
    }
    // sol brillant
    for k in 0..8 {
        let u = k as f32 / 8.0;
        let y = base.y + (view.y - base.y) * u;
        let c = [0, 1, 2].map(|i| m.sky[1][i] * (0.55 - 0.45 * u));
        list.rect(white, Vec2::new(0.0, y.round()), Vec2::new(view.x, ((view.y - base.y) / 8.0).ceil()), [c[0], c[1], c[2], fade]);
    }
    list.rect(white, Vec2::new(0.0, base.y), Vec2::new(view.x, 1.0), with_alpha(m.main, 0.6 * fade));
    for r in [2, 3, 1] {
        let h = heights[r as usize - 1];
        step(list, ctx, Vec2::new(mid(r) - w * 0.5, base.y - h).round(), Vec2::new(w, h), r, m, if r == mine { on } else { 0.0 }, fade);
    }
    if mine == 3 {
        // braseros de part et d'autre : ils s'embrasent a l'atterrissage
        for (i, x) in [0.07, 0.15, 0.23, 0.79, 0.86, 0.94].iter().enumerate() {
            let at = Vec2::new(view.x * x, base.y + 4.0 + 5.0 * hash(i as u32 + 3)).round();
            let grow = if since > hash(i as u32 + 9) * 0.4 { 3.0 } else { 1.0 };
            halo(list, ctx, at - Vec2::new(0.0, 10.0 * grow), Vec2::new(24.0, 22.0) * grow * 0.7, rgb(255, 120, 40), 0.16 * grow * fade * (0.8 + 0.2 * (t * 9.0 + i as f32 * 2.0).sin()));
            if let Some(f) = ctx.atlas.find("fx_flame", "0") {
                let lean = if hash((t * 6.0) as u32 + i as u32 * 31) > 0.5 { -1.0 } else { 1.0 };
                list.frame(ctx.atlas.frame(f, t * 0.9 + i as f32 * 0.07), at, &Params::default().scale(Vec2::splat(grow)).flip(lean > 0.0).color([1.0, 1.0, 1.0, fade]));
            }
        }
    }
    // reflet qui balaie la marche gagnee
    if on > 0.0 {
        let h = heights[mine as usize - 1];
        let u = (t * 0.45).fract() * 1.6 - 0.3;
        list.set(Space::Ui, Blend::Add);
        for k in 0..(h / 2.0) as i32 {
            let x = (u + k as f32 * 2.0 / h * -0.18) * w;
            if (0.0..w - 6.0).contains(&x) {
                list.rect(white, Vec2::new(top.x - w * 0.5 + x, base.y - h + k as f32 * 2.0).round(), Vec2::new(6.0, 2.0), with_alpha(m.light, 0.22 * fade));
            }
        }
        list.set(Space::Ui, Blend::Alpha);
    }
    // course : de l'exterieur de l'ecran jusqu'au pied du podium
    let foot = mid(2) - w * 0.5 - 26.0;
    let run = (t - 0.15) / (JUMP - 0.15);
    let x = -30.0 + (foot + 30.0) * run.clamp(0.0, 1.0);
    // poursuivants : l'onde de choc les renverse, ils disparaissent en fumee sans quitter l'ecran
    for (i, &(a, flip)) in p.chasers.iter().enumerate() {
        let f = hash(p.seed.wrapping_add(i as u32 * 40503));
        let hover = |t: f32| Vec2::new((t * (2.0 + f * 2.0) + f * 6.0).sin() * 8.0, -34.0 - f * 26.0 + (t * (4.0 + f * 3.0) + i as f32).sin() * 9.0);
        let chase = |t: f32| Vec2::new(-30.0 + (foot + 30.0) * (t - 0.15) / (JUMP - 0.15) - 52.0 - i as f32 * 40.0, base.y) + hover(t);
        let hit = LAND + 0.06 * i as f32;
        let mut at = chase(t.min(JUMP));
        at.x += (t.clamp(JUMP, hit) - JUMP) * 20.0;
        let gone = (t - hit) / 0.55;
        if gone >= 1.0 {
            // bouffee de fumee ou il s'est evanoui
            let end = Vec2::new((at.x - 46.0).max(20.0), at.y - 14.0);
            if let (Some(poof), true) = (ctx.atlas.find("fx_poof", "0"), gone < 1.6) {
                list.frame(ctx.atlas.frame(poof, (gone - 1.0) * 0.55), end.round(), &Params::default().scale(Vec2::splat(3.0)).color([1.0, 1.0, 1.0, fade]));
            }
            continue;
        }
        let g = gone.max(0.0);
        let q = Vec2::new((at.x - 46.0 * g).max(20.0f32.min(at.x)), at.y - 14.0 * g - (g * PI).sin() * 34.0);
        let prm = Params::default().scale(Vec2::splat(2.0 * (1.0 - 0.4 * g))).flip(flip).rot(-g * TAU).flash([1.0, 1.0, 1.0], if g > 0.0 { 0.5 * (1.0 - g) } else { 0.0 });
        list.frame(ctx.atlas.frame(a, t), q.round(), &prm.color([1.0, 1.0, 1.0, fade]));
    }
    if let Some((r, flip)) = p.runner {
        if t < JUMP {
            shade(list, ctx, shadow, Vec2::new(x, base.y), sc, fade);
            hero(list, ctx, r, flip, Vec2::new(x, base.y), sc, t * 1.5, fade);
            // poussiere sous ses pas
            for k in 0..5u32 {
                let ph = (t * 3.0 + k as f32 * 0.2).fract();
                list.rect(white, Vec2::new(x - 14.0 - ph * 26.0, base.y - 2.0 - ph * 8.0 * hash(k)).round(), Vec2::splat(3.0 - 2.0 * ph), with_alpha(m.light, 0.5 * (1.0 - ph) * fade));
            }
        } else if since < 0.0 {
            let u = (t - JUMP) / (LAND - JUMP);
            let y = base.y + (top.y - base.y) * u - (u * PI).sin() * 46.0;
            hero(list, ctx, r, flip, Vec2::new(foot + (top.x - foot) * u, y), sc, t, fade);
        }
    }
    if since < 0.0 {
        return;
    }
    // rubis lances par l'atterrissage : ils retombent, rebondissent et restent par terre
    let gems = ["rupee_green", "rupee_blue", "rupee_red"].map(|s| ctx.atlas.find(s, "0"));
    let n = [44, 30, 20][mine as usize - 1];
    for k in 0..n {
        let (a, b, c) = (hash(k * 3 + p.seed), hash(k * 3 + 1 + p.seed), hash(k * 3 + 2));
        let u = since - 0.6 * hash(k * 5 + 9);
        let Some(g) = gems[k as usize % 3].filter(|_| u > 0.0) else { continue };
        let floor = base.y + 14.0 + 10.0 * b;
        let (vx, vy, from) = ((a - 0.5) * view.x * 0.95, 190.0 + 130.0 * c, top.y - 20.0);
        // temps de chute jusqu'au sol, puis un petit rebond
        let fall = (vy + (vy * vy + 2.0 * 520.0 * (floor - from)).sqrt()) / 520.0;
        let (x, y, still) = if u < fall {
            (vx * u / fall, from - vy * u + 260.0 * u * u, false)
        } else {
            let r = ((u - fall) / 0.3).min(1.0);
            (vx * (1.0 + 0.08 * r), floor - (r * PI).sin() * 10.0, r >= 1.0)
        };
        let at = Vec2::new((top.x + x).clamp(8.0, view.x - 8.0), y).round();
        list.frame(ctx.atlas.frame(g, if still { 0.0 } else { t + a }), at, &Params::default().scale(Vec2::splat(if view.y < 320.0 { 1.0 } else { 1.5 })).color([1.0, 1.0, 1.0, fade]));
    }
    if mine == 1 {
        // la basse-cour fait la fete : chaque cucco traverse la scene a sa facon, en sautillant
        if let Some(c) = ctx.atlas.find("fx_cucco", "0") {
            for k in 0..7u32 {
                let r = |j: u32| hash(k * 23 + j + p.seed % 777);
                let (dir, speed) = (if r(0) < 0.5 { -1.0 } else { 1.0 }, 34.0 + 46.0 * r(1));
                let x = ((k as f32 + 0.8 * r(2)) / 7.0 * view.x + (since - 0.3) * speed).rem_euclid(view.x + 60.0) - 30.0;
                let x = if dir > 0.0 { x } else { view.x - x };
                let hop = (since * (5.0 + 3.0 * r(3)) + r(4) * TAU).sin().abs() * (4.0 + 12.0 * r(5));
                let a = ((since - 0.3 - r(6)) / 0.4).clamp(0.0, 1.0) * fade;
                let at = Vec2::new(x, base.y + 12.0 + 12.0 * r(7));
                shade(list, ctx, shadow, at, 1.0, a);
                list.frame(ctx.atlas.frame(c, t + r(1)), (at - Vec2::new(0.0, hop)).round(), &Params::default().scale(Vec2::splat(2.0)).flip(dir > 0.0).color([1.0, 1.0, 1.0, a]));
            }
        }
        // abeilles d'or
        if let Some(b) = ctx.atlas.find("proj_golden_bee", "0") {
            for k in 0..9u32 {
                let r = |j: u32| hash(k * 19 + j + 60);
                let path = |t: f32| heart + Vec2::new((t * (0.7 + r(0)) + r(1) * TAU).sin() * (60.0 + 120.0 * r(2)) + (t * 3.1 + r(3) * TAU).sin() * 14.0, (t * (0.9 + 1.2 * r(4)) + r(5) * TAU).cos() * (26.0 + 40.0 * r(6)) - 14.0);
                for g in 1..9 {
                    let q = path(t - g as f32 * 0.05);
                    list.rect(white, q.round(), Vec2::splat(if g < 4 { 2.0 } else { 1.0 }), with_alpha(m.light, on * fade * (0.8 - g as f32 * 0.09)));
                }
                let left = path(t + 0.02).x < path(t).x;
                list.frame(ctx.atlas.frame(b, t + r(1)), path(t).round(), &Params::default().scale(Vec2::splat(2.0)).flip(!left).color([1.0, 1.0, 1.0, on * fade]));
            }
        }
    }
    confetti(list, white, view, since, [230, 160, 110][mine as usize - 1], |k| with_alpha([m.main, m.light, m.dark][k as usize % 3], fade));
    // il saute de joie sur sa marche, dans un halo
    if let Some(a) = p.face.or(p.runner.map(|r| r.0)) {
        let hop = ((since * 5.5).sin().abs() * 12.0 * (1.0 - (since / 7.0).min(0.7))).round();
        shade(list, ctx, shadow, top, sc, fade);
        hero(list, ctx, a, false, top - Vec2::new(0.0, hop), sc, t, fade);
    }
    // atterrissage : la poussiere roule au sol, une gerbe de metal part en l'air
    if let Some(d) = ctx.atlas.find("fx_poof", "0") {
        for k in 0..12u32 {
            let r = |j: u32| hash(k * 29 + j + 5);
            let age = since - 0.12 * r(0);
            if (0.0..0.5).contains(&age) {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let at = top + Vec2::new(side * (12.0 + (30.0 + 80.0 * r(1)) * (1.0 - (-4.0 * age).exp())), -4.0 - 26.0 * r(2) * age * 2.0);
                list.frame(ctx.atlas.frame(d, age), at.round(), &Params::default().scale(Vec2::splat(if r(3) < 0.4 { 3.0 } else { 2.0 })).flash([m.light[0], m.light[1], m.light[2]], 0.6).color([1.0, 1.0, 1.0, 0.85 * fade]));
            }
        }
    }
    fling(list, ctx, top, since, 90, Vec2::new(330.0, 270.0), p.seed % 500, fade, |k| if k % 4 == 0 { WHITE } else if k % 2 == 0 { m.light } else { m.main });
    motes(list, ctx, heart - Vec2::new(95.0, 40.0), Vec2::new(190.0, 90.0), since, 26, 16.0, on * fade, |_| m.light);
    list.set(Space::Ui, Blend::Add);
    let f = (1.0 - since / 0.3).max(0.0);
    list.rect(white, Vec2::ZERO, view, with_alpha(m.light, 0.75 * f * f * fade));
    list.set(Space::Ui, Blend::Alpha);
}

fn draw_fairies(list: &mut DrawList, ctx: &Ctx, shadow: AnimId, p: &Party, base: Vec2, t: f32, fade: f32) {
    let view = ctx.view;
    let white = &ctx.atlas.white;
    let since = t - BLESS;
    let small = view.y < 320.0;
    let sc = if small { 1.0 } else { 2.0 };
    sky(list, ctx, base.y - 34.0, [[0.006, 0.008, 0.035], [0.060, 0.060, 0.180]], fade);
    // etoiles
    for k in 0..60u32 {
        let q = Vec2::new(hash(k * 3 + 5) * view.x, hash(k * 3 + 6) * base.y * 0.8).round();
        list.rect(white, q, Vec2::splat(1.0), [0.75, 0.85, 1.0, (0.25 + 0.35 * (t * (0.8 + hash(k)) + k as f32).sin().max(0.0)) * fade]);
    }
    // herbe sombre, puis le bassin de lumiere
    list.rect(white, Vec2::new(0.0, base.y - 34.0), Vec2::new(view.x, view.y - base.y + 34.0), [0.010, 0.022, 0.050, fade]);
    let pond = Vec2::new(base.x, base.y - 14.0);
    let r = Vec2::new((view.x * 0.36).min(230.0), 26.0);
    let glow = ease((t - 0.9) / 1.0);
    for k in -13..13 {
        let y = k as f32 * 2.0;
        let half = (1.0 - ((y + 1.0) / r.y).powi(2)).max(0.0).sqrt() * r.x;
        let wave = 0.5 + 0.5 * (t * 2.0 + k as f32 * 0.9).sin();
        list.rect(white, Vec2::new(pond.x - half - 3.0, pond.y + y).round(), Vec2::new(2.0 * half + 6.0, 2.0), [0.16, 0.24, 0.42, fade]);
        list.rect(white, Vec2::new(pond.x - half, pond.y + y).round(), Vec2::new(2.0 * half, 2.0), [0.03 + 0.20 * glow, 0.14 + 0.30 * glow + 0.05 * wave, 0.42 + 0.35 * glow, fade]);
        // reflets
        let x = pond.x + ((k as f32 * 2.7 + t * 0.7).sin()) * half * 0.7;
        list.rect(white, Vec2::new(x, pond.y + y).round(), Vec2::new((half * 0.16).max(2.0), 1.0), [0.9, 1.0, 1.0, (0.25 + 0.4 * wave) * fade]);
    }
    // la Grande Fee sort de l'eau, dans une lumiere blanche
    let up = ease((t - 1.5) / 1.1);
    let feet = pond - Vec2::new(0.0, 9.0);
    let tall = if small { 1.0 } else { 3.0 };
    let body = feet - Vec2::new(0.0, 25.0 * tall);
    if up > 0.0 {
        halo(list, ctx, body, Vec2::new((view.x * 0.34).min(240.0), view.y * 0.36), rgb(170, 205, 255), 0.55 * up * fade);
    }
    // buissons de la source, ronds dans l'eau, bulles qui montent
    for (i, (x, y)) in [(-1.12, -18.0), (-1.0, 6.0), (-0.86, -30.0), (0.90, -29.0), (1.05, -8.0), (1.16, 10.0)].into_iter().enumerate() {
        put(list, ctx, if i % 3 == 1 { "prop_bush_pride" } else { "prop_bush" }, pond + Vec2::new(x * r.x, y), sc, i as f32 * 0.2, fade);
    }
    sprinkle(list, ctx, "fx_rain_splash", pond - Vec2::new(r.x * 0.7, r.y * 0.6), Vec2::new(r.x * 1.4, r.y * 1.2), t, 9, 2.0, fade);
    motes(list, ctx, pond - Vec2::new(r.x * 0.85, 10.0), Vec2::new(r.x * 1.7, 24.0), t, 44, 40.0, glow * fade, |k| if k % 3 == 0 { rgb(255, 205, 240) } else { rgb(190, 235, 255) });
    let ring = |k: usize| t * 0.85 + k as f32 / 8.0 * TAU;
    // les petites arrivent des bords et tournent autour du bassin : la moitie du tour derriere elle, l'autre devant
    let come = ease((t - 0.5) / 1.6);
    let orbit = |k: usize| {
        let an = ring(k);
        let far = 1.0 + (1.0 - come) * 2.2;
        body + Vec2::new(an.cos() * (view.x * 0.36).min(235.0) * far, 24.0 + an.sin() * 40.0 + (t * 3.0 + k as f32).sin() * 5.0 - 26.0 * (1.0 - come))
    };
    let tiny = |list: &mut DrawList, front: bool| {
        let Some(f) = ctx.atlas.find("fairy", "0") else { return };
        for k in (0..8).filter(|&k| (ring(k).sin() >= 0.0) == front) {
            let at = orbit(k);
            list.set(Space::Ui, Blend::Add);
            for s in 0..9u32 {
                let ph = (t * 0.8 + s as f32 / 9.0).fract();
                // trainee de paillettes, la ou elle etait
                let back = ring(k) - ph * 0.55;
                let q = Vec2::new(body.x + back.cos() * (at.x - body.x) / ring(k).cos().abs().max(0.05) * ring(k).cos().signum(), at.y + ph * 26.0);
                let q = if (q.x - at.x).abs() > 60.0 { at + Vec2::new(0.0, ph * 26.0) } else { q };
                let q = q + Vec2::new((hash(s + k as u32 * 9) - 0.5) * 10.0, 0.0);
                list.rect(white, q.round(), Vec2::splat(if s % 3 == 0 { 2.0 } else { 1.0 }), with_alpha(WHITE, (1.0 - ph) * fade));
            }
            list.set(Space::Ui, Blend::Alpha);
            let near = 0.75 + 0.25 * ring(k).sin();
            list.frame(ctx.atlas.frame(f, t + k as f32 * 0.13), at.round(), &Params::default().scale(Vec2::splat(sc * near)).flip(ring(k).sin() > 0.0).color([1.0, 1.0, 1.0, fade]));
        }
    };
    tiny(list, false);
    if let Some(f) = ctx.atlas.find("offering_fairy", "0").filter(|_| up > 0.0) {
        let y = body.y + 26.0 * (1.0 - up) + (t * 2.0).sin() * 2.0;
        list.frame(ctx.atlas.frame(f, t), Vec2::new(body.x, y).round(), &Params::default().scale(Vec2::splat(tall)).color([1.0, 1.0, 1.0, up * fade]));
    }
    // le personnage du defi s'avance jusque devant le bassin, puis se tourne vers nous quand elle le benit
    let spot = Vec2::new(base.x, base.y + 18.0);
    let u = ((t - 0.15) / 1.5).clamp(0.0, 1.0);
    let at = Vec2::new(-30.0 + (spot.x + 30.0) * u, spot.y);
    let hop = if since > 0.0 { ((since * 5.0).sin().abs() * 7.0 * (1.0 - since / 2.0).max(0.0)).round() } else { 0.0 };
    shade(list, ctx, shadow, at, sc, fade);
    match (p.runner, p.face) {
        (Some((a, flip)), _) if u < 1.0 => hero(list, ctx, a, flip, at, sc, t * 1.3, fade),
        (_, Some(a)) => hero(list, ctx, a, false, at - Vec2::new(0.0, hop), sc, if since > 0.0 { t } else { 0.0 }, fade),
        (Some((a, flip)), None) => hero(list, ctx, a, flip, at, sc, 0.0, fade),
        _ => {}
    }
    tiny(list, true);
    // petales, et les coeurs qu'elle seme en benissant
    fall(list, ctx, "fx_bush_pride", base.y + 20.0, t, 7, 34.0, 1.0, 0.8 * fade);
    if since > 0.0 {
        fall(list, ctx, "heart_small", base.y - 30.0, since, 12, -44.0, 2.0, fade);
    }
    // neige de paillettes blanches : fine partout, puis plus dense quand elle benit le joueur
    list.set(Space::Ui, Blend::Add);
    for k in 0..240u32 {
        let born = if k < 50 { 0.3 } else { BLESS };
        if t < born {
            continue;
        }
        let (a, b, c) = (hash(k * 3 + 400), hash(k * 3 + 401), hash(k * 3 + 402));
        let y = (t - born) * (16.0 + 26.0 * b) - 10.0 - if k < 50 { 0.0 } else { a * view.y * 0.6 } + if k < 50 { a * view.y } else { 0.0 };
        if y < -8.0 {
            continue;
        }
        let q = Vec2::new(c * view.x + (t * (0.6 + a) + b * TAU).sin() * 18.0, y.rem_euclid(view.y + 16.0) - 8.0);
        let tw = (t * (3.0 + 4.0 * a) + k as f32).sin().max(0.0);
        let c = with_alpha(if k % 5 == 0 { rgb(255, 220, 245) } else { WHITE }, (0.25 + 0.75 * tw) * fade);
        list.rect(white, q.round(), Vec2::splat(if k % 9 == 0 { 3.0 } else if k % 3 == 0 { 2.0 } else { 1.0 }), c);
    }
    // benediction : la lumiere eclate autour de lui
    sprinkle(list, ctx, "fx_twinkle", Vec2::ZERO, view, t, 14, 2.0, 0.8 * fade);
    if since > 0.0 {
        fling(list, ctx, spot - Vec2::new(0.0, 24.0), since, 100, Vec2::new(300.0, 250.0), p.seed % 500, fade, |k| if k % 4 == 0 { rgb(255, 205, 240) } else { WHITE });
        list.set(Space::Ui, Blend::Add);
        let f = (1.0 - since / 0.35).max(0.0);
        list.rect(white, Vec2::ZERO, view, [0.8, 0.9, 1.0, 0.45 * f * f * fade]);
    }
    list.set(Space::Ui, Blend::Alpha);
}
