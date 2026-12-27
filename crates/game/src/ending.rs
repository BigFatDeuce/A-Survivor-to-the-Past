//! Fin du jeu (1.0) : premiere victoire sur Ganon. Mort epique (plein ecran, partie figee), puis au
//! portail de sortie le generique (les personnages du jeu courent de droite a gauche en bas de
//! l'ecran), et la fee felicite le joueur au retour sur l'ecran titre (`fairy_tip::Talk::Victory`).
use crate::hub::SOFT;
use crate::hud::{text, wrap, GOLD};
use crate::lang::Lang;
use assetkit::meta::Frame;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::defs::Content;
use std::f32::consts::TAU;

/// Duree de la mort de Ganon (s), et debut du blanc total.
pub const DEATH: f32 = 6.0;
const WHITE_AT: f32 = 3.7;
/// Explosions par seconde autour de Ganon, jusqu'au blanc.
pub const BLASTS: f32 = 7.0;

/// Sons de la mort de Ganon : (instant, son, volume, hauteur).
pub const DEATH_SFX: [(f32, &str, f32, f32); 17] = [
    (0.0, "boss_die", 1.0, 0.8),
    (0.0, "quake", 1.0, 1.0),
    (0.05, "screen_rumble", 1.0, 0.9),
    (0.4, "explosion", 0.9, 0.9),
    (0.75, "explosion", 0.9, 1.1),
    (1.05, "bomb", 0.9, 0.8),
    (1.4, "explosion", 0.9, 1.0),
    (1.7, "explosion", 1.0, 0.85),
    (2.0, "bomb", 0.9, 1.2),
    (2.3, "bombos", 1.0, 1.0),
    (2.7, "explosion", 1.0, 0.75),
    (3.0, "explosion", 1.0, 1.0),
    (3.3, "ether", 0.9, 0.9),
    (3.6, "storm_thunder", 1.0, 1.0),
    (3.7, "screen_clear", 1.0, 0.8),
    (3.75, "boss_die", 1.0, 0.6),
    (4.6, "victory", 0.8, 1.0),
];

/// Nombre pseudo-aleatoire stable dans [0, 1).
fn hash(x: u32) -> f32 {
    let mut v = x.wrapping_mul(2_654_435_761) ^ 0x9e37_79b9;
    v ^= v >> 15;
    v = v.wrapping_mul(2_246_822_519);
    v ^= v >> 13;
    (v & 0xffff) as f32 / 65536.0
}

/// Decalage (monde) de la k-ieme explosion autour de Ganon : de plus en plus large.
pub fn blast_offset(k: u32) -> Vec2 {
    let a = hash(k * 2) * TAU;
    let r = 8.0 + hash(k * 2 + 1) * (18.0 + k as f32 * 2.5);
    Vec2::new(a.cos() * r, a.sin() * r * 0.7 - 16.0)
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Plein ecran pendant la mort de Ganon (`at` : Ganon, en pixels d'interface) : voile rouge sombre,
/// rayons de lumiere qui tournent et grandissent, blanc total, puis « Ganon est vaincu ! ». `wtf` (Pyramid of WTF?) :
/// la meme scene, de toutes les couleurs.
pub fn draw_death(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &Frame, at: Vec2, t: f32, wtf: bool) {
    use crate::worldrec::rainbow;
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    let veil = smooth(0.0, 1.0, t) * (1.0 - smooth(WHITE_AT, WHITE_AT + 0.4, t));
    let dark = if wtf { with_alpha(rainbow(t * 0.4), 0.3 * veil) } else { [0.22, 0.0, 0.06, 0.5 * veil] };
    list.rect(white, Vec2::ZERO, view, dark);
    // rayons de lumiere depuis Ganon (additifs), de plus en plus longs, qui tournent
    list.set(Space::Ui, Blend::Add);
    let grow = smooth(0.2, 3.2, t);
    let fade = 1.0 - smooth(WHITE_AT + 0.2, WHITE_AT + 0.6, t);
    let len = view.length() * (0.15 + 0.95 * grow);
    for k in 0..20 {
        let a = k as f32 / 20.0 * TAU + t * (0.5 + 0.4 * grow) + hash(k) * 0.2;
        let flick = 0.6 + 0.4 * (t * 23.0 + k as f32 * 1.7).sin().abs();
        let w = (2.0 + 6.0 * grow * hash(k + 40)).round();
        let c: Color = if wtf {
            rainbow(k as f32 / 20.0 + t * 0.3)
        } else if k % 2 == 0 { GOLD } else { rgb(255, 250, 235) };
        list.frame(white, at, &Params::default().scale(Vec2::new(len, w)).rot(a).color(with_alpha(c, 0.32 * flick * fade * smooth(0.05, 0.4, t))));
    }
    list.set(Space::Ui, Blend::Alpha);
    // eclair blanc au coup final, blanc total, retour
    let first = 1.0 - smooth(0.0, 0.25, t);
    let out = smooth(WHITE_AT - 0.3, WHITE_AT, t) * (1.0 - smooth(WHITE_AT + 0.5, DEATH - 0.3, t));
    let a = first.max(out);
    if a > 0.0 && wtf {
        // bandes de l'arc-en-ciel qui defilent en biais, a la place du blanc
        let w = (view.x / 64.0).ceil();
        for k in 0..64 {
            let c = rainbow(k as f32 / 64.0 - t * 0.5);
            let c = [0.25 + 0.75 * c[0], 0.25 + 0.75 * c[1], 0.25 + 0.75 * c[2], a];
            list.rect(white, Vec2::new(k as f32 * w, 0.0), Vec2::new(w, view.y), c);
        }
    } else if a > 0.0 {
        list.rect(white, Vec2::ZERO, view, [1.0, 1.0, 1.0, a]);
    }
    // titre
    let ta = smooth(WHITE_AT + 0.4, WHITE_AT + 0.8, t) * (1.0 - smooth(DEATH - 0.5, DEATH, t));
    if ta > 0.0 {
        // sous la rangee des reliques du HUD, meme en 4:3
        let y = (view.y * 0.34).round();
        if wtf {
            crate::worldrec::rainbow_text(list, main, lang.get("ending.ganon_down"), Vec2::new((view.x * 0.5).round(), y), 3.0, t, ta);
        } else {
            text(list, main, lang.get("ending.ganon_down"), Vec2::new((view.x * 0.5).round(), y), 3.0, with_alpha(GOLD, ta), Align::Center);
        }
    }
}

/// Une ligne du generique (position dans le rouleau).
struct Line {
    y: f32,
    x: f32,
    text: String,
    scale: f32,
    color: Color,
}

/// Generique : `data/credits.ron` (titres traduits, noms), mis en page pour une largeur de vue.
pub struct Credits {
    lines: Vec<Line>,
    /// Defilement ou le message de fin est au centre de l'ecran (le rouleau s'y arrete).
    pub stop: f32,
    width: f32,
}

/// Sections du fichier : (cle du titre, noms, colonnes).
type Sections = Vec<(String, Vec<String>, usize)>;

/// Vitesse du rouleau (pixels d'interface par seconde).
pub const SPEED: f32 = 26.0;
/// Hauteur reservee en bas au defile des personnages.
fn parade_h(view: Vec2) -> f32 {
    (view.y * 0.3).round()
}

impl Credits {
    pub fn new(ctx: &Ctx, lang: &Lang) -> Credits {
        let view = ctx.view;
        let main = ctx.atlas.font("main");
        let sections: Sections = engine::vfs::read_string(&ctx.root.join("data/credits.ron"))
            .and_then(|t| ron::from_str(&t).map_err(|e| log::warn!("credits.ron : {e}")).ok())
            .unwrap_or_default();
        let mut lines = Vec::new();
        let cx = (view.x * 0.5).round();
        let mut y = 0.0;
        let mut push = |y: f32, x: f32, s: &str, scale: f32, color: Color| lines.push(Line { y, x, text: s.to_string(), scale, color });
        push(y, cx, "A Survivor to the Past", 3.0, GOLD);
        y += 54.0;
        push(y, cx, lang.get("credits.by"), 1.0, SOFT);
        y += 16.0;
        push(y, cx, "Deuce (Holy C)", 2.0, WHITE);
        y += 64.0;
        for (key, names, cols) in &sections {
            push(y, cx, lang.get(key), 1.0, GOLD);
            y += 22.0;
            let cols = (*cols).clamp(1, 3);
            let col_w = (view.x - 40.0).min(420.0) / cols as f32;
            let x0 = cx - col_w * cols as f32 * 0.5 + col_w * 0.5;
            let owners = cols == 1 && names.iter().any(|n| n.starts_with("# "));
            for (i, n) in names.iter().enumerate() {
                // une colonne : « # Ayant droit » en titre, puis une ligne par oeuvre (personnages), coupee a la largeur
                if owners && n.starts_with("# ") {
                    y += if i == 0 { 0.0 } else { 10.0 };
                    push(y, cx, &n[2..], 1.0, GOLD);
                    y += crate::hud::LINE;
                    continue;
                }
                if owners {
                    for l in wrap(main, n, col_w, 1.0) {
                        push(y, cx, &l, 1.0, SOFT);
                        y += crate::hud::LINE;
                    }
                    continue;
                }
                let c = i % cols;
                push(y, (x0 + col_w * c as f32).round(), n, 1.0, WHITE);
                if c + 1 == cols || i + 1 == names.len() {
                    y += 15.0;
                }
            }
            y += 40.0;
        }
        // mot de l'auteur, centre a l'arret du rouleau
        y += 30.0;
        let top = y;
        for l in wrap(main, lang.get("credits.thanks"), (view.x - 48.0).min(400.0), 1.0) {
            push(y, cx, &l, 1.0, WHITE);
            y += crate::hud::LINE;
        }
        y += 10.0;
        push(y, cx, lang.get("credits.sign"), 1.0, GOLD);
        y += 40.0;
        push(y, cx, lang.get("credits.end"), 2.0, GOLD);
        y += 24.0;
        let area = view.y - parade_h(view);
        // ligne a l'ecran = zone + 8 - defilement + y : le message de fin s'arrete au milieu de la zone
        let stop = ((top + y) * 0.5 + area * 0.5 + 8.0).max(0.0);
        Credits { lines, stop, width: view.x }
    }

    /// Mise en page faite pour une autre largeur (fenetre redimensionnee).
    pub fn stale(&self, ctx: &Ctx) -> bool {
        self.width != ctx.view.x
    }
}

/// 1.5.3 : boutons du generique au doigt, sur le defile des personnages, dans le style de la galerie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pad {
    /// Retour a « A propos » (generique revu depuis le menu seulement).
    Back,
    /// Tenus : le rouleau recule, avance vite.
    Rewind,
    Fast,
    /// Au message de fin, puis « Continuer ».
    Skip,
}

const PAD_R: f32 = 20.0;
/// Fond plein : les personnages passent derriere sans gener la lecture.
const PAD_BACK: Color = rgb(4, 6, 14);

/// Boutons montres et leur centre ; `replay` : generique revu depuis le menu ; `end` : rouleau arrete.
pub fn pads(view: Vec2, replay: bool, end: bool) -> Vec<(Pad, Vec2)> {
    let y = view.y - 52.0;
    let x = view.x - 46.0;
    [(Pad::Back, Vec2::new(46.0, y)), (Pad::Rewind, Vec2::new(x - 108.0, y)), (Pad::Fast, Vec2::new(x - 54.0, y)), (Pad::Skip, Vec2::new(x, y))]
        .into_iter()
        .filter(|(p, _)| match p {
            Pad::Back => replay,
            Pad::Fast => !end,
            _ => true,
        })
        .collect()
}

/// Bouton sous le doigt (marge de 6 pixels, comme en partie).
pub fn pad_at(pads: &[(Pad, Vec2)], p: Vec2) -> Option<Pad> {
    pads.iter().find(|(_, c)| p.distance(*c) <= PAD_R + 6.0).map(|(b, _)| *b)
}

/// Vitesse du rouleau avec les boutons tenus : x5 en avant, x5 en arriere, sinon None.
pub fn pad_speed(pads: &[(Pad, Vec2)], fingers: impl Iterator<Item = Vec2>) -> Option<f32> {
    fingers.filter_map(|p| pad_at(pads, p)).find_map(|b| match b {
        Pad::Fast => Some(5.0),
        Pad::Rewind => Some(-5.0),
        _ => None,
    })
}

/// Triangle plein de 9 pixels de haut, pointe a droite (`dir` 1) ou a gauche (-1), a partir de `at` (base, milieu).
fn wedge(list: &mut DrawList, white: &Frame, at: Vec2, dir: f32, color: Color) {
    for i in 0..5 {
        let h = 9.0 - i as f32 * 2.0;
        let x = if dir > 0.0 { at.x + i as f32 } else { at.x - 1.0 - i as f32 };
        list.rect(white, Vec2::new(x, at.y - 4.0 + i as f32), Vec2::new(1.0, h), color);
    }
}

pub fn draw_pads(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &Frame, pads: &[(Pad, Vec2)], end: bool) {
    let main = ctx.atlas.font("main");
    let ink = with_alpha(WHITE, 0.95);
    for &(b, c) in pads {
        let c = c.round();
        let on = ctx.input.touches.iter().any(|t| pad_at(&[(b, c)], t.pos / ctx.scale as f32).is_some());
        crate::touch::disc(list, white, c, PAD_R, if on { rgb(26, 24, 44) } else { PAD_BACK });
        crate::touch::ring(list, white, c, PAD_R, with_alpha(if on { GOLD } else { WHITE }, if on { 1.0 } else { 0.75 }));
        let label = match b {
            Pad::Back => {
                wedge(list, white, c + Vec2::new(-1.0, 0.0), -1.0, ink);
                list.rect(white, c + Vec2::new(-1.0, -1.0), Vec2::new(7.0, 3.0), ink);
                "ui.back"
            }
            Pad::Rewind => {
                for x in [0.0, 6.0] {
                    wedge(list, white, c + Vec2::new(x, 0.0), -1.0, ink);
                }
                continue;
            }
            Pad::Fast => {
                for x in [-6.0, 0.0] {
                    wedge(list, white, c + Vec2::new(x, 0.0), 1.0, ink);
                }
                continue;
            }
            Pad::Skip => {
                wedge(list, white, c + Vec2::new(if end { -2.0 } else { -4.0 }, 0.0), 1.0, ink);
                if !end {
                    list.rect(white, c + Vec2::new(2.0, -4.0), Vec2::new(2.0, 9.0), ink);
                }
                if end { "ui.continue" } else { "ui.skip" }
            }
        };
        // fond sous le mot : les personnages passent derriere
        let s = lang.get(label);
        let w = main.measure(s) as f32;
        let y = c.y + PAD_R + 4.0;
        list.rect(white, Vec2::new((c.x - w * 0.5).round() - 4.0, y), Vec2::new(w + 8.0, 16.0), PAD_BACK);
        text(list, main, s, Vec2::new(c.x, crate::hud::mid_y(main, y, 16.0, 1.0)), 1.0, WHITE, Align::Center);
    }
}

/// Generique : ciel etoile, rouleau de noms (fondu en haut et en bas de sa zone), personnages qui
/// courent de droite a gauche en bas. `scroll` : defilement du rouleau ; `t` : temps ecoule.
#[allow(clippy::too_many_arguments)]
pub fn draw_credits(list: &mut DrawList, ctx: &Ctx, lang: &Lang, content: &Content, roster: &[String], white: &Frame, c: &Credits, t: f32, scroll: f32, done: bool, touch: Option<&[(Pad, Vec2)]>) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let main = atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    list.rect(white, Vec2::ZERO, view, [0.01, 0.01, 0.05, 1.0]);
    for k in 0..70u32 {
        let p = Vec2::new((hash(k * 3) * view.x).round(), (hash(k * 3 + 1) * view.y * 0.8).round());
        let tw = 0.35 + 0.35 * (t * (0.8 + hash(k * 3 + 2) * 2.0) + k as f32).sin();
        list.rect(white, p, Vec2::ONE, with_alpha(WHITE, tw));
    }
    // rouleau
    let area = view.y - parade_h(view);
    let base = area + 8.0 - scroll;
    for l in &c.lines {
        let y = (base + l.y).round();
        let h = 12.0 * l.scale;
        if y + h < 0.0 || y > area {
            continue;
        }
        let a = smooth(-4.0, 26.0, y) * (1.0 - smooth(area - 30.0, area - 6.0, y + h));
        if a > 0.0 && !l.text.is_empty() {
            text(list, main, &l.text, Vec2::new(l.x, y), l.scale, with_alpha(l.color, l.color[3] * a), Align::Center);
        }
    }
    // sol et defile : 4 couloirs, les plus lointains plus sombres et plus lents (parallaxe)
    let ground = view.y - parade_h(view);
    list.rect(white, Vec2::new(0.0, ground), Vec2::new(view.x, view.y - ground), [0.03, 0.05, 0.1, 1.0]);
    list.rect(white, Vec2::new(0.0, ground), Vec2::new(view.x, 1.0), with_alpha(GOLD, 0.35));
    if !roster.is_empty() {
        let lanes = 4;
        for lane in 0..lanes {
            let depth = lane as f32 / (lanes - 1) as f32; // 0 = au fond
            let y = (ground + 26.0 + depth * (view.y - ground - 34.0)).round();
            let v = 55.0 + 45.0 * depth;
            let period = 1.25 - 0.3 * depth + hash(lane * 7) * 0.3;
            let travel = (view.x + 60.0) / v;
            let n1 = (t / period).floor() as i64;
            let n0 = ((t - travel) / period).floor().max(0.0) as i64;
            let shade = 0.45 + 0.55 * depth;
            for n in n0..=n1 {
                let born = n as f32 * period;
                let x = (view.x + 30.0 - (t - born) * v).round();
                let pick = (hash(lane * 1000 + n as u32) * roster.len() as f32) as usize % roster.len();
                let Some(def) = content.characters.get(&roster[pick]) else { continue };
                let Some(anim) = atlas.find(&def.sprite, "walk_side") else { continue };
                let f = atlas.frame(anim, t * 1.6 + hash(n as u32) * 2.0);
                let prm = Params::default().flip(!def.side_faces_left).color([shade, shade, shade, 1.0]);
                list.frame(f, Vec2::new(x, y), &prm);
            }
        }
    }
    // aide, ou boutons au doigt, chacun sur un fond plein
    list.probe_layer();
    if let Some(pads) = touch {
        draw_pads(list, ctx, lang, white, pads, scroll >= c.stop);
        return;
    }
    let hint = lang.get(if done { "credits.hint_end" } else { "credits.hint" });
    let w = main.measure(hint) as f32;
    list.rect(white, Vec2::new(view.x - 12.0 - w, view.y - 17.0), Vec2::new(w + 8.0, 16.0), PAD_BACK);
    if (t * 1.2).fract() < 0.8 || !done {
        text(list, main, hint, Vec2::new(view.x - 8.0, view.y - 14.0), 1.0, with_alpha(SOFT, if done { 0.9 } else { 0.5 }), Align::Right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1.5.3 : boutons du generique au doigt : dans l'ecran, sur le defile, sans se recouvrir ; chacun fait ce qu'il montre.
    #[test]
    fn credits_pads() {
        for view in [Vec2::new(480.0, 360.0), Vec2::new(640.0, 360.0), Vec2::new(853.0, 360.0)] {
            for (replay, end) in [(false, false), (false, true), (true, false), (true, true)] {
                let all = pads(view, replay, end);
                assert_eq!(all.iter().any(|b| b.0 == Pad::Back), replay);
                assert_eq!(all.iter().any(|b| b.0 == Pad::Fast), !end);
                assert!(all.iter().any(|b| b.0 == Pad::Rewind) && all.iter().any(|b| b.0 == Pad::Skip));
                for (k, &(b, c)) in all.iter().enumerate() {
                    assert_eq!(pad_at(&all, c), Some(b));
                    assert!(c.x >= PAD_R && c.x + PAD_R <= view.x && c.y - PAD_R > view.y - parade_h(view) && c.y + PAD_R + 20.0 <= view.y);
                    assert!(all[k + 1..].iter().all(|o| o.1.distance(c) > 2.0 * (PAD_R + 6.0)));
                    let want = match b {
                        Pad::Fast => Some(5.0),
                        Pad::Rewind => Some(-5.0),
                        _ => None,
                    };
                    assert_eq!(pad_speed(&all, [c].into_iter()), want);
                }
                assert_eq!(pad_at(&all, Vec2::new(view.x * 0.5, 60.0)), None);
            }
        }
    }
}
