//! 1.5.5 : Personnalisation, onglet Stats : recherche d'un lot par ses bonus, comme celle des personnages (`charfind`).
use crate::charfind::{cell, inside_row, stat_cells, Item, Layout, NO_HEAD, STATS};
use crate::hud::{frame_rect, mid_y, text, BACK, GOLD};
use crate::hub::Row;
use crate::lang::Lang;
use crate::meta::{stat_good, Meta, StatSet};
use engine::app::Ctx;
use engine::draw::{with_alpha, Align, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::defs::Stat;

const M: f32 = 14.0;
const GAP: f32 = 4.0;
/// Ligne de l'apercu.
const LINE: f32 = 20.0;

fn bonus(set: &StatSet, s: Stat) -> f32 {
    set.stats.iter().filter(|&&(k, v)| k == s && stat_good(s, v)).map(|x| x.1.abs()).sum()
}

/// Lots qui donnent tous ces bonus a la fois (rang dans `meta.custom.stats`), du plus fort au moins fort ; aucun bonus choisi : tous,
/// dans leur ordre.
pub fn find(meta: &Meta, want: &[Stat]) -> Vec<usize> {
    let sets = &meta.custom.stats;
    let mut v: Vec<usize> = (0..sets.len()).filter(|&k| want.iter().all(|&s| bonus(&sets[k], s) > 0.0)).collect();
    // chaque bonus compte autant : rapporte au plus grand des lots trouves
    let top: Vec<f32> = want.iter().map(|&s| v.iter().map(|&k| bonus(&sets[k], s)).fold(0.001, f32::max)).collect();
    v.sort_by_key(|&k| std::cmp::Reverse((want.iter().zip(&top).map(|(&s, t)| bonus(&sets[k], s) / t).sum::<f32>() * 1000.0) as u32));
    v
}

/// Bonus choisis, en une ligne.
pub fn summary(lang: &Lang, want: &[Stat]) -> String {
    want.iter().map(|&s| crate::charfind::stat_name(lang, s)).collect::<Vec<_>>().join(", ")
}

pub fn layout(font: &assetkit::meta::Font, lang: &Lang, view: Vec2) -> Layout {
    let w = (view.x - 2.0 * M).min(700.0);
    let x0 = ((view.x - w) * 0.5).round();
    let mut items = Vec::new();
    let head = 36.0;
    let mut y = head + 16.0;
    let (cols, cw) = stat_cells(font, lang, w);
    for r in (0..STATS.len()).map(|k| (Item::Stat(k), cw)).collect::<Vec<_>>().chunks(cols) {
        inside_row(&mut items, r, x0, y, 20.0);
        y += 20.0 + GAP;
    }
    let by = view.y - 27.0;
    let bw = (w - 2.0 * GAP) / 3.0;
    inside_row(&mut items, &[(Item::Back, bw), (Item::Clear, bw), (Item::Show, bw)], x0, by, 20.0);
    y += 4.0;
    Layout { items, heads: [head, NO_HEAD, NO_HEAD], strip: (Vec2::new(x0, y), Vec2::new(w, by - 6.0 - y)) }
}

/// Fenetre : `want` : bonus choisis, `sel` : case sous le curseur, `rows` : lignes de l'onglet (dessin et nom de chaque lot).
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, meta: &Meta, rows: &[Row], want: &[Stat], sel: usize) {
    let view = ctx.view;
    let (white, main) = (&ctx.atlas.white, ctx.atlas.font("main"));
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.01, 0.01, 0.05, 0.85]);
    text(list, main, lang.get("ui.search"), Vec2::new(view.x * 0.5, 3.0), 2.0, WHITE, Align::Center);
    let l = layout(main, lang, view);
    text(list, main, lang.get("ui.find.stats"), Vec2::new(l.strip.0.x, l.heads[0]), 1.0, GOLD, Align::Left);
    let found = find(meta, want);
    for (k, &(it, p, s)) in l.items.iter().enumerate() {
        let on = matches!(it, Item::Stat(k) if want.contains(&STATS[k].0));
        let dead = match it {
            Item::Clear => want.is_empty(),
            Item::Show => found.is_empty(),
            _ => false,
        };
        let c = cell(list, ctx, p, s, on, k == sel, dead);
        let (label, c) = match it {
            Item::Stat(k) => (lang.get(STATS[k].1).to_string(), crate::hud::stat_col(crate::card::stat_code(STATS[k].0)).unwrap_or(c)),
            Item::Back => (lang.get("ui.back").to_string(), c),
            Item::Clear => (lang.get("ui.find.clear").to_string(), c),
            _ => (format!("{} ({})", lang.get("ui.find.show"), found.len()), c),
        };
        let label = crate::worldboard::clip(main, &label, s.x - 6.0);
        text(list, main, &label, Vec2::new((p.x + s.x * 0.5).round(), mid_y(main, p.y, s.y, 1.0)), 1.0, c, Align::Center);
    }
    // apercu : les premiers lots trouves, avec leurs valeurs pour les bonus choisis
    let (sp, ss) = l.strip;
    list.rect(white, sp, ss, with_alpha(BACK, 0.75));
    frame_rect(list, white, sp, ss, with_alpha(GOLD, 0.35));
    if found.is_empty() {
        text(list, main, lang.get("ui.search_none"), Vec2::new((sp.x + ss.x * 0.5).round(), mid_y(main, sp.y, ss.y, 1.0)), 1.0, crate::hub::DIMMED, Align::Center);
        return;
    }
    let cols = ((ss.x / 210.0) as usize).max(2);
    let lines = ((ss.y - 6.0) / LINE) as usize;
    let room = cols * lines;
    let shown = if found.len() > room { room - 1 } else { found.len() };
    let cw = ((ss.x - 12.0) / cols as f32).floor();
    let top = sp.y + ((ss.y - lines as f32 * LINE) * 0.5).round();
    let at = |k: usize| Vec2::new(sp.x + 6.0 + (k / lines) as f32 * cw, top + (k % lines) as f32 * LINE);
    for (j, &k) in found.iter().take(shown).enumerate() {
        let (q, r) = (at(j), &rows[k]);
        if let Some(icon) = r.icon {
            crate::hub::draw_line_icon(list, ctx, icon, (r.icon_dim, r.icon_crop), q + Vec2::new(10.0, LINE * 0.5), LINE);
        }
        let vals: Vec<String> = meta.custom.stats[k].stats.iter().filter(|x| want.contains(&x.0)).map(|&(s, v)| crate::meta::stat_mark(s, v, &crate::menus::stat_parts(lang, s, v).1)).collect();
        let vals = vals.join(" ");
        let ty = mid_y(main, q.y, LINE, 1.0);
        let vw = main.measure(&vals) as f32;
        // trop de bonus choisis pour cette largeur : le nom seul
        let vw = if vw > cw - 90.0 { 0.0 } else { vw };
        if vw > 0.0 {
            text(list, main, &vals, Vec2::new(q.x + cw - 10.0, ty), 1.0, WHITE, Align::Right);
        }
        text(list, main, &crate::worldboard::clip(main, &r.label, cw - 44.0 - vw), Vec2::new(q.x + 24.0, ty), 1.0, crate::hub::SOFT, Align::Left);
    }
    if shown < found.len() {
        let q = at(shown);
        text(list, main, &format!("+{}", found.len() - shown), Vec2::new(q.x + 24.0, mid_y(main, q.y, LINE, 1.0)), 1.0, crate::hub::SOFT, Align::Left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Chaque bonus, et chaque paire, donne des lots qui les ont tous ; le plus fort d'abord.
    #[test]
    fn sets_by_bonus() {
        let meta = Meta::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        assert_eq!(find(&meta, &[]), (0..meta.custom.stats.len()).collect::<Vec<_>>());
        for (a, _) in STATS {
            let v = find(&meta, &[a]);
            assert!(!v.is_empty() && v.windows(2).all(|w| bonus(&meta.custom.stats[w[0]], a) >= bonus(&meta.custom.stats[w[1]], a)), "{a:?}");
            for (b, _) in STATS {
                let two = find(&meta, &[a, b]);
                assert!(!two.is_empty() && two.iter().all(|k| v.contains(k) && bonus(&meta.custom.stats[*k], b) > 0.0), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn window_fits() {
        let lang = Lang::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), "de");
        let font = assetkit::meta::Font { space: 6, ..Default::default() };
        for view in crate::uicheck::VIEWS {
            let l = layout(&font, &lang, Vec2::new(view.0, view.1));
            assert_eq!(l.items.len(), STATS.len() + 3);
            assert!(l.items.iter().all(|&(_, p, s)| p.x >= 0.0 && p.x + s.x <= view.0 && p.y + s.y <= view.1) && l.strip.1.y >= 3.0 * LINE, "{view:?}");
        }
    }
}
