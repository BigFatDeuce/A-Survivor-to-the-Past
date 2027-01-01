//! 1.4.1 : onglet Monde des Classements. Ferme : une carte par stage (nom, boss final, 3 premiers) sur
//! trois colonnes. Ouvert : le classement du stage choisi, le podium puis les places suivantes, trois par
//! ligne. Le bouton Solo / Coop est en haut a droite (les deux vues).
use crate::hub::{focus_frame, DIMMED, LOST, SOFT, TABS_ROW, WON};
use crate::hud::{frame_rect, mid_y, text, BACK as BACK_BG, GOLD};
use crate::menus::NavIn;
use crate::stages::grid_slot;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::DrawList;
use engine::Vec2;

/// Bouton Solo / Coop.
pub const MODE: usize = 0;
/// Premiere carte (grille) ou premiere place (vue d'un stage). Pour changer de stage, on revient a la grille.
pub const FIRST: usize = 2;
/// Bouton Retour.
pub const BACK: usize = usize::MAX - 2;

const SILVER: Color = rgb(200, 214, 230);
const BRONZE: Color = rgb(222, 150, 96);
const GAP: f32 = 4.0;
const CARD_MIN_H: f32 = 61.0;
const CELL_H: f32 = 20.0;
/// Bas du podium (sous la barre du stage) : le podium du 1er fait 92 px.
const PODIUM_H: [f32; 3] = [92.0, 86.0, 80.0];
/// Du nom au bas de la marche, et du nom au score : le cadre dore du nom (4 pixels de plus que la ligne) ne touche ni l'un ni l'autre.
const NAME_UP: f32 = 39.0;
const SCORE_DOWN: f32 = 20.0;
/// Place des personnages : la meme sur les trois marches, pour que tous y aient la meme taille.
pub const HERO_ROOM: f32 = PODIUM_H[2] - NAME_UP - 9.0;

/// Une place : rang, nom, score, personnage (image de face), victoire, le joueur lui-meme.
pub struct Place {
    pub rank: u32,
    pub name: String,
    pub score: String,
    pub icon: Option<AnimId>,
    pub won: bool,
    pub me: bool,
    /// Indice de la ligne dans la liste des Classements (`scores::build_view`).
    pub key: usize,
}

/// Carte d'un stage : nom, boss final (image, agrandissement), 3 premiers ; `note` : a la place des places
/// (chargement, aucun score).
pub struct Card {
    pub name: String,
    /// Boss final : ses morceaux (image, decalage depuis ses pieds, en pixels de l'image).
    pub boss: Vec<(AnimId, Vec2)>,
    pub top: Vec<Place>,
    pub note: Option<String>,
}

fn inside(m: Vec2, (p, s): (Vec2, Vec2)) -> bool {
    m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y
}

fn rank_color(rank: u32) -> Color {
    match rank {
        1 => GOLD,
        2 => SILVER,
        3 => BRONZE,
        _ => SOFT,
    }
}

/// Zone de la liste : x, largeur, haut, bas (au-dessus du bouton Retour).
fn zone(view: Vec2) -> (f32, f32, f32, f32) {
    let l = crate::hub::layout(view, crate::scores::TABS.len(), 0, 0, false, None);
    let x0 = l.tabs.first().map_or(16.0, |t| t.0.x);
    let x1 = l.tabs.last().map_or(view.x - 16.0, |t| t.0.x + t.1.x);
    (x0, x1 - x0, 68.0, l.back.0.y - 6.0)
}

pub fn mode_rect(view: Vec2) -> (Vec2, Vec2) {
    let (x0, w, ..) = zone(view);
    (Vec2::new((x0 + w - 120.0).round(), 10.0), Vec2::new(120.0, 18.0))
}

fn back_rect(view: Vec2) -> (Vec2, Vec2) {
    crate::hub::layout(view, crate::scores::TABS.len(), 0, 0, false, None).back
}

/// Grille des stages : lignes visibles et hauteur des cartes.
fn card_fit(view: Vec2) -> (usize, f32) {
    let (_, _, top, bottom) = zone(view);
    let h = bottom - top;
    let fit = (((h + GAP) / (CARD_MIN_H + GAP)).floor() as usize).max(1);
    (fit, ((h - GAP * (fit - 1) as f32) / fit as f32).floor())
}

/// Cartes visibles : (indice de la carte, rectangle) ; `top` : premiere ligne visible.
pub fn card_rects(view: Vec2, n: usize, top: usize) -> Vec<(usize, (Vec2, Vec2))> {
    let (x0, w, y0, _) = zone(view);
    let (fit, ch) = card_fit(view);
    let cw = ((w - 2.0 * GAP) / 3.0).floor();
    (top * 3..n.min((top + fit) * 3))
        .map(|k| {
            let (c, r) = ((k % 3) as f32, (k / 3 - top) as f32);
            // derniere rangee incomplete : centree (comme le choix des stages)
            let in_row = (n - k / 3 * 3).min(3);
            let shift = ((3 - in_row) as f32 * (cw + GAP) * 0.5).round();
            (grid_slot(k, n), (Vec2::new(x0 + shift + c * (cw + GAP), y0 + r * (ch + GAP)), Vec2::new(cw, ch)))
        })
        .collect()
}

fn stage_bar(view: Vec2) -> (Vec2, Vec2) {
    let (x0, w, y0, _) = zone(view);
    (Vec2::new(x0, y0), Vec2::new(w, 20.0))
}

/// Podium : rectangles du 1er (au centre), du 2e (a gauche) et du 3e (a droite).
fn podium_rects(view: Vec2) -> [(Vec2, Vec2); 3] {
    let (x0, w, y0, _) = zone(view);
    let bw = ((w - 2.0 * GAP) / 3.0).floor();
    let base = y0 + 26.0 + PODIUM_H[0];
    let at = |col: f32, h: f32| (Vec2::new(x0 + col * (bw + GAP), base - h), Vec2::new(bw, h));
    [at(1.0, PODIUM_H[0]), at(0.0, PODIUM_H[1]), at(2.0, PODIUM_H[2])]
}

/// Places 4 et suivantes, trois par ligne : lignes visibles.
fn cell_fit(view: Vec2) -> usize {
    let (_, _, y0, bottom) = zone(view);
    let top = y0 + 26.0 + PODIUM_H[0] + 8.0;
    (((bottom - top + 3.0) / (CELL_H + 3.0)).floor() as usize).max(1)
}

/// Places visibles (4e et suivantes) : (indice de la place, rectangle) ; `top` : premiere ligne visible.
fn cell_rects(view: Vec2, n: usize, top: usize) -> Vec<(usize, (Vec2, Vec2))> {
    let (x0, w, y0, _) = zone(view);
    let y = y0 + 26.0 + PODIUM_H[0] + 8.0;
    let cw = ((w - 2.0 * GAP) / 3.0).floor();
    let m = n.saturating_sub(3);
    (top * 3..m.min((top + cell_fit(view)) * 3))
        .map(|j| {
            let (c, r) = ((j % 3) as f32, (j / 3 - top) as f32);
            (j + 3, (Vec2::new(x0 + c * (cw + GAP), y + r * (CELL_H + 3.0)), Vec2::new(cw, CELL_H)))
        })
        .collect()
}

/// Premiere ligne visible pour montrer la ligne `row` (`fit` lignes visibles).
fn follow(top: usize, row: usize, fit: usize) -> usize {
    if row < top {
        row
    } else if row >= top + fit {
        row + 1 - fit
    } else {
        top
    }
}

/// Ce que demande l'onglet Monde.
#[derive(Debug, PartialEq)]
pub enum Act {
    None,
    Moved,
    /// Autre onglet des Classements.
    Tab(usize),
    /// Solo / coop : -1 ou 1.
    Players(i32),
    /// Ouvre le classement de ce stage (indice de la carte).
    Open(usize),
    /// Revient a la grille des stages.
    Close,
    /// Partie de cette place (indice dans la liste).
    Pick(usize),
    /// Retour a l'ecran titre.
    Exit,
}

/// Commandes de la vue. `open` : `Some(places)` (vue d'un stage), sinon la grille de `cards` stages.
/// `sel`, `top` : choix et premiere ligne visible ; `tab` : onglet en cours.
pub fn input(nav: &NavIn, view: Vec2, (cards, open): (usize, Option<usize>), tab: usize, sel: &mut usize, top: &mut usize) -> Act {
    let ntabs = crate::scores::TABS.len();
    let before = *sel;
    if nav.tab_next || nav.tab_prev {
        let d = if nav.tab_next { 1 } else { ntabs - 1 };
        return Act::Tab((tab + d) % ntabs);
    }
    if nav.back {
        return if open.is_some() { Act::Close } else { Act::Exit };
    }
    if nav.skin {
        return Act::Players(1);
    }
    let tabs = crate::hub::layout(view, ntabs, 0, 0, false, None).tabs;
    // souris : survol et clic
    let mut rects: Vec<(usize, (Vec2, Vec2))> = vec![(MODE, mode_rect(view)), (BACK, back_rect(view))];
    match open {
        None => rects.extend(card_rects(view, cards, *top).into_iter().map(|(k, r)| (FIRST + k, r))),
        Some(n) => {
            rects.extend(podium_rects(view).into_iter().enumerate().take(n).map(|(i, r)| (FIRST + i, r)));
            rects.extend(cell_rects(view, n, *top).into_iter().map(|(i, r)| (FIRST + i, r)));
        }
    }
    let rows = match open {
        None => cards.div_ceil(3).saturating_sub(card_fit(view).0),
        Some(n) => n.saturating_sub(3).div_ceil(3).saturating_sub(cell_fit(view)),
    };
    // jamais plus bas que la derniere page (sinon la grille ne montre que ses dernieres cartes)
    *top = (*top).min(rows);
    if nav.wheel != 0 {
        *top = (*top as i64 + nav.wheel as i64).clamp(0, rows as i64) as usize;
        // 1.4.1 : le choix suit la molette (sinon « la ligne choisie reste visible » ramenait la liste en arriere)
        let (base, n, fit) = match open {
            None => (FIRST, cards, card_fit(view).0),
            Some(n) => (FIRST + 3, n.saturating_sub(3), cell_fit(view)),
        };
        if *sel >= base && *sel < base + n {
            let slot = |k| if open.is_none() { grid_slot(k, n) } else { k };
            let j = slot(*sel - base);
            let row = (j / 3).clamp(*top, *top + fit.max(1) - 1);
            *sel = base + slot((row * 3 + j % 3).min(n - 1));
        }
        return Act::Moved;
    }
    if let Some(m) = nav.hover {
        if let Some(&(k, _)) = rects.iter().find(|(_, r)| inside(m, *r)) {
            *sel = k;
        } else if tabs.iter().any(|t| inside(m, *t)) {
            *sel = TABS_ROW;
        }
    }
    if nav.click {
        if let Some(t) = tabs.iter().position(|t| inside(nav.mouse, *t)) {
            return Act::Tab(t);
        }
        if let Some(&(k, r)) = rects.iter().find(|(_, r)| inside(nav.mouse, *r)) {
            let side = if nav.mouse.x < r.0.x + r.1.x * 0.5 { -1 } else { 1 };
            return activate(k, open, side);
        }
    }
    // fleches
    let (mut l, mut r, u, d) = (nav.left, nav.right, nav.up, nav.down);
    if crate::menus::diagonal(nav) {
        // en diagonale : de cote sur la meme rangee, puis en haut ou en bas ; ailleurs que dans les cases, haut ou bas seulement
        let step = if r { 1 } else { -1 };
        match (*sel, open) {
            (s, None) if s >= FIRST && s < FIRST + cards => {
                let j = grid_slot(s - FIRST, cards);
                *sel = FIRST + grid_slot(crate::menus::row_nav(nav, j, cards, 3), cards);
            }
            (s, Some(n)) if s >= FIRST && s < FIRST + n.min(3) => {
                let order = [1usize, 0, 2];
                let at = order.iter().position(|&o| o == s - FIRST).unwrap_or(1) as i32 + step;
                if let Some(&o) = order.get(at as usize).filter(|&&o| o < n) {
                    *sel = FIRST + o;
                }
            }
            (s, Some(n)) if s >= FIRST + 3 && s < FIRST + n => *sel = FIRST + 3 + crate::menus::row_nav(nav, s - FIRST - 3, n - 3, 3),
            _ => {}
        }
        (l, r) = (false, false);
    }
    match (*sel, open) {
        (TABS_ROW, _) => {
            if l || r {
                return Act::Tab((tab + if r { 1 } else { ntabs - 1 }) % ntabs);
            }
            if u {
                *sel = MODE;
            } else if d {
                *sel = match open {
                    Some(n) if n > 0 => FIRST,
                    None if cards > 0 => FIRST,
                    _ => BACK,
                };
            }
        }
        (MODE, _) => {
            if l || r {
                return Act::Players(if l { -1 } else { 1 });
            }
            if d {
                *sel = TABS_ROW;
            }
        }
        (BACK, _) => {
            if u {
                *sel = match open {
                    None if cards > 0 => FIRST + cards - 1,
                    None => TABS_ROW,
                    Some(0) => TABS_ROW,
                    Some(n) => FIRST + n - 1,
                };
            } else if d {
                *sel = TABS_ROW;
            }
        }
        (s, None) if s >= FIRST && s < FIRST + cards => {
            // case de la grille : la rangee du bas n'est pas dans l'ordre des stages
            let j = grid_slot(s - FIRST, cards);
            let at = |j: usize| FIRST + grid_slot(j, cards);
            if l {
                *sel = at(if j == 0 { cards - 1 } else { j - 1 });
            } else if r {
                *sel = at((j + 1) % cards);
            } else if u {
                // carte seule centree en bas : remonte sur celle du milieu
                let shift = (3 - (cards - j / 3 * 3).min(3)) / 2;
                *sel = if j >= 3 { at(j - 3 + shift) } else { TABS_ROW };
            } else if d {
                *sel = if j + 3 < cards {
                    at(j + 3)
                } else if j / 3 < (cards - 1) / 3 {
                    at(cards - 1)
                } else {
                    BACK
                };
            }
        }
        (s, Some(n)) if s >= FIRST && s < FIRST + n => {
            let i = s - FIRST;
            if i < 3 {
                // podium, de gauche a droite : 2e, 1er, 3e
                let order = [1usize, 0, 2];
                let at = order.iter().position(|&o| o == i).unwrap_or(1);
                if l && at > 0 && order[at - 1] < n {
                    *sel = FIRST + order[at - 1];
                } else if r && at < 2 && order[at + 1] < n {
                    *sel = FIRST + order[at + 1];
                } else if u {
                    *sel = TABS_ROW;
                } else if d {
                    *sel = if n > 3 { FIRST + 3 + (at.min(n - 4)) } else { BACK };
                }
            } else {
                let j = i - 3;
                if l && i > 3 {
                    *sel = s - 1;
                } else if r && i + 1 < n {
                    *sel = s + 1;
                } else if u {
                    *sel = if j >= 3 { s - 3 } else { FIRST + [1, 0, 2][j % 3].min(n - 1) };
                } else if d {
                    *sel = if i + 3 < n {
                        s + 3
                    } else if j / 3 < (n - 4) / 3 {
                        FIRST + n - 1
                    } else {
                        BACK
                    };
                }
            }
        }
        _ => *sel = TABS_ROW,
    }
    // la ligne choisie reste visible
    match open {
        None if *sel >= FIRST && *sel < FIRST + cards => *top = follow(*top, (*sel - FIRST) / 3, card_fit(view).0),
        Some(n) if *sel >= FIRST + 3 && *sel < FIRST + n => *top = follow(*top, (*sel - FIRST - 3) / 3, cell_fit(view)),
        _ => {}
    }
    if nav.confirm {
        return activate(*sel, open, 1);
    }
    if *sel != before {
        Act::Moved
    } else {
        Act::None
    }
}

fn activate(k: usize, open: Option<usize>, side: i32) -> Act {
    match (k, open) {
        (MODE, _) => Act::Players(side),
        (BACK, Some(_)) => Act::Close,
        (BACK, None) => Act::Exit,
        (k, None) if k >= FIRST => Act::Open(k - FIRST),
        (k, Some(_)) if k >= FIRST => Act::Pick(k - FIRST),
        _ => Act::None,
    }
}

/// Onglet Histoire : les deux jeux cote a cote (ecran etroit : l'un sous l'autre).
fn story_rects(view: Vec2) -> [(Vec2, Vec2); 2] {
    let (x0, w, y0, bottom) = zone(view);
    let gap = 12.0;
    if w < 420.0 {
        let h = ((bottom - y0 - gap) * 0.5).min(150.0).floor();
        return std::array::from_fn(|k| (Vec2::new(x0, y0 + k as f32 * (h + gap)), Vec2::new(w, h)));
    }
    let cw = ((w - gap) * 0.5).min(290.0).floor();
    let h = (bottom - y0).min(200.0).floor();
    let (x, y) = ((x0 + (w - 2.0 * cw - gap) * 0.5).round(), (y0 + (bottom - y0 - h) * 0.5).round());
    std::array::from_fn(|k| (Vec2::new(x + k as f32 * (cw + gap), y), Vec2::new(cw, h)))
}

/// Choix du jeu : `Act::Open(0)` A Link to the Past, `Act::Open(1)` The Minish Cap.
pub fn input_story(nav: &NavIn, view: Vec2, tab: usize, sel: &mut usize) -> Act {
    let ntabs = crate::scores::TABS.len();
    let before = *sel;
    let (r, back) = (story_rects(view), back_rect(view));
    let tabs = crate::hub::layout(view, ntabs, 0, 0, false, None).tabs;
    let hit = |m: Vec2| r.iter().position(|&x| inside(m, x)).map(|k| FIRST + k).or_else(|| inside(m, back).then_some(BACK));
    if nav.back {
        return Act::Exit;
    }
    if nav.tab_next || nav.tab_prev || (*sel == TABS_ROW && (nav.left || nav.right)) {
        return Act::Tab((tab + if nav.tab_next || nav.right { 1 } else { ntabs - 1 }) % ntabs);
    }
    if let Some(m) = nav.hover {
        match hit(m) {
            Some(k) => *sel = k,
            None if tabs.iter().any(|t| inside(m, *t)) => *sel = TABS_ROW,
            None => {}
        }
    }
    if nav.click {
        if let Some(t) = tabs.iter().position(|t| inside(nav.mouse, *t)) {
            return Act::Tab(t);
        }
        match hit(nav.mouse) {
            Some(BACK) => return Act::Exit,
            Some(k) => return Act::Open(k - FIRST),
            None => {}
        }
    }
    let tall = r[1].0.y > r[0].0.y;
    *sel = match *sel {
        TABS_ROW if nav.down => FIRST,
        BACK if nav.up => if tall { FIRST + 1 } else { FIRST },
        s if s == FIRST && (nav.right || (tall && nav.down)) => FIRST + 1,
        s if s == FIRST + 1 && (nav.left || (tall && nav.up)) => FIRST,
        s if (FIRST..FIRST + 2).contains(&s) && nav.up => TABS_ROW,
        s if (FIRST..FIRST + 2).contains(&s) && nav.down => BACK,
        s if s == TABS_ROW || s == BACK || (FIRST..FIRST + 2).contains(&s) => s,
        _ => TABS_ROW,
    };
    match *sel {
        BACK if nav.confirm => Act::Exit,
        s if nav.confirm && s != TABS_ROW => Act::Open(s - FIRST),
        s if s != before => Act::Moved,
        _ => Act::None,
    }
}

/// Les deux logos des jeux (ceux du menu Jouer).
pub fn draw_story(list: &mut DrawList, ctx: &Ctx, sel: usize, t: f32) {
    let white = &ctx.atlas.white;
    for (k, ((p, s), logo)) in story_rects(ctx.view).into_iter().zip(["lttp_logo", "mc_title_logo"]).enumerate() {
        let on = sel == FIRST + k;
        list.rect(white, p, s, with_alpha(BACK_BG, if on { 0.95 } else { 0.78 }));
        frame_rect(list, white, p, s, with_alpha(GOLD, if on { 0.0 } else { 0.3 }));
        if on {
            focus_frame(list, ctx, p, s);
        }
        list.probe_panel(p, s, "jeu");
        let Some(a) = ctx.atlas.find(logo, "0") else { continue };
        let f = ctx.atlas.frame(a, 0.0);
        let sc = ((s.x - 16.0) / f.w as f32).min((s.y - 16.0) / f.h as f32).min(1.0);
        let off = Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5) * sc;
        let bob = if on { ((t * 2.2).sin() * 1.5).round() } else { 0.0 };
        list.frame(f, (p + s * 0.5 + off - Vec2::new(0.0, bob)).round(), &Params::default().scale(Vec2::splat(sc)));
    }
}

/// Bouton Solo / Coop (haut droite) : « ◀ texte ▶ ».
fn arrow_box(list: &mut DrawList, ctx: &Ctx, (p, s): (Vec2, Vec2), label: &str, on: bool) {
    let atlas = &ctx.atlas;
    let (white, main) = (&atlas.white, atlas.font("main"));
    list.rect(white, p, s, with_alpha(BACK_BG, if on { 0.95 } else { 0.8 }));
    frame_rect(list, white, p, s, with_alpha(GOLD, if on { 0.0 } else { 0.35 }));
    if on {
        focus_frame(list, ctx, p, s);
    }
    list.probe_panel(p, s, "choix");
    let c = if on { GOLD } else { SOFT };
    let mid = (p.y + s.y * 0.5).floor();
    for (x, dir) in [(p.x + 5.0, -1.0f32), (p.x + s.x - 5.0, 1.0)] {
        for k in 0..4 {
            let h = 1.0 + 2.0 * k as f32;
            list.rect(white, Vec2::new(x - dir * k as f32 - if dir > 0.0 { 1.0 } else { 0.0 }, mid - k as f32), Vec2::new(1.0, h), c);
        }
    }
    text(list, main, label, Vec2::new(p.x + s.x * 0.5, mid_y(main, p.y, s.y, 1.0)), 1.0, c, Align::Center);
}

/// Echelle des personnages du podium : leur taille d'origine, celle du choix du personnage (1.5.2 ; agrandis avant).
pub fn podium_scale(h: f32) -> f32 {
    crate::chars::list_scale(h, HERO_ROOM, 1.0)
}

/// Image d'un personnage centree en x sur `foot.x`, posee sur `foot.y`.
fn sprite(list: &mut DrawList, ctx: &Ctx, a: AnimId, foot: Vec2, t: f32) {
    let f = ctx.atlas.frame(a, t);
    let (w, h) = (f.w as f32, f.h as f32);
    let sc = podium_scale(crate::chars::tallest(ctx.atlas.anim(a)));
    // l'image est posee par son point d'ancrage (px, py)
    let pos = Vec2::new(foot.x - (w * 0.5 - f.px as f32) * sc, foot.y - (h - f.py as f32) * sc);
    list.frame(f, pos.round(), &Params::default().scale(Vec2::splat(sc)));
}

/// Boss en morceaux (`parts` : image, decalage depuis ses pieds) centre en x sur `foot.x`, pose sur
/// `foot.y`, a la plus grande taille qui tient dans `max` (x2 au plus, x1,5 ou x1 ; en dessous de x1, la taille exacte).
/// Chaque image est posee sur ses pieds (bas de l'image) : le pivot vertical propre a chaque image (Arrghus
/// qui flotte 63 px plus haut, Mothula 3 px plus bas) faisait sauter le boss hors de sa carte. La boite englobe
/// toutes les images : elle ne bouge pas quand le boss s'anime, et aucune image n'en sort.
pub fn boss_sprite(list: &mut DrawList, ctx: &Ctx, parts: &[(AnimId, Vec2)], foot: Vec2, max: Vec2, t: f32) {
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for &(a, off) in parts {
        for f in &ctx.atlas.anim(a).frames {
            let tl = off - Vec2::new(f.px as f32, f.h as f32);
            lo = lo.min(tl);
            hi = hi.max(tl + Vec2::new(f.w as f32, f.h as f32));
        }
    }
    if lo.x > hi.x {
        return;
    }
    let size = hi - lo;
    let fit = (max.x / size.x).min(max.y / size.y);
    let sc = if fit >= 2.0 { 2.0 } else if fit >= 1.5 { 1.5 } else if fit >= 1.0 { 1.0 } else { fit };
    let origin = foot - Vec2::new((lo.x + hi.x) * 0.5, hi.y) * sc;
    for &(a, off) in parts {
        let f = ctx.atlas.frame(a, t);
        let feet = Vec2::new(0.0, (f.py - f.h as i16) as f32);
        list.frame(f, (origin + (off + feet) * sc).round(), &Params::default().scale(Vec2::splat(sc)));
    }
}

/// `s` coupe a la lettre pres pour tenir dans `w` (avec « … » s'il est coupe).
pub fn clip(font: &assetkit::meta::Font, s: &str, w: f32) -> String {
    if font.measure(s) as f32 <= w {
        return s.to_string();
    }
    let (name, mark) = crate::hud::split_prestige(s);
    let mut cut: String = name.to_string();
    while cut.pop().is_some() {
        let c = format!("{}…{mark}", cut.trim_end());
        if font.measure(&c) as f32 <= w {
            return c;
        }
    }
    "…".into()
}

/// Ligne « 1. Nom ........ score » dans la largeur `w`.
fn place_line(list: &mut DrawList, ctx: &Ctx, p: &Place, at: Vec2, w: f32, hot: bool) {
    let main = ctx.atlas.font("main");
    let score_w = main.measure(&p.score) as f32;
    let name_c = if p.me {
        GOLD
    } else if p.won {
        WON
    } else {
        LOST
    };
    let shown = clip(main, &format!("{}. {}", p.rank, p.name), (w - score_w - 8.0).max(20.0));
    text(list, main, &shown, at, 1.0, if hot { WHITE } else { name_c }, Align::Left);
    text(list, main, &p.score, Vec2::new(at.x + w, at.y), 1.0, rank_color(p.rank), Align::Right);
}

/// Grille des stages.
pub fn draw_grid(list: &mut DrawList, ctx: &Ctx, cards: &[Card], sel: usize, top: usize, mode: &str, t: f32) {
    let atlas = &ctx.atlas;
    let (white, main) = (&atlas.white, atlas.font("main"));
    let view = ctx.view;
    arrow_box(list, ctx, mode_rect(view), mode, sel == MODE);
    for (k, (p, s)) in card_rects(view, cards.len(), top) {
        let c = &cards[k];
        let on = sel == FIRST + k;
        list.rect(white, p, s, with_alpha(BACK_BG, if on { 0.95 } else { 0.78 }));
        frame_rect(list, white, p, s, with_alpha(GOLD, if on { 0.0 } else { 0.3 }));
        if on {
            focus_frame(list, ctx, p, s);
        }
        list.probe_panel(p, s, "stage");
        // boss final a gauche, sous le nom (jambages du nom compris : « Lac gelé » touchait la carapace)
        let bw = 56.0;
        boss_sprite(list, ctx, &c.boss, Vec2::new(p.x + 4.0 + bw * 0.5, p.y + s.y - 3.0), Vec2::new(bw, s.y - 23.0), if on { t } else { 0.0 });
        let x = p.x + 6.0;
        let name = clip(main, &c.name, s.x - 12.0);
        text(list, main, &name, Vec2::new(x, p.y + 2.0), 1.0, if on { GOLD } else { WHITE }, Align::Left);
        let (lx, lw) = (p.x + bw + 8.0, s.x - bw - 14.0);
        if let Some(n) = &c.note {
            // 1.4.2 : texte court (« Aucun score ») ; coupe s'il depasse encore de la carte
            text(list, main, &clip(main, n, lw), Vec2::new(lx, p.y + 18.0), 1.0, DIMMED, Align::Left);
        }
        for (j, e) in c.top.iter().enumerate() {
            place_line(list, ctx, e, Vec2::new(lx, p.y + 17.0 + 14.0 * j as f32), lw, false);
        }
    }
    if let Some((first, ..)) = card_rects(view, cards.len(), top).first() {
        let (_, _, y0, bottom) = zone(view);
        let (x0, w, ..) = zone(view);
        crate::hub::scrollbar(list, white, x0 + w + 4.0, y0, bottom - y0, first / 3, card_fit(view).0, cards.len().div_ceil(3));
    }
}

/// Classement d'un stage : barre du stage, podium, places suivantes ; `note` : a la place des places.
#[allow(clippy::too_many_arguments)]
pub fn draw_stage(list: &mut DrawList, ctx: &Ctx, stage: &str, places: &[Place], note: Option<&str>, sel: usize, top: usize, mode: &str, t: f32) {
    let atlas = &ctx.atlas;
    let (white, main) = (&atlas.white, atlas.font("main"));
    let view = ctx.view;
    arrow_box(list, ctx, mode_rect(view), mode, sel == MODE);
    // nom du stage : un titre, pas un choix (on change de stage depuis la grille)
    let (bp, bs) = stage_bar(view);
    list.rect(white, bp, bs, with_alpha(BACK_BG, 0.8));
    frame_rect(list, white, bp, bs, with_alpha(GOLD, 0.35));
    text(list, main, stage, Vec2::new(bp.x + bs.x * 0.5, mid_y(main, bp.y, bs.y, 1.0)), 1.0, GOLD, Align::Center);
    if let Some(n) = note {
        let (x0, w, y0, _) = zone(view);
        text(list, main, n, Vec2::new(x0 + w * 0.5, y0 + 40.0), 1.0, DIMMED, Align::Center);
    }
    for (i, (p, s)) in podium_rects(view).into_iter().enumerate().take(places.len()) {
        let e = &places[i];
        let on = sel == FIRST + i;
        let c = rank_color(e.rank);
        list.rect(white, p, s, with_alpha(BACK_BG, if on { 0.95 } else { 0.85 }));
        frame_rect(list, white, p, s, with_alpha(c, if on { 0.0 } else { 0.85 }));
        if on {
            focus_frame(list, ctx, p, s);
        }
        list.probe_panel(p, s, "podium");
        text(list, main, &format!("{}", e.rank), Vec2::new(p.x + 6.0, p.y + 3.0), 1.0, c, Align::Left);
        let name_y = p.y + s.y - NAME_UP;
        if let Some(a) = e.icon {
            sprite(list, ctx, a, Vec2::new(p.x + s.x * 0.5, name_y - 7.0), if on { t } else { 0.0 });
        }
        // 1.5.2 : la Triforce d'un prestige des deux cotes : le nom reste au milieu
        let (bare, mark) = crate::hud::split_prestige(&e.name);
        let mw = main.measure(mark) as f32;
        let name = clip(main, bare, s.x - 10.0 - 2.0 * mw);
        let nc = if e.me {
            GOLD
        } else if e.won {
            WON
        } else {
            LOST
        };
        let (cx, half) = (p.x + s.x * 0.5, main.measure(&name) as f32 * 0.5);
        text(list, main, &name, Vec2::new(cx, name_y), 1.0, if on { WHITE } else { nc }, Align::Center);
        if mw > 0.0 {
            // le signe porte deja son ecart a gauche
            let gap = assetkit::meta::PRESTIGE_GAP as f32;
            text(list, main, mark, Vec2::new((cx + half).round(), name_y), 1.0, WHITE, Align::Left);
            text(list, main, mark, Vec2::new((cx - half).round() - mw - gap, name_y), 1.0, WHITE, Align::Left);
        }
        text(list, main, &e.score, Vec2::new(cx, name_y + SCORE_DOWN), 1.0, c, Align::Center);
    }
    for (i, (p, s)) in cell_rects(view, places.len(), top) {
        let on = sel == FIRST + i;
        list.rect(white, p, s, with_alpha(BACK_BG, if on { 0.95 } else { 0.75 }));
        if on {
            focus_frame(list, ctx, p, s);
        }
        list.probe_panel(p, s, "place");
        place_line(list, ctx, &places[i], Vec2::new(p.x + 5.0, mid_y(main, p.y, s.y, 1.0)), s.x - 10.0, on);
    }
    if let Some((first, (p0, _))) = cell_rects(view, places.len(), top).first() {
        let (x0, w, _, bottom) = zone(view);
        crate::hub::scrollbar(list, white, x0 + w + 4.0, p0.y, bottom - p0.y, (first - 3) / 3, cell_fit(view), places.len().saturating_sub(3).div_ceil(3));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_fits_and_nothing_overlaps() {
        for view in [Vec2::new(640.0, 360.0), Vec2::new(854.0, 480.0), Vec2::new(480.0, 360.0)] {
            let (_, _, y0, bottom) = zone(view);
            let cards = card_rects(view, 11, 0);
            assert!(cards.len() >= 6, "{view}");
            for (_, (p, s)) in &cards {
                assert!(p.y >= y0 && p.y + s.y <= bottom + 0.5, "{view}");
                assert!(s.y >= CARD_MIN_H, "{view}");
            }
            let pod = podium_rects(view);
            let cells = cell_rects(view, 30, 0);
            assert!(!cells.is_empty());
            for (_, (p, s)) in &cells {
                assert!(p.y > pod[0].0.y + pod[0].1.y && p.y + s.y <= bottom + 0.5, "{view}");
            }
            assert!(mode_rect(view).0.y + mode_rect(view).1.y < 40.0);
        }
    }

    #[test]
    fn arrows_walk_the_grid_and_podium() {
        let view = Vec2::new(640.0, 360.0);
        let go = |nav: NavIn, open, sel: &mut usize| {
            let mut top = 0;
            input(&nav, view, (11, open), 1, sel, &mut top)
        };
        let mut sel = FIRST;
        go(NavIn { down: true, ..Default::default() }, None, &mut sel);
        assert_eq!(sel, FIRST + 3);
        assert_eq!(go(NavIn { confirm: true, ..Default::default() }, None, &mut sel), Act::Open(3));
        // 10 stages : le dernier, seul et centre, remonte sur la carte du milieu
        let mut sel = FIRST + 9;
        let mut top = 0;
        input(&NavIn { up: true, ..Default::default() }, view, (10, None), 1, &mut sel, &mut top);
        assert_eq!(sel, FIRST + 7);
        let r = card_rects(view, 10, 0);
        let (a, b) = (r[7].1, r[9].1);
        assert!((a.0.x - b.0.x).abs() < 1.0, "derniere carte sous celle du milieu");
        // les 12 stages : la rangee du bas comme au choix des stages (Pyramide au centre, WTF a gauche, Boss Rush a droite)
        let xs: Vec<f32> = [10, 9, 11].map(|k| card_rects(view, 12, 1).into_iter().find(|c| c.0 == k).unwrap().1 .0.x).to_vec();
        assert!(xs[0] < xs[1] && xs[1] < xs[2]);
        let mut sel = FIRST + 7;
        for (nav, want) in [(NavIn { down: true, ..Default::default() }, 9), (NavIn { left: true, ..Default::default() }, 10), (NavIn { up: true, ..Default::default() }, 6), (NavIn { left: true, ..Default::default() }, 5)] {
            input(&nav, view, (12, None), 1, &mut sel, &mut top);
            assert_eq!(sel, FIRST + want);
        }
        // podium : 2e, 1er, 3e de gauche a droite
        let mut sel = FIRST;
        go(NavIn { left: true, ..Default::default() }, Some(10), &mut sel);
        assert_eq!(sel, FIRST + 1);
        go(NavIn { down: true, ..Default::default() }, Some(10), &mut sel);
        assert_eq!(sel, FIRST + 3);
        go(NavIn { down: true, ..Default::default() }, Some(10), &mut sel);
        assert_eq!(sel, FIRST + 6);
        assert_eq!(go(NavIn { back: true, ..Default::default() }, Some(10), &mut sel), Act::Close);
    }

    /// La molette fait defiler la liste d'un stage sans que le choix la ramene en arriere.
    #[test]
    fn story_games_are_reached() {
        for (x, y) in [(640.0, 360.0), (480.0, 270.0), (480.0, 360.0), (360.0, 640.0), (270.0, 480.0), (840.0, 360.0)] {
            let view = Vec2::new(x, y);
            let [a, b] = story_rects(view);
            assert!((a.0 + a.1).cmple(b.0).any() && b.0.y + b.1.y <= back_rect(view).0.y, "{view}");
            let mut sel = TABS_ROW;
            let go = |nav: NavIn, sel: &mut usize| input_story(&nav, view, crate::scores::STORY, sel);
            for (nav, want) in [(NavIn { down: true, ..Default::default() }, FIRST), (NavIn { right: true, ..Default::default() }, FIRST + 1), (NavIn { down: true, ..Default::default() }, BACK)] {
                assert_eq!((go(nav, &mut sel), sel), (Act::Moved, want), "{view}");
            }
            assert_eq!(go(NavIn { confirm: true, ..Default::default() }, &mut sel), Act::Exit);
            for (k, r) in [a, b].into_iter().enumerate() {
                let m = r.0 + r.1 * 0.5;
                assert_eq!(go(NavIn { click: true, mouse: m, hover: Some(m), ..Default::default() }, &mut sel), Act::Open(k));
            }
        }
    }

    #[test]
    fn wheel_scrolls_and_stays() {
        let view = Vec2::new(640.0, 360.0);
        let n = 100;
        let (mut sel, mut top) = (FIRST + 3, 0);
        let wheel = NavIn { wheel: 1, ..Default::default() };
        for k in 1..=5 {
            input(&wheel, view, (11, Some(n)), 1, &mut sel, &mut top);
            assert_eq!(top, k, "la molette descend d'une ligne");
            // image suivante sans rien toucher : rien ne bouge
            input(&NavIn::default(), view, (11, Some(n)), 1, &mut sel, &mut top);
            assert_eq!(top, k, "la liste ne remonte pas toute seule");
        }
        let up = NavIn { wheel: -2, ..Default::default() };
        input(&up, view, (11, Some(n)), 1, &mut sel, &mut top);
        input(&NavIn::default(), view, (11, Some(n)), 1, &mut sel, &mut top);
        assert_eq!(top, 3);
    }
}
