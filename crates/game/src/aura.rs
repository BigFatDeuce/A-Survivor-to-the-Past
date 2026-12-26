//! 1.5.0 : auras : une flamme de couleur autour du personnage, purement visuelle (profil, coop, replays). Onglet du menu
//! Personnalisation (1.5.1) ; une couleur par stage gagne, deux pour les stages caches, et 38 de plus, vomies par Gay Link,
//! quand tout est gagne.
use crate::hub::{focus_frame, inside};
use crate::hud::{frame_rect, mid_y, text, wrap, BACK, GOLD};
use crate::lang::Lang;
use crate::menus::NavIn;
use crate::profile::Profile;
use crate::worldrec::{hash, rainbow};
use assetkit::meta::Frame;
use engine::app::Ctx;
use engine::assets::Atlas;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use std::f32::consts::{PI, TAU};

enum Paint {
    One(u8, u8, u8),
    Rainbow,
    /// Rouge sombre au coeur, noir au bord.
    Blood,
}
use Paint::*;

/// Dans l'ordre du menu ; la couleur `k` (moins de 9) se gagne sur le stage `k`.
#[rustfmt::skip]
const AURAS: [(&str, Paint); 49] = [
    ("green", One(56, 200, 72)), ("blue", One(48, 112, 255)), ("red", One(236, 40, 40)), ("yellow", One(255, 224, 40)), ("purple", One(152, 56, 232)),
    ("orange", One(255, 136, 24)), ("pink", One(255, 120, 184)), ("white", One(240, 244, 255)), ("black", One(26, 22, 38)), ("rainbow", Rainbow),
    ("blood", Blood),
    // les 38 couleurs de Gay Link, de plus en plus obscures
    ("gold", One(232, 184, 40)), ("silver", One(176, 188, 204)), ("magenta", One(255, 0, 200)), ("candy", One(255, 84, 160)), ("turquoise", One(48, 214, 200)),
    ("cyan", One(0, 224, 255)), ("lime", One(170, 255, 0)), ("crimson", One(190, 12, 52)), ("coral", One(255, 112, 88)), ("salmon", One(250, 146, 122)),
    ("lavender", One(184, 164, 250)), ("lilac", One(206, 150, 214)), ("indigo", One(70, 24, 190)), ("navy", One(16, 28, 110)), ("teal", One(0, 124, 124)),
    ("emerald", One(0, 164, 92)), ("jade", One(74, 176, 132)), ("mint", One(150, 250, 200)), ("olive", One(124, 124, 16)), ("khaki", One(190, 178, 112)),
    ("amber", One(255, 184, 0)), ("copper", One(196, 108, 52)), ("bronze", One(160, 112, 40)), ("rust", One(174, 66, 14)), ("chocolate", One(104, 54, 24)),
    ("ivory", One(255, 246, 214)), ("peach", One(255, 198, 156)), ("apricot", One(252, 172, 100)), ("plum", One(116, 30, 94)), ("burgundy", One(110, 10, 36)),
    ("fuchsia", One(244, 50, 136)), ("cerulean", One(40, 140, 206)), ("ultramarine", One(38, 20, 236)), ("celadon", One(156, 208, 160)), ("vermilion", One(236, 70, 24)),
    ("ochre", One(204, 128, 32)), ("puce", One(140, 78, 88)), ("goose", One(150, 142, 0)),
];
/// Couleurs a gagner stage par stage, puis avec les deux stages caches ; le reste vient avec la surprise.
const JOURNEY: usize = 9;
const BASE: usize = 11;

pub fn find(id: &str) -> Option<usize> {
    AURAS.iter().position(|a| a.0 == id)
}

fn won(p: &Profile, map: &str) -> bool {
    p.stages.get(map).is_some_and(|r| r.wins > 0)
}

/// Stage a gagner pour l'aura `k` (aucun : celles de la surprise).
fn stage_of(k: usize, stages: &[String]) -> Option<&str> {
    match k {
        0..JOURNEY => stages.get(k).map(String::as_str),
        9 => Some(crate::stages::WTF),
        10 => Some(crate::stages::RUSH),
        _ => None,
    }
}

pub fn open(k: usize, p: &Profile, stages: &[String]) -> bool {
    stage_of(k, stages).map_or(p.aura_party, |s| won(p, s))
}

/// Aura gagnee avec la premiere victoire sur ce stage.
pub fn of_stage(map: &str, stages: &[String]) -> Option<usize> {
    (0..BASE).find(|&k| stage_of(k, stages) == Some(map))
}

/// Tout est gagne : la surprise attend a la prochaine ouverture du menu.
pub fn party_due(p: &Profile, stages: &[String]) -> bool {
    !p.aura_party && !stages.is_empty() && stages.iter().all(|s| won(p, s))
}

/// Auras gagnees (le bouton du menu brille tant qu'il y en a de nouvelles).
pub fn owned(p: &Profile, stages: &[String]) -> u32 {
    (0..AURAS.len()).filter(|&k| open(k, p, stages)).count() as u32
}

/// Une aura gagnee depuis la derniere visite, ou la surprise.
pub fn news(p: &Profile, stages: &[String]) -> bool {
    party_due(p, stages) || owned(p, stages) > p.auras_seen
}

/// Cases du menu : « Aucune », puis les couleurs connues.
pub fn count(p: &Profile) -> usize {
    1 + if p.aura_party { AURAS.len() } else { BASE }
}

pub fn id(k: usize) -> &'static str {
    AURAS[k].0
}

pub fn name(lang: &Lang, k: usize) -> String {
    lang.get(&format!("aura.{}", AURAS[k].0)).to_string()
}

/// Couleur d'une aura : `depth` 0 au coeur, 1 au bord ; `h` : place dans la flamme (arc-en-ciel, tours).
pub fn tone(k: usize, depth: f32, h: f32) -> Color {
    let d = depth.clamp(0.0, 1.0);
    // couleurs en espace lineaire
    let lin = |c: [u8; 3]| c.map(|v| (v as f32 / 255.0).powf(2.2));
    let three = |core: [f32; 3], main: [f32; 3], edge: [f32; 3]| {
        let (a, b, u) = if d < 0.5 { (core, main, d * 2.0) } else { (main, edge, d * 2.0 - 1.0) };
        [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u, 1.0]
    };
    let auto = |m: [f32; 3]| {
        let lum = m[0] * 0.3 + m[1] * 0.6 + m[2] * 0.1;
        // teintes sombres : coeur a peine plus clair, pour qu'elles le restent
        let up = if lum < 0.05 { 0.1 } else { 0.5 };
        three(m.map(|v| v + (1.0 - v) * up), m, m.map(|v| v * 0.42))
    };
    match AURAS[k].1 {
        One(r, g, b) => auto(lin([r, g, b])),
        Rainbow => {
            let c = rainbow(h);
            auto([c[0], c[1], c[2]])
        }
        Blood => three(lin([236, 28, 34]), lin([128, 6, 18]), lin([10, 2, 8])),
    }
}

/// Aura autour du personnage dessine avec l'image `f`, les pieds en `at`, a l'echelle `k` ; `dash` : direction du dash en
/// cours. A appeler avant le personnage (`front` faux), puis apres.
#[allow(clippy::too_many_arguments)]
pub fn draw_hero(list: &mut DrawList, space: Space, white: &Frame, f: &Frame, at: Vec2, flip: bool, aura: usize, t: f32, dash: Option<Vec2>, k: f32, front: bool) {
    let at = at.round();
    let (w, h) = (f.w as f32 * k, f.h as f32 * k);
    list.set(space, Blend::Alpha);
    let shape = |list: &mut DrawList, off: Vec2, c: Color, a: f32| {
        list.frame(f, at + off, &Params::default().scale(Vec2::splat(k)).flip(flip).flash([c[0], c[1], c[2]], 1.0).color([1.0, 1.0, 1.0, a]));
    };
    if !front {
        // lueur au sol, qui respire
        let r = w * (0.8 + 0.06 * (t * 4.0).sin());
        for (j, a) in [(1.0, 0.14), (0.75, 0.16), (0.5, 0.2)] {
            let (rx, ry) = (r * j, (r * j * 0.42).round());
            let c = with_alpha(tone(aura, 0.6, t * 0.3), a);
            let mut y = -ry;
            while y <= ry {
                let hw = (rx * (1.0 - (y / ry.max(1.0)).powi(2)).max(0.0).sqrt()).round();
                list.rect(white, Vec2::new(at.x - hw, at.y + y - k), Vec2::new(hw * 2.0, k), c);
                y += k;
            }
        }
        // dash : silhouettes laissees derriere
        if let Some(d) = dash {
            for j in (1..=8).rev() {
                let u = j as f32 / 9.0;
                shape(list, (-d * j as f32 * 7.0 * k).round(), tone(aura, u, t * 0.6 + u), 0.6 * (1.0 - u));
            }
        }
        // la silhouette s'etire vers le haut en ondulant, du bord au coeur
        for j in (1..=4).rev() {
            let u = j as f32 / 4.0;
            let sway = ((t * 9.0 + j as f32 * 1.4).sin() * u * 1.6).round();
            let lift = (j as f32 * 1.7 + (t * 13.0 + j as f32).sin() * 0.8).round();
            let back = dash.map_or(Vec2::ZERO, |d| -d * j as f32 * 2.0);
            shape(list, (Vec2::new(sway, -lift) + back).round() * k, tone(aura, 0.35 + 0.65 * u, t * 0.6 + u * 0.3), 0.5 - 0.3 * u);
        }
        // contour net : bord a deux pixels, coeur a un pixel
        for (r, depth, a) in [(2.0, 0.8, 0.35), (1.0, 0.4, 0.95)] {
            for n in 0..8 {
                let v = Vec2::from_angle(n as f32 * TAU / 8.0);
                shape(list, Vec2::new(v.x.round(), v.y.round()) * r * k, tone(aura, depth, t * 0.6 + n as f32 / 8.0), a);
            }
        }
    }
    // flammeches : naissent autour du corps, montent en s'affinant
    let (n0, n1) = if front { (0, 4) } else { (4, 18) };
    for n in n0..n1 {
        let v = |j: u32| hash(n * 11 + j);
        let u = (t * (0.9 + 0.6 * v(0)) + v(1)).fract();
        // devant : sur les cotes seulement, le visage reste degage
        let side = v(2) * 2.0 - 1.0;
        let side = if front { side.signum() * (0.62 + 0.3 * side.abs()) } else { side * 0.72 };
        let x = side * w * (if front { 0.72 } else { 1.0 - 0.55 * u }) + (t * 7.0 + n as f32).sin() * 1.2 * k;
        let y = -v(3) * h * if front { 0.15 } else { 0.55 } - u * h * 0.85;
        let blow = dash.map_or(Vec2::ZERO, |d| -d * u * 22.0 * k);
        let s: f32 = if u < 0.3 && !front { 3.0 } else if u < 0.65 { 2.0 } else { 1.0 };
        let p = Vec2::new(x, y) + blow;
        let p = (p / k).round() * k;
        let c = with_alpha(tone(aura, u * 1.1, t * 0.6 + v(4)), (1.0 - u * u) * 0.95);
        list.rect(white, at + p - Vec2::new((s * 0.5).floor(), s) * k, Vec2::new(s, s + if s > 1.0 { 1.0 } else { 0.0 }) * k, c);
    }
    list.set(space, Blend::Alpha);
}

/// Flamme d'une case du menu (`aura` absente : grise), le pied en `c`.
fn flame(list: &mut DrawList, white: &Frame, c: Vec2, h: f32, aura: Option<usize>, t: f32) {
    let rows = h.round() as i32;
    for (size, depth) in [(1.0, 1.0), (0.74, 0.5), (0.42, 0.0)] {
        for r in 0..rows {
            let u = (r as f32 + 0.5) / rows as f32;
            // pointe en haut, ventre rond en bas ; les couches interieures sont plus basses
            let v = 1.0 - (1.0 - u) / size;
            if v <= 0.0 {
                continue;
            }
            let half = (v.powf(0.85) * (1.0 - v.powi(5)).max(0.0).sqrt() * h * 0.42 * size).round();
            let sway = ((t * 5.0 + r as f32 * 0.4).sin() * (1.0 - u) * 1.8).round();
            let col = match aura {
                Some(k) => tone(k, depth, t * 0.3 + u * 0.8),
                None => [0.03 + 0.035 * (1.0 - depth), 0.03 + 0.035 * (1.0 - depth), 0.05 + 0.05 * (1.0 - depth), 1.0],
            };
            if half > 0.0 {
                list.rect(white, Vec2::new(c.x - half + sway, c.y - rows as f32 + r as f32), Vec2::new(half * 2.0, 1.0), col);
            }
        }
    }
}

type Rect = (Vec2, Vec2);

/// `*mot*` en couleur, comme les paroles de la fee.
fn marks(s: &str) -> String {
    s.split('*').enumerate().map(|(k, w)| if k % 2 == 1 { crate::hud::hl(w) } else { w.to_string() }).collect()
}

struct Layout {
    cells: Vec<Rect>,
    cols: usize,
    back: Rect,
    panel: Rect,
}

/// Sous le cadre commun des menus (titre, onglets, Retour : `crate::hub`).
fn layout(view: Vec2, n: usize) -> Layout {
    let (m, gap) = (14.0, 4.0);
    let pw = (view.x * 0.42).clamp(190.0, 300.0).round();
    let gw = view.x - 2.0 * m - 10.0 - pw;
    let h = crate::hub::layout(view, crate::custom::TABS.len(), 0, 0, false, None);
    let top = h.tabs[0].0.y + h.tabs[0].1.y + 8.0;
    let room = h.back.0.y - 8.0 - top;
    // rangees toujours pleines : 4 x 3, puis 10 x 5
    let cols = if n > 12 { 10 } else { 4 };
    let rows = n.div_ceil(cols);
    let size = (((gw + gap) / cols as f32).min((room + gap) / rows as f32) - gap).floor().min(56.0);
    let used = cols as f32 * (size + gap) - gap;
    let x0 = (m + (gw - used) * 0.5).round();
    let y0 = (top + (room - (rows as f32 * (size + gap) - gap)) * 0.5).round();
    let cells = (0..n).map(|k| (Vec2::new(x0 + (k % cols) as f32 * (size + gap), y0 + (k / cols) as f32 * (size + gap)), Vec2::splat(size))).collect();
    Layout { cells, cols, back: h.back, panel: (Vec2::new(m + gw + 10.0, top), Vec2::new(pw, room)) }
}

/// Case choisie (validee ou cliquee ; `n` : Retour) et curseur deplace. Au-dessus de la premiere ligne : les onglets
/// (`hub::TABS_ROW`, dont gauche et droite sont traitees par `hub::input`).
pub fn input(nav: &NavIn, view: Vec2, n: usize, sel: &mut usize) -> (Option<usize>, bool) {
    use crate::hub::TABS_ROW;
    let l = layout(view, n);
    let before = *sel;
    if *sel == TABS_ROW {
        if nav.up {
            *sel = n;
        } else if nav.down {
            *sel = (l.cols / 2).min(n - 1);
        }
    } else if *sel >= n {
        if nav.up {
            *sel = ((n - 1) / l.cols * l.cols + l.cols / 2).min(n - 1);
        } else if nav.down {
            *sel = TABS_ROW;
        }
    } else {
        if nav.left || nav.right {
            *sel = crate::menus::row_step(*sel, n, l.cols, if nav.left { -1 } else { 1 });
        }
        if nav.up {
            *sel = if *sel >= l.cols { *sel - l.cols } else { TABS_ROW };
        } else if nav.down {
            *sel = if *sel + l.cols < n {
                *sel + l.cols
            } else if *sel / l.cols < (n - 1) / l.cols {
                n - 1
            } else {
                n
            };
        }
    }
    let at = |m: Vec2| l.cells.iter().chain([&l.back]).position(|r| inside(m, r.0, r.1));
    if let Some(k) = nav.hover.and_then(at) {
        *sel = k;
    }
    let mut pick = (nav.confirm && *sel != TABS_ROW).then_some(*sel);
    if nav.click {
        if let Some(k) = at(nav.mouse) {
            *sel = k;
            pick = Some(k);
        }
    }
    (pick, *sel != before)
}

/// Course de demonstration : 1,5 s dans chaque direction, un dash a la fin. Rend (sens : bas, cote, haut ; miroir ; direction
/// ; en dash ; chemin parcouru).
fn demo(t: f32) -> (usize, bool, Vec2, bool, Vec2) {
    const RUN: f32 = 1.5;
    const LEN: f32 = RUN + 0.35;
    let steps = [(1, false, Vec2::X), (0, false, Vec2::Y), (1, true, -Vec2::X), (2, false, -Vec2::Y)];
    let far = |u: f32| u.min(RUN) * 60.0 + (u - RUN).max(0.0) * 300.0;
    let u = t.rem_euclid(LEN * 4.0);
    let k = ((u / LEN) as usize).min(3);
    let mut way = Vec2::ZERO;
    for s in &steps[..k] {
        way += s.2 * far(LEN);
    }
    let v = u - k as f32 * LEN;
    let (face, flip, dir) = steps[k];
    (face, flip, dir, v >= RUN, way + dir * far(v))
}

/// Sol qui defile sous le personnage (tuiles de la plaine), coupe aux bords du cadre.
fn ground(list: &mut DrawList, tiles: &[Frame], p: Vec2, s: Vec2, scroll: Vec2) {
    if tiles.is_empty() {
        return;
    }
    let off = scroll.round();
    let (x0, y0) = ((off.x / 16.0).floor() as i32, (off.y / 16.0).floor() as i32);
    for ty in y0..=y0 + (s.y / 16.0) as i32 + 1 {
        for tx in x0..=x0 + (s.x / 16.0) as i32 + 1 {
            let mut f = tiles[crate::stages::ground_index(tx, ty, tiles.len())];
            let at = Vec2::new(tx as f32, ty as f32) * 16.0 - off;
            let cut = (-at).max(Vec2::ZERO);
            let end = (at + Vec2::new(f.w as f32, f.h as f32)).min(s);
            let at = at + cut;
            if end.x > at.x && end.y > at.y {
                (f.x, f.y) = (f.x + cut.x as u16, f.y + cut.y as u16);
                (f.w, f.h) = ((end.x - at.x) as u16, (end.y - at.y) as u16);
                list.frame(&f, p + at, &Params::default());
            }
        }
    }
}

/// Onglet des auras, dans le cadre deja dessine. `hero` : Link, celui du debut du jeu ; `given` : a qui elle est donnee.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, p: &Profile, stages: &[String], hero: &crate::visuals::CharVis, shadow: &Frame, sel: usize, t: f32, given: impl Fn(&str) -> Option<String>) {
    let view = ctx.view;
    let atlas: &Atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    let n = count(p);
    let l = layout(view, n);
    list.set(Space::Ui, Blend::Alpha);
    let worn = find(&p.aura);
    for (j, &(at, s)) in l.cells.iter().enumerate() {
        let on = j == sel;
        let k = j.checked_sub(1);
        let have = k.is_none_or(|k| open(k, p, stages));
        list.rect(white, at, s, with_alpha(BACK, if on { 0.95 } else { 0.75 }));
        let mid = at + s * 0.5;
        match k {
            None => {
                // aucune : cercle barre
                let r = (s.x * 0.26).round();
                for d in 0..48 {
                    let v = Vec2::from_angle(d as f32 / 48.0 * TAU) * r;
                    list.rect(white, (mid + v).round(), Vec2::ONE, rgb(150, 150, 180));
                }
                for d in 0..(r * 1.4) as i32 {
                    let v = d as f32 - r * 0.7;
                    list.rect(white, (mid + Vec2::new(v, -v)).round(), Vec2::ONE, rgb(150, 150, 180));
                }
            }
            Some(k) => flame(list, white, Vec2::new(mid.x.round(), at.y + s.y - (s.y * 0.16).round()), s.y * 0.68, have.then_some(k), t + j as f32 * 0.37),
        }
        if !have {
            crate::stages::padlock(list, white, at + Vec2::new(s.x - 10.0, 2.0), rgb(140, 136, 160));
        }
        if worn == k || k.is_some_and(|k| p.auras.values().any(|a| a == id(k))) {
            // portee : coin plein ; par tous les personnages : cadre dore aussi
            frame_rect(list, white, at, s, with_alpha(GOLD, if worn == k { 1.0 } else { 0.25 }));
            for r in 0..5 {
                list.rect(white, at + Vec2::new(1.0, 1.0 + r as f32), Vec2::new(5.0 - r as f32, 1.0), GOLD);
            }
        } else {
            frame_rect(list, white, at, s, with_alpha(GOLD, if have && !on { 0.25 } else { 0.0 }));
        }
        if on {
            focus_frame(list, ctx, at, s);
        }
    }
    // panneau : Link court et fonce dans les quatre directions, l'aura du curseur autour de lui
    let (pp, ps) = l.panel;
    list.rect(white, pp, ps, with_alpha(BACK, 0.92));
    frame_rect(list, white, pp + Vec2::ONE, ps - Vec2::splat(2.0), with_alpha(GOLD, 0.5));
    list.probe_panel(pp, ps, "aura");
    // sur Retour ou les onglets : celle de tous les personnages
    let k = if sel >= n { worn } else { sel.checked_sub(1) };
    let have = k.is_none_or(|k| open(k, p, stages));
    let title = k.map_or_else(|| lang.get("ui.aura_none").to_string(), |k| name(lang, k));
    let status = match k {
        Some(k) if !have => stage_of(k, stages).map(|s| marks(lang.get("ui.aura_hint")).replace("{s}", &crate::stages::stage_name(lang, s))).unwrap_or_default(),
        _ => given(k.map_or("", id)).unwrap_or_else(|| lang.get("ui.custom.choose").to_string()),
    };
    let lines = wrap(main, &status, ps.x - 20.0, 1.0);
    let ts = if main.measure(&title) as f32 * 2.0 <= ps.x - 16.0 { 2.0 } else { 1.0 };
    let below = 17.0 * ts + 2.0 * crate::hud::LINE + 14.0;
    let (gp, gs) = (pp + Vec2::splat(6.0), Vec2::new(ps.x - 12.0, ps.y - 6.0 - below));
    let (face, flip, dir, dash, way) = demo(t);
    ground(list, atlas.tiles("grass"), gp, gs, way);
    list.set(Space::Ui, Blend::Alpha);
    frame_rect(list, white, gp, gs, [0.0, 0.0, 0.0, 0.6]);
    let feet = (gp + Vec2::new(gs.x * 0.5, gs.y * 0.5 + 24.0)).round();
    list.frame(shadow, feet, &Params::default().scale(Vec2::splat(2.0)).color([0.0, 0.0, 0.0, 0.4]));
    let f = atlas.frame(hero.walk[face], t * if dash { 2.0 } else { 1.0 });
    let flip = flip != (hero.side_faces_left && face == 1);
    let dash = dash.then_some(dir);
    if let Some(k) = k {
        draw_hero(list, Space::Ui, white, f, feet, flip, k, t, dash, 2.0, false);
    }
    list.frame(f, feet, &Params::default().scale(Vec2::splat(2.0)).flip(flip));
    if let Some(k) = k {
        draw_hero(list, Space::Ui, white, f, feet, flip, k, t, dash, 2.0, true);
    }
    let mut y = gp.y + gs.y + 5.0;
    let c = if have { WHITE } else { rgb(150, 146, 170) };
    text(list, main, &title, Vec2::new(pp.x + ps.x * 0.5, y), ts, c, Align::Center);
    y += 17.0 * ts + 2.0;
    for line in lines.iter().take(2) {
        text(list, main, line, Vec2::new(pp.x + ps.x * 0.5, y), 1.0, rgb(210, 210, 236), Align::Center);
        y += crate::hud::LINE;
    }
}

/// Bouton a gauche de Retour dans la grille des personnages (« Tous » : donner une aura a tous ; sinon « Personnalisation ») : souris, clavier et manette (gauche depuis Retour, `back_sel`), pendant de `hub::search_nav`.
pub fn nav(nav: &NavIn, (p, s): Rect, sel: &mut usize, back_sel: usize) -> Option<crate::hub::Search> {
    use crate::hub::{Search, AURA_ROW};
    if nav.click && inside(nav.mouse, p, s) {
        return Some(Search::Open);
    }
    let over = nav.hover.map(|m| inside(m, p, s));
    if *sel != AURA_ROW {
        if over == Some(true) || (*sel == back_sel && nav.left) {
            *sel = AURA_ROW;
            return Some(Search::Moved);
        }
        return None;
    }
    if nav.confirm {
        return Some(Search::Open);
    }
    if nav.right {
        *sel = back_sel;
        return Some(Search::Moved);
    }
    if nav.up || nav.down || nav.back || nav.search || nav.tab_prev || nav.tab_next || nav.click || nav.wheel != 0 || over == Some(false) {
        *sel = back_sel;
        return None;
    }
    Some(Search::Stay)
}

/// `all` (bouton « Tous ») : ils la portent deja tous.
pub fn draw_button(list: &mut DrawList, ctx: &Ctx, label: &str, (p, s): Rect, on: bool, all: bool) {
    let main = ctx.atlas.font("main");
    let white = &ctx.atlas.white;
    list.rect(white, p, s, with_alpha(BACK, if on { 0.95 } else { 0.75 }));
    if all {
        frame_rect(list, white, p, s, with_alpha(crate::hub::GREEN, 0.9));
    }
    if on {
        focus_frame(list, ctx, p, s);
    }
    list.probe_panel(p, s, "tous");
    text(list, main, label, Vec2::new(p.x + s.x * 0.5, mid_y(main, p.y, s.y, 1.0)), 1.0, if on { GOLD } else { rgb(210, 210, 236) }, Align::Center);
}

// ------------------------------------------------------------------------------------------
// La surprise : tous les stages gagnes, Gay Link est si heureux qu'il en vomit des auras

/// Il saute de joie, se fige, vomit ; le texte est lisible a `PARTY_READY`.
const SICK: f32 = 2.2;
const SPEW: f32 = 3.0;
const DONE: f32 = 7.0;
pub const PARTY_READY: f32 = 4.5;

/// Sons entre deux instants : (son, volume, hauteur).
pub fn party_sounds(t0: f32, t1: f32) -> Vec<(&'static str, f32, f32)> {
    let hit = |at: f32| t0 <= at && t1 > at;
    let mut v = Vec::new();
    if hit(0.0) {
        v.push(("roll_fanfare", 1.0, 1.0));
    }
    for k in 0..4 {
        if hit(0.3 + k as f32 * 0.45) {
            v.push(("roc_feather", 0.7, 1.0 + k as f32 * 0.08));
        }
    }
    if hit(SPEW) {
        v.push(("offering_splash", 1.0, 0.8));
    }
    // une note par aura qui jaillit
    for k in 0..38 {
        if hit(SPEW + 0.4 + k as f32 * 0.09) {
            v.push(("rupee", 0.35, 0.8 + k as f32 * 0.025));
        }
    }
    if hit(DONE) {
        v.push(("evolution", 0.9, 1.0));
    }
    v
}

pub fn draw_party(list: &mut DrawList, ctx: &Ctx, lang: &Lang, t: f32) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    for k in 0..16 {
        let u = k as f32 / 15.0;
        let h = (view.y / 16.0).ceil();
        list.rect(white, Vec2::new(0.0, k as f32 * h), Vec2::new(view.x, h), [0.03 + 0.05 * u, 0.01 + 0.03 * u, 0.08 + 0.12 * u, 1.0]);
    }
    list.probe_layer();
    // texte en bas, dans son cadre
    let w = (view.x - 24.0).min(520.0).round();
    let lines = wrap(main, &marks(lang.get("ui.aura_party")), w - 24.0, 1.0);
    // cadre a la largeur du texte
    let w = lines.iter().map(|l| main.measure(l)).max().unwrap_or(0) as f32 + 24.0;
    let bh = lines.len() as f32 * crate::hud::LINE + 14.0;
    let (bp, bs) = (Vec2::new(((view.x - w) * 0.5).round(), view.y - bh - 8.0), Vec2::new(w, bh));
    let floor = bp.y - 14.0;
    let title = lang.get("ui.aura_party_title");
    let ts = (1..=3).rev().map(|k| k as f32).find(|k| main.measure(title) as f32 * k <= view.x - 24.0).unwrap_or(1.0);
    crate::worldrec::rainbow_text(list, main, title, Vec2::new(view.x * 0.5, 10.0), ts, t, (t / 0.3).min(1.0));

    // Gay Link, a gauche : bonds de joie, puis plie en deux
    let hx = (view.x * 0.27).round();
    let spewing = (SPEW..DONE).contains(&t);
    let hop = if t < SICK { ((t - 0.3).max(0.0) / 0.45 * PI).sin().abs() * 16.0 } else { 0.0 };
    let shake = if (SICK..DONE).contains(&t) { ((t * 45.0).sin() * 1.5).round() } else { 0.0 };
    let sc = if view.y >= 300.0 { 4.0 } else { 3.0 };
    let side = (SICK..DONE).contains(&t);
    if let Some(a) = atlas.find("zspr_pridelink", if side { "idle_side" } else { "walk_down" }) {
        let f = atlas.frame(a, t);
        let squash = if (SICK..SPEW).contains(&t) { 1.0 + 0.12 * ((t - SICK) / (SPEW - SICK)) } else { 1.0 };
        // le teint verdit juste avant
        let green = if (SICK..SPEW).contains(&t) { 0.35 * (t - SICK) / (SPEW - SICK) } else if spewing { 0.2 } else { 0.0 };
        list.frame(f, Vec2::new(hx + shake, floor - hop.round()), &Params::default().scale(Vec2::new(sc * squash, sc / squash)).flash([0.2, 0.8, 0.2], green));
    }
    // le jet : gouttes de toutes les couleurs qui retombent en flaque
    let mouth = Vec2::new(hx + 6.0 * sc, floor - 9.0 * sc);
    let land = Vec2::new(view.x * 0.5, floor);
    if t >= SPEW {
        let flood = ((t - SPEW - 0.4) / 2.5).clamp(0.0, 1.0);
        for r in 0..6 {
            let u = r as f32 / 5.0;
            let hw = (view.x * 0.17 * flood * (1.0 - (u * 2.0 - 1.0).powi(2) * 0.8).max(0.0).sqrt()).round();
            for j in 0..12 {
                let c = rainbow(j as f32 / 12.0 + t * 0.35 + u * 0.1);
                list.rect(white, Vec2::new((land.x - hw + hw * j as f32 / 6.0).floor(), floor - 4.0 + r as f32 * 2.0), Vec2::new((hw / 6.0).ceil(), 2.0), c);
            }
        }
        for n in 0..150u32 {
            let born = SPEW + n as f32 * 0.026;
            let u = (t - born) / 0.55;
            if born > DONE - 0.3 || !(0.0..1.0).contains(&u) {
                continue;
            }
            let end = land + Vec2::new((hash(n) - 0.5) * 50.0, 0.0);
            let p = mouth.lerp(end, u) - Vec2::new(0.0, (u * PI).sin() * 16.0 - (hash(n + 9) - 0.5) * 12.0 * u);
            list.rect(white, p.round(), Vec2::splat(3.0 + (hash(n + 3) * 3.0).floor()), rainbow(n as f32 * 0.043));
        }
    }
    // les 38 auras jaillissent de la flaque et se rangent dans le ciel
    let cols = 13;
    let top = 10.0 + 17.0 * ts + 10.0;
    let step = Vec2::new(((view.x * 0.56) / cols as f32).floor(), ((floor - 34.0 - top) / 3.0).clamp(16.0, 30.0).floor());
    for k in 0..AURAS.len() - BASE {
        let born = SPEW + 0.4 + k as f32 * 0.09;
        if t < born {
            break;
        }
        let u = ((t - born) / 0.6).min(1.0);
        let e = 1.0 - (1.0 - u).powi(3);
        let row = k / cols;
        let home = Vec2::new(view.x * 0.4 + (k % cols) as f32 * step.x + step.x * 0.5, top + (row as f32 + 0.8) * step.y + ((t * 2.0 + k as f32 * 0.5).sin() * 1.5).round());
        let p = land.lerp(home, e) - Vec2::new(0.0, (u * PI).sin() * 24.0);
        flame(list, white, p.round(), (step.y * 0.72).min(18.0), Some(BASE + k), t + k as f32 * 0.3);
    }
    if t < SICK {
        crate::worldrec::confetti(list, white, view, t + 0.6, 40, |k| rainbow(k as f32 * 0.137));
    }
    list.rect(white, bp, bs, with_alpha(BACK, 0.95));
    frame_rect(list, white, bp, bs, with_alpha(GOLD, 0.8));
    list.probe_panel(bp, bs, "surprise");
    let mut left = if t >= PARTY_READY { usize::MAX } else { ((t - 0.5).max(0.0) * 60.0) as usize };
    for (j, line) in lines.iter().enumerate() {
        let part: String = line.chars().take(left).collect();
        left = left.saturating_sub(line.chars().count());
        text(list, main, &part, Vec2::new(bp.x + 12.0, bp.y + 7.0 + j as f32 * crate::hud::LINE), 1.0, WHITE, Align::Left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cinquante choix avec « Aucune », des noms uniques, et tout s'ouvre dans l'ordre prevu.
    #[test]
    fn fifty_choices_unlock_in_order() {
        assert_eq!(AURAS.len() + 1, 50);
        let ids: std::collections::BTreeSet<_> = AURAS.iter().map(|a| a.0).collect();
        assert_eq!(ids.len(), AURAS.len());
        let mut stages: Vec<String> = (0..10).map(|k| format!("s{k}")).collect();
        stages.extend([crate::stages::WTF.to_string(), crate::stages::RUSH.to_string()]);
        let mut p = Profile::default();
        assert_eq!((owned(&p, &stages), count(&p)), (0, 12));
        for (k, s) in stages.clone().iter().enumerate() {
            assert!(!party_due(&p, &stages));
            p.stages.entry(s.clone()).or_default().wins = 1;
            // le dixieme stage (la Pyramide) ouvre les rideaux, pas une aura
            assert_eq!(owned(&p, &stages), (k + 1 - (k >= 9) as usize) as u32);
        }
        assert!(party_due(&p, &stages) && !open(BASE, &p, &stages));
        p.aura_party = true;
        assert_eq!((owned(&p, &stages), count(&p)), (49, 50));
        assert!(!party_due(&p, &stages));
    }

    /// Fleches et souris atteignent chaque case et Retour, a toutes les tailles d'ecran.
    #[test]
    fn grid_reaches_everything() {
        for view in [Vec2::new(480.0, 270.0), Vec2::new(480.0, 360.0), Vec2::new(640.0, 360.0), Vec2::new(860.0, 360.0)] {
            for n in [12, 50] {
                let l = layout(view, n);
                assert_eq!(l.cells.len(), n);
                assert!(l.cells.iter().all(|c| c.0.x >= 0.0 && c.0.x + c.1.x <= l.panel.0.x && c.0.y + c.1.y <= l.back.0.y), "{view} {n}");
                let mut seen = std::collections::BTreeSet::from([0]);
                let mut todo = vec![0];
                while let Some(s) = todo.pop() {
                    for d in 0..4 {
                        let mut sel = s;
                        input(&NavIn { up: d == 0, down: d == 1, left: d == 2, right: d == 3, ..NavIn::default() }, view, n, &mut sel);
                        if seen.insert(sel) {
                            todo.push(sel);
                        }
                    }
                }
                // chaque case, Retour, les onglets
                assert_eq!(seen.len(), n + 2);
            }
        }
    }
}
