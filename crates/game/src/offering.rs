//! 1.1.5 : offrande a la Grande Fee pour un cadre dore du classement. Link jette ses rubis rouges dans le
//! bassin de la Cascade des Voeux, la Grande Fee sort de l'eau, Link brandit le cadre et le pseudo encadre
//! s'affiche. Ne se passe pas : il faut un appui, une fois la scene finie, pour revenir a la boutique.
use crate::hud::{name_frame, text, GOLD};
use crate::lang::Lang;
use assetkit::meta::Frame;
use engine::app::Ctx;
use engine::draw::{with_alpha, Align, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;

/// Rubis jetes, a ce rythme, chacun en vol pendant `FLIGHT`.
const THROWS: usize = 20;
const THROW_AT: f32 = 1.3;
const GAP: f32 = 0.11;
const FLIGHT: f32 = 0.45;
/// Le bassin s'illumine, la fee monte, Link se retourne et brandit le cadre, le bandeau arrive.
const GLOW: f32 = 3.7;
const FAIRY: f32 = 4.1;
const REWARD: f32 = 5.5;
const BANNER: f32 = 5.9;
/// A partir d'ici un appui ramene a la boutique.
pub const READY: f32 = 6.8;

/// Salle du bassin (sprite centre) : le bassin et les pieds de Link, par rapport au centre de la salle.
const POND: (Vec2, Vec2) = (Vec2::new(-24.0, -70.0), Vec2::new(24.0, -14.0));
const LINK: Vec2 = Vec2::new(1.0, 20.0);

fn pond_mid() -> Vec2 {
    (POND.0 + POND.1) * 0.5
}

fn ease(x: f32) -> f32 {
    0.5 - 0.5 * (std::f32::consts::PI * x.clamp(0.0, 1.0)).cos()
}

fn hash(n: u32) -> f32 {
    let x = (n as f32 * 12.9898).sin() * 43758.547;
    x - x.floor()
}

/// Point d'arrivee du rubis `k` dans le bassin.
fn target(k: usize) -> Vec2 {
    pond_mid() + Vec2::new((hash(k as u32 * 2) - 0.5) * 40.0, (hash(k as u32 * 2 + 1) - 0.5) * 30.0)
}

/// Sons a jouer entre `t0` (exclu) et `t1` (inclus) : (evenement, hauteur). Les rubis montent la gamme.
pub fn sounds(t0: f32, t1: f32) -> Vec<(&'static str, f32)> {
    let mut out = Vec::new();
    let mut at = |t: f32, s: &'static str, pitch: f32| {
        if t0 < t && t <= t1 {
            out.push((s, pitch));
        }
    };
    for k in 0..THROWS {
        let t = THROW_AT + k as f32 * GAP;
        at(t, "offering_throw", 1.0);
        at(t + FLIGHT, "rupee", 1.0 + k as f32 * 0.025);
        at(t + FLIGHT + 0.02, "offering_splash", 1.0);
    }
    at(GLOW + 0.2, "offering_glow", 1.0);
    at(FAIRY + 0.2, "offering_fairy", 1.0);
    at(FAIRY + 0.5, "offering_fairy", 1.15);
    at(REWARD + 0.1, "offering_reward", 1.0);
    out
}

/// `name` : pseudo deja mis en forme (`shop::titled_name`, donc avec son cadre) ; `title` : nom du cadre ;
/// `before` : rubis rouges avant l'achat, `price` : prix du cadre.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &Frame, name: &str, title: &str, tier: u32, t: f32, before: u64, price: u64) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let main = atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    // couleur du rocher autour de la salle (40, 32, 32) ; les aplats sont en espace lineaire
    list.rect(white, Vec2::ZERO, view, [0.0212, 0.0137, 0.0137, 1.0]);
    // camera : toute la salle, puis zoom sur Link et le bassin ; recule quand la fee monte, puis encore pour
    // montrer la fee, Link et son cadre au-dessus du bandeau
    let base = (view.y / 224.0).max(1.0);
    let end = ease((t - REWARD + 0.2) / 0.6);
    let zoom = base * (1.0 + ease((t - 0.2) / 1.2) - 0.2 * ease((t - GLOW) / 0.6) - 0.45 * end);
    let pm = pond_mid();
    let cy = pm.y + (LINK.y - 20.0 - pm.y) * 0.55 - 14.0 * ease((t - GLOW) / 0.6);
    let cam = Vec2::new(pm.x, cy + (-8.0 - cy) * end);
    let at = |w: Vec2| (view * 0.5 + (w - cam) * zoom).round();
    let px = |list: &mut DrawList, w: Vec2, c: [f32; 4]| list.rect(white, at(w), Vec2::splat(zoom.round().max(1.0)), c);
    let sc = Params::default().scale(Vec2::splat(zoom));
    if let Some(room) = atlas.find("offering_room", "0") {
        list.frame(atlas.frame(room, 0.0), at(Vec2::ZERO), &sc);
    }
    // bassin qui brille quand la fee arrive
    if t > GLOW {
        let g = ease((t - GLOW) / 0.6) * (0.6 + 0.4 * (t * 9.0).sin());
        list.rect(white, at(POND.0), (POND.1 - POND.0) * zoom, [0.8, 0.95, 1.0, 0.45 * g]);
    }
    // ronds dans l'eau et gouttes
    for k in 0..THROWS {
        let u = t - (THROW_AT + k as f32 * GAP + FLIGHT);
        if !(0.0..0.6).contains(&u) {
            continue;
        }
        let p = target(k);
        let r = 2.0 + u * 12.0;
        let a = 1.0 - u / 0.6;
        for j in 0..14 {
            let an = j as f32 / 14.0 * std::f32::consts::TAU;
            px(list, p + Vec2::new(an.cos() * r, an.sin() * r * 0.5), [0.9, 0.98, 1.0, a]);
        }
        if u < 0.25 {
            for j in 0..4 {
                let an = j as f32 * std::f32::consts::FRAC_PI_2 + 0.6;
                px(list, p + Vec2::new(an.cos() * u * 30.0, -2.0 - u * 30.0 + u * u * 90.0), WHITE);
            }
        }
    }
    // la Grande Fee sort de l'eau
    if t > FAIRY {
        if let Some(f) = atlas.find("offering_fairy", "0") {
            let u = ease((t - FAIRY) / 1.0);
            let y = pm.y + 10.0 - 34.0 * u + 2.0 * (t * 3.0).sin();
            list.frame(atlas.frame(f, t), at(Vec2::new(pm.x, y)), &sc.color(with_alpha(WHITE, u)));
        }
    }
    // etincelles : du bassin pendant que la fee monte, puis en pluie sur Link
    for k in 0..40u32 {
        let born = FAIRY + k as f32 * 0.05;
        let age = t - born;
        if !(0.0..0.9).contains(&age) {
            continue;
        }
        let (from, v) = if born < REWARD - 0.3 {
            (pm + Vec2::new((hash(k * 5) - 0.5) * 44.0, (hash(k * 5 + 1) - 0.5) * 20.0), -14.0 - hash(k * 5 + 2) * 16.0)
        } else {
            (LINK + Vec2::new((hash(k * 5) - 0.5) * 32.0, -50.0), 20.0 + hash(k * 5 + 2) * 20.0)
        };
        let p = from + Vec2::new(0.0, v * age);
        let c = if ((age * 12.0) as i32) % 2 == 0 { WHITE } else { [1.0, 1.0, 0.8, 1.0] };
        px(list, p, c);
        if age < 0.5 {
            for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                px(list, p + d, c);
            }
        }
    }
    // Link : monte vers le bassin, saute un peu a chaque lancer, puis se retourne et brandit le cadre
    let throwing = (0..THROWS).any(|k| (0.0..0.08).contains(&(t - THROW_AT - k as f32 * GAP)));
    let (anim, y) = if t < 1.1 {
        ("back", LINK.y + 26.0 * (1.0 - ease(t / 1.1)))
    } else if t < REWARD - 0.1 {
        ("back", LINK.y - if throwing { 2.0 } else { 0.0 })
    } else {
        ("front", LINK.y - if t < REWARD + 0.3 && ((t * 6.0) as i32) % 2 == 0 { 2.0 } else { 0.0 })
    };
    let mut link_h = 22.0;
    if let Some(l) = atlas.find("offering_link", anim) {
        let f = atlas.frame(l, 0.0);
        link_h = f.h as f32;
        list.frame(f, at(Vec2::new(LINK.x, y)), &sc);
    }
    // rubis en vol
    if let Some(r) = atlas.find("rupee_red", "0") {
        for k in 0..THROWS {
            let u = (t - THROW_AT - k as f32 * GAP) / FLIGHT;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let from = LINK - Vec2::new(0.0, 22.0);
            let p = from + (target(k) - from) * u - Vec2::new(0.0, 34.0 * (std::f32::consts::PI * u).sin() - 7.0);
            list.frame(atlas.frame(r, t + k as f32 * 0.1), at(p), &sc);
        }
    }
    // le petit cadre dore brandi au-dessus de la tete
    if t > REWARD {
        let u = ease((t - REWARD) / 0.3);
        let c = at(Vec2::new(LINK.x - 7.0, y - link_h - 12.0 - 4.0 * u));
        let s = zoom.round().max(1.0);
        name_frame(list, white, c.x + 3.0 * s, c.x + 11.0 * s, c.y + s, 7.0 * s, tier, t, u, s);
    }
    // compteur de rubis rouges qui se vide pendant les lancers
    let paid = price as f64 * ease((t - THROW_AT) / (THROWS as f32 * GAP + FLIGHT)) as f64;
    let left = before.saturating_sub(paid.round() as u64);
    let ui = (view.y / 240.0).floor().max(1.0);
    // rubis (ancre en bas, 14 px de haut) centre sur les chiffres, a la meme echelle
    let (ink, ink_h) = engine::draw::ink_band(main, ui * 2.0, false);
    if let Some(r) = atlas.find("rupee_red", "0") {
        let y = (8.0 * ui + ink + ink_h * 0.5 + 7.0 * ui * 2.0).round();
        list.frame(atlas.frame(r, t), Vec2::new(14.0 * ui, y), &Params::default().scale(Vec2::splat(ui * 2.0)));
    }
    text(list, main, &crate::scores::fmt_score(left), Vec2::new(24.0 * ui, 8.0 * ui), ui * 2.0, [1.0, 0.45, 0.45, 1.0], Align::Left);
    if paid >= 1.0 && t < GLOW {
        text(list, main, &format!("- {}", crate::scores::fmt_score(paid.round() as u64)), Vec2::new(24.0 * ui, 34.0 * ui), ui, [1.0, 0.85, 0.85, 1.0], Align::Left);
    }
    // bandeau : le pseudo dans son cadre, puis ce qu'il devient
    if t > BANNER {
        let a = ease((t - BANNER) / 0.4);
        // le cadre du pseudo (en grand) va de 2 a 48 px sous le haut du bandeau ; puis 2 lignes de 14 px et une marge
        let h = 90.0 * ui;
        let top = view.y - h;
        list.rect(white, Vec2::new(0.0, top), Vec2::new(view.x, h), [0.0, 0.0, 0.16, 0.82 * a]);
        text(list, main, name, Vec2::new(view.x * 0.5, top + 13.0 * ui), ui * 2.0, with_alpha(WHITE, a), Align::Center);
        let msg = lang.get("ui.offering_done").replace("{s}", &crate::hud::hl(title));
        text(list, main, &msg, Vec2::new(view.x * 0.5, top + 53.0 * ui), ui, with_alpha(GOLD, a), Align::Center);
        if t > READY && ((t - READY) * 2.0).fract() < 0.7 {
            text(list, main, lang.get("credits.hint_end"), Vec2::new(view.x * 0.5, top + 68.0 * ui), ui, [0.8, 0.8, 0.9, 1.0], Align::Center);
        }
    }
    // fondu d'entree (depuis la boutique)
    if t < 0.35 {
        list.rect(white, Vec2::ZERO, view, with_alpha(WHITE, 1.0 - t / 0.35));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_sound_once() {
        // decoupe du temps en petites tranches : chaque son tombe une seule fois
        let mut all = Vec::new();
        let mut t = 0.0;
        while t < READY {
            all.extend(sounds(t, t + 1.0 / 60.0));
            t += 1.0 / 60.0;
        }
        assert_eq!(all.len(), sounds(-1.0, 100.0).len());
        assert_eq!(all.iter().filter(|s| s.0 == "offering_splash").count(), THROWS);
    }
}
