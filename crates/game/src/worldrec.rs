//! Record du monde battu (1.5.0) : scene plein ecran quand le serveur repond que la partie envoyee passe devant toutes les
//! autres (stage, Boss Rush ou defi du jour). La Triforce se forme, feux d'artifice et papillotes aux couleurs d'A Link to
//! the Past ; de toutes les couleurs pour la Pyramid of WTF?.
use crate::hud::{text, GOLD};
use crate::lang::Lang;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use std::f32::consts::TAU;

/// Record a feter.
#[derive(Clone, Debug, Default)]
pub struct Rec {
    /// Points ou temps, deja ecrits.
    pub value: String,
    /// Stage (et « Defi du jour »), puis le ou les joueurs.
    pub place: String,
    pub who: String,
    pub wtf: bool,
    /// 1.6.1 : rubis rouges gagnes (le record d'un autre est battu) ; 0 : la scene seule.
    pub rupees: u64,
}

/// La Triforce est formee ; ensuite un appui ferme la scene (`READY`).
const SET: f32 = 1.1;
pub const READY: f32 = SET + 1.4;
/// Rubis gagnes : ils jaillissent de la Triforce a partir de `PAY`, un tous les `EACH`, volent `FLY` s jusqu'au personnage.
const PAY: f32 = SET + 1.1;
const GEMS: u32 = 72;
const EACH: f32 = 0.036;
const FLY: f32 = 1.1;

/// Tous les rubis sont arrives (un appui avant y amene) ; sans rubis, `READY`.
pub fn done(r: &Rec) -> f32 {
    if r.rupees > 0 { PAY + GEMS as f32 * EACH + FLY + 0.2 } else { READY }
}

/// Rubis arrives a l'instant `t`.
fn paid(t: f32) -> u32 {
    ((t - PAY - FLY) / EACH).clamp(0.0, GEMS as f32) as u32
}
/// Fusees par seconde.
const BURSTS: f32 = 2.6;

/// Couleur de l'arc-en-ciel (`h` : tours).
pub fn rainbow(h: f32) -> Color {
    let c = |o: f32| (0.5 + 0.5 * ((h + o) * TAU).cos()).clamp(0.0, 1.0).powf(0.7);
    [c(0.0), c(0.667), c(0.333), 1.0]
}

/// Or de la Triforce, rubis vert, bleu et rouge.
const HYRULE: [Color; 4] = [rgb(255, 214, 80), rgb(88, 208, 96), rgb(88, 144, 255), rgb(240, 84, 68)];

fn color(wtf: bool, k: u32) -> Color {
    if wtf { rainbow(k as f32 * 0.137) } else { HYRULE[[0, 1, 0, 2, 0, 3][k as usize % 6]] }
}

pub fn hash(x: u32) -> f32 {
    let mut v = x.wrapping_mul(2_654_435_761) ^ 0x51ab_37c9;
    v ^= v >> 15;
    v = v.wrapping_mul(2_246_822_519);
    v ^= v >> 13;
    (v & 0xffff) as f32 / 65536.0
}

fn burst_index(t: f32) -> u32 {
    ((t - SET).max(0.0) * BURSTS) as u32
}

/// Sons entre deux instants : (son, volume, hauteur).
pub fn sounds(r: &Rec, t0: f32, t1: f32) -> Vec<(&'static str, f32, f32)> {
    let hit = |at: f32| t0 <= at && t1 > at;
    let mut v = Vec::new();
    if hit(0.0) {
        v.push(("roll_energy", 0.9, 1.0));
    }
    if hit(SET) {
        v.extend([("ether", 0.8, 1.0), ("evolution", 1.0, 1.0), ("roll_fanfare", 1.0, 1.0)]);
    }
    // les fusees s'entendent les premieres secondes, puis de moins en moins
    for n in burst_index(t0)..burst_index(t1) {
        v.push(("explosion", 0.3 / (1.0 + n as f32 * 0.12), 1.1 + hash(n + 5) * 0.5));
    }
    if r.rupees > 0 {
        if hit(PAY) {
            v.push(("arrive_twinkle", 0.8, 1.0));
        }
        // un rubis sur trois s'entend, de plus en plus aigu
        let (a, b) = (paid(t0), paid(t1));
        if b / 3 > a / 3 {
            v.push(("rupee", 0.8, 0.9 + 0.7 * b as f32 / GEMS as f32));
        }
        if a < GEMS && b == GEMS {
            v.push(("reward", 1.0, 1.0));
        }
    }
    v
}

/// Fusee eclatee depuis `age` s (0 a `ROCKET`) en `c`.
pub const ROCKET: f32 = 1.1;
pub fn rocket(list: &mut DrawList, white: &assetkit::meta::Frame, c: Vec2, seed: u32, age: f32, col: Color) {
    for j in 0..34 {
        let dir = Vec2::from_angle(j as f32 / 34.0 * TAU + hash(seed) * 3.0);
        let far = (1.0 - (1.0 - age / ROCKET).powi(3)) * (34.0 + 36.0 * hash(seed * 31 + j));
        let p = c + dir * far + Vec2::new(0.0, age * age * 22.0);
        list.rect(white, p.round(), Vec2::splat(if age < 0.5 { 3.0 } else { 2.0 }), with_alpha(if j % 4 == 0 { WHITE } else { col }, 1.0 - age / ROCKET));
    }
}

/// Papillotes qui tombent en tournant (`n` par ecran).
pub fn confetti(list: &mut DrawList, white: &assetkit::meta::Frame, view: Vec2, t: f32, n: u32, color: impl Fn(u32) -> Color) {
    for k in 0..n {
        let (a, b, c) = (hash(k * 3), hash(k * 3 + 1), hash(k * 3 + 2));
        let y = t * (46.0 + 50.0 * b) - 14.0 - a * view.y * 0.8;
        if y < -10.0 {
            continue;
        }
        let y = y.rem_euclid(view.y + 24.0) - 12.0;
        let x = c * view.x + (t * (1.2 + b) + a * TAU).sin() * 14.0;
        let flat = (t * (4.0 + 4.0 * a) + b * TAU).cos().abs().max(0.2);
        let (col, shade) = (color(k), 0.6 + 0.4 * flat);
        list.rect(white, Vec2::new(x, y).round(), Vec2::new(3.0, (5.0 * flat).ceil()), [col[0] * shade, col[1] * shade, col[2] * shade, col[3]]);
    }
}

/// Fete a la Zelda derriere un record (1.5.0, a la place des rayons qui tournaient) : reflets de l'ecran titre eparpilles
/// partout, rubis qui tombent en tournant, fees qui passent en semant de la poussiere. `t` : depuis le record.
pub fn magic(list: &mut DrawList, atlas: &engine::assets::Atlas, view: Vec2, t: f32, wtf: bool) {
    let white = &atlas.white;
    list.set(Space::Ui, Blend::Alpha);
    // rubis : peu nombreux, a des hauteurs et des vitesses differentes
    let rupees = ["rupee_green", "rupee_green", "rupee_blue", "rupee_green", "rupee_red"].map(|s| atlas.find(s, "0"));
    for k in 0..22u32 {
        let (a, b, c) = (hash(k * 3 + 50), hash(k * 3 + 51), hash(k * 3 + 52));
        let y = t * (34.0 + 46.0 * b) - 16.0 - a * view.y;
        if y < -14.0 {
            continue;
        }
        let y = y.rem_euclid(view.y + 32.0) - 16.0;
        // chute de feuille : ecrasement horizontal en pixels entiers (piece qui tourne)
        let turn = (t * (2.5 + 2.0 * a) + b * TAU).cos();
        if let Some(r) = rupees[k as usize % rupees.len()] {
            let col = if wtf { rainbow(k as f32 * 0.09 + t * 0.1) } else { WHITE };
            let at = Vec2::new((k as f32 + c) / 22.0 * view.x + (t * 1.1 + a * TAU).sin() * 6.0, y);
            list.frame(atlas.frame(r, 0.0), at.round(), &Params::default().scale(Vec2::new(turn.abs().max(0.25), 1.0)).color(with_alpha(col, 0.85)));
        }
    }
    // reflets : chacun nait, s'ouvre et s'eteint, puis revient ailleurs
    let glints = ["fx_twinkle", "title_glint", "title_glint_x"].map(|s| atlas.find(s, "0"));
    for k in 0..34u32 {
        let period = 1.1 + 1.3 * hash(k * 11 + 7);
        let u = t / period - hash(k * 11 + 8);
        if u < 0.0 {
            continue;
        }
        let (turn, age) = (u.floor() as u32, u.fract() * period);
        let n = k * 131 + turn * 977;
        if age > 0.8 {
            continue;
        }
        if let Some(g) = glints[n as usize % glints.len()] {
            // colonnes regulieres, hauteur libre : eparpille sans paquet ni vide
            let at = Vec2::new((((k * 13) % 34) as f32 + hash(n)) / 34.0 * view.x, hash(n + 1) * view.y);
            let col = if wtf { rainbow(hash(n + 2)) } else { [WHITE, rgb(255, 232, 150), rgb(170, 215, 255)][n as usize / 3 % 3] };
            list.frame(atlas.frame(g, age), at.round(), &Params::default().scale(Vec2::splat(if n % 5 == 0 { 2.0 } else { 1.0 })).color(col));
        }
    }
    // fees : une boucle paresseuse chacune, poussiere qui retombe derriere
    if let Some(f) = atlas.find("fairy", "0") {
        for k in 0..4u32 {
            let path = |t: f32| {
                let s = t * (0.055 + 0.012 * k as f32) + hash(k + 300);
                let x = s.rem_euclid(1.0) * (view.x + 120.0) - 60.0;
                let x = if k % 2 == 0 { x } else { view.x - x };
                Vec2::new(x, view.y * (0.18 + 0.2 * k as f32) + (t * 1.7 + k as f32 * 2.0).sin() * 16.0 + (t * 4.1).sin() * 4.0)
            };
            let start = (t * 2.0 - k as f32 * 0.4).clamp(0.0, 1.0);
            for j in 1..14u32 {
                // grains fixes dans l'espace : semes tous les 0,07 s
                let i = (t / 0.07).floor() as u32;
                if i < j {
                    break;
                }
                let born = (i - j) as f32 * 0.07;
                let age = t - born;
                let p = path(born) + Vec2::new((hash(i - j + k * 71) - 0.5) * 8.0, 2.0 + age * 14.0);
                let col = if wtf { rainbow(born * 0.6) } else if (i - j).is_multiple_of(2) { rgb(255, 240, 170) } else { rgb(190, 225, 255) };
                list.rect(white, p.round(), Vec2::splat(if age < 0.4 { 2.0 } else { 1.0 }), with_alpha(col, start * (1.0 - age).max(0.0)));
            }
            list.frame(atlas.frame(f, t), path(t).round(), &Params::default().flip(k % 2 == 0).color([1.0, 1.0, 1.0, start]));
        }
    }
    // les textes passent devant
    list.probe_layer();
}

/// Texte centre en `pos.x`, lettre par lettre : elles ondulent, chacune sa couleur (`color` : rang de la lettre).
#[allow(clippy::too_many_arguments)]
pub fn wave_text(list: &mut DrawList, font: &assetkit::meta::Font, s: &str, pos: Vec2, scale: f32, t: f32, alpha: f32, color: impl Fn(f32) -> Color) {
    // controle des ecrans : le texte entier (les lettres qui ondulent se frolent, c'est voulu)
    if list.probe.is_some() {
        list.text_ex(font, s, pos.round(), scale, WHITE, Align::Center, None);
        return;
    }
    let mut x = (pos.x - font.measure(s) as f32 * scale * 0.5).round();
    for (k, ch) in s.chars().enumerate() {
        // meme avance que `text_ex` : sans l'espacement (negatif), le titre s'elargit et part a droite
        x += if k > 0 { font.spacing as f32 * scale } else { 0.0 };
        let c = ch.to_string();
        let hop = ((t * 6.0 - k as f32 * 0.5).sin() * 1.5 * scale).max(0.0);
        list.text_ex(font, &c, Vec2::new(x, pos.y - hop).round(), scale, with_alpha(color(k as f32), alpha), Align::Left, Some([0.0, 0.0, 0.0, 0.8 * alpha]));
        x += font.measure(&c) as f32 * scale;
    }
}

/// Lettres de l'arc-en-ciel, qui avance.
pub fn rainbow_text(list: &mut DrawList, font: &assetkit::meta::Font, s: &str, pos: Vec2, scale: f32, t: f32, alpha: f32) {
    wave_text(list, font, s, pos, scale, t, alpha, |k| rainbow(k * 0.07 - t * 0.6));
}

/// Les rubis gagnes sortent de la Triforce (`from`), contournent les textes et entrent dans le personnage (`to`).
fn payday(list: &mut DrawList, ctx: &Ctx, r: &Rec, from: Vec2, to: Vec2, t: f32) {
    let atlas = &ctx.atlas;
    let gem = atlas.find("rupee_red", "0");
    let sc = if ctx.view.y >= 330.0 { 2.0 } else { 1.0 };
    for k in 0..GEMS {
        let u = (t - PAY - k as f32 * EACH) / FLY;
        let (Some(g), true) = (gem, (0.0..1.0).contains(&u)) else { continue };
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        // courbe a quatre points : lent au depart, avale a l'arrivee
        let far = (ctx.view.x * (0.24 + 0.22 * hash(k * 3 + 400))).max(110.0);
        let p1 = from + Vec2::new(side * far, -30.0 - 50.0 * hash(k * 3 + 401));
        let p2 = Vec2::new(to.x + side * far * 0.9, to.y + 14.0 - 60.0 * hash(k * 3 + 402));
        let path = |u: f32| {
            let u = u * u * (1.6 - 0.6 * u);
            let v = 1.0 - u;
            from * (v * v * v) + p1 * (3.0 * v * v * u) + p2 * (3.0 * v * u * u) + to * (u * u * u)
        };
        for j in 1..5 {
            let q = path((u - 0.018 * j as f32).max(0.0));
            let c = if r.wtf { rainbow(k as f32 * 0.07) } else { rgb(255, 150, 120) };
            list.rect(&atlas.white, q.round(), Vec2::splat(if j < 3 { 2.0 } else { 1.0 }), with_alpha(c, 0.6 - 0.12 * j as f32));
        }
        // pivot en bas du rubis
        let at = path(u) + Vec2::new(0.0, 7.0 * sc);
        let col = if r.wtf { rainbow(k as f32 * 0.07 + t * 0.3) } else { WHITE };
        list.frame(atlas.frame(g, t + hash(k)), at.round(), &Params::default().scale(Vec2::splat(sc)).color(with_alpha(col, (u * 8.0).min(1.0))));
    }
}

/// `hero` : le personnage de la partie, qui court en bas de l'ecran.
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, r: &Rec, hero: Option<AnimId>, t: f32) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    let cx = (view.x * 0.5).round();
    let after = (t - SET).max(0.0);
    let set = t >= SET;
    list.set(Space::Ui, Blend::Alpha);
    // nuit bleue, plus claire vers le bas
    for k in 0..16 {
        let u = k as f32 / 15.0;
        let h = (view.y / 16.0).ceil();
        list.rect(white, Vec2::new(0.0, k as f32 * h), Vec2::new(view.x, h), [0.02 + 0.03 * u, 0.02 + 0.05 * u, 0.09 + 0.13 * u, 1.0]);
    }
    list.probe_layer();
    // de haut en bas : titre, Triforce (aussi grande que la place le permet), valeur, stage, joueur, personnage
    let big = view.y >= 330.0;
    let (title_y, ts_max, hero_k) = if big { (12.0, 3, 2.0) } else { (4.0, 2, 1.0) };
    let line = 17.0 * ts_max as f32;
    let top = title_y + line + 8.0;
    // les rubis gagnes, sous le joueur
    let pay_h = if r.rupees == 0 { 0.0 } else if big { 38.0 } else { 20.0 };
    let below = line + 8.0 + 2.0 * crate::hud::LINE + 26.0 * hero_k + 20.0 + pay_h;
    let k = (((view.y - top - below) / 84.0 * 2.0).floor() * 0.5).clamp(0.5, 2.0);
    let mid = Vec2::new(cx, top + 42.0 * k);

    // etoiles qui scintillent
    for n in 0..60 {
        let p = Vec2::new(hash(n * 5 + 900) * view.x, hash(n * 5 + 901) * view.y * 0.85);
        let a = 0.25 + 0.55 * (t * (1.0 + 2.0 * hash(n + 77)) + n as f32).sin().abs();
        list.rect(white, p.round(), Vec2::splat(if n % 7 == 0 { 2.0 } else { 1.0 }), [0.85, 0.9, 1.0, a]);
    }
    if set {
        magic(list, atlas, view, after, r.wtf);
    }
    crate::title::triforce(list, ctx, mid, (20.0 * k) as i32, after, Some((t / SET).min(1.0)), 1.0);

    // fusees de part et d'autre
    for n in burst_index(t).saturating_sub(4)..burst_index(t) {
        let age = after - (n + 1) as f32 / BURSTS;
        if !(0.0..ROCKET).contains(&age) {
            continue;
        }
        let side = if n % 2 == 0 { hash(n * 7) * 0.26 } else { 0.74 + hash(n * 7) * 0.26 };
        let c = Vec2::new(side * view.x, (0.14 + 0.5 * hash(n * 7 + 1)) * view.y);
        let col = if r.wtf { rainbow(hash(n * 7 + 2)) } else { HYRULE[n as usize % 4] };
        rocket(list, white, c, n, age, col);
    }
    if set && r.wtf {
        confetti(list, white, view, after, 60, |k| color(true, k));
    }

    // saut du personnage, et les rubis qui entrent en lui
    let jump = (t * 5.0).sin().abs() * 9.0;
    let ground = view.y - 10.0;
    if r.rupees > 0 {
        payday(list, ctx, r, mid, Vec2::new(cx, ground - jump - 11.0 * hero_k), t);
    }
    // titre, valeur sous la Triforce, stage et joueur
    let fit = |s: &str, max: u32| (1..=max).rev().map(|k| k as f32).find(|k| main.measure(s) as f32 * k <= view.x - 24.0).unwrap_or(1.0);
    let a = (after / 0.25).min(1.0);
    if set {
        let title = lang.get("ui.rush_world");
        let ts = fit(title, ts_max);
        let at = Vec2::new(cx, title_y);
        if r.wtf {
            rainbow_text(list, main, title, at, ts, t, a);
        } else {
            // un reflet blanc passe sur les lettres d'or
            let shine = (after * 14.0) % 34.0;
            wave_text(list, main, title, at, ts, t, a, |k| {
                let u = (1.0 - (k - shine).abs() / 2.5).max(0.0);
                [GOLD[0] + (1.0 - GOLD[0]) * u, GOLD[1] + (1.0 - GOLD[1]) * u, GOLD[2] + (1.0 - GOLD[2]) * u, 1.0]
            });
        }
        let vs = fit(&r.value, ts_max);
        let pop = (1.0 - (after / 0.2).min(1.0)) * 10.0;
        text(list, main, &r.value, Vec2::new(cx, mid.y + 42.0 * k + 4.0 - pop), vs, with_alpha(if r.wtf { rainbow(t * 0.4) } else { WHITE }, a), Align::Center);
        let y = mid.y + 42.0 * k + 8.0 + line;
        text(list, main, &r.place, Vec2::new(cx, y), 1.0, with_alpha(GOLD, a), Align::Center);
        text(list, main, &r.who, Vec2::new(cx, y + crate::hud::LINE), 1.0, with_alpha(WHITE, a), Align::Center);
        // montant : il monte a chaque rubis recu, puis bondit une fois complet
        let a = ((t - PAY - FLY - EACH) / 0.2).clamp(0.0, 1.0);
        if r.rupees > 0 && a > 0.0 {
            let n = paid(t);
            let after = t - PAY - FLY - GEMS as f32 * EACH;
            let s = format!("+{}", crate::scores::fmt_score(r.rupees * n as u64 / GEMS as u64));
            let ks = if big { 2.0 } else { 1.0 };
            let hop = if (0.0..0.35).contains(&after) { (after / 0.35 * std::f32::consts::PI).sin() * 4.0 * ks } else { 0.0 };
            let glow = (1.0 - after.max(0.0) / 0.8).clamp(0.0, 1.0) * if n == GEMS { 1.0 } else { 0.0 };
            let red = rgb(255, 128, 112);
            let c = if r.wtf { rainbow(t * 0.4) } else { [0, 1, 2, 3].map(|i| red[i] + (WHITE[i] - red[i]) * glow) };
            let py = y + 2.0 * crate::hud::LINE + 2.0;
            let w = text(list, main, &s, Vec2::new(cx, (py - hop).round()), ks, with_alpha(c, a), Align::Center);
            if let Some(g) = atlas.find("rupee_red", "0") {
                for side in [-1.0, 1.0] {
                    let at = Vec2::new(cx + side * (w * 0.5 + 9.0 * ks), py - hop + 15.0 * ks);
                    list.frame(atlas.frame(g, 0.0), at.round(), &Params::default().scale(Vec2::splat(ks)).color([1.0, 1.0, 1.0, a]));
                }
            }
        }
    }
    if let (Some(h), true) = (hero, set) {
        // il grossit un instant a chaque rubis, et luit
        let busy = r.rupees > 0 && t > PAY + FLY && paid(t) < GEMS;
        let gulp = if busy { 1.0 - ((t - PAY - FLY) / (EACH * 3.0)).fract() } else { 0.0 };
        let prm = Params::default().scale(Vec2::splat(hero_k * (1.0 + 0.08 * gulp))).flash([1.0, 0.85, 0.7], 0.35 * gulp);
        list.frame(atlas.frame(h, t), Vec2::new(cx, ground - jump).round(), &prm);
        // tout est la : une gerbe d'eclats
        let since = t - PAY - FLY - GEMS as f32 * EACH;
        if r.rupees > 0 {
            crate::flourish::fling(list, ctx, Vec2::new(cx, ground - 11.0 * hero_k), since, 60, Vec2::new(230.0, 200.0), 77, 1.0, |k| if k % 3 == 0 { WHITE } else if r.wtf { rainbow(k as f32 * 0.07) } else if k % 3 == 1 { rgb(255, 120, 100) } else { GOLD });
        }
    }
    // eclair quand elle se referme
    let hit = t - SET;
    if (0.0..0.4).contains(&hit) {
        list.set(Space::Ui, Blend::Add);
        list.rect(white, Vec2::ZERO, view, [1.0, 0.95, 0.75, 0.8 * (1.0 - hit / 0.4)]);
        list.set(Space::Ui, Blend::Alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use assetkit::meta::{Font, Glyph};

    /// Les lettres qui ondulent sont aux memes places que celles d'un titre ordinaire centre : meme largeur, meme milieu.
    #[test]
    fn wave_text_is_centred() {
        let mut font = Font { line_height: 14, space: 5, spacing: -1, ..Default::default() };
        for (c, w) in [('R', 7), ('e', 6), ('i', 3), ('!', 4)] {
            font.glyphs.insert(c, Glyph { x: w, w, h: 10, ..Default::default() });
        }
        for (s, scale) in [("Rei eR!", 3.0), ("Re", 2.0), ("iiiiiiiiiiiiiiiiiiii !", 1.0)] {
            let xs = |draw: &dyn Fn(&mut DrawList)| {
                let mut l = DrawList::default();
                l.set(Space::Ui, Blend::Alpha);
                draw(&mut l);
                l.instances.iter().map(|i| i.pos[0]).collect::<Vec<_>>()
            };
            let at = Vec2::new(320.0, 12.0);
            // une ombre puis la lettre, a chaque fois : une instance sur deux
            let wavy: Vec<f32> = xs(&|l| wave_text(l, &font, s, at, scale, 0.3, 1.0, |_| WHITE)).into_iter().skip(1).step_by(2).collect();
            let plain = xs(&|l| {
                l.text_ex(&font, s, at, scale, WHITE, Align::Center, None);
            });
            assert_eq!(wavy, plain, "{s}");
        }
    }
}
