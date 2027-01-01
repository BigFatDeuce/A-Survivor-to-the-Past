//! Les trois modes de « Jouer » : The Minish Cap a gauche, A Link to the Past au centre, Master Quest a droite. Chacun est une
//! carte avec son logo ; un mode pas encore ouvert est gris et dit comment l'ouvrir.
use crate::hud::{frame_rect, text, wrap, GOLD, LINE};
use crate::lang::Lang;
use crate::menus::NavIn;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;

pub const MINISH: usize = 0;
pub const PAST: usize = 1;
pub const QUEST: usize = 2;
pub const COUNT: usize = 3;
/// « Retour », sous les cartes.
pub const BACK: usize = COUNT;

const EDGE: [Color; COUNT] = [rgb(120, 220, 120), rgb(250, 200, 60), rgb(225, 80, 70)];
const INSIDE: [Color; COUNT] = [[0.03, 0.14, 0.08, 0.93], [0.05, 0.06, 0.20, 0.93], [0.15, 0.04, 0.05, 0.93]];

struct Layout {
    cards: [(Vec2, Vec2); COUNT],
    back: (Vec2, Vec2),
    /// Ecran debout : les cartes l'une sous l'autre, logo a gauche du texte.
    tall: bool,
    title_y: f32,
}

fn layout(view: Vec2) -> Layout {
    let tall = view.x < 440.0;
    let (gap, top, foot) = (8.0, 30.0, 32.0);
    let cards = if tall {
        let h = ((view.y - top - foot - 2.0 * gap) / 3.0).min(170.0).floor();
        let y0 = (top + (view.y - top - foot - 3.0 * h - 2.0 * gap) * 0.5).round();
        std::array::from_fn(|k| (Vec2::new(8.0, y0 + k as f32 * (h + gap)), Vec2::new(view.x - 16.0, h)))
    } else {
        let w = ((view.x - 16.0 - 2.0 * gap) / 3.0).min(250.0).floor();
        let h = (view.y - top - foot).min(250.0).floor();
        let x0 = ((view.x - 3.0 * w - 2.0 * gap) * 0.5).round();
        let y0 = (top + (view.y - top - foot - h) * 0.5).round();
        std::array::from_fn(|k| (Vec2::new(x0 + k as f32 * (w + gap), y0), Vec2::new(w, h)))
    };
    let last = cards[2].0.y + cards[2].1.y;
    Layout { cards, back: (Vec2::new((view.x * 0.5 - 55.0).round(), last + 7.0), Vec2::new(110.0, 20.0)), tall, title_y: cards[0].0.y - 19.0 }
}

pub fn card(view: Vec2, k: usize) -> (Vec2, Vec2) {
    layout(view).cards[k]
}

/// Choix valide (une carte ou `BACK`), et si le curseur a bouge.
pub fn input(nav: &NavIn, view: Vec2, sel: &mut usize) -> (Option<usize>, bool) {
    let l = layout(view);
    let before = *sel;
    let inside = |m: Vec2, (p, s): (Vec2, Vec2)| m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y;
    let hit = |m: Vec2| l.cards.iter().position(|&c| inside(m, c)).or_else(|| inside(m, l.back).then_some(BACK));
    let (prev, next) = (nav.left || (l.tall && nav.up), nav.right || (l.tall && nav.down));
    if *sel == BACK {
        if nav.up || nav.left || nav.right {
            *sel = if l.tall { QUEST } else { PAST };
        }
    } else if prev {
        *sel = sel.saturating_sub(1);
    } else if next && *sel + 1 < COUNT {
        *sel += 1;
    } else if nav.down {
        *sel = BACK;
    }
    if let Some(k) = nav.hover.and_then(hit) {
        *sel = k;
    }
    let pick = if nav.back {
        Some(BACK)
    } else if nav.click {
        hit(nav.mouse)
    } else {
        nav.confirm.then_some(*sel)
    };
    if let Some(k) = pick {
        *sel = k;
    }
    (pick, *sel != before && pick.is_none())
}

/// `open` : modes ouverts ; `lines` : texte sous chaque logo (description, ou comment l'ouvrir) ; `status` : ligne doree du bas ;
/// `new` : Master Quest jamais ouverte, son nom brille en vert.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, sel: usize, open: [bool; COUNT], lines: &[String; COUNT], status: &[String; COUNT], new: bool) {
    let (view, atlas, white) = (ctx.view, &ctx.atlas, &ctx.atlas.white);
    let main = atlas.font("main");
    let l = layout(view);
    let rt = ctx.real_time as f32;
    list.set(Space::Ui, Blend::Alpha);
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.04, 0.45]);
    text(list, main, lang.get("mode.title"), Vec2::new((view.x * 0.5).round(), l.title_y), 1.0, GOLD, Align::Center);
    for k in 0..COUNT {
        let (p, s) = l.cards[k];
        let (on, free) = (sel == k, open[k]);
        let c = INSIDE[k];
        list.rect(white, p, s, if free { c } else { [0.06, 0.06, 0.08, 0.93] });
        let edge = if free { EDGE[k] } else { rgb(95, 95, 110) };
        frame_rect(list, white, p, s, with_alpha(edge, if on { 1.0 } else { 0.6 }));
        list.probe_panel(p, s, "carte d'un mode");
        if on {
            crate::hub::focus_frame(list, ctx, p, s);
        }
        // logo : sa place en haut de la carte (ecran debout : a gauche)
        let room = if l.tall { Vec2::new((s.x * 0.46).round(), s.y) } else { Vec2::new(s.x, (s.y * 0.58).round()) };
        let mid = p + (room * 0.5).round();
        let grey = |q: Params| if free { q } else { q.flash([0.16, 0.16, 0.19], 0.82) };
        let bob = if on && free { ((rt * 2.2).sin() * 1.5).round() } else { 0.0 };
        // image entiere dans sa place ; jamais agrandie
        let put = |list: &mut DrawList, name: &str, c: Vec2, max: Vec2, most: f32| {
            let Some(a) = atlas.find(name, "0") else { return };
            let f = atlas.frame(a, 0.0);
            let k = (max.x / f.w as f32).min(max.y / f.h as f32).min(most);
            let off = Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5) * k;
            list.frame(f, (c + off - Vec2::new(0.0, bob)).round(), &grey(Params::default().scale(Vec2::splat(k))));
        };
        let fit = room - Vec2::new(10.0, 10.0);
        match k {
            MINISH => put(list, "mc_title_logo", mid, fit, 1.0),
            PAST => put(list, "lttp_logo", mid, fit, 1.0),
            _ => {
                // l'arbre Mojo a la moitie de sa taille (pixels nets), le nom du mode dessous
                let name = lang.get("ui.master_quest");
                let big = if main.measure(name) as f32 * 2.0 <= fit.x { 2.0 } else { 1.0 };
                let h = main.line_height as f32 * big;
                put(list, "deku_tree", mid - Vec2::new(0.0, (h * 0.5).round()), fit - Vec2::new(0.0, h + 2.0), 0.5);
                text(list, main, name, Vec2::new(mid.x, p.y + room.y - h - 2.0 - bob), big, if !free { rgb(110, 110, 125) } else if new { rgb(120, 255, 150) } else { rgb(255, 120, 95) }, Align::Center);
            }
        }
        let (x, y0, w) = if l.tall { (p.x + room.x + ((s.x - room.x) * 0.5).round(), p.y + 8.0, s.x - room.x - 10.0) } else { (p.x + (s.x * 0.5).round(), p.y + room.y + 5.0, s.x - 14.0) };
        let end = p.y + s.y - LINE - 3.0;
        let fits = ((end - y0) / LINE).floor().max(1.0) as usize;
        for (i, t) in wrap(main, &lines[k], w, 1.0).iter().take(fits).enumerate() {
            text(list, main, t, Vec2::new(x, y0 + i as f32 * LINE), 1.0, if free { WHITE } else { rgb(175, 175, 190) }, Align::Center);
        }
        if !status[k].is_empty() {
            text(list, main, &status[k], Vec2::new(x, end), 1.0, GOLD, Align::Center);
        }
    }
    let (p, s) = l.back;
    list.rect(white, p, s, [0.04, 0.05, 0.10, 0.9]);
    if sel == BACK {
        crate::hub::focus_frame(list, ctx, p, s);
    }
    text(list, main, lang.get("ui.back"), Vec2::new((view.x * 0.5).round(), crate::hud::mid_y(main, p.y, s.y, 1.0)), 1.0, if sel == BACK { GOLD } else { WHITE }, Align::Center);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cartes et « Retour » dans l'ecran, sans se toucher ; chacun s'atteint aux fleches et au doigt.
    #[test]
    fn every_mode_fits_and_is_reached() {
        for (x, y) in [(640.0, 360.0), (480.0, 270.0), (480.0, 360.0), (360.0, 640.0), (270.0, 480.0), (840.0, 360.0), (960.0, 540.0)] {
            let view = Vec2::new(x, y);
            let l = layout(view);
            let all: Vec<_> = l.cards.iter().copied().chain([l.back]).collect();
            assert!(l.title_y >= 2.0);
            for (i, a) in all.iter().enumerate() {
                assert!(a.0.cmpge(Vec2::ZERO).all() && (a.0 + a.1).cmple(view).all(), "{view} : {a:?}");
                for b in &all[i + 1..] {
                    assert!((a.0 + a.1).cmple(b.0).any() || (b.0 + b.1).cmple(a.0).any(), "{view}");
                }
                let m = a.0 + a.1 * 0.5;
                let mut sel = PAST;
                assert_eq!(input(&NavIn { click: true, mouse: m, hover: Some(m), ..Default::default() }, view, &mut sel).0, Some(i));
            }
            let mut sel = PAST;
            input(&NavIn { left: true, ..Default::default() }, view, &mut sel);
            assert_eq!(sel, MINISH);
            for want in [PAST, QUEST] {
                input(&NavIn { right: true, ..Default::default() }, view, &mut sel);
                assert_eq!(sel, want);
            }
            input(&NavIn { down: true, ..Default::default() }, view, &mut sel);
            assert_eq!(sel, BACK);
        }
    }
}
