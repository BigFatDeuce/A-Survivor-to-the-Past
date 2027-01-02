//! Ecran « Nouveautes » (1.2.1) : les changements de chaque version depuis la 1.0, dans la langue du
//! jeu. Textes : `changelog.<version>` dans data/lang (une ligne par changement, prefixe `+ ` ajoute,
//! `~ ` modifie, `- ` retire, `! ` corrige). A chaque version : une ligne en tete de `VERSIONS` et son
//! texte dans les 7 langues (tests ci-dessous et release_check.py).
use crate::hud::{frame_rect, mid_y, text, wrap, BACK, GOLD};
use crate::lang::Lang;
use crate::menus::NavIn;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, WHITE};
use engine::gfx::DrawList;
use engine::Vec2;

/// Versions, de la plus recente a la plus ancienne, avec leur nom de code (1.0.0 n'en avait pas).
pub const VERSIONS: [(&str, &str); 36] = [
    ("1.7.1", "Kodongo"),
    ("1.7.0", "Deku Tree"),
    ("1.6.1", "Lanmola"),
    ("1.6.0", "Vaati"),
    ("1.5.4", "Mothula"),
    ("1.5.3", "Trinexx"),
    ("1.5.2", "Helmasaur"),
    ("1.5.1", "Vitreous"),
    ("1.5.0", "Agahnim"),
    ("1.4.2", "Moldorm"),
    ("1.4.1", "Kholdstare"),
    ("1.4.0", "Sahasrahla"),
    ("1.3.2", "Hoarder"),
    ("1.3.1", "Freezor"),
    ("1.3.0", "Zelda"),
    ("1.2.3", "Tektite"),
    ("1.2.2", "Pengator"),
    ("1.2.1", "Poe"),
    ("1.2.0", "Aginah"),
    ("1.1.5", "Buzzblob"),
    ("1.1.4", "Wizzrobe"),
    ("1.1.3", "Arrghus"),
    ("1.1.2", "Rope"),
    ("1.1.1", "Keese"),
    ("1.1.0", "Ganon"),
    ("1.0.10", "Gibdo"),
    ("1.0.9", "Stalfos"),
    ("1.0.8", "Lynel"),
    ("1.0.7", "Hinox"),
    ("1.0.6", "Moblin"),
    ("1.0.5", "Leever"),
    ("1.0.4", "Sand Crab"),
    ("1.0.3", "Octorok"),
    ("1.0.2", "Bee"),
    ("1.0.1", "Armos"),
    ("1.0.0", ""),
];

/// Sortes de changement : prefixe dans les textes, nom dans la legende, couleur.
const KINDS: [(&str, &str, Color); 4] = [
    ("+ ", "ui.changelog.new", rgb(120, 240, 130)),
    ("~ ", "ui.changelog.changed", rgb(248, 216, 88)),
    ("- ", "ui.changelog.removed", rgb(255, 120, 110)),
    ("! ", "ui.changelog.fixed", rgb(140, 200, 255)),
];

const LH: f32 = crate::hud::LINE;
const SOFT: Color = rgb(228, 228, 244);

/// Ligne affichee : texte, retrait, couleur du carre (premiere ligne d'un changement) ou titre de version.
struct Line {
    text: String,
    indent: bool,
    mark: Option<Color>,
    head: bool,
}

pub struct Layout {
    pub panel: (Vec2, Vec2),
    text_x: f32,
    text_w: f32,
    title_y: f32,
    legend_y: f32,
    /// Haut de la zone qui defile et nombre de lignes visibles.
    top: f32,
    rows: usize,
    /// Fleches de defilement (souris, tactile) et bouton Retour.
    pub up: (Vec2, Vec2),
    pub down: (Vec2, Vec2),
    pub back: (Vec2, Vec2),
}

pub fn layout(view: Vec2) -> Layout {
    let w = (view.x - 24.0).min(640.0).round();
    let h = (view.y - 16.0).round();
    let pos = ((view - Vec2::new(w, h)) * 0.5).round();
    let text_x = pos.x + 16.0;
    let title_y = pos.y + 10.0;
    let legend_y = title_y + 32.0;
    let top = legend_y + 20.0;
    let back = (Vec2::new(pos.x + w * 0.5 - 60.0, pos.y + h - 28.0), Vec2::new(120.0, 20.0));
    let rows = (((back.0.y - 8.0 - top) / LH).floor().max(1.0)) as usize;
    let ax = pos.x + w - 24.0;
    Layout {
        panel: (pos, Vec2::new(w, h)),
        text_x,
        text_w: ax - 8.0 - text_x,
        title_y,
        legend_y,
        top,
        rows,
        up: (Vec2::new(ax, top), Vec2::new(16.0, 16.0)),
        down: (Vec2::new(ax, top + rows as f32 * LH - 16.0), Vec2::new(16.0, 16.0)),
        back,
    }
}

fn lines(lang: &Lang, font: &assetkit::meta::Font, width: f32) -> Vec<Line> {
    let mut out = Vec::new();
    for (k, (v, code)) in VERSIONS.iter().enumerate() {
        if k > 0 {
            out.push(Line { text: String::new(), indent: false, mark: None, head: false });
        }
        out.push(Line { text: format!("{v} {code}").trim().to_string(), indent: false, mark: None, head: true });
        let key = format!("changelog.{v}");
        if !lang.has(&key) {
            continue;
        }
        for item in lang.get(&key).lines() {
            let kind = KINDS.iter().find(|k| item.starts_with(k.0));
            let body = kind.map_or(item, |k| &item[k.0.len()..]);
            for (i, l) in wrap(font, body, width - 12.0, 1.0).into_iter().enumerate() {
                out.push(Line { text: l, indent: true, mark: if i == 0 { kind.map(|k| k.2) } else { None }, head: false });
            }
        }
    }
    out
}

/// Plus haute premiere ligne visible.
pub fn max_scroll(view: Vec2, lang: &Lang, font: &assetkit::meta::Font) -> usize {
    let l = layout(view);
    lines(lang, font, l.text_w).len().saturating_sub(l.rows)
}

fn inside(m: Vec2, (p, s): (Vec2, Vec2)) -> bool {
    m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y
}

/// Defilement (haut / bas, molette, fleches cliquees) ; rend vrai pour quitter (Retour, Valider, clic sur
/// Retour).
pub fn input(nav: &NavIn, view: Vec2, lang: &Lang, font: &assetkit::meta::Font, scroll: &mut usize) -> bool {
    let l = layout(view);
    let max = max_scroll(view, lang, font) as i64;
    let mut d: i64 = nav.wheel as i64 * 3;
    if nav.up {
        d -= 1;
    }
    if nav.down {
        d += 1;
    }
    if nav.left {
        d -= l.rows as i64 - 1;
    }
    if nav.right {
        d += l.rows as i64 - 1;
    }
    if nav.click {
        if inside(nav.mouse, l.up) {
            d -= 4;
        } else if inside(nav.mouse, l.down) {
            d += 4;
        } else if inside(nav.mouse, l.back) {
            return true;
        }
    }
    *scroll = (*scroll as i64 + d).clamp(0, max) as usize;
    if let Some(f) = crate::menus::bar_drag(nav, bar(&l), l.rows, max as usize + l.rows) {
        *scroll = f;
    }
    nav.back || nav.confirm
}

/// Barre de defilement entre les deux fleches : x, haut, hauteur (dessin et souris).
fn bar(l: &Layout) -> (f32, f32, f32) {
    let ty = l.up.0.y + l.up.1.y + 2.0;
    (l.up.0.x + 6.0, ty, l.down.0.y - 2.0 - ty)
}

/// Triangle de 7 x 4 pixels pointe vers le haut (`dir` -1) ou le bas (1), pointe en `tip`.
fn triangle(list: &mut DrawList, white: &assetkit::meta::Frame, tip: Vec2, dir: f32, c: Color) {
    for i in 0..4 {
        let w = 1.0 + 2.0 * i as f32;
        list.rect(white, Vec2::new(tip.x - (w - 1.0) * 0.5 - 0.5, tip.y - dir * i as f32), Vec2::new(w, 1.0), c);
    }
}

pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &assetkit::meta::Frame, scroll: usize, t: f32) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    let l = layout(view);
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.05, 0.45]);
    let (pp, ps) = l.panel;
    list.rect(white, pp, ps, with_alpha(BACK, 0.94));
    frame_rect(list, white, pp + Vec2::splat(2.0), ps - Vec2::splat(4.0), with_alpha(GOLD, 0.8));
    list.probe_panel(pp, ps, "nouveautes");
    text(list, main, lang.get("ui.changelog"), Vec2::new(pp.x + ps.x * 0.5, l.title_y), 2.0, WHITE, Align::Center);
    // legende : un carre de couleur par sorte de changement, centree
    let parts: Vec<(&str, Color)> = KINDS.iter().map(|k| (lang.get(k.1), k.2)).collect();
    let total: f32 = parts.iter().map(|(s, _)| main.measure(s) as f32 + 10.0).sum::<f32>() + 14.0 * (parts.len() - 1) as f32;
    let mut x = (pp.x + (ps.x - total) * 0.5).round();
    for (s, c) in parts {
        list.rect(white, Vec2::new(x, l.legend_y + 3.0), Vec2::splat(6.0), c);
        x += 10.0;
        x += text(list, main, s, Vec2::new(x, l.legend_y - 1.0), 1.0, SOFT, Align::Left) + 14.0;
    }
    let all = lines(lang, main, l.text_w);
    let scroll = scroll.min(all.len().saturating_sub(l.rows));
    for (i, line) in all.iter().skip(scroll).take(l.rows).enumerate() {
        let y = l.top + i as f32 * LH;
        if let Some(c) = line.mark {
            list.rect(white, Vec2::new(l.text_x, y + 3.0), Vec2::splat(6.0), c);
        }
        let x = if line.indent { l.text_x + 12.0 } else { l.text_x };
        text(list, main, &line.text, Vec2::new(x, y - 1.0), 1.0, if line.head { GOLD } else { SOFT }, Align::Left);
    }
    // barre de defilement entre les deux fleches
    let (up, down) = (l.up, l.down);
    if all.len() > l.rows {
        let (x, ty, th) = bar(&l);
        crate::hub::scrollbar(list, white, x, ty, th, scroll, l.rows, all.len());
        let on = |s: usize, lim: usize| if s == lim { 0.3 } else { 1.0 };
        triangle(list, white, up.0 + Vec2::new(8.0, 5.0), -1.0, with_alpha(GOLD, on(scroll, 0)));
        triangle(list, white, down.0 + Vec2::new(8.0, 11.0), 1.0, with_alpha(GOLD, on(scroll, all.len() - l.rows)));
    }
    // Retour (seul choix : toujours en surbrillance) et aide
    let (bp, bs) = l.back;
    crate::hub::focus_frame(list, ctx, bp, bs);
    let blink = (t * 3.0).fract() < 0.75;
    text(list, main, "▶", Vec2::new(bp.x + 4.0, mid_y(main, bp.y, bs.y, 1.0)), 1.0, with_alpha(GOLD, if blink { 1.0 } else { 0.6 }), Align::Left);
    text(list, main, lang.get("ui.back"), Vec2::new(bp.x + bs.x * 0.5, mid_y(main, bp.y, bs.y, 1.0)), 1.0, GOLD, Align::Center);
    text(list, main, lang.get("ui.changelog.hint"), Vec2::new(pp.x + ps.x - 12.0, mid_y(main, bp.y, bs.y, 1.0)), 1.0, [0.6, 0.6, 0.72, 1.0], Align::Right);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La version du jeu est la premiere de la liste, avec le nom de code de l'ecran titre ; chaque
    /// version a son texte dans les 7 langues, avec un prefixe connu sur chaque ligne.
    #[test]
    fn every_version_in_every_language() {
        assert_eq!(VERSIONS[0], (crate::title::VERSION, crate::title::CODENAME));
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for code in crate::lang::LANGS {
            let s = std::fs::read_to_string(root.join(format!("data/lang/{code}.ron"))).unwrap();
            let map: std::collections::HashMap<String, String> = ron::from_str(&s).unwrap();
            for (v, _) in VERSIONS {
                let text = map.get(&format!("changelog.{v}")).unwrap_or_else(|| panic!("{code} : changelog.{v} absent"));
                for line in text.lines() {
                    assert!(KINDS.iter().any(|k| line.starts_with(k.0)), "{code} {v} : {line}");
                }
            }
            for k in ["ui.changelog", "ui.changelog.new", "ui.changelog.changed", "ui.changelog.removed", "ui.changelog.fixed", "ui.changelog.hint"] {
                assert!(map.contains_key(k), "{code} : {k}");
            }
        }
    }
}
