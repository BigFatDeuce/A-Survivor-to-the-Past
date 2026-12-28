//! 1.5.0 : Magikarp, « un cadeau d'une valeur inestimable ». Offert par la fee a ceux qui jouaient avant la 1.5.0
//! (`Profile::carp_due`), ou achete un million de rubis a la boutique. Dans les deux cas : la scene de deblocage
//! d'un personnage, en grand, avec sa presentation parlee (`magikarp.ogg`).
use crate::hud::{frame_rect, text, wrap, GOLD};
use crate::lang::Lang;
use crate::menus::{spark};
use assetkit::meta::Frame;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use std::f32::consts::{PI, TAU};

/// Fichier du personnage (`data/characters/magikarp.ron`).
pub const ID: &str = "magikarp";

/// Il tombe du ciel, touche le sol, puis la voix le presente (11,8 s).
const FALL: f32 = 0.7;
const LAND: f32 = 1.25;
pub const VOICE: f32 = 1.7;
/// A partir d'ici un appui passe la scene (les appuis de la boite de dialogue ou de l'achat sont derriere).
pub const READY: f32 = 3.0;
/// Un bond toutes les `HOP` secondes.
const HOP: f32 = 0.62;

const SOFT: [f32; 4] = rgb(210, 210, 236);
const WATER: [f32; 4] = [0.45, 0.8, 1.0, 1.0];

/// Effets a jouer entre `t0` (exclu) et `t1` (inclus) ; la voix part a `VOICE` (`Audio::play_jingle`).
pub fn sounds(t0: f32, t1: f32) -> impl Iterator<Item = &'static str> {
    [(0.05, "offering_glow"), (LAND, "offering_splash"), (LAND + 0.05, "offering_reward")].into_iter().filter(move |s| t0 < s.0 && s.0 <= t1).map(|s| s.1)
}

/// `gift` : offert par la fee (sinon achete) ; `price` : son prix a la boutique ; `stats` : ses bonus et malus.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &Frame, t: f32, gift: bool, price: u64, stats: &str) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let main = atlas.font("main");
    let cx = (view.x * 0.5).round();
    list.set(Space::Ui, Blend::Alpha);
    // couleurs en espace lineaire
    list.rect(white, Vec2::ZERO, view, [0.002, 0.005, 0.022, 1.0]);
    // fond marin : plus clair vers le bas, des bulles qui montent
    for k in 0..12 {
        let h = (view.y / 12.0).ceil();
        list.rect(white, Vec2::new(0.0, k as f32 * h), Vec2::new(view.x, h), [0.0, 0.06, 0.14, 0.05 * k as f32]);
    }
    for k in 0..36 {
        let (x, v) = ((k as f32 * 0.618).fract(), 0.06 + (k as f32 * 0.377).fract() * 0.1);
        let y = 1.0 - (t * v + (k as f32 * 0.283).fract()).fract() * 1.1;
        let p = Vec2::new(x * view.x + (t * 1.5 + k as f32).sin() * 4.0, y * view.y).round();
        let s = 2.0 + (k % 3) as f32;
        frame_rect(list, white, p, Vec2::splat(s + 1.0), with_alpha(WATER, 0.28));
    }
    // bandeau du bas, comme une boite de dialogue : portrait, nom, valeur, description
    let w = (view.x - 24.0).min(460.0).round();
    let tw = w - 72.0;
    let about = format!("{}\n{stats}\n{}", lang.get(&format!("char.{ID}.desc")), lang.get("ui.carp.portrait"));
    let lines: Vec<String> = about.lines().flat_map(|l| wrap(main, l, tw, 1.0)).collect();
    let bh = (14.0 + crate::hud::LINE * (lines.len() + 2) as f32).max(60.0);
    let bp = Vec2::new(((view.x - w) * 0.5).round(), (view.y - bh - 28.0).round());
    // sol : Magikarp fretille entre le titre et le bandeau
    let foot = Vec2::new(cx, bp.y - 18.0);
    let sc = ((foot.y - 62.0) / 34.0).floor().clamp(2.0, 5.0);
    let lit = ((t - 0.1) / 0.5).clamp(0.0, 1.0);
    let landed = t >= LAND;
    // colonne de lumiere sur le point de chute
    list.set(Space::Ui, Blend::Add);
    let k = if landed { 0.35 } else { 1.0 };
    for s in 1..=9 {
        let (bw, a) = ((s as f32 * 3.6 * sc * lit).round(), 0.055);
        list.rect(white, Vec2::new((cx - bw * 0.5).round(), 0.0), Vec2::new(bw, foot.y), [1.0, 0.85, 0.4, a * k * lit]);
    }
    // flaque de lumiere au sol
    for s in 0..7 {
        let r = (1.0 - ((s as f32 - 3.0) / 3.6).powi(2)).sqrt() * 24.0 * sc * lit;
        list.rect(white, Vec2::new((cx - r).round(), foot.y + (s as f32 - 3.0) * sc * 0.75), Vec2::new((r * 2.0).round(), (sc * 0.75).ceil()), [1.0, 0.85, 0.4, 0.22 * k * lit]);
    }
    if landed {
        // il retombe dans une gerbe d'eau ; bulles et ronds dans la flaque de lumiere
        let (since, box_) = (t - LAND, Vec2::new(30.0 * sc, 16.0 * sc));
        crate::flourish::sprinkle(list, ctx, "fx_rain_splash", foot - Vec2::new(22.0 * sc, 3.0 * sc), Vec2::new(44.0 * sc, 5.0 * sc), t, 7, 2.0, 0.9);
        crate::flourish::motes(list, ctx, foot - Vec2::new(box_.x, 12.0 * sc), Vec2::new(box_.x * 2.0, 12.0 * sc), since, 40, 9.0 * sc, 0.9, |k| if k % 3 == 0 { WHITE } else if k % 3 == 1 { GOLD } else { WATER });
        crate::flourish::fling(list, ctx, foot, since, 90, Vec2::new(66.0 * sc, 62.0 * sc), 5, 1.0, |k| if k % 4 == 0 { WHITE } else { WATER });
        list.set(Space::Ui, Blend::Add);
        // etincelles qui montent
        for k in 0..14 {
            let ph = (t * 0.45 + k as f32 / 14.0).fract();
            let x = ((k as f32 * 2.7).sin() * 26.0 * sc).round();
            spark(list, white, foot + Vec2::new(x, -ph * 40.0 * sc), 2.0, with_alpha(GOLD, (1.0 - ph) * 0.9));
        }
        // onde du choc
        let v = (t - LAND) / 0.6;
        if v < 1.0 {
            for s in 0..48 {
                let an = s as f32 / 48.0 * TAU;
                spark(list, white, foot + Vec2::new(an.cos(), an.sin() * 0.35) * (v * view.x * 0.4), 3.0, with_alpha(WHITE, 1.0 - v));
            }
        }
    }
    list.set(Space::Ui, Blend::Alpha);
    // chute, puis bonds sur place ; il change de cote de temps en temps
    if t >= FALL {
        let since = t - LAND;
        let hop = (since.max(0.0) / HOP) as u32;
        let ph = (since.max(0.0) / HOP).fract();
        let up = if landed { (PI * ph).sin() * 9.0 * sc } else { (1.0 - ((t - FALL) / (LAND - FALL)).powi(2)) * (foot.y + 40.0 * sc) };
        let (anim, flip) = [("walk_down", false), ("walk_side", false), ("walk_down", false), ("walk_side_flip", true)][(hop / 3 % 4) as usize];
        let flat = 22.0 * sc * (1.0 - up / (40.0 * sc)).clamp(0.3, 1.0);
        list.rect(white, (foot - Vec2::new(flat * 0.5, 2.0)).round(), Vec2::new(flat.round(), 4.0), [0.0, 0.0, 0.0, 0.5]);
        // eclaboussures a chaque retombee
        if landed && ph < 0.55 {
            let u = ph / 0.55;
            for s in 0..10u32 {
                let side = if s % 2 == 0 { 1.0 } else { -1.0 };
                let v = 8.0 + ((s * 7 + hop * 3) % 11) as f32 * 1.6;
                let p = foot + Vec2::new(side * (6.0 + u * v), -u * (26.0 - v * 0.5) + u * u * 26.0) * sc * 0.8;
                list.rect(white, p.round(), Vec2::splat((sc * 0.8).round().max(2.0)), with_alpha(if s % 3 == 0 { WHITE } else { WATER }, 1.0 - u));
            }
        }
        if let Some(a) = atlas.find(ID, anim) {
            // ecrase a l'atterrissage
            let sq = if landed { (1.0 - ph / 0.18).max(0.0) * 0.22 } else { 0.0 };
            list.frame(atlas.frame(a, t), (foot - Vec2::new(0.0, up)).round(), &Params::default().scale(Vec2::new(sc * (1.0 + sq), sc * (1.0 - sq))).flip(flip));
        }
    }
    if landed {
        let big = crate::hud::title_scale(main, lang.get("ui.carp.title"), view.x, 2.0);
        let ts = if t < LAND + 0.1 { big + 1.0 } else { big };
        text(list, main, &crate::hud::hl(lang.get("ui.carp.title")), Vec2::new(cx, 14.0), ts, WHITE, Align::Center);
        let a = ((t - LAND - 0.2) / 0.3).clamp(0.0, 1.0);
        list.rect(white, bp, Vec2::new(w, bh), [0.02, 0.02, 0.1, 0.94 * a]);
        frame_rect(list, white, bp, Vec2::new(w, bh), with_alpha(WHITE, a));
        frame_rect(list, white, bp + Vec2::splat(2.0), Vec2::new(w, bh) - Vec2::splat(4.0), with_alpha(rgb(110, 130, 220), a));
        let fp = bp + Vec2::new(10.0, ((bh - 40.0) * 0.5).round());
        if let Some(f) = atlas.find("magikarp_face", "0") {
            list.frame(atlas.frame(f, 0.0), fp + Vec2::splat(20.0), &Params::default().color(with_alpha(WHITE, a)));
        }
        frame_rect(list, white, fp - Vec2::splat(1.0), Vec2::splat(42.0), with_alpha(GOLD, a));
        let x = bp.x + 62.0;
        let mut y = bp.y + 8.0;
        text(list, main, &crate::chars::name(lang, ID), Vec2::new(x, y), 1.0, with_alpha(GOLD, a), Align::Left);
        y += crate::hud::LINE;
        let value = lang.get(if gift { "ui.carp.gift" } else { "ui.carp.bought" }).replace("{n}", &crate::hud::hl(&crate::scores::fmt_score(price)));
        text(list, main, &value, Vec2::new(x, y), 1.0, with_alpha(WHITE, a), Align::Left);
        for l in &lines {
            y += crate::hud::LINE;
            text(list, main, l, Vec2::new(x, y), 1.0, with_alpha(SOFT, a), Align::Left);
        }
    }
    if t >= READY && (t * 2.0).fract() < 0.7 {
        text(list, main, lang.get("ui.continue"), Vec2::new(cx, view.y - 18.0), 1.0, SOFT, Align::Center);
    }
    // eclair blanc : ouverture de la scene, puis le choc
    let flash = if t < 0.25 { 1.0 - t / 0.25 } else if landed { 1.0 - (t - LAND) / 0.35 } else { 0.0 };
    if flash > 0.0 {
        list.rect(white, Vec2::ZERO, view, with_alpha(WHITE, flash * 0.85));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::Profile;

    #[test]
    fn each_sound_once() {
        let n: usize = (0..600).map(|k| sounds(k as f32 / 60.0, (k + 1) as f32 / 60.0).count()).sum();
        assert_eq!(n, 3);
    }

    #[test]
    fn offered_once_to_players_from_before() {
        // sauvegarde d'avant : le champ `born` n'existait pas
        let mut old: Profile = ron::from_str("(version: 5, rupees: 10)").unwrap();
        assert!(!old.carp_due(), "jamais joue");
        old.totals.runs = 1;
        assert!(old.carp_due());
        assert_eq!(old.avatars(), crate::players::CARP_AVATAR);
        old.take_carp();
        assert!(old.avatar == crate::players::CARP_AVATAR && old.avatars() == crate::players::AVATAR_COUNT);
        assert!(!old.carp_due() && old.chars_bought.contains(ID) && old.new_chars.contains(ID));
        // un code d'export relu garde la trace du cadeau
        assert!(!Profile::import_code(&old.export_code()).unwrap().carp_due());

        // nouveau joueur : rien, meme apres des parties
        let mut new = Profile::new();
        new.totals.runs = 50;
        assert!(!new.carp_due() && !Profile::import_code(&new.export_code()).unwrap().carp_due());
        // il relie son ancienne sauvegarde en ligne : c'est bien un ancien joueur
        let mut before: Profile = ron::from_str("(version: 5)").unwrap();
        before.totals.runs = 3;
        new.merge(&before);
        assert!(new.carp_due());
        // cadeau deja recu sur l'autre appareil
        new.merge(&old);
        assert!(!new.carp_due() && new.chars_bought.contains(ID));
    }
}
