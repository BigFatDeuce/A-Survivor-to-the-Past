//! Stages : choix du stage (deblocage en gagnant le precedent) et ecran de victoire.
use crate::hud::{frame_rect, text, wrap, BACK, GOLD};
use crate::lang::Lang;
use crate::menus::{input_rects, NavIn};
use crate::profile::Profile;
use engine::app::Ctx;
use engine::assets::Atlas;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::defs::{Content, MapDef};
use sim::World;

const SOFT: Color = rgb(210, 210, 236);
/// Rubis verts (ecrans de fin : ceux ramasses en partie).
pub const GREEN_RUPEE: Color = rgb(120, 230, 120);
const DIMMED: Color = rgb(120, 116, 140);
const WIN: Color = rgb(250, 214, 90);

/// Stages proposes, dans l'ordre (les cartes de rang 0 sont des arenes d'essai).
pub fn stage_ids(content: &Content) -> Vec<String> {
    let mut v: Vec<(&u32, &String)> = content.maps.iter().filter(|(_, m)| m.order > 0).map(|(id, m)| (&m.order, id)).collect();
    v.sort();
    v.into_iter().map(|(_, id)| id.clone()).collect()
}

/// 1.6.0 : stages du « DLC » (The Minish Cap), dans l'ordre.
pub fn dlc_ids(content: &Content) -> Vec<String> {
    let mut v: Vec<(u32, &String)> = content.maps.iter().filter(|(_, m)| m.dlc > 0).map(|(id, m)| (m.dlc, id)).collect();
    v.sort();
    v.into_iter().map(|(_, id)| id.clone()).collect()
}

/// Le « DLC » s'ouvre une fois les trois premiers stages gagnes ; un prestige ne le referme pas (mais efface ses victoires).
pub fn dlc_open(ids: &[String], p: &Profile) -> bool {
    p.prestige > 0 || ids.iter().take(3).all(|id| p.won(id))
}

/// Texte ou un visiteur est nomme : celui qui tient son role dans ce stage.
pub fn cast_text(lang: &Lang, roles: &std::collections::BTreeMap<String, String>, key: &str) -> String {
    roles.iter().filter(|(who, _)| *who != "npc_witch").fold(lang.get(key).to_string(), |s, (who, by)| {
        let name = lang.get(&format!("enemy.{by}"));
        let s = s.replace(lang.get(&format!("enemy.{who}")), name);
        // l'article s'accorde devant une voyelle (anglais, francais, italien)
        if !name.starts_with(['A', 'E', 'I', 'O', 'U']) {
            return s;
        }
        let l = format!("L'{name}");
        s.replace(&format!("A {name}"), &format!("An {name}")).replace(&format!("Le {name}"), &l).replace(&format!("Il {name}"), &l)
    })
}

/// 1.5.0 : la Pyramide, derniere du voyage ; la gagner leve le rideau des deux stages caches qui la suivent.
pub const LAST: usize = 9;
pub const WTF: &str = "pyramid_wtf";
/// Boss Rush : pas de score, un temps.
pub const RUSH: &str = "boss_rush";

/// Case (ou stage) `k` d'une grille des `n` stages : les deux caches de part et d'autre de la Pyramide. Echange : sert dans les deux sens.
pub fn grid_slot(k: usize, n: usize) -> usize {
    if n == LAST + 3 && k >= LAST && k < n { [LAST + 1, LAST, LAST + 2][k - LAST] } else { k }
}

/// Stage cache derriere un rideau tant que la Pyramide n'est pas gagnee.
pub fn curtain(ids: &[String], k: usize) -> bool {
    k > LAST && k < ids.len()
}

/// Stages du voyage (sans les deux caches) deja gagnes.
pub fn journey(p: &Profile) -> usize {
    p.stages.iter().filter(|(id, r)| r.wins > 0 && ![WTF, RUSH].contains(&id.as_str()) && !aside(id)).count()
}

/// Stages gagnes et total, jeu par jeu (A Link to the Past, The Minish Cap) ; les deux caches comptent une fois leur rideau leve.
/// Celui de l'arbre Mojo ne se gagne qu'en equipe : il n'y est pas.
pub fn tally(content: &Content, p: &Profile) -> [(usize, usize); 2] {
    let mut past = stage_ids(content);
    if !p.won("pyramid") {
        past.truncate(LAST + 1);
    }
    [past, dlc_ids(content)].map(|ids| (ids.iter().filter(|id| p.won(id)).count(), ids.len()))
}

/// Hors du voyage : stages du DLC, et (1.7.0, en coop) celui de l'arbre Mojo.
pub fn aside(id: &str) -> bool {
    id.starts_with("mc_") || id == crate::quest::FIRST
}

/// Un stage est ouvert si c'est le premier ou si le precedent a ete gagne (stages caches : la Pyramide).
pub fn unlocked(ids: &[String], profile: &Profile, k: usize) -> bool {
    if curtain(ids, k) {
        return profile.won(&ids[LAST]);
    }
    // un stage deja gagne reste ouvert (l'ordre des stages a change en 0.6.3)
    k == 0 || ids.get(k - 1).is_some_and(|p| profile.won(p)) || ids.get(k).is_some_and(|s| profile.won(s))
}

/// 1.5.0 : nouveau joueur (aucun stage gagne, le deuxieme est donc ferme) sur le premier stage : une fee le ranime
/// une fois par partie.
pub fn helped(ids: &[String], profile: &Profile, map: &str) -> bool {
    ids.first().is_some_and(|s| s == map) && profile.stages.values().all(|r| r.wins == 0)
}

/// 1.5.0 : cadeau de la Grande Fee : premiere defaite ou victoire d'un nouveau joueur (`profile` : avant la partie),
/// pas une partie quittee.
pub fn gift_due(ids: &[String], profile: &Profile, map: &str, ended: bool) -> bool {
    ended && !profile.gift && helped(ids, profile, map)
}

/// Premier stage ouvert et pas encore gagne (sinon le dernier ouvert).
pub fn suggested(ids: &[String], profile: &Profile) -> usize {
    (0..ids.len()).find(|&k| unlocked(ids, profile, k) && !profile.won(&ids[k])).unwrap_or_else(|| {
        (0..ids.len()).rev().find(|&k| unlocked(ids, profile, k)).unwrap_or(0)
    })
}

/// Tuile du sol en (tx, ty) : surtout la tuile de base, quelques touffes, fleurs et buissons.
pub fn ground_index(tx: i32, ty: i32, n: usize) -> usize {
    // un carre de tuiles : un motif qui se repete tel quel (Bois Minish)
    if n >= 16 {
        let w = n.isqrt() as i32;
        return (ty.rem_euclid(w) * w + tx.rem_euclid(w)) as usize;
    }
    let h = (tx.wrapping_mul(73856093) ^ ty.wrapping_mul(19349663)) as u32;
    let h = h.wrapping_mul(2654435761) >> 16;
    let r = h % 1000;
    let idx = match r {
        0..=919 => 0,
        920..=969 => 1 + (h / 1000 % 3) as usize,
        970..=996 => 4 + (h / 1000 % 2) as usize,
        _ => 6,
    };
    idx.min(n.saturating_sub(1))
}

pub fn fmt_time(secs: f32) -> String {
    let s = secs.max(0.0) as u32;
    format!("{:02}:{:02}", s / 60, s % 60)
}

pub fn stage_name(lang: &Lang, id: &str) -> String {
    lang.get(&format!("map.{id}.name")).to_string()
}

// ---------------------------------------------------------------------------------------------
// Choix du stage

pub struct SelectLayout {
    /// 1.4.1 : cartes des stages (3 par rangee, la derniere centree) puis « Retour ».
    pub items: Vec<(Vec2, Vec2)>,
    /// Bandeau du stage choisi (sous la grille, a gauche de « Retour »).
    pub panel: (Vec2, Vec2),
    pub title_y: f32,
}

const COLS: usize = 3;
const GAP: f32 = 5.0;
/// Bandeau du nom en haut d'une carte, puis 3 rangees de sol de 16 px.
const BAND: f32 = 19.0;
const CARD_H: f32 = BAND + 48.0 + 2.0;

/// 1.6.0 : logo de The Minish Cap, au-dessus des stages du DLC (a la place du titre de l'ecran).
const LOGO: Vec2 = Vec2::new(164.0, 83.0);

/// 1.4.1 : grille de cartes (3 par rangee), bandeau du stage choisi et « Retour » en bas ; `dlc` : sous le logo.
pub fn select_layout(view: Vec2, n: usize, dlc: bool) -> SelectLayout {
    let m = 14.0;
    let w = view.x - 2.0 * m;
    let cw = ((w - GAP * (COLS - 1) as f32) / COLS as f32).floor();
    let rows = n.div_ceil(COLS);
    // deux lignes de texte (17 px) et leur marge : rien ne touche le cadre
    let bottom_h = 44.0;
    // cartes : hauteur fixe si elle tient, sinon partagee
    let y0 = if dlc { LOGO.y + 11.0 } else { 44.0 };
    let room = view.y - y0 - bottom_h - 10.0 - GAP * (rows.max(1) - 1) as f32;
    let ch = CARD_H.min((room / rows.max(1) as f32).floor());
    let mut items: Vec<(Vec2, Vec2)> = (0..n)
        .map(|k| {
            let (r, c) = (k / COLS, grid_slot(k, n) % COLS);
            // derniere rangee incomplete : centree
            let in_row = (n - r * COLS).min(COLS);
            let x0 = m + ((COLS - in_row) as f32 * (cw + GAP) * 0.5).round();
            (Vec2::new(x0 + c as f32 * (cw + GAP), y0 + r as f32 * (ch + GAP)), Vec2::new(cw, ch))
        })
        .collect();
    let by = (y0 + rows as f32 * (ch + GAP) + 3.0).min(view.y - bottom_h - 6.0);
    let back_w = 96.0;
    items.push((Vec2::new(m + w - back_w, by), Vec2::new(back_w, bottom_h)));
    SelectLayout { items, panel: (Vec2::new(m, by), Vec2::new(w - back_w - GAP, bottom_h)), title_y: 10.0 }
}

/// Grille du choix des stages : fleches et joystick (la carte vraiment dans cette direction : depuis la
/// derniere rangee centree, haut remonte sur la carte du dessus), souris, manette, tactile.
pub fn input_select(nav: &NavIn, view: Vec2, n: usize, dlc: bool, sel: &mut usize) -> (Option<usize>, bool) {
    let l = select_layout(view, n, dlc);
    let before = *sel;
    let plain = NavIn { up: false, down: false, left: false, right: false, ..*nav };
    for nav in crate::menus::steps(nav) {
        if let Some(k) = crate::menus::nav_dir(&nav).and_then(|d| crate::menus::step_dir(&l.items, *sel, d)) {
            *sel = k;
        }
    }
    let (pick, moved) = input_rects(&plain, &l.items, sel);
    (pick, moved || *sel != before)
}

/// Couleur propre a chaque stage (liseré et nom de sa carte).
fn stage_color(id: &str) -> Color {
    match id {
        "hyrule_field" => rgb(120, 220, 110),
        "desert" => rgb(240, 200, 110),
        "death_mountain" => rgb(235, 120, 80),
        "hyrule_castle" => rgb(150, 180, 240),
        "dark_palace" => rgb(200, 120, 240),
        "swamp" => rgb(110, 200, 170),
        "lost_woods" => rgb(80, 200, 90),
        "thieves_town" => rgb(210, 170, 130),
        "ice_lake" => rgb(160, 230, 255),
        "pyramid" => rgb(255, 210, 70),
        "mc_hyrule_field" => rgb(190, 232, 64),
        "mc_minish_woods" => rgb(255, 140, 214),
        "mc_melari_mine" => rgb(255, 150, 60),
        "mc_castor_wilds" => rgb(72, 200, 224),
        "mc_royal_valley" => rgb(178, 110, 230),
        "mc_wind_ruins" => rgb(236, 206, 120),
        "mc_dark_castle" => rgb(120, 140, 220),
        "inside_deku" => rgb(150, 200, 90),
        RUSH => rgb(200, 28, 36),
        _ => GOLD,
    }
}

/// Petit cadenas (pixel art) : stage verrouille.
pub(crate) fn padlock(list: &mut DrawList, white: &assetkit::meta::Frame, p: Vec2, c: Color) {
    list.rect(white, p + Vec2::new(1.0, 0.0), Vec2::new(5.0, 1.0), c);
    list.rect(white, p + Vec2::new(1.0, 0.0), Vec2::new(1.0, 4.0), c);
    list.rect(white, p + Vec2::new(5.0, 0.0), Vec2::new(1.0, 4.0), c);
    list.rect(white, p + Vec2::new(0.0, 4.0), Vec2::new(7.0, 5.0), c);
    list.rect(white, p + Vec2::new(3.0, 6.0), Vec2::new(1.0, 2.0), [0.0, 0.0, 0.0, c[3]]);
}

/// Pendentif dore (losange) : stage gagne.
fn pendant(list: &mut DrawList, white: &assetkit::meta::Frame, p: Vec2, c: Color) {
    for (k, w) in [1.0, 3.0, 5.0, 7.0, 5.0, 3.0, 1.0].iter().enumerate() {
        list.rect(white, p + Vec2::new((7.0 - w) * 0.5, k as f32), Vec2::new(*w, 1.0), c);
    }
}

/// Sol d'un stage remplissant exactement `size` (les tuiles du bord sont coupees). Pas de decor : il
/// passerait sous l'accroche de la carte.
fn preview(list: &mut DrawList, atlas: &Atlas, map: &MapDef, pos: Vec2, size: Vec2, seed: i32, locked: bool) {
    list.set(Space::Ui, Blend::Alpha);
    let tiles = atlas.tiles(&map.ground);
    let tint = if locked { [0.3, 0.3, 0.35, 1.0] } else { [1.0f32; 4] };
    let (cols, rows) = ((size.x / 16.0).ceil() as i32, (size.y / 16.0).ceil() as i32);
    if !tiles.is_empty() {
        for ty in 0..rows {
            for tx in 0..cols {
                let mut f = tiles[ground_index(tx + seed, ty, tiles.len())];
                let at = Vec2::new(tx as f32 * 16.0, ty as f32 * 16.0);
                f.w = f.w.min((size.x - at.x).max(0.0) as u16);
                f.h = f.h.min((size.y - at.y).max(0.0) as u16);
                if f.w > 0 && f.h > 0 {
                    list.frame(&f, pos + at, &Params::default().color(tint));
                }
            }
        }
    }
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Cadre arc-en-ciel qui tourne autour d'une carte (`w` pixels d'epaisseur).
fn rainbow_frame(list: &mut DrawList, white: &assetkit::meta::Frame, p: Vec2, s: Vec2, w: f32, t: f32) {
    const SEG: f32 = 4.0;
    let around = 2.0 * (s.x + s.y);
    let mut seg = |at: Vec2, size: Vec2, d: f32| list.rect(white, at, size, crate::worldrec::rainbow(d / around * 2.0 - t * 0.25));
    let (nx, ny) = ((s.x / SEG).ceil() as i32, (s.y / SEG).ceil() as i32);
    for k in 0..nx {
        let x = k as f32 * SEG;
        let l = SEG.min(s.x - x);
        seg(p + Vec2::new(x, 0.0), Vec2::new(l, w), x);
        seg(p + Vec2::new(x, s.y - w), Vec2::new(l, w), 2.0 * s.x + s.y - x);
    }
    for k in 0..ny {
        let y = k as f32 * SEG;
        let l = SEG.min(s.y - y);
        seg(p + Vec2::new(0.0, y), Vec2::new(w, l), around - y);
        seg(p + Vec2::new(s.x - w, y), Vec2::new(w, l), s.x + y);
    }
}

/// Battement de coeur (deux coups puis un silence), de 0 a 1.
fn heartbeat(t: f32) -> f32 {
    let u = (t * 0.8).fract();
    let hit = |at: f32, len: f32| if u < at { 0.0 } else { (1.0 - (u - at) / len).max(0.0) };
    hit(0.0, 0.22).max(0.7 * hit(0.24, 0.4))
}

/// Cadre du Boss Rush, l'inverse de l'arc-en-ciel : presque noir, deux lueurs de sang y rampent en sens contraire et
/// il bat comme un coeur.
fn dread_frame(list: &mut DrawList, white: &assetkit::meta::Frame, p: Vec2, s: Vec2, w: f32, t: f32) {
    const SEG: f32 = 2.0;
    let around = 2.0 * (s.x + s.y);
    let beat = heartbeat(t);
    let mut seg = |at: Vec2, size: Vec2, d: f32| {
        // distance derriere la tete de la lueur : vive devant, longue traine
        let u = ((d / around) * 2.0 + t * 0.16).fract();
        let k = ((1.0 - u * 1.7).max(0.0).powi(2) + 0.1 * beat).min(1.0);
        list.rect(white, at, size, [0.012 + 0.6 * k, 0.012 * k * k, 0.002 + 0.006 * k, 1.0]);
    };
    let (nx, ny) = ((s.x / SEG).ceil() as i32, (s.y / SEG).ceil() as i32);
    for k in 0..nx {
        let x = k as f32 * SEG;
        let l = SEG.min(s.x - x);
        seg(p + Vec2::new(x, 0.0), Vec2::new(l, w), x);
        seg(p + Vec2::new(x, s.y - w), Vec2::new(l, w), 2.0 * s.x + s.y - x);
    }
    for k in 0..ny {
        let y = k as f32 * SEG;
        let l = SEG.min(s.y - y);
        seg(p + Vec2::new(0.0, y), Vec2::new(w, l), around - y);
        seg(p + Vec2::new(s.x - w, y), Vec2::new(w, l), s.x + y);
    }
}

/// Fond de la carte du Boss Rush : flammes sombres, noires au coeur, qui lechent la carte depuis le bas ; braises.
fn dread_fire(list: &mut DrawList, white: &assetkit::meta::Frame, (p, s): (Vec2, Vec2), t: f32, on: bool) {
    const W: f32 = 2.0;
    let beat = heartbeat(t);
    let hot = (if on { 1.25 } else { 0.8 }) * (1.0 + 0.5 * beat);
    for k in 0..(s.x / W).ceil() as i32 {
        let x = k as f32 * W;
        // plus hautes vers les bords : le milieu reste a la Triforce
        let side = ((x / s.x - 0.5).abs() * 2.0).powi(2);
        // langues pointues (deux rangs qui se croisent), chacune grandit et retombe a son rythme
        let tongue = |step: f32, drift: f32, speed: f32| {
            let u = x / step + (t * drift).sin() * 0.35;
            let tall = 0.6 + 0.4 * (u.floor() * 2.4 + t * speed).sin();
            (1.0 - (u.fract() * 2.0 - 1.0).abs()).powf(1.6) * tall
        };
        let h = s.y * (0.1 + 0.18 * side) + s.y * (0.3 + 0.35 * side) * tongue(15.0, 0.7, 2.6).max(0.8 * tongue(9.0, -1.1, 3.7));
        let w = W.min(s.x - x);
        for (part, c) in [(1.0, [0.2, 0.004, 0.003]), (0.74, [0.07, 0.001, 0.002]), (0.46, [0.008, 0.0, 0.001])] {
            let h = (h * part).round().min(s.y);
            list.rect(white, p + Vec2::new(x, s.y - h), Vec2::new(w, h), [c[0] * hot, c[1] * hot, c[2], 1.0]);
        }
    }
    for k in 0..if on { 14 } else { 9 } {
        let seed = k as f32 * 0.618;
        let u = (t * (0.22 + 0.13 * (seed * 7.0).fract()) + seed).fract();
        let x = ((seed * 5.3).fract() * (s.x - 6.0) + 3.0 + (t * 1.7 + k as f32).sin() * 2.0).round();
        list.rect(white, p + Vec2::new(x, ((1.0 - u) * (s.y - 3.0)).round()), Vec2::ONE, with_alpha(rgb(255, 70, 40), 1.0 - u));
    }
}

/// Carte d'un stage cache, rideau leve : son nom, et au milieu Gay Link dans un cadre de toutes les couleurs (Pyramid of
/// WTF?) ou une Triforce qui tourne dans des flammes d'ombre (Boss Rush). Pas de description.
#[allow(clippy::too_many_arguments)]
fn secret_card(list: &mut DrawList, ctx: &Ctx, lang: &Lang, map: &MapDef, id: &str, (p, s): (Vec2, Vec2), won: bool, on: bool, t: f32) {
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    let wtf = id == WTF;
    let c = if wtf { crate::worldrec::rainbow(t * 0.12) } else { stage_color(id) };
    let area = (p + Vec2::new(1.0, BAND), Vec2::new(s.x - 2.0, s.y - BAND - 1.0));
    list.rect(white, p, s, [0.02, 0.02, 0.06, 1.0]);
    preview(list, atlas, map, area.0, area.1, if wtf { 5 } else { 11 }, false);
    list.set(Space::Ui, Blend::Alpha);
    list.rect(white, area.0, area.1, if wtf { [0.0, 0.0, 0.04, 0.12] } else { [0.012, 0.0, 0.005, 0.95] });
    if !wtf {
        dread_fire(list, white, area, t, on);
    }
    let mid = area.0 + area.1 * 0.5;
    // halo derriere l'image, plus vif quand la carte est choisie
    list.set(Space::Ui, Blend::Add);
    for r in 0..5 {
        // largeur impaire si le milieu de la carte tombe au milieu d'un pixel : halo symetrique
        let w = Vec2::new(66.0 - r as f32 * 12.0 + mid.x.fract() * 2.0, area.1.y);
        let col = if wtf { crate::worldrec::rainbow(t * 0.2 + r as f32 * 0.17) } else { [0.25, 0.004, 0.004, 1.0] };
        let a = if wtf { 0.0 } else { 0.08 * heartbeat(t) };
        list.rect(white, Vec2::new(mid.x - w.x * 0.5, area.0.y), w, with_alpha(col, a + if on { 0.1 } else { 0.06 }));
    }
    list.set(Space::Ui, Blend::Alpha);
    if wtf {
        if let Some(a) = atlas.find("zspr_pridelink", "walk_down") {
            // en buste, deux fois plus grand (jamais une taille intermediaire : des pixels se perdraient)
            let f = atlas.frame(a, t);
            let show = ((area.1.y - 3.0) / 2.0).floor().min(f.h as f32) as u16;
            let bust = assetkit::meta::Frame { h: show, py: 0, ..*f };
            list.frame(&bust, Vec2::new(mid.x.floor(), area.0.y + area.1.y - show as f32 * 2.0), &Params::default().scale(Vec2::splat(2.0)));
        }
    } else {
        crate::title::triforce(list, ctx, mid, ((area.1.y - 2.0) / 4.0 - 0.5).floor() as i32, t, None, 1.0);
    }
    let dim = if wtf { 0.55 } else { 0.13 };
    list.rect(white, p, Vec2::new(s.x, BAND), with_alpha([c[0] * dim, c[1] * dim, c[2] * dim, 1.0], if on || !wtf { 1.0 } else { 0.85 }));
    list.rect(white, p + Vec2::new(0.0, BAND - 1.0), Vec2::new(s.x, 1.0), with_alpha(c, 0.9));
    let name = crate::worldboard::clip(main, &stage_name(lang, id), s.x - 36.0);
    text(list, main, &name, Vec2::new(p.x + s.x * 0.5, p.y + 2.0), 1.0, if on { WHITE } else { rgb(236, 236, 250) }, Align::Center);
    if won {
        pendant(list, white, Vec2::new(p.x + s.x - 12.0, p.y + 4.0), WIN);
    }
}

/// Rideau de theatre rouge : deux pans plisses qui s'ecartent (`lift` : 0 ferme, 1 ouvert), lambrequin a franges d'or.
fn draw_curtain(list: &mut DrawList, white: &assetkit::meta::Frame, (p, s): (Vec2, Vec2), lift: f32, t: f32, on: bool) {
    const W: f32 = 2.0;
    list.set(Space::Ui, Blend::Alpha);
    let half = s.x * 0.5;
    let n = (half / W).ceil() as i32;
    let glow = if on { 1.12 } else { 0.92 };
    let sway = if on { 1.6 } else { 0.8 };
    for side in 0..2 {
        for k in 0..n {
            // position dans le tissu (0 : au mur, 1 : au milieu) ; en s'ouvrant, les plis se resserrent vers le mur
            let u = k as f32 / n as f32;
            let w = half * (1.0 - lift);
            let x = if side == 0 { p.x + u * w } else { p.x + s.x - u * w - (w / n as f32).max(1.0) };
            let fold = (u * 34.0 + (t * 1.3 + u * 4.0).sin() * 0.35 * sway + side as f32 * 0.9).sin();
            let l = (0.62 + 0.38 * fold) * glow;
            let hem = ((u * 34.0).sin() * 1.5).round();
            let c: Color = [0.78 * l, 0.06 * l + 0.01, 0.09 * l + 0.01, 1.0];
            let cw = (w / n as f32).ceil().max(1.0);
            list.rect(white, Vec2::new(x, p.y), Vec2::new(cw, s.y - 3.0 + hem.min(0.0)), c);
            // galon dore en bas
            list.rect(white, Vec2::new(x, p.y + s.y - 5.0 + hem.min(0.0)), Vec2::new(cw, 2.0), [0.95 * l.min(1.0), 0.72 * l.min(1.0), 0.2, 1.0]);
        }
    }
    // lambrequin : festons, bord dore, glands
    let up = (lift * 16.0).round();
    let scallops = 6.0;
    let m = (s.x / W).ceil() as i32;
    for k in 0..m {
        let u = k as f32 / m as f32 * scallops;
        let h = 8.0 + 6.0 * (u.fract() * std::f32::consts::PI).sin() - up;
        if h <= 0.0 {
            continue;
        }
        let l = (0.55 + 0.25 * (u.fract() * std::f32::consts::PI).sin()) * glow;
        let x = p.x + k as f32 * W;
        let w = W.min(p.x + s.x - x);
        list.rect(white, Vec2::new(x, p.y), Vec2::new(w, h.round()), [0.62 * l, 0.03, 0.06, 1.0]);
        list.rect(white, Vec2::new(x, p.y + h.round()), Vec2::new(w, 1.0), rgb(236, 190, 70));
    }
    frame_rect(list, white, p, s, with_alpha(rgb(236, 190, 70), if on { 0.9 } else { 0.55 }));
}

/// Premiere phrase d'un texte (accroche d'une carte).
fn first_sentence(s: &str) -> &str {
    s.find(". ").map_or(s, |k| &s[..=k])
}

/// 1.4.1 : choix du stage : une carte par stage, 3 par rangee. Chaque carte a son sol, son decor, sa
/// couleur et son boss final (`bosses`, dans l'ordre de `ids`) ; en bas, le bandeau du stage choisi. `free` (coop) : tous ouverts.
#[allow(clippy::too_many_arguments)]
pub fn draw_select(
    list: &mut DrawList,
    ctx: &Ctx,
    lang: &Lang,
    content: &Content,
    profile: &Profile,
    ids: &[String],
    bosses: &[Vec<(engine::assets::AnimId, Vec2)>],
    sel: usize,
    t: f32,
    curtain_t: f32,
    free: bool,
) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.01, 0.01, 0.05, 0.55]);
    let dlc = ids.first().and_then(|id| content.maps.get(id)).is_some_and(|m| m.dlc > 0);
    let l = select_layout(view, ids.len(), dlc);
    if dlc {
        list.frame(atlas.frame(atlas.get("mc_title", "0"), 0.0), Vec2::new((view.x * 0.5).round(), 5.0 + LOGO.y), &Params::default());
    } else {
        text(list, main, lang.get("ui.stages"), Vec2::new(view.x * 0.5, l.title_y), 2.0, WHITE, Align::Center);
    }
    for (k, &(p, s)) in l.items.iter().enumerate().take(ids.len()) {
        let id = &ids[k];
        let Some(map) = content.maps.get(id) else { continue };
        let open = free || unlocked(ids, profile, k);
        let won = profile.won(id);
        let on = k == sel;
        if curtain(ids, k) {
            // ouverture des rideaux : la premiere fois que le joueur les voit leves
            let lift = if open { smooth((curtain_t - 0.7) / 1.5) } else { 0.0 };
            // Boss Rush ouvert : le voile dore du choix passe dessous, la carte reste noire
            let under = on && id == RUSH && lift >= 1.0;
            if under {
                crate::hub::focus_frame(list, ctx, p, s);
            }
            if lift > 0.0 {
                secret_card(list, ctx, lang, map, id, (p, s), won, on, t);
            } else {
                list.rect(white, p, s, [0.1, 0.0, 0.02, 1.0]);
            }
            if lift < 1.0 {
                draw_curtain(list, white, (p, s), lift, t + k as f32 * 1.7, on);
                if lift == 0.0 {
                    text(list, main, "?", Vec2::new(p.x + s.x * 0.5, crate::hud::mid_y(main, p.y, s.y, 2.0) + 2.0), 2.0, with_alpha(GOLD, if on { 1.0 } else { 0.8 }), Align::Center);
                }
            }
            list.set(Space::Ui, Blend::Alpha);
            if on && !under {
                crate::hub::focus_frame(list, ctx, p, s);
            }
            if lift >= 1.0 {
                let frame = if id == WTF { rainbow_frame } else { dread_frame };
                frame(list, white, p, s, if on { 3.0 } else { 2.0 }, t);
            }
            list.probe_panel(p, s, "carte de stage");
            continue;
        }
        let c = if open { stage_color(id) } else { DIMMED };
        list.set(Space::Ui, Blend::Alpha);
        list.rect(white, p, s, [0.02, 0.02, 0.06, 1.0]);
        // sol et decor du stage, sous le bandeau du nom (tuiles entieres, centrees)
        let area = (p + Vec2::new(1.0, BAND), Vec2::new(s.x - 2.0, s.y - BAND - 1.0));
        preview(list, atlas, map, area.0, area.1, k as i32 * 37, !open);
        list.set(Space::Ui, Blend::Alpha);
        if !open {
            list.rect(white, area.0, area.1, [0.0, 0.0, 0.03, 0.55]);
        }
        // voile a gauche pour lire l'accroche
        let veil = (s.x * 0.62).round();
        for j in 0..8 {
            let a = 0.62 * (1.0 - j as f32 / 8.0);
            let x = area.0.x + veil * j as f32 / 8.0;
            list.rect(white, Vec2::new(x, area.0.y), Vec2::new((veil / 8.0).ceil(), area.1.y), [0.0, 0.0, 0.04, a]);
        }
        list.probe_veil(area.0, Vec2::new(veil, area.1.y));
        // boss final en portrait, a droite
        if open {
            let bw = (s.x * 0.34).round();
            crate::worldboard::boss_sprite(list, ctx, bosses.get(k).map_or(&[][..], |b| &b[..]), Vec2::new(p.x + s.x - 4.0 - bw * 0.5, p.y + s.y - 3.0), Vec2::new(bw, area.1.y - 4.0), if on { t } else { 0.0 });
        }
        // bandeau du nom : couleur du stage
        list.rect(white, p, Vec2::new(s.x, BAND), with_alpha(c, if on { 0.5 } else { 0.28 }));
        list.rect(white, p + Vec2::new(0.0, BAND - 1.0), Vec2::new(s.x, 1.0), with_alpha(c, 0.9));
        let num = format!("{}", k + 1);
        let ty = p.y + 2.0;
        text(list, main, &num, Vec2::new(p.x + 5.0, ty), 1.0, if open { c } else { DIMMED }, Align::Left);
        let name = if open { stage_name(lang, id) } else { lang.get("ui.locked").to_string() };
        let nx = p.x + 11.0 + main.measure("10") as f32;
        let name = crate::worldboard::clip(main, &name, p.x + s.x - 14.0 - nx);
        text(list, main, &name, Vec2::new(nx, ty), 1.0, if on { WHITE } else if open { SOFT } else { DIMMED }, Align::Left);
        let icon = Vec2::new(p.x + s.x - 11.0, p.y + 3.0);
        if won {
            pendant(list, white, icon, WIN);
        } else if !open {
            padlock(list, white, icon, with_alpha(DIMMED, 1.0));
        }
        // accroche : premiere phrase de la description, ou comment ouvrir le stage
        let blurb = if open {
            first_sentence(lang.get(&format!("map.{id}.desc"))).to_string()
        } else {
            lang.get("ui.unlock_hint").replace("{s}", &stage_name(lang, &ids[k.saturating_sub(1)]))
        };
        let tw = if open { veil - 8.0 } else { s.x - 12.0 };
        let mut y = area.0.y + 5.0;
        let lines = wrap(main, &blurb, tw, 1.0);
        let fit = ((area.1.y - 6.0) / crate::hud::LINE).floor().max(1.0) as usize;
        for (j, line) in lines.iter().enumerate().take(fit) {
            let line = if j + 1 == fit && lines.len() > fit { crate::worldboard::clip(main, &format!("{line}…"), tw) } else { line.clone() };
            text(list, main, &line, Vec2::new(p.x + 6.0, y), 1.0, if open { SOFT } else { DIMMED }, Align::Left);
            y += crate::hud::LINE;
        }
        frame_rect(list, white, p, s, with_alpha(c, if on { 0.0 } else { 0.55 }));
        if on {
            crate::hub::focus_frame(list, ctx, p, s);
        }
        list.probe_panel(p, s, "carte de stage");
    }
    // bandeau du stage choisi : boss et meilleur temps
    let (pp, ps) = l.panel;
    list.rect(white, pp, ps, with_alpha(BACK, 0.92));
    frame_rect(list, white, pp + Vec2::splat(1.0), ps - Vec2::splat(2.0), with_alpha(GOLD, 0.5));
    list.probe_panel(pp, ps, "bandeau du stage");
    if let Some(id) = ids.get(sel) {
        let open = free || unlocked(ids, profile, sel);
        let map = content.maps.get(id);
        let boss = |b: Option<&sim::defs::SpawnAt>| b.map(|b| lang.get(&format!("enemy.{}", b.enemy)).to_string());
        let x = pp.x + 8.0;
        let w = ps.x - 16.0;
        let y1 = pp.y + ((ps.y - crate::hud::LINE - 15.0) * 0.5).floor();
        let y2 = y1 + crate::hud::LINE;
        let secret = curtain(ids, sel);
        if open && secret {
            // stages caches : pas de description, seulement le meilleur temps
            let rec = profile.stages.get(id.as_str()).filter(|r| r.wins > 0);
            let time = |s: f32| if id == RUSH { crate::rush::clock((s as f64 * 100.0).round() as u64) } else { fmt_time(s) };
            let best = rec.map(|r| time(r.best_time)).unwrap_or_else(|| lang.get("ui.not_won").to_string());
            let y = crate::hud::mid_y(main, pp.y, ps.y, 1.0);
            text(list, main, &format!("{} : {best}", lang.get("ui.best_time")), Vec2::new(x, y), 1.0, if rec.is_some() { WIN } else { DIMMED }, Align::Left);
        } else if open {
            let mut line1: Vec<String> = Vec::new();
            if let Some(b) = boss(map.and_then(|m| m.boss.as_ref())) {
                line1.push(format!("{} : {b}", lang.get("ui.miniboss")));
            }
            if let Some(b) = boss(map.and_then(|m| m.final_boss.as_ref())) {
                line1.push(format!("{} : {b}", lang.get("ui.final_boss")));
            }
            text(list, main, &crate::worldboard::clip(main, &line1.join("   "), w), Vec2::new(x, y1), 1.0, SOFT, Align::Left);
            let rec = profile.stages.get(id.as_str());
            let best = rec.filter(|r| r.wins > 0).map(|r| fmt_time(r.best_time)).unwrap_or_else(|| lang.get("ui.not_won").to_string());
            text(list, main, &format!("{} : {best}", lang.get("ui.best_time")), Vec2::new(x, y2), 1.0, if rec.is_some_and(|r| r.wins > 0) { WIN } else { DIMMED }, Align::Left);
        } else if secret {
            let hint = lang.get("ui.unlock_hint").replace("{s}", &stage_name(lang, &ids[LAST]));
            for (k, line) in wrap(main, &hint, w, 1.0).iter().take(2).enumerate() {
                text(list, main, line, Vec2::new(x, y1 + k as f32 * crate::hud::LINE), 1.0, DIMMED, Align::Left);
            }
        } else {
            text(list, main, lang.get("ui.locked"), Vec2::new(x, y1), 1.0, DIMMED, Align::Left);
        }
    }
    let (bp, bs) = l.items[ids.len()];
    let on = sel == ids.len();
    list.rect(white, bp, bs, with_alpha(BACK, if on { 0.95 } else { 0.8 }));
    if on {
        crate::hub::focus_frame(list, ctx, bp, bs);
    }
    list.probe_panel(bp, bs, "retour");
    text(list, main, lang.get("ui.back"), Vec2::new(bp.x + bs.x * 0.5, crate::hud::mid_y(main, bp.y, bs.y, 1.0)), 1.0, if on { GOLD } else { SOFT }, Align::Center);
}

// ---------------------------------------------------------------------------------------------
// Victoire

/// Delai avant de pouvoir choisir.
pub const VICTORY_LOCK: f32 = 1.2;

/// Entrees de l'ecran de victoire (cles de texte).
pub fn victory_items(has_next: bool) -> Vec<&'static str> {
    let mut v = vec!["ui.to_title"];
    if has_next {
        v.push("ui.next_stage");
    }
    v.extend(["ui.stage_select", "ui.world_board"]);
    v
}

pub fn victory_y(view: Vec2, n: usize, k: usize) -> f32 {
    (view.y - 18.0 - n as f32 * 20.0).round() + k as f32 * 20.0
}

pub fn input_victory(nav: &NavIn, view: Vec2, n: usize, sel: &mut usize) -> (Option<usize>, bool) {
    let rects: Vec<(Vec2, Vec2)> =
        (0..n).map(|k| (Vec2::new(((view.x - 240.0) * 0.5).round(), victory_y(view, n, k) - 3.0), Vec2::new(240.0, 18.0))).collect();
    input_rects(nav, &rects, sel)
}

/// Ecran de victoire : bilan de la partie, recompense et stage debloque.
#[allow(clippy::too_many_arguments)]
pub fn draw_victory(
    list: &mut DrawList,
    ctx: &Ctx,
    world: &World,
    lang: &Lang,
    t: f32,
    sel: usize,
    items: &[&str],
    banked: Option<u64>,
    score: Option<(u64, bool)>,
    parts: Option<&crate::profile::ScoreParts>,
    notes: &[String],
) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    let a = (t / 0.6).min(1.0);
    list.rect(white, Vec2::ZERO, view, [0.04, 0.03, 0.0, 0.7 * a]);
    // rayons dores derriere le titre
    list.set(Space::Ui, Blend::Add);
    let c = Vec2::new(view.x * 0.5, (view.y * 0.16).round() + 6.0);
    for r in 0..12 {
        let ang = r as f32 / 12.0 * std::f32::consts::TAU + t * 0.25;
        for s in 0..8 {
            let p = c + Vec2::from_angle(ang) * (30.0 + s as f32 * 9.0);
            list.rect(white, p.round(), Vec2::splat(3.0), [1.0, 0.8, 0.3, 0.12 * a * (1.0 - s as f32 / 8.0)]);
        }
    }
    list.set(Space::Ui, Blend::Alpha);
    // titre remonte de 6 px : ses jambages (« y ») et son ombre touchaient le nom du stage
    text(list, main, lang.get("ui.victory"), Vec2::new(view.x * 0.5, (view.y * 0.16).round() - 6.0), 3.0, with_alpha(WIN, a), Align::Center);
    let name = stage_name(lang, &world.map_id);
    text(list, main, &name, Vec2::new(view.x * 0.5, (view.y * 0.16).round() + 40.0), 1.0, with_alpha(SOFT, a), Align::Center);
    let p = &world.player;
    let kills = crate::scores::kills_row(world, lang);
    let mut rows = vec![
        (lang.get("ui.time_win"), fmt_time(world.time), WHITE),
        (lang.get("ui.level_reached"), p.level.to_string(), WHITE),
        (kills.0, kills.1, WHITE),
    ];
    rows.extend(crate::scores::combo_row(lang, parts).map(|(l, v)| (l, v, GOLD)));
    // 1.1.4 : temps mis a vaincre le boss final et bonus de vitesse du score
    if let (Some((at, _)), Some(down)) = (world.final_at, world.final_down) {
        let pct = crate::profile::speed_bonus(down - at);
        let v = if pct > 0 { format!("{} (+{pct} %)", fmt_time(down - at)) } else { fmt_time(down - at) };
        rows.push((lang.get("ui.boss_speed"), v, if pct > 0 { GOLD } else { WHITE }));
    }
    // 1.2.3 : chutes (fee comprise) ; en or quand elles valent le bonus sans chute
    let falls = p.falls as usize;
    rows.push((lang.get("ui.falls"), falls.to_string(), if falls < crate::profile::CLEAN_BONUS.len() { GOLD } else { WHITE }));
    // rubis verts de la partie, puis ce qu'ils deviennent en banque
    rows.push((lang.get("ui.rupees_collected"), p.rupees.to_string(), GREEN_RUPEE));
    rows.extend(banked.map(|b| (lang.get("ui.rupees_banked"), format!("+{b}"), WIN)));
    if let Some(s) = score {
        rows.push((lang.get("ui.score"), crate::scores::fmt_score(s.0), GOLD));
    }
    let w = 300.0f32.min(view.x - 40.0);
    let x0 = ((view.x - w) * 0.5).round();
    let ry = (view.y * 0.16).round() + 62.0;
    // 1.3.0 : pas des paragraphes (le detail du score suit s'il tient encore) ; 1.6.1 : neuf lignes avec le combo, plus haut et plus
    // serrees quand elles toucheraient le menu
    let full = ry + rows.len() as f32 * crate::hud::LINE > victory_y(view, items.len(), 0) - 10.0;
    let (ry, step) = if full { (ry - 7.0, main.line_height as f32 + 1.0) } else { (ry, crate::hud::LINE) };
    // le score un peu a part, en bas
    let gap = |k: usize| if score.is_some() && k + 1 == rows.len() { 3.0 } else { 0.0 };
    for (k, (l, v, vc)) in rows.iter().enumerate() {
        let y = ry + k as f32 * step + gap(k);
        text(list, main, l, Vec2::new(x0, y), 1.0, with_alpha(SOFT, a), Align::Left);
        text(list, main, v, Vec2::new(x0 + w, y), 1.0, with_alpha(*vc, a), Align::Right);
    }
    let mut y = ry + rows.len() as f32 * step + 9.0;
    // d'ou vient le score : ennemis, temps, boss, victoire, bonus de vitesse et multiplicateur
    // (seulement s'il reste la place au-dessus du menu, ligne du record comprise)
    if let (Some(p), true) = (parts, score.is_some()) {
        let lines = wrap(main, &crate::scores::parts_line(lang, p), view.x - 40.0, 1.0);
        let need = lines.len() as f32 * crate::hud::LINE + 2.0 + if score.is_some_and(|s| s.1) { 14.0 } else { 0.0 };
        if y + need <= victory_y(view, items.len(), 0) - 10.0 {
            for line in lines {
                text(list, main, &line, Vec2::new(view.x * 0.5, y), 1.0, with_alpha(SOFT, a * 0.85), Align::Center);
                y += crate::hud::LINE;
            }
            y += 2.0;
        }
    }
    let blink = (t * 2.5).fract() < 0.75;
    if score.is_some_and(|s| s.1) {
        let rec = with_alpha(GOLD, if blink { a } else { a * 0.6 });
        if y + 14.0 <= victory_y(view, items.len(), 0) - 6.0 {
            text(list, main, lang.get("ui.new_record"), Vec2::new(view.x * 0.5, y), 1.0, rec, Align::Center);
            y += crate::hud::LINE;
        } else {
            // plus de place sous le bilan : au milieu de la ligne du score
            let sy = ry + (rows.len() - 1) as f32 * step + gap(rows.len() - 1);
            text(list, main, lang.get("ui.new_record"), Vec2::new(view.x * 0.5, sy), 1.0, rec, Align::Center);
        }
    }
    // notes entre le bilan et le menu, ou de part et d'autre du menu si elles n'y tiennent pas
    let bottom = victory_y(view, items.len(), 0) - 10.0;
    let note_c = with_alpha(rgb(150, 240, 150), if blink { a } else { a * 0.7 });
    let one: Vec<String> = notes.iter().flat_map(|s| wrap(main, s, view.x - 40.0, 1.0)).collect();
    let rows_fit = (((bottom - y) / crate::hud::LINE).floor().max(0.0)) as usize;
    if one.len() <= rows_fit {
        for line in &one {
            text(list, main, line, Vec2::new(view.x * 0.5, y), 1.0, note_c, Align::Center);
            y += crate::hud::LINE;
        }
    } else {
        // a cote du menu, chacune entiere : a gauche, puis a droite sous les degats par arme
        let cw = ((view.x - 200.0) * 0.5 - 12.0).floor();
        let tops = [y, y.max(victory_y(view, items.len(), 0) - 4.0)];
        let room = tops.map(|top| ((view.y - 24.0 - top) / crate::hud::LINE).floor().max(1.0) as usize);
        let mut cols: [Vec<String>; 2] = Default::default();
        for note in notes {
            let lines = wrap(main, note, cw, 1.0);
            let side = usize::from(!cols[1].is_empty() || cols[0].len() + lines.len() > room[0]);
            cols[side].extend(lines);
        }
        for (k, col) in cols.iter().enumerate() {
            let x = if k == 0 { 12.0 + cw * 0.5 } else { view.x - 12.0 - cw * 0.5 };
            for (n, line) in col.iter().enumerate().take(room[k]) {
                let s = if n + 1 == room[k] && col.len() > room[k] { "…" } else { line };
                text(list, main, s, Vec2::new(x.round(), tops[k] + n as f32 * crate::hud::LINE), 1.0, note_c, Align::Center);
            }
        }
    }
    if t > VICTORY_LOCK {
        victory_menu(list, ctx, lang, sel, items);
    }
}

/// Menu de fin d'une partie gagnee.
pub fn victory_menu(list: &mut DrawList, ctx: &Ctx, lang: &Lang, sel: usize, items: &[&str]) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    for (k, key) in items.iter().enumerate() {
        let y = victory_y(view, items.len(), k);
        let c = if k == sel { GOLD } else { SOFT };
        let tw = text(list, main, lang.get(key), Vec2::new(view.x * 0.5, y), 1.0, c, Align::Center);
        if k == sel {
            text(list, main, "▶", Vec2::new(((view.x - tw) * 0.5 - 14.0).round(), y), 1.0, GOLD, Align::Left);
        }
    }
}

#[cfg(test)]
mod pad_touch_tests {
    use super::*;

    // 1.3.0 : manette et tactile sur le choix du stage et l'ecran de victoire
    #[test]
    fn select_and_victory() {
        for v in [Vec2::new(640.0, 360.0), Vec2::new(480.0, 360.0), Vec2::new(853.0, 360.0)] {
            for n in 3..=12 {
                for dlc in [false, true] {
                    let rects = select_layout(v, n, dlc).items;
                    crate::menus::pad_touch::check("stages", &rects, |nav, sel| input_select(nav, v, n, dlc, sel).0);
                }
            }
            for n in 3..=4 {
                let rects: Vec<_> = (0..n).map(|k| (Vec2::new(((v.x - 240.0) * 0.5).round(), victory_y(v, n, k) - 3.0), Vec2::new(240.0, 18.0))).collect();
                crate::menus::pad_touch::check("victoire", &rects, |nav, sel| input_victory(nav, v, n, sel).0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{dlc_ids, dlc_open, stage_ids, Profile};
    use engine::Vec2;
    use sim::pickups::PickupKind;
    use sim::{Event, PlayerInput, World};
    use std::path::Path;

    /// « DLC » : ferme a un nouveau joueur jusqu'au troisieme stage gagne ; un prestige le garde ouvert, ses stages a refaire.
    #[test]
    fn dlc_opens_after_three_stages() {
        let c = crate::content::load_content(&engine::assets::find_root());
        let ids = stage_ids(&c);
        let win = |p: &mut Profile, id: &String| {
            p.stages.insert(id.clone(), crate::profile::StageRecord { wins: 1, ..Default::default() });
        };
        let mut p = Profile::fresh(0, "LINK", 0);
        for id in &ids[..3] {
            assert!(!dlc_open(&ids, &p));
            win(&mut p, id);
        }
        assert!(dlc_open(&ids, &p));
        let first = dlc_ids(&c).remove(0);
        win(&mut p, &first);
        p.ascend(1);
        assert!(dlc_open(&ids, &p) && !p.won(&ids[0]) && !p.won(&first));
    }

    /// « DLC » : le visiteur nomme est celui du stage, avec le bon article.
    #[test]
    fn cast_names_agree() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let roles = [("chain_chomp", "mc_eyegore"), ("boo", "mc_ghini"), ("hyu", "mc_lakitu")].map(|(a, b)| (a.to_string(), b.to_string())).into();
        for (l, key, want) in [
            ("fr", "ui.cave.gift", "L'Eyegore s'enfuit"),
            ("en", "ui.cave.chomp", "An Eyegore comes"),
            ("it", "ui.cave.gift", "L'Eyegore si"),
            ("fr", "ui.thief_spawned", "Un Ghini vole"),
            ("ja", "ui.hyu.left", "ジュゲム"),
        ] {
            let s = super::cast_text(&super::Lang::load(&root, l), &roles, key);
            assert!(s.starts_with(want), "{l} : {s}");
        }
    }

    /// 1.5.0 : fee des debutants : premier stage seulement, tant qu'aucun stage n'est gagne ; cadeau : une fois, partie
    /// finie (pas quittee), et plus jamais apres la premiere victoire.
    #[test]
    fn newcomer_help_ends_with_the_first_win() {
        use crate::profile::{Profile, StageRecord};
        let ids = ["hyrule_field".to_string(), "desert".to_string()];
        let mut p = Profile::default();
        assert!(super::helped(&ids, &p, "hyrule_field") && !super::helped(&ids, &p, "desert"));
        assert!(!super::gift_due(&ids, &p, "hyrule_field", false), "partie quittee");
        assert!(super::gift_due(&ids, &p, "hyrule_field", true) && !super::gift_due(&ids, &p, "desert", true));
        // des defaites n'arretent pas la fee ; le cadeau ne vient qu'une fois
        p.stages.insert("hyrule_field".into(), StageRecord { runs: 9, ..Default::default() });
        p.gift = true;
        assert!(super::helped(&ids, &p, "hyrule_field") && !super::gift_due(&ids, &p, "hyrule_field", true));
        // profil d'avant la 1.5.0 qui a deja gagne : ni fee ni cadeau
        p.gift = false;
        p.stages.get_mut("hyrule_field").unwrap().wins = 1;
        assert!(!super::helped(&ids, &p, "hyrule_field") && !super::gift_due(&ids, &p, "hyrule_field", true));
        assert!(super::unlocked(&ids, &p, 1));
    }

    /// 1.4.2 : la grille des stages suit la direction (10 stages : derniere carte seule, centree).
    #[test]
    fn select_follows_direction() {
        let view = Vec2::new(640.0, 360.0);
        let go = |sel: usize, f: fn(&mut crate::menus::NavIn)| {
            let mut nav = crate::menus::NavIn::default();
            f(&mut nav);
            let mut s = sel;
            super::input_select(&nav, view, 10, false, &mut s);
            s
        };
        assert_eq!(go(9, |n| n.up = true), 7, "Pyramide -> Village des Voleurs, au-dessus");
        assert_eq!(go(7, |n| n.down = true), 9);
        assert_eq!(go(6, |n| n.down = true), 9, "en diagonale vers la carte centree");
        assert_eq!(go(9, |n| n.down = true), 10, "Retour");
        assert_eq!(go(4, |n| n.right = true), 5);
        assert_eq!(go(5, |n| n.right = true), 5, "bord droit : on reste");
        assert_eq!(go(1, |n| n.up = true), 1);
        assert_eq!(crate::menus::row_step(2, 7, 3, 1), 0);
        assert_eq!(crate::menus::row_step(6, 7, 3, -1), 6, "rangee d'une case");
    }

    /// Voleur de rubis (Boo) : trois fois la vie d'un ennemi ordinaire ; vaincu, tous les rubis au sol
    /// reviennent au joueur.
    #[test]
    fn thief_brings_back_rupees() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = crate::content::load_content(&root);
        let mut w = World::new(content, "link", "hyrule_field", 11);
        w.player.god = true;
        assert!(w.thief_kind.is_some(), "voleur absent des ennemis");
        let start = w.player.pos;
        for k in 0..6 {
            let at = start + Vec2::from_angle(k as f32) * 260.0;
            w.pickups.spawn(PickupKind::RupeeRed, 20, at, Vec2::ZERO, 0.0);
        }
        w.thief_t = 0.0;
        let input = PlayerInput::default();
        w.tick(&input);
        let pos = w.thief_pos().expect("voleur apparu");
        let i = w.horde.pos.iter().position(|&p| p == pos).unwrap();
        let mobs: Vec<f32> = w.map.waves.iter().filter_map(|v| w.content.enemy_index(&v.enemy)).map(|k| w.content.enemies[k as usize].hp).collect();
        let want = 3.0 * mobs.iter().sum::<f32>() / mobs.len() as f32 * w.map.enemy_hp;
        assert!((w.horde.max_hp[i] / want - 1.0).abs() < 0.05, "vie du voleur {} pour {want}", w.horde.max_hp[i]);
        // il vole les rubis de la partie tant qu'il est la
        w.player.rupees = 1000;
        w.thief.as_mut().unwrap().bag = 1000;
        for _ in 0..600 {
            w.tick(&input);
        }
        let stolen = w.thief.as_ref().expect("voleur encore la").stolen;
        assert!(stolen >= 20, "rubis voles : {stolen}");
        let i = w.horde.uid.iter().position(|&u| u == w.thief.unwrap().uid).unwrap();
        let before = w.player.rupees;
        w.damage_enemy(i, 1.0e6, false, Vec2::X, 0.0, 0);
        let mut looted = None;
        for _ in 0..600 {
            w.tick(&input);
            for e in w.events.drain(..) {
                if let Event::ThiefLooted { count, .. } = e {
                    looted = Some(count);
                }
            }
        }
        assert_eq!(looted, Some(stolen), "rubis rendus");
        assert!(w.player.rupees >= before + stolen + 120, "rubis ramasses : {} -> {}", before, w.player.rupees);
        assert!(w.thief.is_none());
    }

    /// Chaque stage se gagne : boss final, porte de sortie, victoire. Le decor laisse de la place.
    #[test]
    fn every_stage_can_be_won() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = crate::content::load_content(&root);
        let all = super::stage_ids(&content);
        assert_eq!(all[super::LAST + 1..], [super::WTF, super::RUSH], "les deux stages caches a la fin");
        let ids = all[..=super::LAST].to_vec();
        assert_eq!(ids.len(), 10, "10 stages attendus : {ids:?}");
        assert_eq!(ids.last().map(|s| s.as_str()), Some("pyramid"), "la Pyramide est le dernier stage");
        let last = &content.maps["pyramid"];
        assert_eq!(last.final_boss.as_ref().map(|b| b.enemy.as_str()), Some("ganon"), "Ganon est le dernier boss");
        // Ganon est le boss le plus fort : plus de vie que tout autre boss de stage
        let hp = |b: &sim::defs::SpawnAt| b.hp.unwrap_or_else(|| content.enemies[content.enemy_index(&b.enemy).unwrap() as usize].hp);
        let ganon = hp(last.final_boss.as_ref().unwrap());
        for m in ids.iter().map(|id| &content.maps[id]) {
            for b in m.boss.iter().chain(m.final_boss.iter()) {
                assert!(b.enemy == "ganon" || hp(b) < ganon, "{} plus fort que Ganon", b.enemy);
            }
        }
        // difficulte croissante d'un stage a l'autre
        let powers: Vec<f32> = ids.iter().map(|id| content.maps[id].power).collect();
        assert!(powers.windows(2).all(|p| p[0] < p[1]), "{powers:?}");
        // 1.5.0 : vie moyenne des ennemis qui apparaissent (minutes 1 a 9) : croissante de stage en stage
        let life = |id: &String| {
            let m = &content.maps[id];
            let at = |t: f32| {
                let on = m.waves.iter().filter(|w| w.from <= t && t < w.to);
                let (n, hp) = on.fold((0.0, 0.0), |(n, hp), w| {
                    let r = w.rate.0 + (w.rate.1 - w.rate.0) * (t - w.from) / (w.to - w.from);
                    (n + r, hp + r * content.enemies[content.enemy_index(&w.enemy).unwrap() as usize].hp)
                });
                hp / n * m.enemy_hp * (1.0 + t / 60.0 * content.rules.hp_growth)
            };
            [60.0, 180.0, 300.0, 420.0, 540.0].into_iter().map(at).sum::<f32>() / 5.0
        };
        let lives: Vec<f32> = ids.iter().map(life).collect();
        assert!(lives.windows(2).all(|p| p[0] < p[1]), "{lives:?}");
        for id in &all[..=super::LAST + 1] {
            let mut w = World::new(content.clone(), "link", id, 7);
            w.player.god = true;
            w.skip_to(w.map.final_boss.as_ref().unwrap().at - 1.0);
            let idle = PlayerInput::default();
            let mut boss = None;
            let mut portal = None;
            let mut won = false;
            for step in 0..60 * 160 {
                w.tick(&idle);
                for e in w.events.drain(..) {
                    match e {
                        Event::BossSpawned { last: true, .. } => boss = w.final_uid,
                        Event::PortalOpened { pos } => portal = Some(pos),
                        Event::Victory { .. } => won = true,
                        _ => {}
                    }
                }
                // le boss final joue 40 s (toutes ses attaques) puis tombe d'un coup
                if let (Some(uid), true) = (boss, step > 60 * 42) {
                    if let Some(i) = (0..w.horde.len()).find(|&i| w.horde.uid[i] == uid) {
                        if step % 30 == 0 && w.horde.hp[i] > 0.0 {
                            w.damage_enemy(i, 1.0e9, false, engine::Vec2::X, 0.0, 0);
                        }
                    }
                }
                if let Some(p) = portal {
                    w.player.pos = p;
                }
                if won {
                    break;
                }
            }
            assert!(boss.is_some(), "{id} : boss final absent");
            assert!(portal.is_some(), "{id} : porte jamais ouverte");
            assert!(won, "{id} : pas de victoire");
        }
    }

    /// Boss Rush : chaque boss tombe, le suivant vient sur son stage, Ganon en dernier, puis la victoire ; armes de depart
    /// communes a tous, pas de marchand.
    #[test]
    fn boss_rush_can_be_won() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = crate::content::load_content(&root);
        let map = &content.maps[super::RUSH];
        assert_eq!(map.rush.last().map(|s| s.boss.enemy.as_str()), Some("ganon"));
        for hero in ["link", "magikarp", "asmongold"] {
            let mut w = World::new(content.clone(), hero, super::RUSH, 7);
            w.player.god = true;
            let mut started: Vec<_> = w.weapons.iter().map(|x| content.weapon_ids[x.id as usize].clone()).collect();
            started.sort();
            assert_eq!(started, ["bombs", "bow", "sword"], "{hero}");
            let (mut bosses, mut steps, mut portal, mut won) = (0, Vec::new(), None, false);
            let mut dead_at = 0;
            for _ in 0..60 * 60 * 30 {
                w.tick(&PlayerInput::default());
                for e in w.events.drain(..) {
                    match e {
                        Event::BossSpawned { .. } => {
                            // 1.5.1 : 60 s entre la mort d'un boss et le suivant (90 s avant le premier)
                            let gap = (w.ticks - dead_at) as f32 / 60.0;
                            let want = if bosses == 0 { 90.0 } else { 60.0 };
                            assert!((gap - want).abs() < 0.5, "{hero}, boss {bosses} : {gap} s apres le precedent");
                            bosses += 1;
                        }
                        Event::Warped { step } => steps.push(step),
                        Event::PortalOpened { pos } => portal = Some(pos),
                        Event::Victory { .. } => won = true,
                        _ => {}
                    }
                }
                w.pending_rewards = 0;
                w.pending_levels = 0;
                if let Some(p) = portal {
                    w.player.pos = p;
                }
                if let Some(i) = (0..w.horde.len()).find(|&i| content.enemies[w.horde.kind[i] as usize].boss && w.horde.hp[i] > 0.0) {
                    w.damage_enemy(i, 1.0e9, false, engine::Vec2::X, 0.0, 0);
                    dead_at = w.ticks;
                }
                if won {
                    break;
                }
            }
            assert!(won, "{hero} : pas de victoire ({bosses} boss, etapes {steps:?})");
            assert_eq!(steps, (1..map.rush.len()).collect::<Vec<_>>(), "{hero}");
        }
    }
}
