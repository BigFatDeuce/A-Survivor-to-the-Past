//! Boss Rush (1.5.0) : pas de score, un temps. Conversion du temps en points (les classements trient des points)
//! et ecran de fin : le chrono defile de boss en boss, puis s'arrete ; en or pour un record personnel (record du monde : `worldrec.rs`).
use crate::hud::{frame_rect, text, wrap, GOLD};
use crate::lang::Lang;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;

/// Points d'un temps nul : une heure, en centiemes de seconde (le serveur a la meme valeur, RUSH_TOP).
const TOP: u64 = 360_000;

/// Points d'une victoire en `time` secondes : plus c'est court, plus il y en a.
pub fn score(time: f32) -> u64 {
    TOP.saturating_sub((time.max(0.0) as f64 * 100.0).round() as u64).max(1)
}

/// Temps (centiemes) d'un nombre de points.
fn centis(score: u64) -> u64 {
    TOP.saturating_sub(score)
}

/// « 21:07.46 ».
pub fn clock(centis: u64) -> String {
    format!("{:02}:{:02}.{:02}", centis / 6000, centis / 100 % 60, centis % 100)
}

/// Points d'un stage, comme ils s'affichent : un temps pour le Boss Rush.
pub fn points(map: &str, score: u64) -> String {
    if map == crate::stages::RUSH { clock(centis(score)) } else { crate::scores::fmt_score(score) }
}

/// Fin d'un Boss Rush gagne.
#[derive(Clone, Debug, Default)]
pub struct End {
    /// Points (`score`) de la partie, et du record d'avant.
    pub score: u64,
    pub before: Option<u64>,
    /// Partie d'un replay : pas de record a feter.
    pub replay: bool,
    /// Instant de la mort de chaque boss (secondes).
    pub marks: Vec<f32>,
}

impl End {
    pub fn personal(&self) -> bool {
        !self.replay && self.before.is_none_or(|b| self.score > b)
    }
}

/// Le chrono part, avance d'un boss toutes les `STEP` s, s'arrete a `SET` ; la suite a `SHOW`, le menu a `LOCK`.
const START: f32 = 0.5;
const STEP: f32 = 0.16;
pub const SET: f32 = START + 12.0 * STEP + 0.25;
const SHOW: f32 = SET + 0.45;
pub const LOCK: f32 = SHOW + 0.6;

/// Sons entre deux instants : (son, volume, hauteur).
pub fn sounds(e: &End, t0: f32, t1: f32) -> Vec<(&'static str, f32, f32)> {
    let hit = |at: f32| t0 < at && t1 >= at;
    let mut v = Vec::new();
    for k in 0..12 {
        if hit(START + k as f32 * STEP) {
            v.push(("rupee", 0.8, 0.8 + k as f32 * 0.05));
        }
    }
    if hit(SET) {
        v.extend([("hammer", 1.0, 0.8), ("boss_slam", 0.8, 1.0)]);
    }
    if hit(SHOW) {
        v.push(if e.personal() { ("fortune_win", 1.0, 1.0) } else { ("pick", 1.0, 1.0) });
    }
    v
}

/// Ecran de fin : `bosses`, les douze boss dans l'ordre ; `items` : le menu (les memes que la victoire).
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, e: &End, bosses: &[Vec<(AnimId, Vec2)>], t: f32, sel: usize, items: &[&str], notes: &[String]) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    let cx = (view.x * 0.5).round();
    let fade = (t / 0.4).clamp(0.0, 1.0);
    let after = (t - SHOW).max(0.0);
    let shown = t >= SHOW;
    let personal = e.personal() && shown;
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.02, 0.02, 0.07, 0.8 * fade]);
    let timer_y = (view.y * 0.2).round();

    // record : reflets eparpilles, rubis et fees
    if personal {
        crate::worldrec::magic(list, atlas, view, after, false);
    }

    // titre
    let title = if personal {
        lang.get("ui.new_record").to_string()
    } else {
        crate::stages::stage_name(lang, crate::stages::RUSH)
    };
    let big = |s: &str, max: f32| (1..=max as u32).rev().map(|k| k as f32).find(|k| main.measure(s) as f32 * k <= view.x - 24.0).unwrap_or(1.0);
    let pop = if shown { 1.0 - (1.0 - (after / 0.18).min(1.0)) * 0.3 } else { 1.0 };
    // entre les compteurs du HUD, qui se devinent sous le voile
    let ts = (1..=if view.y >= 330.0 { 3 } else { 2 }).rev().map(|k| k as f32).find(|k| main.measure(&title) as f32 * k <= view.x - 320.0).unwrap_or(1.0);
    let ty = ((timer_y - 17.0 * ts) * 0.5).max(2.0).round();
    let c = if personal { GOLD } else { rgb(210, 210, 236) };
    text(list, main, &title, Vec2::new(cx, ty), ts, with_alpha(c, fade * pop), Align::Center);

    // chrono : defile jusqu'a la mort de chaque boss, puis s'arrete net
    let end = centis(e.score);
    let run = ((t - START) / STEP).max(0.0);
    let k = run as usize;
    let mark = |k: usize| if k >= e.marks.len() { end } else { (e.marks[k] as f64 * 100.0) as u64 };
    let now = if t >= SET {
        end
    } else {
        let (a, b) = (if k == 0 { 0 } else { mark(k - 1) }, mark(k));
        a + ((b.saturating_sub(a)) as f32 * run.fract()) as u64
    };
    let s = clock(now.min(end));
    let hit = t - SET;
    let shake = if (0.0..0.3).contains(&hit) { Vec2::new((hit * 90.0).sin() * 4.0, (hit * 70.0).cos() * 3.0) * (1.0 - hit / 0.3) } else { Vec2::ZERO };
    let c = if t < SET {
        rgb(228, 228, 244)
    } else if personal {
        GOLD
    } else {
        WHITE
    };
    let ks = big(&s, 3.0);
    text(list, main, &s, (Vec2::new(cx, timer_y) + shake).round(), ks, with_alpha(c, fade), Align::Center);
    if (0.0..0.35).contains(&hit) {
        list.set(Space::Ui, Blend::Add);
        list.rect(white, Vec2::ZERO, view, [1.0, 0.95, 0.8, 0.55 * (1.0 - hit / 0.35)]);
        list.set(Space::Ui, Blend::Alpha);
    }

    // sous le chrono : ecart avec le record d'avant
    let mut y = timer_y + 17.0 * ks + 2.0;
    if let (Some(b), true) = (e.before, shown) {
        let (b, now) = (centis(b), end);
        let (key, d, c) = if now < b { ("ui.rush_better", b - now, rgb(120, 240, 130)) } else { ("ui.rush_worse", now - b, rgb(235, 150, 140)) };
        text(list, main, &lang.get(key).replace("{d}", &clock(d)).replace("{b}", &clock(b)), Vec2::new(cx, y), 1.0, with_alpha(c, (after / 0.3).min(1.0)), Align::Center);
    }
    y += crate::hud::LINE + 6.0;

    // les douze boss, chacun a son tour, et l'instant de sa mort
    let w = (view.x - 16.0).min(620.0);
    let cell = (w / 12.0).floor();
    let x0 = cx - cell * 6.0;
    let menu_top = crate::stages::victory_y(view, items.len(), 0) - 8.0;
    let bh = (menu_top - y - 17.0 - if notes.is_empty() { 0.0 } else { 20.0 }).clamp(24.0, 44.0);
    for (k, b) in bosses.iter().enumerate().take(12) {
        let age = t - START - k as f32 * STEP;
        let p = Vec2::new(x0 + k as f32 * cell, y);
        let on = age >= 0.0;
        let c = if k == 11 { GOLD } else { rgb(150, 170, 235) };
        list.rect(white, p + Vec2::new(1.0, 0.0), Vec2::new(cell - 2.0, bh), if on { [0.1, 0.1, 0.24, 0.85 * fade] } else { [0.03, 0.03, 0.08, 0.8 * fade] });
        frame_rect(list, white, p + Vec2::new(1.0, 0.0), Vec2::new(cell - 2.0, bh), with_alpha(c, fade * if on { 0.8 } else { 0.2 }));
        if on {
            let hop = (1.0 - (age / 0.18).min(1.0)) * 8.0;
            crate::worldboard::boss_sprite(list, ctx, b, Vec2::new(p.x + cell * 0.5, p.y + bh - 3.0 - hop), Vec2::new(cell - 6.0, bh - 6.0), t);
            if age < 0.18 {
                list.set(Space::Ui, Blend::Add);
                list.rect(white, p + Vec2::new(1.0, 0.0), Vec2::new(cell - 2.0, bh), [1.0, 1.0, 1.0, 0.6 * (1.0 - age / 0.18)]);
                list.set(Space::Ui, Blend::Alpha);
            }
            if let Some(m) = e.marks.get(k) {
                text(list, main, &crate::stages::fmt_time(*m), Vec2::new(p.x + cell * 0.5, p.y + bh + 1.0), 1.0, with_alpha(c, 0.95), Align::Center);
            }
        }
    }
    y += bh + 21.0;
    if shown {
        let blink = if (t * 2.5).fract() < 0.75 { 1.0 } else { 0.7 };
        for line in notes.iter().flat_map(|s| wrap(main, s, view.x - 40.0, 1.0)) {
            if y + crate::hud::LINE > menu_top + 6.0 {
                break;
            }
            text(list, main, &line, Vec2::new(cx, y), 1.0, with_alpha(rgb(150, 240, 150), blink), Align::Center);
            y += crate::hud::LINE;
        }
    }
    if t > LOCK {
        crate::stages::victory_menu(list, ctx, lang, sel, items);
    }
}

#[cfg(test)]
mod tests {
    /// Un temps plus court vaut plus de points, et se relit au centieme.
    #[test]
    fn time_round_trip() {
        for t in [0.0, 61.25, 1207.46, 3599.0] {
            assert_eq!(super::centis(super::score(t)), (t as f64 * 100.0).round() as u64);
        }
        assert!(super::score(1200.0) > super::score(1200.02));
        assert_eq!(super::points(crate::stages::RUSH, super::score(1267.46)), "21:07.46");
        assert_eq!(super::score(9999.0), 1);
    }
}
