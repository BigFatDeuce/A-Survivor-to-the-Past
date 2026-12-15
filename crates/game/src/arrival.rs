//! Arrivee en debut de partie (1.3.0) : l'ecran sort du noir, des etincelles de fee convergent vers le point
//! de depart, l'eclat magique du Mad Batter (A Link to the Past) eclate et le heros se pose ; un bandeau
//! presente le stage, le personnage et son arme. Le monde reste fige ; A / Entree passe la sequence.
use crate::hud::{mid_y, text, GOLD};
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{with_alpha, Align, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;

/// Fin du fondu depuis le noir.
const FADE: f32 = 1.6;
/// Les etincelles tournent en se resserrant.
const SPARK: (f32, f32) = (0.6, 2.0);
/// Eclat magique : le heros apparait dedans.
pub const BURST: f32 = 1.95;
/// Le heros descend et se pose.
const SHOW: f32 = 2.05;
const DROP: f32 = 0.35;
/// Bandeau du stage, du personnage et de l'arme.
const CAPTION: f32 = 2.6;
/// L'arme scintille.
const GLINT: f32 = 4.0;
pub const END: f32 = 4.9;
/// Passer la sequence n'est possible qu'apres ce temps (l'appui sur « Partir ! » ne la saute pas).
pub const SKIP_AFTER: f32 = 0.5;

/// Bruitages : un a la fois, du plus discret au plus fort.
pub const SOUNDS: [(f32, &str); 4] = [(0.6, "arrive_twinkle"), (1.3, "arrive_fairy"), (BURST, "arrive_burst"), (GLINT, "arrive_weapon")];

/// Bruitages a jouer entre `t` et `t2`.
pub fn sounds(t: f32, t2: f32) -> impl Iterator<Item = &'static str> {
    SOUNDS.into_iter().filter(move |&(at, _)| t < at && t2 >= at).map(|(_, s)| s)
}

/// Heros : opacite, hauteur au-dessus du sol (pixels du monde) et eclat blanc.
pub fn player_fx(t: f32) -> (f32, f32, f32) {
    if t < SHOW {
        return (0.0, 0.0, 0.0);
    }
    let k = ((t - SHOW) / DROP).min(1.0);
    (k, ((1.0 - k) * (1.0 - k) * 28.0).round(), 1.0 - k)
}

/// Marges du bandeau et ecart entre ses lignes.
const PAD: f32 = 5.0;
const GAP: f32 = 6.0;

/// Lignes du bandeau (haut relatif au bandeau, hauteur) : stage, heros (agrandi `hs`), arme (icone de 16 px).
/// Chaque ligne commence sous la precedente : les textes ne se chevauchent jamais.
fn caption_rows(line_h: f32, hs: f32) -> [(f32, f32); 3] {
    let stage = (PAD, line_h);
    let hero = (stage.0 + stage.1 + GAP, line_h * hs);
    let weapon = (hero.0 + hero.1 + GAP, line_h.max(16.0));
    [stage, hero, weapon]
}

pub struct View<'a> {
    pub t: f32,
    /// Heros a l'ecran (pixels d'interface) et zoom de la vue.
    pub at: Vec2,
    pub zoom: f32,
    pub stage: &'a str,
    pub hero: &'a str,
    pub weapon: &'a str,
    pub weapon_icon: Option<AnimId>,
}

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

pub fn draw(list: &mut DrawList, ctx: &Ctx, white: &assetkit::meta::Frame, v: &View) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let t = v.t;
    list.set(Space::Ui, Blend::Alpha);
    // fondu adouci : lent au debut et a la fin
    let f = ramp(t, 0.0, FADE);
    let dark = 1.0 - f * f * (3.0 - 2.0 * f);
    if dark > 0.0 {
        list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, dark]);
    }
    let z = v.zoom.max(1.0).round();
    let center = v.at - Vec2::new(0.0, 8.0 * z);
    // etincelles de fee : huit groupes qui tournent en se resserrant sur le point de depart
    if let Some(tw) = atlas.find("fx_twinkle", "0") {
        if t > SPARK.0 && t < SPARK.1 {
            let s = ramp(t, SPARK.0, SPARK.1);
            let r = (1.0 - s * s) * 62.0 * z + 6.0 * z;
            let a = ramp(t, SPARK.0, SPARK.0 + 0.2) * (1.0 - ramp(t, SPARK.1 - 0.15, SPARK.1));
            for i in 0..8 {
                let ang = i as f32 * std::f32::consts::TAU / 8.0 + t * 2.2;
                let p = center + Vec2::new(ang.cos(), ang.sin() * 0.7) * r;
                let f = atlas.frame(tw, (t + i as f32 * 0.13) % 0.79);
                list.frame(f, p.round(), &Params::default().scale(Vec2::splat(z)).color(with_alpha(WHITE, a)));
            }
        }
    }
    // eclat magique, puis la lumiere retombe
    if t >= BURST {
        if let Some(ap) = atlas.find("fx_appear", "0") {
            let k = t - BURST;
            if k < 0.36 {
                list.set(Space::Ui, Blend::Add);
                list.frame(atlas.frame(ap, k), center.round(), &Params::default().scale(Vec2::splat(z * 1.5)));
                list.set(Space::Ui, Blend::Alpha);
            }
        }
        let flash = 0.45 * (1.0 - ramp(t, BURST, BURST + 0.45));
        if flash > 0.0 {
            list.rect(white, Vec2::ZERO, view, [1.0, 1.0, 1.0, flash]);
        }
    }
    // bandeau : stage, heros, arme de depart
    let a = ramp(t, CAPTION, CAPTION + 0.3) * (1.0 - ramp(t, END - 0.4, END));
    if a <= 0.0 {
        return;
    }
    let main = atlas.font("main");
    // nom trop long (personnages du Randomizer) : taille normale
    let hs = if main.measure(v.hero) as f32 * 2.0 > view.x - 24.0 { 1.0 } else { 2.0 };
    let rows = caption_rows(main.line_height as f32, hs);
    let h = rows[2].0 + rows[2].1 + PAD;
    let top = (view.y * 0.70).round().min(view.y - h - 6.0);
    list.rect(white, Vec2::new(0.0, top), Vec2::new(view.x, h), [0.02, 0.02, 0.06, 0.6 * a]);
    list.rect(white, Vec2::new(0.0, top), Vec2::new(view.x, 1.0), with_alpha(GOLD, 0.8 * a));
    list.rect(white, Vec2::new(0.0, top + h - 1.0), Vec2::new(view.x, 1.0), with_alpha(GOLD, 0.8 * a));
    let cx = (view.x * 0.5).round();
    let row = |k: usize, scale: f32| mid_y(main, top + rows[k].0, rows[k].1, scale);
    text(list, main, v.stage, Vec2::new(cx, row(0, 1.0)), 1.0, with_alpha(GOLD, a), Align::Center);
    text(list, main, v.hero, Vec2::new(cx, row(1, hs)), hs, with_alpha(WHITE, a), Align::Center);
    // arme : icone puis nom, centres ensemble ; l'icone scintille
    let ww = main.measure(v.weapon) as f32;
    let icon_w = if v.weapon_icon.is_some() { 20.0 } else { 0.0 };
    let x0 = (cx - (ww + icon_w) * 0.5).round();
    let wy = top + rows[2].0;
    if let Some(i) = v.weapon_icon {
        let glow = 1.0 - ramp(t, GLINT, GLINT + 0.4);
        let at = Vec2::new(x0 + 8.0, wy + rows[2].1 * 0.5);
        let p = if t >= GLINT { Params::default().flash([1.0, 1.0, 1.0], glow * 0.8) } else { Params::default() };
        list.frame(atlas.frame(i, 0.0), at, &p.color(with_alpha(WHITE, a)));
        list.probe_block(at - Vec2::splat(8.0), Vec2::splat(16.0), "icone de l'arme");
        if let (true, Some(tw)) = (t >= GLINT && glow > 0.0, atlas.find("fx_twinkle", "0")) {
            list.frame(atlas.frame(tw, (t - GLINT) * 2.0), at, &Params::default().color(with_alpha(WHITE, a)));
        }
    }
    text(list, main, v.weapon, Vec2::new(x0 + icon_w, row(2, 1.0)), 1.0, with_alpha(WHITE, a), Align::Left);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_play_once_and_apart() {
        let mut heard = Vec::new();
        let mut t = 0.0;
        while t < END {
            heard.extend(sounds(t, t + 1.0 / 60.0).map(|s| (t, s)));
            t += 1.0 / 60.0;
        }
        assert_eq!(heard.len(), SOUNDS.len());
        assert!(heard.windows(2).all(|w| w[1].0 - w[0].0 > 0.4), "{heard:?}");
        assert!(SOUNDS.iter().all(|&(at, _)| at < END));
    }

    #[test]
    fn caption_lines_never_overlap() {
        for lh in [8.0, 12.0, 16.0] {
            for hs in [1.0, 2.0] {
                let r = caption_rows(lh, hs);
                assert!(r.windows(2).all(|w| w[1].0 >= w[0].0 + w[0].1 + GAP), "{r:?}");
                assert_eq!(r[1].1, lh * hs);
            }
        }
    }

    #[test]
    fn hero_lands_after_the_burst() {
        assert_eq!(player_fx(BURST).0, 0.0);
        assert_eq!(player_fx(END), (1.0, 0.0, 0.0));
    }
}
