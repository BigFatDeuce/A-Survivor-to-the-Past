//! Ecran a onglets commun a la boutique (Kakariko, Grande Fee, reliques, defis) et au profil
//! (bestiaire, armurerie, statistiques, sauvegarde) : une liste qui defile, un panneau de detail
//! et un bouton Retour. Clavier, manette et souris.
use crate::hud::{frame_rect, mid_y, text, wrap, BACK, GOLD};
use crate::menus::NavIn;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;

/// Fond des lignes (plus couvrant que celui des menus en partie).
const PANEL: Color = [0.05, 0.035, 0.09, 0.97];
pub const SOFT: Color = rgb(210, 210, 236);
pub const DIMMED: Color = rgb(120, 116, 140);
pub const GREEN: Color = rgb(150, 240, 150);
pub const RED: Color = rgb(255, 120, 110);
/// Classements : partie gagnee (boss final vaincu) ou non.
pub const WON: Color = rgb(120, 240, 130);
pub const LOST: Color = rgb(255, 150, 130);
pub const PUBLISHED: Color = rgb(140, 200, 255);

#[derive(Clone, Default)]
pub struct Row {
    pub icon: Option<AnimId>,
    /// Grand dessin : le coin (x, y) de la partie montree par l'icone, et de combien elle est reduite (1 : pas du tout).
    pub icon_crop: Option<(u16, u16, u16)>,
    /// Icone assombrie (pas encore obtenue).
    pub icon_dim: bool,
    /// Assombrie, elle garde un peu de son dessin (une forme ronde ne se reconnaitrait pas a sa silhouette).
    pub icon_soft: bool,
    pub label: String,
    /// Mots en plus pour la recherche (garde-robe : le personnage).
    pub key: String,
    pub value: String,
    pub value_color: Option<Color>,
    /// Couleur du libelle (classements : partie gagnee ou non), prioritaire sur la selection.
    pub label_color: Option<Color>,
    /// Ligne grisee (indisponible).
    pub dim: bool,
    /// Ligne cochee (equipee, active).
    pub mark: bool,
    /// Couleur de la case cochee (fond, coche) a la place du vert (1.3.3 : difficultes).
    pub tint: Option<Color>,
}

/// Clic sur une valeur « ◀ x ▶ » de la ligne `k` (dessinee a droite, `draw`) : -1 a gauche de son
/// milieu, 1 a droite.
pub fn value_side(l: &Layout, k: usize, value: &str, font: &assetkit::meta::Font, mouse: Vec2) -> i32 {
    let Some(&(_, p, s)) = l.rows.iter().find(|r| r.0 == k) else { return 1 };
    if mouse.x < p.x + s.x - 6.0 - font.measure(value) as f32 * 0.5 {
        -1
    } else {
        1
    }
}

pub struct Layout {
    pub title_y: f32,
    /// Grand bouton en haut, a la place du titre (« Partir ! » des Preparatifs).
    pub go: Option<(Vec2, Vec2)>,
    /// 1.5.0 : case « Tentez votre chance », a gauche du grand bouton.
    pub luck: Option<(Vec2, Vec2)>,
    /// 1.5.1 : bouton « Stats », a droite du grand bouton, avant les rubis.
    pub stats: Option<(Vec2, Vec2)>,
    pub tabs: Vec<(Vec2, Vec2)>,
    /// Les boutons sous les onglets (`set_side`).
    pub side: Option<[(Vec2, Vec2); BOOKS.len()]>,
    /// Lignes visibles : (indice, position, taille).
    pub rows: Vec<(usize, Vec2, Vec2)>,
    pub back: (Vec2, Vec2),
    pub detail: (Vec2, Vec2),
    /// Bandeau au-dessus de la grille (`Grid`).
    pub head: Option<(Vec2, Vec2)>,
}

/// Onglet en grille (reliques, defis) : toutes les cases visibles d'un coup, sans defilement.
pub struct Grid {
    /// Cases par ligne (un rang de reliques par ligne ; les difficultes, puis les sceaux).
    pub lines: Vec<usize>,
    /// Taille d'une case ; plus etroite si la ligne ne tient pas dans la largeur.
    pub cell: Vec2,
    /// Bandeau du haut : cases d'emplacement (icone et couleur du bord, None : vide) et une ou deux lignes de texte.
    pub slots: Vec<Option<(AnimId, Color)>>,
    pub head: String,
}

const GAP: f32 = 6.0;

thread_local! {
    /// 1.3.3 : cases par ligne de la liste de l'ecran en cours (1 : une ligne par element).
    static COLS: std::cell::Cell<usize> = const { std::cell::Cell::new(1) };
    /// 1.5.1 : la premiere case prend toute la largeur.
    static WIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 1.6.0 : liste en deux colonnes independantes (juke-box : une par jeu) : cases de celle de gauche.
    static SPLIT: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    /// Boutons sous les onglets (bestiaire, `BOOKS`) : celui qui est allume.
    static SIDE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// Titres des deux colonnes du juke-box (`set_split`), et leur couleur ; a droite, aussi les autres jeux.
pub const HEADS: [(&str, Color); 2] = [("A Link to the Past", GOLD), ("The Minish Cap & co", rgb(150, 235, 130))];
/// Boutons du bestiaire (`set_side`).
pub const BOOKS: [(&str, Color); 3] = [HEADS[0], ("The Minish Cap", HEADS[1].1), ("Deku Tree", rgb(240, 170, 110))];
/// Hauteur de leur bandeau.
const SPLIT_H: f32 = 20.0;

/// Deux colonnes independantes, `left` cases a gauche puis le reste a droite, chacune sous son titre ; la premiere case large
/// et les titres restent en haut quand la liste defile. Comme `set_cols`.
pub fn set_split(left: Option<usize>) {
    SPLIT.with(|x| x.set(left));
}

/// Un bouton par bestiaire (`BOOKS`) entre les onglets et la liste, le curseur y passe (`SIDE_ROW`) ; comme `set_cols`.
pub fn set_side(on: Option<usize>) {
    SIDE.with(|x| x.set(on));
}

/// Les deux colonnes : cases hors colonnes (la case large), a gauche, a droite.
fn split(nrows: usize) -> Option<(usize, usize, usize)> {
    let left = SPLIT.with(|x| x.get())?;
    let wide = (WIDE.with(|x| x.get()) as usize).min(nrows);
    let left = left.min(nrows - wide);
    Some((wide, left, nrows - wide - left))
}

/// Ligne et colonne de la case `k` (la case large : ligne 0, a gauche).
fn split_at((wide, left, _): (usize, usize, usize), k: usize) -> (usize, usize) {
    match k.checked_sub(wide) {
        None => (0, 0),
        Some(i) if i < left => (i, 0),
        Some(i) => (i - left, 1),
    }
}

/// Case de cette ligne dans la colonne `col` ; sinon celle de l'autre colonne (l'une est plus longue que l'autre).
fn split_cell((wide, left, right): (usize, usize, usize), line: usize, col: usize) -> Option<usize> {
    let at = |c: usize| if c == 0 { (line < left).then_some(wide + line) } else { (line < right).then_some(wide + left + line) };
    at(col).or_else(|| at(1 - col))
}

thread_local! {
    /// 1.4.1 : panneau de detail dessine (non : l'ecran dessine lui-meme sa liste, onglet Monde).
    static DETAIL: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    static LUCK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    static STATS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 1.5.1 : bouton « Stats » a cote du grand bouton (Preparatifs seulement ; pas la galerie) ; comme `set_cols`.
pub fn set_stats(on: bool) {
    STATS.with(|x| x.set(on));
}

/// Case « Tentez votre chance » des Preparatifs (non : Boss Rush, memes regles pour tous) ; comme `set_cols`.
pub fn set_luck(on: bool) {
    LUCK.with(|x| x.set(on));
}

/// Panneau de detail de `draw` (a donner avant chaque image de l'ecran, comme `set_cols`).
pub fn set_detail(on: bool) {
    DETAIL.with(|x| x.set(on));
}

/// Cases par ligne de la liste (`layout`, `input`, `draw`) : a donner avant chaque image de l'ecran.
pub fn set_cols(c: usize) {
    COLS.with(|x| x.set(c.max(1)));
}

pub fn cols() -> usize {
    COLS.with(|x| x.get())
}

/// 1.5.1 : premiere case sur toute la largeur (juke-box : « Aleatoire » ; Personnages : la garde-robe) ; comme `set_cols`.
pub fn set_wide(on: bool) {
    WIDE.with(|x| x.set(on));
}

/// Place de la case `k` dans la grille de `c` colonnes ; une premiere case large y compte pour toute sa ligne.
fn slot(k: usize, c: usize) -> usize {
    if k > 0 && WIDE.with(|x| x.get()) {
        k + c - 1
    } else {
        k
    }
}

/// Case a cette place (`slot` a l'envers).
fn unslot(s: usize, c: usize) -> usize {
    if WIDE.with(|x| x.get()) {
        (s + 1).saturating_sub(c)
    } else {
        s
    }
}

/// Lignes de la liste.
fn lines(nrows: usize, c: usize) -> usize {
    if let Some((_, left, right)) = split(nrows) {
        left.max(right)
    } else if nrows == 0 {
        0
    } else {
        slot(nrows - 1, c) / c + 1
    }
}

/// Ligne de la case `sel` (hors liste : `sel` tel quel, la liste ne bouge pas).
fn line_of(sel: usize, nrows: usize, c: usize) -> usize {
    if sel >= nrows {
        sel
    } else if let Some(s) = split(nrows) {
        split_at(s, sel).0
    } else {
        slot(sel, c) / c
    }
}

/// Defilement (molette, barre) en lignes de `c` cases : `f` le fait sur des lignes, la case garde sa colonne.
fn by_lines(nrows: usize, sel: &mut usize, f: impl FnOnce(usize, &mut usize) -> bool) -> bool {
    let c = cols();
    let mut l = line_of(*sel, nrows, c);
    let moved = f(lines(nrows, c), &mut l);
    if let (true, Some(s)) = (moved && *sel < nrows, split(nrows)) {
        *sel = split_cell(s, l, split_at(s, *sel).1).unwrap_or(*sel);
    } else if moved && *sel < nrows {
        *sel = unslot(l * c + slot(*sel, c) % c, c).min(nrows - 1);
    }
    moved
}
const HEAD_H: f32 = 34.0;

/// 1.1.5 : 26 (22 avant) pour les cadres dores autour des pseudos (`hud::name_frame`).
pub const ROW_H: f32 = 26.0;

/// Valeur de `sel` quand le curseur est sur la rangee des onglets.
pub const TABS_ROW: usize = usize::MAX;
/// Valeur de `sel` quand le curseur est sur le grand bouton du haut (`Layout::go`).
pub const GO_ROW: usize = usize::MAX - 1;
/// Valeur de `sel` quand le curseur est sur « Tentez votre chance » (`Layout::luck`).
pub const LUCK_ROW: usize = usize::MAX - 3;
/// Valeur de `sel` quand le curseur est sur « Stats » (`Layout::stats`).
pub const STATS_ROW: usize = usize::MAX - 4;
/// Valeur de `sel` quand le curseur est sur les boutons (`Layout::side`).
pub const SIDE_ROW: usize = usize::MAX - 5;
/// Place qu'ils prennent a la liste.
const SIDE_H: f32 = 26.0;
/// Onglet donne a `input` et `draw` quand la page Stats est ouverte : aucun des onglets n'est allume.
pub const NO_TAB: usize = usize::MAX;
const LUCK_W: f32 = 118.0;

/// Le bouton « Stats » donne aussi sa touche quand l'ecran est assez large.
fn stats_hint(view: Vec2) -> bool {
    view.x >= 600.0
}

/// Lignes visibles a la fois.
/// panneau de detail : trois lignes de texte avec une marge egale en haut et en bas, cadre dore compris
/// (pseudo des classements, offrandes)
const DETAIL_H: f32 = 56.0;

fn fit(view: Vec2) -> usize {
    let list_top = 40.0 + 28.0 + if SIDE.with(|x| x.get()).is_some() { SIDE_H } else { 0.0 };
    let list_bottom = view.y - 20.0 - DETAIL_H - 18.0;
    if SPLIT.with(|x| x.get()).is_some() {
        let wide = WIDE.with(|x| x.get()) as u8 as f32;
        return (((list_bottom - list_top - SPLIT_H) / ROW_H - wide).floor() as usize).max(2);
    }
    (((list_bottom - list_top) / ROW_H).floor() as usize).max(3)
}

pub fn layout(view: Vec2, ntabs: usize, nrows: usize, sel: usize, go: bool, grid: Option<&Grid>) -> Layout {
    let w = (view.x - 32.0).min(560.0);
    let x0 = ((view.x - w) * 0.5).round();
    // 1.3.3 : 3 comme le choix du personnage (a 10, le titre en double taille touchait les onglets)
    let title_y = 3.0;
    // de la place a droite pour les rubis, a gauche pour « Tentez votre chance »
    let with_stats = go && STATS.with(|x| x.get());
    let gw = (view.x - 2.0 * (x0 + LUCK_W + 6.0)).min(if with_stats { 284.0 } else { 300.0 }).round();
    let luck = (go && LUCK.with(|x| x.get())).then(|| (Vec2::new(x0, 8.0), Vec2::new(LUCK_W, 22.0)));
    let go = go.then(|| (Vec2::new(((view.x - gw) * 0.5).round(), 4.0), Vec2::new(gw, 30.0)));
    let stats = go.filter(|_| with_stats).map(|(p, s)| (Vec2::new(p.x + s.x + 6.0, 8.0), Vec2::new(if stats_hint(view) { 58.0 } else { 40.0 }, 22.0)));
    let tab_y = 40.0;
    let tw = (w / ntabs.max(1) as f32).floor();
    // Preparatifs avec un seul onglet (Boss Rush, invite de coop) : rien a choisir, pas de bandeau d'onglet
    let bare = go.is_some() && ntabs <= 1;
    let tabs = (0..if bare { 0 } else { ntabs }).map(|k| (Vec2::new(x0 + k as f32 * tw, tab_y), Vec2::new(tw - 4.0, 20.0))).collect();
    let back_h = 20.0;
    let detail_h = DETAIL_H;
    let list_top = if bare { tab_y + 14.0 } else { tab_y + 28.0 };
    let n = BOOKS.len() as f32;
    let sw = ((w - GAP * (n - 1.0)) / n).floor();
    let side = SIDE.with(|x| x.get()).map(|_| std::array::from_fn(|k| (Vec2::new(x0 + k as f32 * (sw + GAP), list_top - 2.0), Vec2::new(sw, 20.0))));
    let list_top = list_top + side.map_or(0.0, |_| SIDE_H);
    let list_bottom = view.y - back_h - detail_h - 18.0;
    let fit = fit(view);
    // onglets (TABS_ROW) ou bouton Retour : la liste ne bouge pas. 1.3.3 : `cols` cases par ligne (Recueil,
    // Boutique), le defilement compte en lignes
    let c = cols();
    let cw = ((w - GAP * (c as f32 - 1.0)) / c as f32).floor();
    let first = crate::menus::first_row(crate::menus::List::Hub, lines(nrows, c), fit, line_of(sel, nrows, c));
    let full = WIDE.with(|x| x.get());
    let rows = (0..nrows)
        .map(|k| (k, slot(k, c)))
        .filter(|s| (first..first + fit).contains(&(s.1 / c)))
        .map(|(k, s)| {
            let rw = if full && k == 0 { (cw + GAP) * c as f32 - GAP } else { cw };
            (k, Vec2::new(x0 + (s % c) as f32 * (cw + GAP), list_top + (s / c - first) as f32 * ROW_H), Vec2::new(rw, ROW_H - 3.0))
        })
        .collect();
    let (rows, head) = match (grid, split(nrows)) {
        (Some(g), _) => grid_cells(g, x0, w, list_top, list_bottom),
        (None, Some(sp)) => {
            let head = list_top + sp.0 as f32 * ROW_H;
            let rows = (0..nrows)
                .filter(|&k| k < sp.0 || (first..first + fit).contains(&split_at(sp, k).0))
                .map(|k| {
                    let (line, col) = split_at(sp, k);
                    if k < sp.0 {
                        return (k, Vec2::new(x0, list_top), Vec2::new(2.0 * cw + GAP, ROW_H - 3.0));
                    }
                    (k, Vec2::new(x0 + col as f32 * (cw + GAP), head + SPLIT_H + (line - first) as f32 * ROW_H), Vec2::new(cw, ROW_H - 3.0))
                })
                .collect();
            (rows, Some((Vec2::new(x0, head), Vec2::new(2.0 * cw + GAP, SPLIT_H))))
        }
        (None, None) => (rows, None),
    };
    let detail = (Vec2::new(x0, list_bottom + 4.0), Vec2::new(w, detail_h));
    let bw = 140.0;
    let back = (Vec2::new(((view.x - bw) * 0.5).round(), view.y - back_h - 8.0), Vec2::new(bw, back_h));
    Layout { title_y, go, luck, stats, tabs, side, rows, back, detail, head }
}

/// Cases de la grille, chaque ligne centree. shortcut: une ligne trop longue retrecit ses cases au lieu
/// de passer a la ligne ; a revoir si un rang depasse une douzaine de reliques.
#[allow(clippy::type_complexity)]
fn grid_cells(g: &Grid, x0: f32, w: f32, top: f32, bottom: f32) -> (Vec<(usize, Vec2, Vec2)>, Option<(Vec2, Vec2)>) {
    let head = (g.slots.len() + g.head.len() > 0).then(|| (Vec2::new(x0, top), Vec2::new(w, HEAD_H)));
    let mut y = top + head.map_or(0.0, |_| HEAD_H + GAP);
    // 1.3.0 : cases moins hautes si les lignes depassent sur le panneau de detail (defis : trois lignes
    // de 52 en 640 x 360 mordaient de 6 px sur le cadre du bas)
    let n = g.lines.len().max(1) as f32;
    let ch = g.cell.y.min(((bottom - y - GAP * (n - 1.0)) / n).floor());
    let mut cells = Vec::new();
    for &n in &g.lines {
        let cw = g.cell.x.min(((w - GAP * (n as f32 - 1.0)) / n.max(1) as f32).floor());
        let x = (x0 + (w - n as f32 * (cw + GAP) + GAP) * 0.5).round();
        for j in 0..n {
            cells.push((cells.len(), Vec2::new(x + j as f32 * (cw + GAP), y), Vec2::new(cw, ch)));
        }
        y += ch + GAP;
    }
    (cells, head)
}

/// Haut / bas dans la grille : la case la plus proche en x sur la ligne voisine ; gauche / droite :
/// la case d'avant ou d'apres sur la meme ligne (1.4.2 : fait le tour de la ligne au lieu de passer a la
/// suivante). `exit` : au-dessus de la premiere ligne.
fn grid_step(l: &Layout, nav: &NavIn, sel: usize, nrows: usize, exit: usize) -> usize {
    if nav.left || nav.right {
        let Some(fy) = l.rows.iter().find(|c| c.0 == sel).map(|c| c.1.y) else { return sel };
        let line: Vec<usize> = l.rows.iter().filter(|c| c.1.y == fy).map(|c| c.0).collect();
        let i = line.iter().position(|&k| k == sel).unwrap_or(0);
        return line[crate::menus::row_nav(nav, i, line.len(), line.len())];
    }
    if sel >= nrows && nav.down {
        return exit;
    }
    let (from, fy) = match l.rows.iter().find(|c| c.0 == sel) {
        Some(c) => (c.1.x + c.2.x * 0.5, c.1.y),
        None => (l.back.0.x + l.back.1.x * 0.5, l.back.0.y),
    };
    let ys = l.rows.iter().map(|c| c.1.y);
    let line = if nav.up { ys.filter(|&y| y < fy).reduce(f32::max) } else { ys.filter(|&y| y > fy).reduce(f32::min) };
    let Some(line) = line else { return if nav.up { exit } else { nrows } };
    let dist = |c: &&(usize, Vec2, Vec2)| (c.1.x + c.2.x * 0.5 - from).abs();
    l.rows.iter().filter(|c| c.1.y == line).min_by(|a, b| dist(a).total_cmp(&dist(b))).map_or(sel, |c| c.0)
}

pub enum Input {
    None,
    Moved,
    /// Onglet choisi a la souris.
    Tab(usize),
    Pick(usize),
    /// Grand bouton du haut valide.
    Go,
    /// « Tentez votre chance » coche ou decoche.
    Luck,
    /// « Stats » : ouvre ou referme la page.
    Stats,
    Left(usize),
    Right(usize),
    /// Un des boutons (`set_side`), de gauche a droite.
    Side(usize),
    Back,
}

/// `sel` va de 0 a `nrows` (la derniere valeur est le bouton Retour), ou vaut `TABS_ROW` (onglets :
/// gauche / droite changent d'onglet), `GO_ROW` (grand bouton du haut, avec `go`), `LUCK_ROW` (a sa gauche) ou `STATS_ROW` (a
/// sa droite). Les gachettes (Q / E) changent d'onglet de partout, Y (R) ouvre « Stats » de partout.
#[allow(clippy::too_many_arguments)]
pub fn input(nav: &NavIn, view: Vec2, ntabs: usize, tab: usize, nrows: usize, sel: &mut usize, go: bool, grid: Option<&Grid>) -> Input {
    use crate::menus::{bar_scroll, dragging, keep_scroll, wheel_scroll, List};
    if grid.is_some() || tab == NO_TAB {
        return input_rows(nav, view, ntabs, tab, nrows, sel, go, grid);
    }
    let fit = fit(view);
    let bar = list_bar(&layout(view, ntabs, nrows, *sel, go, None));
    let r = if by_lines(nrows, sel, |n, s| bar_scroll(List::Hub, nav, bar, n, fit, s) || wheel_scroll(List::Hub, nav.wheel, n, fit, s)) {
        Input::Moved
    } else if dragging() {
        Input::None
    } else {
        input_rows(nav, view, ntabs, tab, nrows, sel, go, None)
    };
    let c = cols();
    keep_scroll(List::Hub, lines(nrows, c), fit, line_of(*sel, nrows, c));
    r
}

#[allow(clippy::too_many_arguments)]
fn input_rows(nav: &NavIn, view: Vec2, ntabs: usize, tab: usize, nrows: usize, sel: &mut usize, go: bool, grid: Option<&Grid>) -> Input {
    let l = layout(view, ntabs, nrows, *sel, go, grid);
    let n = nrows + 1;
    // page Stats ouverte : les onglets se cliquent, le curseur va du haut a Retour ; les gachettes la referment
    let open = tab == NO_TAB;
    let ntabs = if open { 1 } else { ntabs.max(1) };
    // haut de la boucle de navigation : le grand bouton, sinon les onglets, sinon la premiere ligne
    let top = if go { GO_ROW } else if ntabs > 1 { TABS_ROW } else { 0 };
    if nav.back || (open && (nav.tab_prev || nav.tab_next)) {
        return Input::Back;
    }
    if nav.skin && l.stats.is_some() {
        return Input::Stats;
    }
    if nav.tab_prev || nav.tab_next {
        let d = if nav.tab_next { 1 } else { ntabs - 1 };
        return Input::Tab((tab + d) % ntabs);
    }
    // au-dessus de la premiere ligne : les boutons, sinon les onglets
    let roof = if l.side.is_some() { SIDE_ROW } else { TABS_ROW };
    if let Some(k) = l.side.filter(|_| nav.click).and_then(|b| b.iter().position(|b| inside(nav.mouse, b.0, b.1))) {
        return Input::Side(k);
    }
    if let Some((p, s)) = l.go {
        if nav.click && inside(nav.mouse, p, s) {
            return Input::Go;
        }
        if nav.hover.is_some_and(|m| inside(m, p, s)) && *sel != GO_ROW {
            *sel = GO_ROW;
            return Input::Moved;
        }
    }
    if let Some((p, s)) = l.luck {
        if nav.click && inside(nav.mouse, p, s) {
            return Input::Luck;
        }
        if nav.hover.is_some_and(|m| inside(m, p, s)) && *sel != LUCK_ROW {
            *sel = LUCK_ROW;
            return Input::Moved;
        }
    }
    if let Some((p, s)) = l.stats {
        if nav.click && inside(nav.mouse, p, s) {
            return Input::Stats;
        }
        if nav.hover.is_some_and(|m| inside(m, p, s)) && *sel != STATS_ROW {
            *sel = STATS_ROW;
            return Input::Moved;
        }
    }
    if [GO_ROW, LUCK_ROW, STATS_ROW].contains(sel) {
        if let Some(m) = nav.hover {
            let back = inside(m, l.back.0, l.back.1).then_some(nrows);
            if let Some(k) = l.rows.iter().find(|r| inside(m, r.1, r.2)).map(|r| r.0).or(back) {
                *sel = k;
                return Input::Moved;
            }
        }
        if nav.click && inside(nav.mouse, l.back.0, l.back.1) {
            return Input::Back;
        }
        if nav.click {
            for (k, &(p, s)) in l.tabs.iter().enumerate() {
                if inside(nav.mouse, p, s) {
                    return Input::Tab(k);
                }
            }
        }
        if nav.confirm {
            return match *sel {
                GO_ROW => Input::Go,
                LUCK_ROW => Input::Luck,
                _ => Input::Stats,
            };
        }
        // de gauche a droite ; pas de case de chance au Boss Rush, rien a cote dans la galerie
        let line: Vec<usize> = [l.luck.map(|_| LUCK_ROW), Some(GO_ROW), l.stats.map(|_| STATS_ROW)].into_iter().flatten().collect();
        if (nav.left || nav.right) && line.len() > 1 {
            let k = line.iter().position(|k| k == sel).unwrap_or(0) + if nav.left { line.len() - 1 } else { 1 };
            *sel = line[k % line.len()];
            return Input::Moved;
        }
        if nav.up || nav.down {
            *sel = if nav.up { nrows } else if ntabs > 1 { TABS_ROW } else { 0 };
            return Input::Moved;
        }
        return Input::None;
    }
    if *sel == TABS_ROW || (*sel == SIDE_ROW && l.side.is_some()) {
        let on_side = *sel == SIDE_ROW;
        if let Some(m) = nav.hover {
            let back = inside(m, l.back.0, l.back.1).then_some(nrows);
            if let Some(k) = l.rows.iter().find(|r| inside(m, r.1, r.2)).map(|r| r.0).or(back) {
                *sel = k;
                return Input::Moved;
            }
        }
        if nav.click && inside(nav.mouse, l.back.0, l.back.1) {
            return Input::Back;
        }
        if nav.click {
            for (k, &(p, s)) in l.tabs.iter().enumerate() {
                if inside(nav.mouse, p, s) {
                    return Input::Tab(k);
                }
            }
        }
        if on_side && (nav.left || nav.right || nav.confirm) {
            let now = SIDE.with(|x| x.get()).unwrap_or(0);
            return Input::Side(if nav.left { now.saturating_sub(1) } else if nav.right { (now + 1).min(BOOKS.len() - 1) } else { (now + 1) % BOOKS.len() });
        }
        if nav.left {
            return Input::Tab((tab + ntabs - 1) % ntabs);
        }
        if nav.right || nav.confirm {
            return Input::Tab((tab + 1) % ntabs);
        }
        if nav.up {
            *sel = if on_side { TABS_ROW } else if go { GO_ROW } else { nrows };
            return Input::Moved;
        }
        if nav.down {
            *sel = if on_side || l.side.is_none() { 0 } else { SIDE_ROW };
            return Input::Moved;
        }
        return Input::None;
    }
    *sel = (*sel).min(nrows);
    if let Some(m) = nav.hover {
        for &(k, p, s) in &l.rows {
            if inside(m, p, s) && *sel != k {
                *sel = k;
                return Input::Moved;
            }
        }
        if inside(m, l.back.0, l.back.1) && *sel != nrows {
            *sel = nrows;
            return Input::Moved;
        }
    }
    if nav.click {
        for (k, &(p, s)) in l.tabs.iter().enumerate() {
            if inside(nav.mouse, p, s) {
                return Input::Tab(k);
            }
        }
        for &(k, p, s) in &l.rows {
            if inside(nav.mouse, p, s) {
                return Input::Pick(k);
            }
        }
        if inside(nav.mouse, l.back.0, l.back.1) {
            return Input::Back;
        }
    }
    if grid.is_some() && nrows > 0 && (nav.up || nav.down || nav.left || nav.right) {
        let exit = if ntabs > 1 { TABS_ROW } else if go { GO_ROW } else { nrows };
        if crate::menus::diagonal(nav) {
            // en diagonale : de cote (jusqu'au bord), puis en haut ou en bas
            let up_down = &crate::menus::steps(nav)[1];
            *sel = grid_step(&l, up_down, grid_step(&l, nav, *sel, nrows, exit), nrows, exit);
        } else {
            *sel = grid_step(&l, nav, *sel, nrows, exit);
        }
        return Input::Moved;
    }
    if let (true, Some(sp)) = (*sel < nrows && (nav.up || nav.down || nav.left || nav.right), split(nrows)) {
        return split_step(sp, nav, sel, nrows, if ntabs > 1 { TABS_ROW } else if go { GO_ROW } else { nrows });
    }
    // 1.3.3 : cases sur plusieurs colonnes : haut / bas d'une ligne, gauche / droite d'une case (en diagonale
    // les deux) ; gauche depuis la premiere colonne et droite depuis la derniere changent d'onglet
    let c = cols();
    if c > 1 && *sel < nrows && (nav.up || nav.down || nav.left || nav.right) {
        let (here, count) = (slot(*sel, c), slot(nrows - 1, c) + 1);
        let col = here % c;
        // une premiere case large : rien a sa droite
        let last = col + 1 == c || *sel + 1 == nrows || (*sel == 0 && slot(1, c) > 1);
        if !(nav.up || nav.down) && ((nav.left && col == 0) || (nav.right && last)) {
            return if nav.left { Input::Left(*sel) } else { Input::Right(*sel) };
        }
        let mut s = here as i64;
        if nav.up {
            if s < c as i64 {
                *sel = if ntabs > 1 { roof } else if go { GO_ROW } else { nrows };
                return Input::Moved;
            }
            s -= c as i64;
        }
        if nav.down {
            let last_line = (count - 1) / c;
            if here / c == last_line {
                *sel = nrows;
                return Input::Moved;
            }
            s = (s + c as i64).min(count as i64 - 1);
        }
        let line = s / c as i64;
        if nav.left && s % c as i64 > 0 {
            s -= 1;
        }
        if nav.right && s % c as i64 + 1 < c as i64 && s + 1 < count as i64 {
            s += 1;
        }
        debug_assert_eq!(s / c as i64, line);
        *sel = unslot(s as usize, c);
        return Input::Moved;
    }
    // haut depuis la premiere ligne : les onglets (ou le grand bouton) ; bas depuis Retour : le haut
    if nav.up {
        *sel = if *sel == 0 && ntabs > 1 { roof } else if *sel == 0 && go { GO_ROW } else { (*sel + n - 1) % n };
        return Input::Moved;
    }
    if nav.down {
        *sel = if *sel == nrows && top != 0 { top } else { (*sel + 1) % n };
        return Input::Moved;
    }
    if nav.left {
        return Input::Left(*sel);
    }
    if nav.right {
        return Input::Right(*sel);
    }
    if nav.confirm {
        return if *sel == nrows { Input::Back } else { Input::Pick(*sel) };
    }
    Input::None
}

/// Fleches dans deux colonnes independantes : au bas de la plus courte, on continue dans l'autre ; de cote, la case d'en face, ou
/// la derniere de l'autre colonne. `exit` : au-dessus de la premiere ligne.
fn split_step(sp: (usize, usize, usize), nav: &NavIn, sel: &mut usize, nrows: usize, exit: usize) -> Input {
    let (wide, left, right) = sp;
    let in_wide = *sel < wide;
    let (mut line, mut col) = split_at(sp, *sel);
    let (from, count) = (col, [left, right]);
    let side = !in_wide && ((nav.left && col == 1) || (nav.right && col == 0)) && count[1 - col] > 0;
    if !(nav.up || nav.down || side) {
        return if nav.left { Input::Left(*sel) } else { Input::Right(*sel) };
    }
    if side {
        col = 1 - col;
        line = line.min(count[col] - 1);
    }
    let to = if nav.up {
        match (in_wide, line) {
            (true, _) => Some(exit),
            (false, 0) => Some(if wide > 0 { 0 } else { exit }),
            _ => split_cell(sp, line - 1, col),
        }
    } else if nav.down {
        split_cell(sp, if in_wide { 0 } else { line + 1 }, if in_wide { from } else { col })
    } else {
        split_cell(sp, line, col)
    };
    *sel = to.unwrap_or(nrows);
    Input::Moved
}

pub fn inside(m: Vec2, p: Vec2, s: Vec2) -> bool {
    m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y
}

/// Haut des Preparatifs : libelle du grand bouton, sa valeur (le stage), au maximum de la difficulte ou non ;
/// « Tentez votre chance », coche ou non.
pub struct Go<'a> {
    pub label: &'a str,
    pub value: &'a str,
    pub max: bool,
    pub luck: (&'a str, bool),
    /// « Stats », page ouverte ou non.
    pub stats: (&'a str, bool),
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    list: &mut DrawList,
    ctx: &Ctx,
    title: &str,
    corner: Option<(AnimId, String)>,
    tabs: &[String],
    tab: usize,
    rows: &[Row],
    sel: usize,
    detail: &str,
    lang: &crate::lang::Lang,
    go: Option<Go>,
    grid: Option<&Grid>,
) {
    let back = lang.get("ui.back");
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.01, 0.01, 0.05, 0.85]);
    let l = layout(view, tabs.len(), rows.len(), sel, go.is_some(), grid);
    match (l.go, go) {
        // grand bouton vert a la place du titre : libelle en grand, puis la valeur (le stage)
        (Some((p, s)), Some(Go { label, value, max, luck, stats })) => {
            if let Some(r) = l.luck {
                draw_luck(list, ctx, r, luck, sel == LUCK_ROW);
            }
            if let Some(r) = l.stats {
                draw_stats(list, ctx, r, stats, sel == STATS_ROW);
            }
            let on = sel == GO_ROW;
            let t = ctx.real_time as f32;
            let pulse = 0.75 + 0.25 * (t * 4.0).sin();
            let ink = if max { MAX_RED } else { GREEN };
            if max {
                draw_max(list, white, p, s, t);
            } else {
                list.rect(white, p, s, [0.06, 0.24 * if on { pulse } else { 0.8 }, 0.1, 0.97]);
            }
            if on {
                focus_frame(list, ctx, p, s);
            } else {
                frame_rect(list, white, p, s, with_alpha(ink, 0.8));
            }
            list.probe_panel(p, s, "partir");
            let lw = main.measure(label) as f32 * 2.0;
            let vw = if value.is_empty() { 0.0 } else { main.measure(value) as f32 + 10.0 };
            let vw = if lw + vw > s.x - 16.0 { 0.0 } else { vw };
            let x = (p.x + (s.x - lw - vw) * 0.5).round();
            if max {
                draw_eyes(list, white, p, s, x - p.x, t);
            }
            // police doublee : un pixel plus haut pour centrer l'encre des lettres (controle des ecrans)
            text(list, main, label, Vec2::new(x, mid_y(main, p.y, s.y, 2.0) - 1.0), 2.0, if on || max { GOLD } else { ink }, Align::Left);
            if vw > 0.0 {
                text(list, main, value, Vec2::new(x + lw + 10.0, mid_y(main, p.y, s.y, 1.0)), 1.0, GOLD, Align::Left);
            }
        }
        _ => {
            text(list, main, title, Vec2::new(view.x * 0.5, l.title_y), 2.0, WHITE, Align::Center);
        }
    }
    if let Some((icon, s)) = corner {
        let x = l.tabs.last().map_or(l.detail.0.x + l.detail.1.x - 4.0, |t| t.0.x + t.1.x);
        // une tres grosse bourse prend sur la marge de droite, pas sur le bouton « Stats »
        let x = l.stats.map_or(x, |(p, b)| x.max(p.x + b.x + 20.0 + main.measure(&s) as f32).min(view.x - 6.0).round());
        let y = l.title_y + 8.0;
        let w = text(list, main, &s, Vec2::new(x, y), 1.0, GOLD, Align::Right);
        // rubis (centre) a la hauteur du milieu des chiffres
        let (top, h) = engine::draw::ink_band(main, 1.0, false);
        list.frame(atlas.frame(icon, 0.0), Vec2::new(x - w - 8.0, (y + top + h * 0.5).round()), &Params::default());
    }
    let on_tabs = sel == TABS_ROW;
    // onglet sous la souris : surligne (fond plus clair, cadre doux, nom en blanc)
    let mouse = (ctx.input.last_device == engine::input::Device::Mouse && ctx.input.mouse_inside).then(|| ctx.mouse_ui());
    for (k, (&(p, s), name)) in l.tabs.iter().zip(tabs).enumerate() {
        let on = k == tab;
        let hot = !on && mouse.is_some_and(|m| inside(m, p, s));
        list.rect(white, p, s, with_alpha(BACK, if on || hot { 0.95 } else { 0.7 }));
        if on && on_tabs {
            focus_frame(list, ctx, p, s);
        } else if on {
            frame_rect(list, white, p, s, with_alpha(GOLD, 0.9));
        } else if hot {
            list.rect(white, p, s, [1.0, 1.0, 1.0, 0.08]);
            frame_rect(list, white, p, s, with_alpha(SOFT, 0.7));
        }
        list.probe_panel(p, s, "onglet");
        let lines = wrap(main, name, s.x - 8.0, 1.0);
        let shown = if lines.len() > 1 { format!("{}…", lines[0]) } else { name.clone() };
        let ink = if on { GOLD } else if hot { WHITE } else { SOFT };
        text(list, main, &shown, Vec2::new(p.x + s.x * 0.5, mid_y(main, p.y, s.y, 1.0)), 1.0, ink, Align::Center);
    }
    for (k, (&(p, s), (name, ink))) in l.side.iter().flatten().zip(&BOOKS).enumerate() {
        let on = SIDE.with(|x| x.get()) == Some(k);
        let hot = !on && mouse.is_some_and(|m| inside(m, p, s));
        list.rect(white, p, s, with_alpha(BACK, if on || hot { 0.95 } else { 0.7 }));
        if on {
            list.rect(white, p, s, with_alpha(*ink, 0.15));
        }
        if on && sel == SIDE_ROW {
            focus_frame(list, ctx, p, s);
        } else if on || hot {
            frame_rect(list, white, p, s, with_alpha(if on { *ink } else { SOFT }, if on { 0.9 } else { 0.7 }));
        }
        list.probe_panel(p, s, "jeu");
        text(list, main, name, Vec2::new((p.x + s.x * 0.5).round(), mid_y(main, p.y, s.y, 1.0)), 1.0, if on { *ink } else if hot { WHITE } else { DIMMED }, Align::Center);
    }
    if let (Some(g), Some((hp, hs))) = (grid, l.head) {
        draw_head(list, ctx, g, hp, hs);
    }
    if let (None, Some((hp, hs)), true) = (grid, l.head, split(rows.len()).is_some()) {
        draw_heads(list, ctx, hp, hs, lang);
    }
    let narrow = l.rows.iter().map(|r| r.2.x).fold(f32::INFINITY, f32::min);
    for &(k, p, s) in l.rows.iter().filter(|_| grid.is_some()) {
        draw_cell(list, ctx, &rows[k], k == sel, p, s, narrow);
    }
    // 1.2.1 : barre de defilement a droite de la liste quand elle ne tient pas
    let wide = split(rows.len()).map_or(0, |s| s.0);
    if let (None, Some((x, top, h)), Some(&(first, ..))) = (grid, list_bar(&l), l.rows.get(wide)) {
        let c = cols();
        scrollbar(list, white, x, top, h, line_of(first, rows.len(), c), fit(view), lines(rows.len(), c));
    }
    for &(k, p, s) in l.rows.iter().filter(|_| grid.is_none()) {
        let r = &rows[k];
        let on = k == sel;
        list.rect(white, p, s, with_alpha(PANEL, if on { 1.0 } else { 0.94 }));
        if on {
            focus_frame(list, ctx, p, s);
        }
        list.probe_panel(p, s, "ligne");
        let mut x = p.x + 6.0;
        if r.mark {
            check(list, white, Vec2::new(x, p.y + 5.0), GREEN);
        }
        x += 12.0;
        if let Some(icon) = r.icon {
            let c = Vec2::new(x + 8.0, p.y + s.y * 0.5);
            draw_line_icon(list, ctx, icon, (r.icon_dim, r.icon_crop), c, s.y);
            if r.icon_dim && r.icon_soft {
                let f = *atlas.frame(icon, 0.0);
                let f = assetkit::meta::Frame { px: 0, py: 0, ..f };
                list.frame(&f, (c - Vec2::new(f.w as f32, f.h as f32) * 0.5).round(), &Params::default().color([1.0, 1.0, 1.0, 0.2]));
            }
            x += 22.0;
        }
        let vw = if r.value.is_empty() { 0.0 } else { main.measure(&r.value) as f32 + 12.0 };
        let room = p.x + s.x - vw - x - 4.0;
        let shown = crate::hud::one_line(main, &r.label, room.max(20.0));
        let c = if r.dim {
            DIMMED
        } else if let Some(lc) = r.label_color {
            lc
        } else if on {
            GOLD
        } else {
            SOFT
        };
        let ty = mid_y(main, p.y, s.y, 1.0);
        text(list, main, &shown, Vec2::new(x, ty), 1.0, c, Align::Left);
        if !r.value.is_empty() {
            let vc = r.value_color.unwrap_or(if r.dim { DIMMED } else { WHITE });
            text(list, main, &r.value, Vec2::new(p.x + s.x - 6.0, ty), 1.0, vc, Align::Right);
        }
    }
    // panneau de detail
    if DETAIL.with(|x| x.get()) {
        draw_detail(list, ctx, l.detail, detail);
    }
    let (bp, bs) = l.back;
    let on = sel == rows.len();
    list.rect(white, bp, bs, with_alpha(BACK, if on { 0.95 } else { 0.75 }));
    if on {
        focus_frame(list, ctx, bp, bs);
    }
    list.probe_panel(bp, bs, "retour");
    text(list, main, back, Vec2::new(bp.x + bs.x * 0.5, mid_y(main, bp.y, bs.y, 1.0)), 1.0, if on { GOLD } else { SOFT }, Align::Center);
}

/// Titres des deux colonnes, chacun entre deux filets de sa couleur.
fn draw_heads(list: &mut DrawList, ctx: &Ctx, p: Vec2, s: Vec2, lang: &crate::lang::Lang) {
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    let cw = (s.x - GAP) * 0.5;
    for (k, (name, ink)) in HEADS.iter().enumerate() {
        let key = ["track.title_link_to_the_past", "track.mc_title"][k];
        let name = if lang.has(key) { lang.get(key) } else { *name };
        let x = p.x + k as f32 * (cw + GAP);
        let ty = mid_y(main, p.y, s.y - 3.0, 1.0);
        let w = text(list, main, name, Vec2::new((x + cw * 0.5).round(), ty), 1.0, *ink, Align::Center);
        let y = (p.y + (s.y - 3.0) * 0.5).round();
        let len = ((cw - w) * 0.5 - 14.0).max(0.0).round();
        for (at, d) in [(x + 4.0, 1.0), (x + cw - 4.0, -1.0)] {
            // de plus en plus clair vers le titre
            for j in 0..4 {
                let part = (len / 4.0).round();
                let from = at + d * part * j as f32;
                list.rect(white, Vec2::new(if d > 0.0 { from } else { from - part }, y), Vec2::new(part, 1.0), with_alpha(*ink, 0.2 + 0.2 * j as f32));
            }
        }
    }
}

/// Panneau de detail (bas de l'ecran) : 1 a 3 lignes.
fn draw_detail(list: &mut DrawList, ctx: &Ctx, (dp, ds): (Vec2, Vec2), detail: &str) {
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    list.rect(white, dp, ds, PANEL);
    frame_rect(list, white, dp + Vec2::splat(1.0), ds - Vec2::splat(2.0), with_alpha(GOLD, 0.5));
    list.probe_panel(dp, ds, "detail");
    // bloc de 1 a 3 lignes centre verticalement dans le panneau ; une ligne avec un cadre dore s'ecarte
    // de ses voisines
    let lines = wrap(main, detail, ds.x - 16.0, 1.0);
    let lines = &lines[..lines.len().min(3)];
    let room: Vec<f32> = lines.iter().map(|l| crate::hud::frame_room(l)).collect();
    let span: f32 = room.windows(2).map(|w| crate::hud::LINE + w[0] + w[1]).sum();
    let (first, last) = (room.first().copied().unwrap_or(0.0), room.last().copied().unwrap_or(0.0));
    let mut y = mid_y(main, dp.y, ds.y, 1.0) - ((span + last - first) * 0.5).floor();
    for (k, line) in lines.iter().enumerate() {
        text(list, main, line, Vec2::new(dp.x + 8.0, y), 1.0, SOFT, Align::Left);
        y += crate::hud::LINE + room[k] + room.get(k + 1).copied().unwrap_or(0.0);
    }
}

/// Bord du bouton au maximum (Heros et tous les Sceaux) : le violet du Monde des Tenebres.
const MAX_RED: Color = rgb(205, 90, 225);

/// « Partir ! » au maximum de la difficulte (1.5.0 : plus de bords rouges autour de l'ecran, la pluie double) : brume
/// du Monde des Tenebres, pourpre au centre et violette aux bords, qui respire lentement ; quelques braises.
fn draw_max(list: &mut DrawList, white: &assetkit::meta::Frame, p: Vec2, s: Vec2, t: f32) {
    let beat = 0.5 + 0.5 * (t * 1.6).sin();
    list.rect(white, p, s, [0.02, 0.0, 0.035, 0.97]);
    // brume : colonnes de 6 px dont la hauteur et la teinte ondulent
    let n = (s.x / 6.0).ceil() as u32;
    for k in 0..n {
        let u = k as f32 / (n - 1).max(1) as f32;
        let edge = (u * 2.0 - 1.0).abs();
        let wave = 0.5 + 0.25 * (u * 17.0 + t * 1.1).sin() + 0.25 * (u * 31.0 - t * 0.7).sin();
        let x = p.x + k as f32 * 6.0;
        let w = (s.x - k as f32 * 6.0).min(6.0);
        let c = [0.26 - 0.17 * edge, 0.012, 0.05 + 0.14 * edge];
        list.rect(white, Vec2::new(x, p.y), Vec2::new(w, s.y), [c[0], c[1], c[2], 0.45 + 0.25 * beat]);
        let h = (s.y * (0.25 + 0.5 * wave)).round();
        list.rect(white, Vec2::new(x, p.y + s.y - h), Vec2::new(w, h), [c[0] * 1.5, c[1], c[2] * 1.5, 0.4]);
    }
    for k in 0..12 {
        let f = k as f32;
        let phase = (t * (0.16 + 0.03 * (f * 1.7).sin().abs()) + f * 0.618).fract();
        let at = Vec2::new(p.x + 4.0 + (f * 0.381 + 0.13).fract() * (s.x - 8.0) + (t * 1.2 + f).sin() * 3.0, p.y + s.y - 3.0 - phase * (s.y - 5.0));
        list.rect(white, at.round(), Vec2::splat(if k % 4 == 0 { 2.0 } else { 1.0 }), [0.85, 0.25, 0.9, (1.0 - phase) * 0.8]);
    }
}

/// Regards dans la brume, de chaque cote du libelle (`room` : place libre) : ils s'ouvrent, suivent, clignent et
/// disparaissent chacun a son rythme.
fn draw_eyes(list: &mut DrawList, white: &assetkit::meta::Frame, p: Vec2, s: Vec2, room: f32, t: f32) {
    const EYES: [(f32, f32, f32, f32); 4] = [(16.0, 0.42, 5.3, 0.0), (42.0, 0.68, 7.1, 2.6), (16.0, 0.66, 6.1, 3.4), (42.0, 0.36, 8.3, 1.2)];
    for (k, &(dx, dy, period, lag)) in EYES.iter().enumerate() {
        // une paire large de 13 px, jamais sous les lettres
        if dx + 10.0 > room {
            continue;
        }
        let u = ((t + lag) / period).fract() * period;
        let open = (u / 0.35).min(1.0) * ((period - 1.2 - u) / 0.35).clamp(0.0, 1.0);
        let blink = (u - period * 0.45).abs() < 0.07;
        let h = if blink { 1.0 } else { (open * 3.0).round() };
        if h < 1.0 {
            continue;
        }
        let look = if (t * 0.5 + lag).sin() > 0.0 { 1.0 } else { 0.0 };
        let c = Vec2::new(if k < 2 { p.x + dx } else { p.x + s.x - dx }, p.y + s.y * dy).round();
        for side in [-1.0f32, 1.0] {
            // oeil en amande, le coin interieur plus bas : regard mauvais
            let x = if side < 0.0 { c.x - 6.0 } else { c.x + 2.0 };
            let outer = if side < 0.0 { x } else { x + 2.0 };
            let inner = if side < 0.0 { x + 2.0 } else { x };
            let y = c.y - (h * 0.5).floor();
            list.rect(white, Vec2::new(outer, y - 1.0), Vec2::new(2.0, h), [1.0, 0.55, 0.05, 0.95]);
            list.rect(white, Vec2::new(inner, y), Vec2::new(2.0, h), [1.0, 0.72, 0.1, 0.95]);
            if h > 1.0 {
                list.rect(white, Vec2::new(x + 1.0 + look, y), Vec2::new(1.0, h - 1.0), [0.25, 0.0, 0.02, 1.0]);
            }
        }
    }
}

/// « Tentez votre chance » : une case a cocher et son nom.
fn draw_luck(list: &mut DrawList, ctx: &Ctx, (p, s): (Vec2, Vec2), (label, on): (&str, bool), sel: bool) {
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    list.rect(white, p, s, with_alpha(PANEL, 0.94));
    if on {
        list.rect(white, p, s, with_alpha(GREEN, 0.12));
    }
    if sel {
        focus_frame(list, ctx, p, s);
    } else {
        frame_rect(list, white, p, s, with_alpha(if on { GREEN } else { SOFT }, if on { 0.9 } else { 0.55 }));
    }
    list.probe_panel(p, s, "chance");
    // case creuse des menus d'ALttP : bord clair, fond noir
    let b = p + Vec2::new(5.0, 5.0);
    list.rect(white, b, Vec2::splat(12.0), [0.0, 0.0, 0.0, 0.8]);
    frame_rect(list, white, b, Vec2::splat(12.0), if on || sel { GOLD } else { SOFT });
    if on {
        check(list, white, b + Vec2::new(1.0, 1.0), GREEN);
    }
    let x = b.x + 12.0;
    text(list, main, label, Vec2::new((x + (p.x + s.x - x) * 0.5).round(), mid_y(main, p.y, s.y, 1.0)), 1.0, if on || sel { GOLD } else { SOFT }, Align::Center);
}

/// « Stats » : comme un onglet, allume quand sa page est ouverte ; sa touche a cote (Y a la manette, R au clavier).
fn draw_stats(list: &mut DrawList, ctx: &Ctx, (p, s): (Vec2, Vec2), (label, open): (&str, bool), sel: bool) {
    use engine::input::Device;
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    list.rect(white, p, s, with_alpha(PANEL, 0.94));
    if sel {
        focus_frame(list, ctx, p, s);
    } else {
        frame_rect(list, white, p, s, with_alpha(if open { GOLD } else { SOFT }, if open { 0.9 } else { 0.55 }));
    }
    list.probe_panel(p, s, "stats");
    let key = match ctx.input.last_device {
        Device::Gamepad => " (Y)",
        Device::Touch => "",
        _ => " (R)",
    };
    let label = if stats_hint(ctx.view) { format!("{label}{key}") } else { label.to_string() };
    text(list, main, &label, Vec2::new((p.x + s.x * 0.5).round(), mid_y(main, p.y, s.y, 1.0)), 1.0, if open || sel { GOLD } else { SOFT }, Align::Center);
}

pub fn check(list: &mut DrawList, white: &assetkit::meta::Frame, at: Vec2, c: Color) {
    for (dx, dy) in [(0.0, 4.0), (1.0, 5.0), (2.0, 6.0), (3.0, 5.0), (4.0, 4.0), (5.0, 3.0), (6.0, 2.0), (7.0, 1.0)] {
        list.rect(white, at + Vec2::new(dx, dy), Vec2::splat(2.0), c);
    }
}

/// Icone centree sur `c` dans un carre de `room` pixels : grands sprites (boss) reduits, petits agrandis d'un nombre entier
/// de fois, le meme pour toutes les icones d'une grille (1.5.3 : 16 pixels au moins comptes) ; pas encore obtenue (`dim`) : silhouette sombre.
fn draw_icon(list: &mut DrawList, ctx: &Ctx, icon: AnimId, dim: bool, c: Vec2, room: f32) {
    let f = ctx.atlas.frame(icon, 0.0);
    let m = f.w.max(f.h).max(1) as f32;
    let k = if m <= room { (room / m.max(16.0)).floor().max(1.0) } else { 1.0 / (m / room).ceil() };
    let at = c + Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5) * k;
    let pr = Params::default().scale(Vec2::splat(k));
    let pr = if dim { pr.flash([0.1, 0.1, 0.16], 1.0) } else { pr };
    list.frame(f, at.round(), &pr);
}

/// Icone d'une ligne de liste (1.5.4) : personnages et monstres a leur vraie taille, comme les objets, jamais reduits de moitie a cote
/// d'un plus petit reste net. Trop grands pour la ligne (`h`) : leur haut, coupe au bord ; au-dela (boss), reduits (`draw_icon`).
pub fn draw_line_icon(list: &mut DrawList, ctx: &Ctx, icon: AnimId, (dim, crop): (bool, Option<(u16, u16, u16)>), c: Vec2, h: f32) {
    let mut f = *ctx.atlas.frame(icon, 0.0);
    let mut k = 1.0;
    let tiny = crop.is_some_and(|c| c.2 == 0);
    let crop = crop.filter(|_| !tiny);
    if tiny {
        k = 2.0;
    } else if let Some((x, y, less)) = crop {
        let (x, y) = (x.min(f.w - 1), y.min(f.h - 1));
        (f.x, f.y, f.w, f.h) = (f.x + x, f.y + y, (f.w - x).min(22 * less), (f.h - y).min(h as u16 * less));
        k = 1.0 / less as f32;
    } else if f.w.max(f.h) > LINE_ICON {
        return draw_icon(list, ctx, icon, dim, c, 18.0);
    }
    let less = crop.map_or(1, |c| c.2);
    let (w, h) = (f.w.min(22 * less), f.h.min(h as u16 * less));
    f.x += (f.w - w) / 2;
    (f.w, f.h, f.px, f.py) = (w, h, 0, 0);
    let pr = Params::default().scale(Vec2::splat(k));
    let pr = if dim { pr.flash([0.1, 0.1, 0.16], 1.0) } else { pr };
    list.frame(&f, (c - Vec2::new(w as f32, h as f32) * 0.5 * k).round(), &pr);
}

/// Plus grand cote d'un dessin montre a sa vraie taille dans une ligne de liste.
const LINE_ICON: u16 = 50;

/// Case de la grille : bord a la couleur du libelle (rang), icone, libelle si la case est large, valeur
/// (prix, bonus) en bas, coche si equipee ou choisie. `narrow` : largeur de la case la plus etroite de la grille, pour que
/// toutes les icones aient la meme taille.
fn draw_cell(list: &mut DrawList, ctx: &Ctx, r: &Row, on: bool, p: Vec2, s: Vec2, narrow: f32) {
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    list.rect(white, p, s, with_alpha(PANEL, if on { 1.0 } else { 0.94 }));
    if r.mark {
        list.rect(white, p, s, with_alpha(r.tint.unwrap_or(GREEN), 0.12));
    }
    let edge = r.label_color.unwrap_or(SOFT);
    if on {
        focus_frame(list, ctx, p, s);
    } else {
        frame_rect(list, white, p, s, with_alpha(edge, if r.mark { 1.0 } else if r.dim { 0.25 } else if r.tint.is_some() { 0.85 } else { 0.55 }));
    }
    list.probe_panel(p, s, "case");
    // de haut en bas : icone, libelle (cases larges), valeur ; le tout centre verticalement
    let label = s.x >= 60.0 && !r.label.is_empty();
    let line = crate::hud::LINE;
    let texts = (label as u8 + !r.value.is_empty() as u8) as f32 * line;
    let mut room = if r.icon.is_some() { (s.y - 6.0 - texts).min(narrow - 2.0).max(8.0) } else { 0.0 };
    let mut cx = p.x + s.x * 0.5;
    // case basse mais large : l'icone a gauche des textes plutot que reduite au-dessus (1.3.0)
    if let (Some(icon), true) = (r.icon, room < 16.0 && s.x >= 120.0 && texts > 0.0) {
        let side = (s.y - 8.0).min(24.0);
        draw_icon(list, ctx, icon, r.icon_dim, Vec2::new(p.x + 6.0 + side * 0.5, p.y + s.y * 0.5).round(), side);
        cx = p.x + 6.0 + side + (s.x - 6.0 - side) * 0.5;
        room = 0.0;
    }
    let mut y = (p.y + (s.y - room - texts) * 0.5).round();
    if let (Some(icon), true) = (r.icon, room > 0.0) {
        draw_icon(list, ctx, icon, r.icon_dim, Vec2::new(cx, y + room * 0.5), room);
        y += room;
    }
    if label {
        let shown = crate::hud::one_line(main, &r.label, s.x - 6.0);
        let c = if r.dim { DIMMED } else if on { GOLD } else { SOFT };
        text(list, main, &shown, Vec2::new(cx, mid_y(main, y, line, 1.0)), 1.0, c, Align::Center);
        y += line;
    }
    if !r.value.is_empty() {
        let vc = r.value_color.unwrap_or(if r.dim { DIMMED } else { WHITE });
        text(list, main, &r.value, Vec2::new(cx, mid_y(main, y, line, 1.0)), 1.0, vc, Align::Center);
    }
    if r.mark {
        check(list, white, p + Vec2::new(3.0, 2.0), r.tint.unwrap_or(GREEN));
    }
}

/// Bandeau au-dessus de la grille : cases d'emplacement a gauche, texte a cote (ou centre sans cases).
fn draw_head(list: &mut DrawList, ctx: &Ctx, g: &Grid, p: Vec2, s: Vec2) {
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    list.rect(white, p, s, with_alpha(PANEL, 0.7));
    list.probe_panel(p, s, "bandeau");
    let box_s = s.y - 6.0;
    let mut x = p.x + 3.0;
    for slot in &g.slots {
        let at = Vec2::new(x, p.y + 3.0);
        list.rect(white, at, Vec2::splat(box_s), [0.0, 0.0, 0.0, 0.5]);
        let edge = slot.map_or(with_alpha(SOFT, 0.3), |(_, c)| c);
        frame_rect(list, white, at, Vec2::splat(box_s), edge);
        if let Some((icon, _)) = slot {
            draw_icon(list, ctx, *icon, false, at + Vec2::splat(box_s * 0.5), box_s - 4.0);
        }
        x += box_s + 4.0;
    }
    let lines: Vec<&str> = g.head.lines().take(2).collect();
    let (tx, align) = if g.slots.is_empty() { (p.x + s.x * 0.5, Align::Center) } else { (x + 6.0, Align::Left) };
    // bloc centre, lignes au pas des paragraphes
    let top = p.y + ((s.y - (lines.len().max(1) - 1) as f32 * crate::hud::LINE - 14.0) * 0.5).floor();
    for (j, l) in lines.iter().enumerate() {
        text(list, main, l, Vec2::new(tx, mid_y(main, top + j as f32 * crate::hud::LINE, 14.0, 1.0)), 1.0, if j == 0 { SOFT } else { GOLD }, align);
    }
}

/// Bouton Rechercher de la Boutique, a droite de Retour (choix du personnage : `chars::GridLayout::search`).
pub fn search_button(back: (Vec2, Vec2)) -> (Vec2, Vec2) {
    (Vec2::new(back.0.x + back.1.x + 6.0, back.0.y), Vec2::new(96.0, back.1.y))
}

/// Valeur de `sel` sur le bouton Rechercher (voisin de droite de Retour).
pub const SEARCH_ROW: usize = usize::MAX - 2;

/// Meme chose pour le bouton Aura (voisin de gauche, choix du personnage).
pub const AURA_ROW: usize = usize::MAX - 3;

pub enum Search {
    Open,
    Moved,
    /// Le choix reste sur Rechercher : le reste du menu ne traite pas l'entree.
    Stay,
}

/// Bouton Rechercher : souris (survol, clic), clavier et manette (droite depuis Retour, `back_sel`).
/// None : au reste du menu de traiter l'entree ; si le choix etait sur Rechercher, il passe sur Retour,
/// d'ou haut / bas / survol continuent comme d'habitude.
pub fn search_nav(nav: &NavIn, (p, s): (Vec2, Vec2), sel: &mut usize, back_sel: usize) -> Option<Search> {
    if nav.search || (nav.click && inside(nav.mouse, p, s)) {
        return Some(Search::Open);
    }
    let over = nav.hover.map(|m| inside(m, p, s));
    if *sel != SEARCH_ROW {
        if over == Some(true) || (*sel == back_sel && nav.right) {
            *sel = SEARCH_ROW;
            return Some(Search::Moved);
        }
        return None;
    }
    if nav.confirm {
        return Some(Search::Open);
    }
    if nav.left {
        *sel = back_sel;
        return Some(Search::Moved);
    }
    if nav.up || nav.down || nav.back || nav.tab_prev || nav.tab_next || nav.click || nav.wheel != 0 || over == Some(false) {
        *sel = back_sel;
        return None;
    }
    Some(Search::Stay)
}

/// Barre de defilement d'une liste (pas d'une grille) : x, haut, hauteur ; la meme pour le dessin et la souris.
fn list_bar(l: &Layout) -> Option<(f32, f32, f32)> {
    // deux colonnes : la barre commence sous leurs titres
    let top = l.head.map_or(l.rows.first()?.1.y, |(p, s)| p.y + s.y);
    let bottom = l.rows.iter().map(|r| r.1.y + r.2.y).fold(top, f32::max);
    Some((l.detail.0.x + l.detail.1.x + 6.0, top, bottom - top))
}

/// Comme le bouton Retour ; libelle avec la touche du clavier ou de la manette.
/// Barre de defilement verticale (piste discrete, curseur or) de `h` px a partir de `top`, en `x` : rien
/// quand toute la liste tient (`n <= fit`). Meme dessin partout (listes, grilles, Nouveautes).
#[allow(clippy::too_many_arguments)]
pub fn scrollbar(list: &mut DrawList, white: &assetkit::meta::Frame, x: f32, top: f32, h: f32, first: usize, fit: usize, n: usize) {
    if n <= fit || h < 8.0 {
        return;
    }
    list.rect(white, Vec2::new(x, top), Vec2::new(4.0, h), [1.0, 1.0, 1.0, 0.12]);
    let bh = (h * fit as f32 / n as f32).max(8.0).round();
    let at = first.min(n - fit) as f32 / (n - fit) as f32;
    list.rect(white, Vec2::new(x, (top + (h - bh) * at).round()), Vec2::new(4.0, bh), with_alpha(GOLD, 0.8));
}

/// 1.3.3 : bouton « Pas encore achetes », a gauche de Retour (Boutique : Personnages, Garde-robe).
pub fn filter_button(back: (Vec2, Vec2), w: f32) -> (Vec2, Vec2) {
    (Vec2::new(back.0.x - 6.0 - w, back.0.y), Vec2::new(w, back.1.y))
}

/// Largeur du bouton du filtre : au moins celle de Rechercher, assez pour son libelle.
const CHECK_ROOM: f32 = 14.0;

pub fn filter_width(font: &assetkit::meta::Font, label: &str) -> f32 {
    // 1.3.3 : place de la coche (14 px a gauche), qu'elle soit la ou non : le bouton ne change pas de taille
    96.0f32.max(font.measure(label) as f32 + 16.0 + CHECK_ROOM).round()
}

/// Libelle du filtre avec sa touche (N au clavier, Y a la manette).
pub fn filter_label(ctx: &Ctx, label: &str) -> String {
    format!("{label} ({})", if ctx.input.last_device == engine::input::Device::Gamepad { "Y" } else { "N" })
}

/// Bouton du filtre : allume (fond vert, coche) quand il est actif.
pub fn draw_filter(list: &mut DrawList, ctx: &Ctx, label: &str, back: (Vec2, Vec2), active: bool) {
    draw_side(list, ctx, &filter_label(ctx, label), back, active);
}

/// Bouton a gauche de Retour (`filter_button`), son libelle complet.
pub fn draw_side(list: &mut DrawList, ctx: &Ctx, label: &str, back: (Vec2, Vec2), active: bool) {
    let main = ctx.atlas.font("main");
    let (p, s) = filter_button(back, filter_width(main, label));
    let white = &ctx.atlas.white;
    list.rect(white, p, s, with_alpha(BACK, if active { 0.95 } else { 0.75 }));
    if active {
        list.rect(white, p, s, with_alpha(GREEN, 0.15));
        frame_rect(list, white, p, s, with_alpha(GREEN, 0.9));
        check(list, white, p + Vec2::new(5.0, ((s.y - 9.0) * 0.5).round()), GREEN);
    }
    list.probe_panel(p, s, "filtre");
    let cx = (p.x + CHECK_ROOM + (s.x - CHECK_ROOM) * 0.5).round();
    text(list, main, label, Vec2::new(cx, mid_y(main, p.y, s.y, 1.0)), 1.0, if active { GREEN } else { SOFT }, Align::Center);
}

pub fn draw_search(list: &mut DrawList, ctx: &Ctx, label: &str, (p, s): (Vec2, Vec2), on: bool) {
    let main = ctx.atlas.font("main");
    let key = if ctx.input.last_device == engine::input::Device::Gamepad { "X" } else { "F" };
    list.rect(&ctx.atlas.white, p, s, with_alpha(BACK, if on { 0.95 } else { 0.75 }));
    if on {
        focus_frame(list, ctx, p, s);
    }
    list.probe_panel(p, s, "recherche");
    text(list, main, &format!("{label} ({key})"), Vec2::new(p.x + s.x * 0.5, mid_y(main, p.y, s.y, 1.0)), 1.0, if on { GOLD } else { SOFT }, Align::Center);
}

/// Cadre de selection bien visible : double bordure doree qui pulse, halo et coins marques.
pub fn focus_frame(list: &mut DrawList, ctx: &Ctx, p: Vec2, s: Vec2) {
    let white = &ctx.atlas.white;
    let pulse = 0.7 + 0.3 * (ctx.real_time as f32 * 6.0).sin();
    list.rect(white, p, s, [1.0, 0.85, 0.3, 0.1 * pulse]);
    frame_rect(list, white, p, s, with_alpha(GOLD, pulse));
    frame_rect(list, white, p + Vec2::ONE, s - Vec2::splat(2.0), with_alpha(GOLD, 0.6 * pulse));
    list.set(Space::Ui, Blend::Add);
    frame_rect(list, white, p - Vec2::ONE, s + Vec2::splat(2.0), [1.0, 0.85, 0.35, 0.35 * pulse]);
    frame_rect(list, white, p - Vec2::splat(2.0), s + Vec2::splat(4.0), [1.0, 0.85, 0.35, 0.15 * pulse]);
    list.set(Space::Ui, Blend::Alpha);
    // coins en equerre, a l'exterieur ; 1.5.0 : plus longs, deux pixels d'epaisseur, ils se resserrent d'un pixel et
    // reviennent (jamais plus loin que 3 px du cadre : les cases voisines sont a 4)
    let out = 2.5 + 0.5 * (ctx.real_time as f32 * 4.0).sin();
    let (a, b) = (p - Vec2::splat(out), p + s + Vec2::splat(out));
    let (w, h) = (((b.x - a.x) * 0.3).round().min(9.0), ((b.y - a.y) * 0.3).round().min(9.0));
    for (right, low) in [(false, false), (true, false), (false, true), (true, true)] {
        let at = |w: f32, h: f32| Vec2::new(if right { b.x - w } else { a.x }, if low { b.y - h } else { a.y });
        list.rect(white, at(w, 2.0), Vec2::new(w, 2.0), WHITE);
        list.rect(white, at(2.0, h), Vec2::new(2.0, h), WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fleches « ◀ x ▶ » : un clic sur la fleche de gauche recule, sur celle de droite avance.
    #[test]
    fn value_arrows_go_both_ways() {
        let font = assetkit::meta::Font { space: 6, ..Default::default() };
        let l = layout(Vec2::new(1280.0, 720.0), 5, 3, 0, false, None);
        let (_, p, s) = l.rows[0];
        let v = "◀ Stage ▶";
        let right = p.x + s.x - 6.0;
        let y = p.y + s.y * 0.5;
        assert_eq!(value_side(&l, 0, v, &font, Vec2::new(right - 2.0, y)), 1);
        assert_eq!(value_side(&l, 0, v, &font, Vec2::new(right - font.measure(v) as f32 + 2.0, y)), -1);
    }

    /// Doigt sur Retour quand le curseur est sur les onglets ou le grand bouton : l'appui revient en arriere.
    #[test]
    fn back_tap_from_tabs_and_go() {
        let view = Vec2::new(640.0, 360.0);
        for (go, from) in [(false, TABS_ROW), (true, GO_ROW), (true, TABS_ROW)] {
            let l = layout(view, 5, 3, from, go, None);
            let c = l.back.0 + l.back.1 * 0.5;
            let down = NavIn { hover: Some(c), mouse: c, ..NavIn::default() };
            let up = NavIn { mouse: c, click: true, ..NavIn::default() };
            let mut sel = from;
            assert!(matches!(input_rows(&down, view, 5, 0, 3, &mut sel, go, None), Input::Moved) && sel == 3);
            assert!(matches!(input_rows(&up, view, 5, 0, 3, &mut sel, go, None), Input::Back));
            let mut sel = from;
            assert!(matches!(input_rows(&up, view, 5, 0, 3, &mut sel, go, None), Input::Back), "appui bref depuis {from}");
        }
    }

    /// Boutons entre les onglets et la liste : atteints au clavier et au doigt, gauche / droite choisit le bestiaire, et la
    /// liste commence plus bas sans toucher le panneau du bas.
    #[test]
    fn bestiary_buttons() {
        for view in [Vec2::new(640.0, 360.0), Vec2::new(480.0, 360.0), Vec2::new(360.0, 640.0)] {
            set_side(Some(0));
            set_cols(3);
            let l = layout(view, 5, 40, 0, false, None);
            let [a, b, c] = l.side.unwrap();
            assert!(a.0.x + a.1.x < b.0.x && b.0.x + b.1.x < c.0.x && c.0.x + c.1.x <= view.x - 16.0 && a.0.y >= l.tabs[0].0.y + l.tabs[0].1.y && a.0.y + a.1.y < l.rows[0].1.y);
            assert!(l.rows.iter().all(|r| r.1.y + r.2.y <= l.detail.0.y));
            let mut sel = TABS_ROW;
            let mut go = |d: NavIn| (input_rows(&d, view, 5, 0, 40, &mut sel, false, None), sel);
            let (up, down) = (NavIn { up: true, ..NavIn::default() }, NavIn { down: true, ..NavIn::default() });
            assert_eq!(go(down).1, SIDE_ROW);
            assert!(matches!(go(NavIn { right: true, ..NavIn::default() }).0, Input::Side(1)));
            assert!(matches!(go(NavIn { left: true, ..NavIn::default() }).0, Input::Side(0)));
            assert!(matches!(go(NavIn { confirm: true, ..NavIn::default() }).0, Input::Side(1)));
            assert!(matches!(go(NavIn { click: true, mouse: b.0 + b.1 * 0.5, ..NavIn::default() }).0, Input::Side(1)));
            assert!(matches!(go(NavIn { click: true, mouse: c.0 + c.1 * 0.5, ..NavIn::default() }).0, Input::Side(2)));
            assert_eq!(go(down).1, 0);
            assert_eq!(go(up).1, SIDE_ROW);
            assert_eq!(go(up).1, TABS_ROW);
            set_side(None);
            set_cols(1);
        }
    }

    /// Premiere case sur toute la largeur : les autres suivent sur deux colonnes, chaque case est atteinte et rien ne se chevauche.
    #[test]
    fn wide_first_cell() {
        let view = Vec2::new(640.0, 360.0);
        set_cols(2);
        set_wide(true);
        let l = layout(view, 5, 6, 0, false, None);
        let (w0, w1) = (l.rows[0].2.x, l.rows[1].2.x);
        assert!(w0 > 2.0 * w1 && l.rows[1].1.y == l.rows[2].1.y && l.rows[0].1.y < l.rows[1].1.y && l.rows[3].1.y > l.rows[2].1.y);
        assert_eq!(l.rows[2].1.x + w1, l.rows[0].1.x + w0);
        let mut sel = 0;
        let mut go = |d: NavIn, want: usize| {
            assert!(matches!(input_rows(&d, view, 5, 0, 6, &mut sel, false, None), Input::Moved));
            assert_eq!(sel, want);
        };
        let (up, down) = (NavIn { up: true, ..NavIn::default() }, NavIn { down: true, ..NavIn::default() });
        let (left, right) = (NavIn { left: true, ..NavIn::default() }, NavIn { right: true, ..NavIn::default() });
        for (d, want) in [(down, 1), (right, 2), (down, 4), (down, 5), (down, 6)] {
            go(d, want);
        }
        for (d, want) in [(up, 5), (up, 3), (right, 4), (up, 2), (left, 1), (right, 2), (up, 0), (up, TABS_ROW)] {
            go(d, want);
        }
        for (k, n) in [(0, 0), (1, 1), (2, 2), (5, 3), (28, 15), (29, 15), (30, 16)] {
            assert_eq!(lines(k, 2), n, "{k} cases");
        }
        assert!((0..30).all(|k| unslot(slot(k, 2), 2) == k));
        set_wide(false);
        set_cols(1);
    }

    /// Juke-box : deux colonnes independantes sous une case large ; rien ne se chevauche, la case choisie est toujours visible, tout s'atteint
    /// au clavier, et la molette va jusqu'en bas meme depuis la colonne la plus courte.
    #[test]
    fn two_separate_columns() {
        let key = |u, d, l, r| NavIn { up: u, down: d, left: l, right: r, ..NavIn::default() };
        let (up, down, left, right) = (key(true, false, false, false), key(false, true, false, false), key(false, false, true, false), key(false, false, false, true));
        for (view, n, l, wide) in [(Vec2::new(640.0, 360.0), 20, 13, true), (Vec2::new(480.0, 270.0), 20, 6, true), (Vec2::new(640.0, 360.0), 5, 0, false), (Vec2::new(640.0, 360.0), 5, 5, false)] {
            set_cols(2);
            set_wide(wide);
            set_split(Some(l));
            let w = wide as usize;
            for sel in 0..n {
                let l = layout(view, 5, n, sel, false, None);
                assert!(l.rows.iter().any(|r| r.0 == sel), "case {sel} cachee");
                for (i, a) in l.rows.iter().enumerate() {
                    assert!(a.1.y + a.2.y <= l.detail.0.y);
                    assert!(l.rows[..i].iter().all(|b| a.1.x >= b.1.x + b.2.x || b.1.x >= a.1.x + a.2.x || a.1.y >= b.1.y + b.2.y || b.1.y >= a.1.y + a.2.y), "{} chevauche", a.0);
                }
            }
            // de haut en bas depuis chaque colonne, puis retour ; de cote, toujours une case qui existe
            let mut seen = std::collections::BTreeSet::new();
            for side in [&left, &right] {
                let mut sel = w;
                input_rows(side, view, 5, 0, n, &mut sel, false, None);
                for _ in 0..n {
                    if sel >= n {
                        break;
                    }
                    seen.insert(sel);
                    input_rows(&down, view, 5, 0, n, &mut sel, false, None);
                }
                assert_eq!(sel, n, "Retour");
            }
            assert_eq!(seen.len(), n - w, "{seen:?}");
            let mut sel = w;
            input_rows(&up, view, 5, 0, n, &mut sel, false, None);
            assert_eq!(sel, if wide { 0 } else { TABS_ROW });
            // bas de la plus longue, puis l'autre : sa derniere case
            if l > 0 && l < n - w {
                let mut sel = l + w - 1;
                input_rows(&right, view, 5, 0, n, &mut sel, false, None);
                assert!(sel >= l + w && sel < n);
                sel = n - 1;
                assert!(by_lines(n, &mut sel, |lines, s| {
                    *s = lines - 1;
                    true
                }));
                assert_eq!(split_at(split(n).unwrap(), sel).0, lines(n, 2) - 1);
            }
        }
        set_split(None);
        set_wide(false);
        set_cols(1);
    }

    /// Rechercher : droite depuis Retour, gauche y revient, A l'ouvre, haut repart de Retour, survol et clic.
    #[test]
    fn search_button_reachable() {
        let back = (Vec2::new(100.0, 200.0), Vec2::new(140.0, 20.0));
        let btn = search_button(back);
        let bp = btn.0;
        let nav = |f: fn(&mut NavIn)| {
            let mut n = NavIn::default();
            f(&mut n);
            n
        };
        let mut sel = 5;
        assert!(search_nav(&nav(|n| n.right = true), btn, &mut sel, 5).is_some() && sel == SEARCH_ROW);
        assert!(matches!(search_nav(&NavIn::default(), btn, &mut sel, 5), Some(Search::Stay)));
        assert!(matches!(search_nav(&nav(|n| n.confirm = true), btn, &mut sel, 5), Some(Search::Open)));
        assert!(matches!(search_nav(&nav(|n| n.left = true), btn, &mut sel, 5), Some(Search::Moved)) && sel == 5);
        sel = SEARCH_ROW;
        assert!(search_nav(&nav(|n| n.up = true), btn, &mut sel, 5).is_none() && sel == 5);
        sel = 2;
        let over = NavIn { hover: Some(bp + Vec2::ONE), ..NavIn::default() };
        assert!(matches!(search_nav(&over, btn, &mut sel, 5), Some(Search::Moved)) && sel == SEARCH_ROW);
        let click = NavIn { click: true, mouse: bp + Vec2::ONE, ..NavIn::default() };
        assert!(matches!(search_nav(&click, btn, &mut 0, 5), Some(Search::Open)));
        // ailleurs dans la liste, droite ne va pas sur Rechercher
        sel = 2;
        assert!(search_nav(&nav(|n| n.right = true), btn, &mut sel, 5).is_none() && sel == 2);
        // son pendant a gauche de Retour (« Tous », « Personnalisation »)
        let side = (Vec2::new(0.0, 200.0), Vec2::new(94.0, 20.0));
        sel = 5;
        assert!(crate::aura::nav(&nav(|n| n.left = true), side, &mut sel, 5).is_some() && sel == AURA_ROW);
        assert!(matches!(crate::aura::nav(&nav(|n| n.confirm = true), side, &mut sel, 5), Some(Search::Open)));
        assert!(matches!(crate::aura::nav(&nav(|n| n.right = true), side, &mut sel, 5), Some(Search::Moved)) && sel == 5);
        let click = NavIn { click: true, mouse: side.0 + Vec2::ONE, ..NavIn::default() };
        assert!(matches!(crate::aura::nav(&click, side, &mut 0, 5), Some(Search::Open)));
    }

    /// Grand bouton du haut : dans la boucle clavier / manette (haut de la liste, sous Retour), et A le valide.
    #[test]
    fn go_button_in_the_loop() {
        let view = Vec2::new(480.0, 270.0);
        let step = |sel: &mut usize, nav: NavIn| input_rows(&nav, view, 2, 0, 3, sel, true, None);
        let (up, down) = (NavIn { up: true, ..NavIn::default() }, NavIn { down: true, ..NavIn::default() });
        let mut sel = GO_ROW;
        assert!(matches!(step(&mut sel, NavIn { confirm: true, ..NavIn::default() }), Input::Go));
        step(&mut sel, down);
        assert_eq!(sel, TABS_ROW);
        step(&mut sel, down);
        assert_eq!(sel, 0);
        step(&mut sel, up);
        step(&mut sel, up);
        assert_eq!(sel, GO_ROW);
        step(&mut sel, up);
        assert_eq!(sel, 3, "Retour");
        step(&mut sel, down);
        assert_eq!(sel, GO_ROW);
        // sans grand bouton : rien ne change
        let mut sel = 0;
        input_rows(&up, view, 2, 0, 3, &mut sel, false, None);
        assert_eq!(sel, TABS_ROW);
        input_rows(&up, view, 2, 0, 3, &mut sel, false, None);
        assert_eq!(sel, 3);
    }

    /// 1.5.1 : « Stats » : a droite du grand bouton sans toucher ni lui ni les rubis, au clavier, a la manette (Y) et au doigt ;
    /// page ouverte : Retour, A ou les gachettes la referment.
    #[test]
    fn stats_button_reachable() {
        set_stats(true);
        for view in [Vec2::new(640.0, 360.0), Vec2::new(480.0, 270.0), Vec2::new(568.0, 320.0), Vec2::new(853.0, 480.0)] {
            let l = layout(view, 4, 3, 0, true, None);
            let (go, (p, s)) = (l.go.unwrap(), l.stats.unwrap());
            assert!(p.x >= go.0.x + go.1.x && p.x + s.x <= view.x - 60.0, "{view} : {p} {s}");
            let press = |sel: &mut usize, tab, nav: NavIn| input_rows(&nav, view, 4, tab, 3, sel, true, None);
            let mut sel = GO_ROW;
            assert!(matches!(press(&mut sel, 0, NavIn { right: true, ..NavIn::default() }), Input::Moved) && sel == STATS_ROW);
            assert!(matches!(press(&mut sel, 0, NavIn { confirm: true, ..NavIn::default() }), Input::Stats));
            assert!(matches!(press(&mut 2, 0, NavIn { skin: true, ..NavIn::default() }), Input::Stats));
            assert!(matches!(press(&mut 2, 0, NavIn { click: true, mouse: p + s * 0.5, ..NavIn::default() }), Input::Stats));
            assert!(matches!(press(&mut 0, NO_TAB, NavIn { back: true, ..NavIn::default() }), Input::Back));
            assert!(matches!(press(&mut 0, NO_TAB, NavIn { tab_next: true, ..NavIn::default() }), Input::Back));
        }
        // hors des Preparatifs : ni bouton, ni touche
        set_stats(false);
        assert!(layout(Vec2::new(640.0, 360.0), 4, 3, 0, true, None).stats.is_none());
        let nav = NavIn { skin: true, ..NavIn::default() };
        assert!(!matches!(input_rows(&nav, Vec2::new(640.0, 360.0), 4, 0, 3, &mut 0, true, None), Input::Stats));
    }

    /// Grille (reliques) : haut / bas vont a la case la plus proche de la ligne voisine, gauche / droite
    /// suivent l'ordre ; au-dessus, les onglets ; en dessous, Retour.
    #[test]
    fn grid_stays_above_detail() {
        let g = Grid { lines: vec![4, 3, 3], cell: Vec2::new(200.0, 52.0), slots: Vec::new(), head: "a\nb".into() };
        for view in [Vec2::new(640.0, 360.0), Vec2::new(568.0, 320.0), Vec2::new(800.0, 480.0)] {
            let l = layout(view, 7, 10, 0, true, Some(&g));
            let bottom = l.rows.iter().map(|c| c.1.y + c.2.y).fold(0.0, f32::max);
            assert!(bottom <= l.detail.0.y, "{view:?} : {bottom} > {}", l.detail.0.y);
        }
    }

    #[test]
    fn grid_moves() {
        let view = Vec2::new(640.0, 360.0);
        let g = Grid { lines: vec![2, 5], cell: Vec2::new(40.0, 44.0), slots: vec![None; 5], head: "x".into() };
        let nav = |f: fn(&mut NavIn)| {
            let mut n = NavIn::default();
            f(&mut n);
            n
        };
        let step = |sel: &mut usize, n: NavIn| input_rows(&n, view, 2, 0, 7, sel, false, Some(&g));
        let mut sel = 0;
        step(&mut sel, nav(|n| n.down = true));
        assert_eq!(sel, 3, "sous la case de gauche de deux : la deuxieme de cinq");
        step(&mut sel, nav(|n| n.right = true));
        step(&mut sel, nav(|n| n.right = true));
        assert_eq!(sel, 5);
        step(&mut sel, nav(|n| n.up = true));
        assert_eq!(sel, 1);
        step(&mut sel, nav(|n| n.up = true));
        assert_eq!(sel, TABS_ROW);
        let mut sel = 6;
        step(&mut sel, nav(|n| n.down = true));
        assert_eq!(sel, 7, "Retour");
        step(&mut sel, nav(|n| n.up = true));
        assert_eq!(sel, 4, "au milieu de la derniere ligne");
        step(&mut sel, nav(|n| n.left = true));
        step(&mut sel, nav(|n| n.left = true));
        step(&mut sel, nav(|n| n.left = true));
        assert_eq!(sel, 6, "1.4.2 : gauche fait le tour de la ligne au lieu de remonter");
    }
}
