//! Commandes du lecteur de replay (1.2.1), en bas de l'ecran pendant la partie rejouee : plus lent, pause,
//! plus vite, -30 s, +30 s, quitter ; barre du temps (un clic y saute), vitesse, avertissement si la partie
//! diverge. Clavier et manette : gauche / droite la vitesse, onglet precedent / suivant -30 s / +30 s,
//! Valider la pause, Retour quitte ; souris et tactile : les boutons et la barre.
use crate::hud::{frame_rect, mid_y, text, BACK, GOLD};
use assetkit::meta::Font;
use crate::lang::Lang;
use crate::menus::NavIn;
use crate::replay::{Player, SPEEDS};
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, WHITE};
use engine::gfx::DrawList;
use engine::Vec2;

const SOFT: Color = rgb(228, 228, 244);
const BAR_H: f32 = 50.0;
/// Hauteur des boutons et de la ligne du haut (joueur, temps).
const ROW_H: f32 = 18.0;

pub enum Action {
    None,
    Changed,
    Quit,
}

/// Saut des boutons -30 s / +30 s.
pub const JUMP: i64 = 30;

/// Bandeau du bas, puis les six boutons (plus lent, pause, plus vite, -30 s, +30 s, quitter).
pub fn layout(view: Vec2) -> ((Vec2, Vec2), [(Vec2, Vec2); 6]) {
    let w = (view.x - 16.0).min(560.0).round();
    let p = Vec2::new(((view.x - w) * 0.5).round(), view.y - BAR_H - 6.0);
    let bw = [32.0, 48.0, 32.0, 40.0, 40.0, 78.0];
    let y = p.y + BAR_H - ROW_H - 6.0;
    let mut x = p.x + 10.0;
    let mut out = [(Vec2::ZERO, Vec2::ZERO); 6];
    for (k, &bwk) in bw.iter().enumerate() {
        // +30 s et Quitter : a droite du bandeau, la barre du temps entre -30 s et +30 s
        if k == 4 {
            x = p.x + w - 10.0 - bw[5] - 4.0 - bwk;
        }
        out[k] = (Vec2::new(x.round(), y), Vec2::new(bwk, ROW_H));
        x += bwk + 4.0;
    }
    ((p, Vec2::new(w, BAR_H)), out)
}

/// Barre du temps (zone cliquable, un peu plus haute que le trait dessine).
fn bar(b: &[(Vec2, Vec2); 6]) -> (Vec2, Vec2) {
    let (x0, x1) = (b[3].0.x + b[3].1.x + 6.0, b[4].0.x - 6.0);
    (Vec2::new(x0, b[0].0.y), Vec2::new((x1 - x0).max(0.0), ROW_H))
}

/// Coin haut-gauche ou ecrire `s` (Align::Left) pour que son encre (contour compris, ombre translucide a
/// part) soit au centre de `rect` : les icones (◀ ⏸ ▶▶) n'ont pas la hauteur des lettres.
fn icon_pos(font: &Font, s: &str, (p, size): (Vec2, Vec2)) -> Vec2 {
    let g: Vec<_> = s.chars().filter_map(|c| font.glyph(c)).collect();
    let top = g.iter().map(|g| g.oy).min().unwrap_or(0) as f32;
    let bottom = g.iter().map(|g| g.oy + g.h as i16).max().unwrap_or(0) as f32;
    let (w, h) = (font.measure(s) as f32, bottom - top);
    Vec2::new(p.x + ((size.x - w) * 0.5).floor(), p.y + ((size.y - h) * 0.5).floor() - top - font.nudge as f32)
}

fn inside(m: Vec2, (p, s): (Vec2, Vec2)) -> bool {
    m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y
}

pub fn input(nav: &NavIn, view: Vec2, pause_key: bool, w: &mut Player) -> Action {
    let (_, b) = layout(view);
    let click = nav.click.then(|| b.iter().position(|&r| inside(nav.mouse, r))).flatten();
    if nav.back || pause_key || click == Some(5) {
        return Action::Quit;
    }
    let before = (w.speed, w.paused, w.seek);
    // 1.4.2 : L2 / R2 (Page prec. / suiv.) seulement : Q / E et L / R zooment
    if nav.jump_back || click == Some(3) {
        w.jump(-JUMP);
    }
    if nav.jump_fwd || click == Some(4) {
        w.jump(JUMP);
    }
    let (bp, bs) = bar(&b);
    if nav.click && bs.x > 0.0 && inside(nav.mouse, (bp, bs)) {
        let f = ((nav.mouse.x - bp.x) / bs.x).clamp(0.0, 1.0);
        w.seek_to((f * w.rep.ticks() as f32) as u64);
    }
    if nav.left || click == Some(0) {
        w.speed = w.speed.saturating_sub(1);
    }
    if nav.right || click == Some(2) {
        w.speed = (w.speed + 1).min(SPEEDS.len() - 1);
    }
    if nav.confirm || click == Some(1) {
        if w.ended && w.seek.is_none() {
            return Action::Quit;
        }
        w.paused = !w.paused;
    }
    if (w.speed, w.paused, w.seek) != before {
        Action::Changed
    } else {
        Action::None
    }
}

fn clock(ticks: u64) -> String {
    let s = ticks / 60;
    format!("{}:{:02}", s / 60, s % 60)
}

fn speed_text(v: f32) -> String {
    if v < 1.0 {
        format!("x{v}").replace('.', ",")
    } else {
        format!("x{}", v as u32)
    }
}

pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &assetkit::meta::Frame, w: &Player, name: &str) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    let ((p, s), b) = layout(view);
    list.rect(white, p, s, with_alpha(BACK, 0.9));
    frame_rect(list, white, p, s, with_alpha(GOLD, 0.7));
    list.probe_panel(p, s, "lecteur de replay");
    // ligne du haut : joueur regarde, temps, vitesse
    let y = mid_y(main, p.y + 5.0, ROW_H, 1.0);
    text(list, main, &format!("{} {name}", lang.get("ui.replay")), Vec2::new(p.x + 10.0, y), 1.0, GOLD, Align::Left);
    let right = format!("{} / {}   {}", clock(w.tick), clock(w.rep.ticks()), speed_text(SPEEDS[w.speed]));
    text(list, main, &right, Vec2::new(p.x + s.x - 10.0, y), 1.0, WHITE, Align::Right);
    // barre du temps entre -30 s et +30 s (saut en cours : la cible, plus pale)
    let (bp, bs) = bar(&b);
    let by = bp.y + ((ROW_H - 4.0) * 0.5).round();
    if bs.x > 10.0 {
        list.rect(white, Vec2::new(bp.x, by), Vec2::new(bs.x, 4.0), [1.0, 1.0, 1.0, 0.15]);
        // partie deja calculee : un saut y est immediat
        let ready = (w.ready.max(w.tick) as f32 / w.rep.ticks().max(1) as f32).min(1.0);
        list.rect(white, Vec2::new(bp.x, by), Vec2::new((bs.x * ready).round(), 4.0), [1.0, 1.0, 1.0, 0.18]);
        if let Some(t) = w.seek {
            let f = t as f32 / w.rep.ticks().max(1) as f32;
            list.rect(white, Vec2::new(bp.x, by), Vec2::new((bs.x * f).round(), 4.0), with_alpha(GOLD, 0.35));
        }
        list.rect(white, Vec2::new(bp.x, by), Vec2::new((bs.x * w.progress()).round(), 4.0), with_alpha(GOLD, 0.85));
    }
    let labels = ["◀", if w.paused || w.ended { "▶" } else { "⏸" }, "▶▶", "-30s", "+30s", lang.get("ui.quit_replay")];
    for (k, (&(bp, bs), label)) in b.iter().zip(labels).enumerate() {
        let on = match k {
            0 => w.speed > 0,
            2 => w.speed + 1 < SPEEDS.len(),
            3 => w.tick > 0,
            4 => w.tick < w.rep.ticks(),
            _ => true,
        };
        list.rect(white, bp, bs, with_alpha(BACK, 0.95));
        frame_rect(list, white, bp, bs, with_alpha(GOLD, if on { 0.6 } else { 0.2 }));
        list.probe_panel(bp, bs, "bouton du lecteur");
        let color = if on { SOFT } else { rgb(120, 120, 140) };
        if k < 3 {
            text(list, main, label, icon_pos(main, label, (bp, bs)), 1.0, color, Align::Left);
        } else {
            text(list, main, label, Vec2::new(bp.x + bs.x * 0.5, mid_y(main, bp.y, bs.y, 1.0)), 1.0, color, Align::Center);
        }
    }
    // message au-dessus du bandeau : fin, ecart, aide
    let msg = if w.seek.is_some() {
        Some((lang.get("ui.loading"), SOFT))
    } else if w.ended {
        Some((lang.get("ui.replay_end"), GOLD))
    } else if w.desync.is_some() {
        Some((lang.get("ui.replay_desync"), rgb(255, 130, 120)))
    } else if w.paused {
        Some((lang.get("ui.replay_paused"), SOFT))
    } else if w.loose && w.tick < 600 {
        // partie d'une version d'avant : dit au debut, pas tout du long
        Some((lang.get("ui.replay_approx"), SOFT))
    } else {
        None
    };
    if let Some((m, c)) = msg {
        text(list, main, m, Vec2::new(view.x * 0.5, p.y - 16.0), 1.0, c, Align::Center);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::{Replay, SPEED_1};

    /// Icones du lecteur au centre de leur bouton : marges egales a un pixel pres (encre et contour, sans
    /// l'ombre), avec les glyphes de la police du jeu (▶ et ◀ 7x11, ⏸ 8x12 comme les majuscules) ; toutes
    /// commencent a la meme hauteur.
    #[test]
    fn icons_are_centered_in_their_buttons() {
        use assetkit::meta::Glyph;
        let mut font = Font { line_height: 14, space: 5, spacing: -1, nudge: 1, ..Default::default() };
        for (c, w, h, oy) in [('▶', 7, 11, 1), ('◀', 7, 11, 1), ('⏸', 8, 12, 0)] {
            font.glyphs.insert(c, Glyph { x: 0, y: 0, w, h, oy });
        }
        let (_, b) = layout(Vec2::new(480.0, 360.0));
        let mut tops = Vec::new();
        for (k, s) in [(0, "◀"), (1, "⏸"), (1, "▶"), (2, "▶▶")] {
            let (p, size) = b[k];
            let at = icon_pos(&font, s, (p, size));
            let g: Vec<_> = s.chars().map(|c| font.glyph(c).unwrap()).collect();
            let top = at.y + font.nudge as f32 + g.iter().map(|g| g.oy).min().unwrap() as f32;
            let bottom = at.y + font.nudge as f32 + g.iter().map(|g| g.oy + g.h as i16).max().unwrap() as f32;
            let right = at.x + font.measure(s) as f32;
            tops.push(top - p.y);
            let (mt, mb) = (top - p.y, p.y + size.y - bottom);
            let (ml, mr) = (at.x - p.x, p.x + size.x - right);
            assert!((mt - mb).abs() <= 1.0 && mt >= 1.0, "{s} : haut {mt} bas {mb}");
            assert!((ml - mr).abs() <= 1.0, "{s} : gauche {ml} droite {mr}");
        }
        assert!(tops.iter().all(|&t| t == tops[0]), "hauts differents : {tops:?}");
    }

    #[test]
    fn keys_and_buttons_drive_the_player() {
        let view = Vec2::new(640.0, 360.0);
        let mut w = Player::new(Replay::default());
        let key = |f: fn(&mut NavIn)| {
            let mut n = NavIn::default();
            f(&mut n);
            n
        };
        assert!(matches!(input(&key(|n| n.right = true), view, false, &mut w), Action::Changed) && w.speed == SPEED_1 + 1);
        assert!(matches!(input(&key(|n| n.left = true), view, false, &mut w), Action::Changed) && w.speed == SPEED_1);
        assert!(matches!(input(&key(|n| n.confirm = true), view, false, &mut w), Action::Changed) && w.paused);
        assert!(matches!(input(&key(|n| n.back = true), view, false, &mut w), Action::Quit));
        let (_, b) = layout(view);
        let at = |k: usize| NavIn { click: true, mouse: b[k].0 + Vec2::ONE, ..NavIn::default() };
        input(&at(0), view, false, &mut w);
        assert_eq!(w.speed, SPEED_1 - 1);
        input(&at(1), view, false, &mut w);
        assert!(!w.paused);
        assert!(matches!(input(&at(5), view, false, &mut w), Action::Quit));
        // -30 s / +30 s (boutons, onglets), bornes au debut et a la fin ; clic sur la barre
        let mut rep = Replay::default();
        (0..60 * 100).for_each(|_| rep.push_input(0));
        let mut w = Player::new(rep);
        input(&at(4), view, false, &mut w);
        assert_eq!(w.seek, Some(1800));
        input(&key(|n| n.tab_next = true), view, false, &mut w);
        assert_eq!(w.seek, Some(1800), "1.4.2 : Q / E et L / R zooment, sans avancer");
        input(&key(|n| n.jump_fwd = true), view, false, &mut w);
        assert_eq!(w.seek, Some(3600));
        input(&key(|n| n.jump_fwd = true), view, false, &mut w);
        input(&key(|n| n.jump_fwd = true), view, false, &mut w);
        assert_eq!(w.seek, Some(6000));
        w.tick = 3000;
        w.seek = None;
        input(&at(3), view, false, &mut w);
        assert_eq!(w.seek, Some(1200));
        input(&key(|n| n.jump_back = true), view, false, &mut w);
        assert_eq!(w.seek, Some(0), "borne au debut");
        let (bp, bs) = bar(&b);
        input(&NavIn { click: true, mouse: bp + Vec2::new(bs.x * 0.25, 2.0), ..NavIn::default() }, view, false, &mut w);
        assert!(w.seek.is_some_and(|t| t.abs_diff(1500) < 60), "{:?}", w.seek);
        // les boutons tiennent dans le bandeau sans se chevaucher, la barre garde de la place (4:3 compris)
        for v in [Vec2::new(480.0, 360.0), view] {
            let ((p, s), b) = layout(v);
            assert!(bar(&b).1.x > 120.0);
            for k in 0..6 {
                assert!(b[k].0.x >= p.x && b[k].0.x + b[k].1.x <= p.x + s.x);
                if k > 0 {
                    assert!(b[k].0.x >= b[k - 1].0.x + b[k - 1].1.x);
                }
            }
        }
    }
}
