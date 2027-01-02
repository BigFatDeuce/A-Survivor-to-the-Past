//! Presentation d'un personnage, deux pages gaies et simples : avant le defi du jour, sa garde-robe et son aura (choisir ou acheter la tenue
//! du jour) ; au debut d'un replay, le heros de la partie, ses caracteristiques, son arme de depart, ses Sceaux et ses reliques.
//! Il arrive en sautillant, les lignes tombent une a une, quelques confettis : rien d'autre.
use crate::daily_intro::{button, icon_at};
use crate::hub::{DIMMED, GREEN, RED, SOFT};
use crate::hud::{frame_rect, mid_y, text, wrap, BACK, GOLD, LINE};
use crate::lang::Lang;
use crate::menus::NavIn;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;

type Rect = (Vec2, Vec2);

/// 0 avant `at`, puis monte jusqu'a 1 en `len` secondes.
fn ramp(t: f32, at: f32, len: f32) -> f32 {
    ((t - at) / len).clamp(0.0, 1.0)
}

/// Hauteur d'un petit saut commence a `at`.
fn hop(t: f32, at: f32, len: f32, high: f32) -> f32 {
    let u = (t - at) / len;
    if (0.0..1.0).contains(&u) { (u * (1.0 - u) * 4.0 * high).round() } else { 0.0 }
}

/// Confettis : une poignee de grains de couleur lances de `c`, qui retombent.
fn confetti(list: &mut DrawList, white: &assetkit::meta::Frame, c: Vec2, t: f32) {
    const HUES: [Color; 5] = [rgb(255, 214, 90), rgb(255, 130, 140), rgb(130, 220, 140), rgb(130, 180, 255), rgb(240, 240, 255)];
    if !(0.0..1.5).contains(&t) {
        return;
    }
    for k in 0..34u32 {
        let r = |n: u32| {
            let h = (k * 7 + n).wrapping_mul(0x9E37_79B9);
            let h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA6B);
            ((h ^ (h >> 13)) % 1000) as f32 / 1000.0
        };
        let v = Vec2::new((r(1) - 0.5) * 230.0, -60.0 - 90.0 * r(2));
        let p = c + v * t + Vec2::new(0.0, 130.0 * t * t);
        let s = if r(3) > 0.5 { 3.0 } else { 2.0 };
        list.rect(white, p.round(), Vec2::splat(s), with_alpha(HUES[k as usize % HUES.len()], (1.5 - t).min(0.5) * 2.0));
    }
}

/// Le heros a montrer : sa tenue, le sens de son profil, son aura.
pub struct Look {
    pub sprite: String,
    pub side_left: bool,
    pub aura: Option<usize>,
}

/// Le heros debout sur un disque de lumiere, les pieds en `at`. `turn` : ou il en est de son tour sur lui-meme (0 a 4 : face,
/// profil, dos, autre profil) ; `up` : saut.
#[allow(clippy::too_many_arguments)]
fn hero(list: &mut DrawList, ctx: &Ctx, l: &Look, at: Vec2, room: f32, want: f32, t: f32, turn: usize, up: f32) {
    let (atlas, white) = (&ctx.atlas, &ctx.atlas.white);
    let (anim, right) = [("walk_down", None), ("walk_side", Some(true)), ("walk_up", None), ("walk_side", Some(false))][turn % 4];
    let flip = right.is_some_and(|r| r == l.side_left);
    let found = if flip { atlas.find(&l.sprite, "walk_side_flip") } else { None };
    let Some(a) = found.or_else(|| atlas.find(&l.sprite, anim)).or_else(|| atlas.find(&l.sprite, "idle_down")) else { return };
    // la meme taille de face, de profil et de dos
    let tall = atlas.find(&l.sprite, "walk_down").map_or(28.0, |d| crate::chars::tallest(atlas.anim(d)));
    let sc = crate::chars::list_scale(tall + if l.aura.is_some() { 8.0 } else { 0.0 }, room, want);
    // disque sous ses pieds, plus petit quand il saute
    let r = Vec2::new(13.0 * sc, 4.0 * sc);
    let mut y = -r.y;
    while y <= r.y {
        let hw = (r.x * (1.0 - (y / r.y).powi(2)).max(0.0).sqrt()).round();
        list.rect(white, Vec2::new(at.x - hw, at.y + y).round(), Vec2::new(hw * 2.0, 1.0), [0.55, 0.6, 1.0, 0.16]);
        y += 1.0;
    }
    let f = atlas.frame(a, t);
    let at = (at - Vec2::new(0.0, up)).round();
    if let Some(k) = l.aura {
        crate::aura::draw_hero(list, Space::Ui, white, f, at, flip, k, t, None, sc, false);
        list.set(Space::Ui, Blend::Alpha);
    }
    list.frame(f, at, &Params::default().scale(Vec2::splat(sc)).flip(flip));
    if let Some(k) = l.aura {
        crate::aura::draw_hero(list, Space::Ui, white, f, at, flip, k, t, None, sc, true);
        list.set(Space::Ui, Blend::Alpha);
    }
}

// ------------------------------------------------------------------------------------------
// Garde-robe avant le defi du jour

/// Une tenue du personnage du jour ; `price` : pas encore achetee.
pub struct Outfit {
    pub sprite: String,
    pub name: String,
    pub price: Option<u64>,
}

pub struct Dress {
    pub name: String,
    pub look: Look,
    pub outfits: Vec<Outfit>,
    /// Le joueur a gagne des auras : il peut en changer ici.
    pub auras: bool,
    pub rupees: u64,
}

/// Ce que le joueur fait sur la page.
pub enum DressAct {
    None,
    Pick(usize),
    /// Aura suivante, ou precedente.
    Aura(bool),
    /// Bouton principal : partir avec la tenue montree, ou l'acheter.
    Go,
    Back,
}

const CELL: Vec2 = Vec2::new(44.0, 48.0);

/// Cases des tenues, bouton Retour, bouton principal.
fn dress_rects(view: Vec2, n: usize) -> (Vec<Rect>, Rect, Rect) {
    let step = (CELL.x + 8.0).min((view.x - 16.0) / n.max(1) as f32).floor();
    let x0 = ((view.x - step * n as f32 + step - CELL.x) * 0.5).round();
    let by = (view.y - 30.0).round();
    let cells = (0..n).map(|k| (Vec2::new(x0 + step * k as f32, by - LINE - 8.0 - CELL.y), CELL)).collect();
    let (wb, wg) = (96.0, 150.0);
    let bx = ((view.x - wb - wg - 12.0) * 0.5).round();
    (cells, (Vec2::new(bx, by), Vec2::new(wb, 20.0)), (Vec2::new(bx + wb + 12.0, by), Vec2::new(wg, 20.0)))
}

/// Demi-largeur du cadre du personnage.
fn dress_half(view: Vec2, cells: &[Rect]) -> f32 {
    ((cells[cells.len() - 1].0.x + CELL.x - cells[0].0.x) * 0.5 + 14.0).max(180.0).min((view.x * 0.5).round() - 4.0)
}

/// Choix de l'aura, a droite du personnage : fleche du haut, place du texte, fleche du bas.
fn aura_rects(view: Vec2, cells: &[Rect]) -> [Rect; 3] {
    let (w, h) = (96.0, 18.0);
    let mid = 3.0 * LINE + 4.0;
    let x = ((view.x * 0.5).round() + dress_half(view, cells) - w - 8.0).round();
    // au-dessus du nom de la tenue
    let y = (cells[0].0.y - 8.0 - 2.0 * LINE - 6.0 - mid - 2.0 * h).round();
    [(Vec2::new(x, y), Vec2::new(w, h)), (Vec2::new(x, y + h), Vec2::new(w, mid)), (Vec2::new(x, y + h + mid), Vec2::new(w, h))]
}

pub fn dress_input(nav: &NavIn, view: Vec2, n: usize, pick: usize, auras: bool) -> DressAct {
    let (cells, back, go) = dress_rects(view, n);
    let on = |(p, s): Rect| nav.click && nav.mouse.x >= p.x && nav.mouse.y >= p.y && nav.mouse.x < p.x + s.x && nav.mouse.y < p.y + s.y;
    if nav.back || on(back) {
        return DressAct::Back;
    }
    if nav.confirm || on(go) {
        return DressAct::Go;
    }
    match cells.iter().position(|&c| on(c)) {
        Some(k) if k == pick => return DressAct::Go,
        Some(k) => return DressAct::Pick(k),
        None => {}
    }
    if auras {
        let [up, _, down] = aura_rects(view, &cells);
        if nav.up || on(up) {
            return DressAct::Aura(false);
        }
        if nav.down || on(down) {
            return DressAct::Aura(true);
        }
    }
    match (nav.left && n > 1, nav.right && n > 1) {
        (true, false) => DressAct::Pick((pick + n - 1) % n),
        (false, true) => DressAct::Pick((pick + 1) % n),
        _ => DressAct::None,
    }
}

/// `since` : depuis que cette tenue est montree ; `got` : depuis son achat.
#[allow(clippy::too_many_arguments)]
pub fn draw_dress(list: &mut DrawList, ctx: &Ctx, lang: &Lang, d: &Dress, icon_rupees: AnimId, pick: usize, t: f32, since: f32, got: Option<f32>) {
    let (view, atlas, white) = (ctx.view, &ctx.atlas, &ctx.atlas.white);
    let main = atlas.font("main");
    let cx = (view.x * 0.5).round();
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.01, 0.01, 0.05, 0.86 * ramp(t, 0.0, 0.25)]);
    let (cells, back, go) = dress_rects(view, d.outfits.len());

    // titre, et la bourse dans le coin
    let u = ramp(t, 0.0, 0.3);
    let drop = (1.0 - u) * (1.0 - u) * -30.0;
    let purse = crate::scores::fmt_score(d.rupees);
    let pw = main.measure(&purse) as f32;
    let title = lang.get("ui.daily");
    let ts = crate::hud::title_scale(main, title, view.x - 2.0 * (pw + 40.0), 2.0);
    text(list, main, &crate::hud::hl(title), Vec2::new(cx, (8.0 + drop).round()), ts, with_alpha(WHITE, u), Align::Center);
    text(list, main, &purse, Vec2::new(view.x - 12.0, 10.0), 1.0, with_alpha(GOLD, u), Align::Right);
    icon_at(list, atlas, icon_rupees, Vec2::new((view.x - 12.0 - pw - 11.0).round(), 16.0), 1.0, u);
    let ask = lang.get("ui.dress.ask").replace("{n}", &crate::hud::hl(&d.name));
    let mut y = 12.0 + main.line_height as f32 * ts;
    for line in wrap(main, &ask, view.x - 24.0, 1.0) {
        text(list, main, &line, Vec2::new(cx, y), 1.0, with_alpha(SOFT, ramp(t, 0.15, 0.25)), Align::Center);
        y += LINE;
    }

    // cadre sombre derriere le personnage et ses tenues
    let half = dress_half(view, &cells);
    let (p, s) = (Vec2::new(cx - half, y), Vec2::new(half * 2.0, cells[0].0.y + CELL.y + LINE + 3.0 - y));
    list.rect(white, p, s, with_alpha(BACK, 0.9 * ramp(t, 0.05, 0.25)));
    frame_rect(list, white, p, s, with_alpha(GOLD, 0.4 * ramp(t, 0.05, 0.25)));
    list.probe_panel(p, s, "garde-robe");

    // le personnage : il arrive d'un saut, tourne sur lui-meme a chaque tenue, et saute de joie quand elle est a lui
    let Some(o) = d.outfits.get(pick) else { return };
    let label_y = cells[0].0.y - 8.0 - 2.0 * LINE;
    let feet = Vec2::new(cx, label_y - 14.0);
    let spin = if since < 0.48 { (since / 0.12) as usize + 1 } else { 0 };
    let up = hop(t, 0.1, 0.4, 16.0) + hop(since, 0.0, 0.4, 9.0) + got.map_or(0.0, |g| hop(g, 0.1, 0.38, 16.0) + hop(g, 0.5, 0.34, 10.0));
    let look = Look { sprite: o.sprite.clone(), side_left: d.look.side_left, aura: d.look.aura };
    hero(list, ctx, &look, feet, feet.y - y - 14.0, 4.0, t, spin, up);
    if let Some(g) = got {
        confetti(list, white, feet - Vec2::new(0.0, 60.0), g);
    }

    // son aura, et deux fleches pour en changer
    if d.auras {
        let u = ramp(t, 0.35, 0.2);
        let [top, (tp, ts), bottom] = aura_rects(view, &cells);
        for ((p, s), way) in [(top, -1.0), (bottom, 1.0)] {
            list.rect(white, p, s, with_alpha(BACK, 0.95 * u));
            frame_rect(list, white, p, s, with_alpha(GOLD, 0.45 * u));
            list.probe_panel(p, s, "aura");
            let c = p + s * 0.5;
            for k in 0..5 {
                let k = k as f32;
                list.rect(white, Vec2::new(c.x - 1.0 - k, c.y + way * (2.0 - k) - 0.5).round(), Vec2::new(2.0 + 2.0 * k, 1.0), with_alpha(GOLD, u));
            }
        }
        let (name, c) = match d.look.aura {
            Some(k) => (crate::aura::name(lang, k), with_alpha(crate::aura::tone(k, 0.0, 0.0), 1.0)),
            None => (lang.get("ui.aura_none").to_string(), WHITE),
        };
        let lines = wrap(main, &name, ts.x, 1.0);
        let mut y = (tp.y + (ts.y - LINE * (1 + lines.len()) as f32) * 0.5 + 1.0).round();
        for (line, c) in std::iter::once((lang.get("ui.aura"), SOFT)).chain(lines.iter().map(|l| (l.as_str(), c))) {
            text(list, main, line, Vec2::new(tp.x + ts.x * 0.5, y), 1.0, with_alpha(c, u), Align::Center);
            y += LINE;
        }
    }

    // son nom, et si elle est a soi
    text(list, main, &o.name, Vec2::new(cx, label_y), 1.0, WHITE, Align::Center);
    let (hint, c) = match o.price {
        None => (lang.get("ui.owned").to_string(), GREEN),
        Some(p) => (lang.get("ui.skin_buy_short").replace("{n}", &crate::scores::fmt_score(p)), if p <= d.rupees { GOLD } else { RED }),
    };
    text(list, main, &hint, Vec2::new(cx, label_y + LINE), 1.0, c, Align::Center);

    // toutes ses tenues, l'une apres l'autre
    for (k, (o, &(p, s))) in d.outfits.iter().zip(&cells).enumerate() {
        let u = ramp(t, 0.25 + 0.07 * k as f32, 0.2);
        let p = p + Vec2::new(0.0, ((1.0 - u) * 14.0).round());
        let on = k == pick;
        list.rect(white, p, s, with_alpha(BACK, if on { 0.95 } else { 0.8 } * u));
        if on {
            crate::hub::focus_frame(list, ctx, p, s);
        } else {
            frame_rect(list, white, p, s, with_alpha(if o.price.is_none() { GREEN } else { GOLD }, 0.45 * u));
        }
        list.probe_panel(p, s, "tenue");
        if let Some(a) = atlas.find(&o.sprite, "walk_down") {
            let sc = crate::chars::list_scale(crate::chars::tallest(atlas.anim(a)), s.y - 8.0, 1.5);
            let mut prm = Params::default().scale(Vec2::splat(sc)).color([1.0, 1.0, 1.0, u]);
            if o.price.is_some() {
                prm = prm.flash([0.42, 0.42, 0.48], 0.45).color([1.0, 1.0, 1.0, 0.8 * u]);
            }
            list.frame(atlas.frame(a, if on { t } else { 0.0 }), p + Vec2::new(s.x * 0.5, s.y - 5.0), &prm);
        }
        if let Some(c) = o.price {
            let c = (crate::scores::fmt_score(c), if c <= d.rupees { GOLD } else { RED });
            text(list, main, &c.0, Vec2::new(p.x + s.x * 0.5, p.y + s.y + 4.0), 1.0, with_alpha(c.1, u), Align::Center);
        }
    }

    // Retour, et partir avec elle ou l'acheter
    let u = ramp(t, 0.5, 0.2);
    let poor = o.price.is_some_and(|p| p > d.rupees);
    let main_label = lang.get(if o.price.is_some() { "ui.dress.buy" } else { "ui.prep_go" });
    for ((p, s), label, c, strong) in [(back, lang.get("ui.back"), SOFT, false), (go, main_label, if poor { DIMMED } else { GOLD }, !poor)] {
        list.rect(white, p, s, with_alpha(BACK, 0.95 * u));
        let pulse = if strong { 0.55 + 0.45 * (ctx.real_time as f32 * 4.0).sin() } else { 0.4 };
        frame_rect(list, white, p, s, with_alpha(if strong { GOLD } else { SOFT }, pulse * u));
        list.probe_panel(p, s, "bouton");
        text(list, main, label, Vec2::new(p.x + s.x * 0.5, mid_y(main, p.y, s.y, 1.0)), 1.0, with_alpha(c, u), Align::Center);
    }
}

// ------------------------------------------------------------------------------------------
// Debut d'un replay

/// Un heros de la partie regardee.
pub struct Card {
    pub title: String,
    pub look: Look,
    pub name: String,
    pub outfit: Option<String>,
    pub stage: String,
    pub difficulty: Option<String>,
    pub seals: Vec<AnimId>,
    pub weapon: (String, Option<AnimId>),
    /// Arme de depart ou caracteristiques changees dans Personnalisation.
    pub own_weapon: bool,
    pub own_stats: Option<String>,
    /// Coeurs, vitesse, puis bonus et malus du personnage.
    pub stats: Vec<String>,
    pub relics: Vec<AnimId>,
}

/// Tout est affiche ; un appui avant passe l'animation.
pub const SHOWN: f32 = 2.6;
/// Il saute de joie, avec ses confettis.
const JOY: f32 = 2.1;
/// La partie part d'elle-meme.
pub const SHOW: f32 = 10.0;
const WALK: f32 = 0.9;
const ROW_AT: f32 = 0.7;
const ROW_STEP: f32 = 0.12;

/// Sons entre deux instants : (son, volume, hauteur).
pub fn sounds(t0: f32, t1: f32) -> impl Iterator<Item = (&'static str, f32, f32)> {
    [(0.0, "arrive_twinkle", 0.6, 1.0), (WALK, "land", 0.4, 1.2), (JOY, "reward_twinkle", 0.6, 1.1)].into_iter().filter(move |s| (t0 <= s.0) && (s.0 < t1)).map(|s| (s.1, s.2, s.3))
}

/// `go` : texte du bouton.
pub fn draw_card(list: &mut DrawList, ctx: &Ctx, lang: &Lang, c: &Card, go: &str, t: f32) {
    let (view, atlas, white) = (ctx.view, &ctx.atlas, &ctx.atlas.white);
    let main = atlas.font("main");
    let cx = (view.x * 0.5).round();
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.01, 0.01, 0.05, 0.78 * ramp(t, 0.0, 0.25)]);

    let u = ramp(t, 0.05, 0.35);
    let drop = (1.0 - u) * (1.0 - u) * -40.0;
    let ts = crate::hud::title_scale(main, &c.title, view.x - 24.0, 2.0);
    text(list, main, &c.title, Vec2::new(cx, (12.0 + drop).round()), ts, with_alpha(GOLD, u), Align::Center);

    // le heros entre par la gauche en sautillant, puis marche sur place
    let (px, feet) = ((view.x * 0.25).round(), (view.y * 0.5 + 14.0).round());
    let half = (view.x * 0.22).floor();
    let go_in = ramp(t, 0.1, WALK - 0.1);
    let x = -40.0 + (px + 40.0) * (1.0 - (1.0 - go_in) * (1.0 - go_in));
    let walking = go_in < 1.0;
    let steps = if walking { ((t * 12.0).sin().abs() * 7.0).round() } else { 0.0 };
    // un petit saut de temps en temps, tant que la page reste ouverte
    let idle = if t > SHOWN { hop((t - SHOWN) % 3.0, 1.6, 0.32, 6.0) + hop((t - SHOWN) % 3.0, 1.96, 0.28, 4.0) } else { 0.0 };
    let up = steps + hop(t, JOY, 0.4, 16.0) + hop(t, JOY + 0.42, 0.34, 9.0) + idle;
    let top = 16.0 + main.line_height as f32 * ts;
    hero(list, ctx, &c.look, Vec2::new(x.round(), feet), feet - top - 14.0, 4.0, t, walking as usize, up);
    confetti(list, white, Vec2::new(px, feet - 60.0), t - JOY);
    let u = ramp(t, WALK, 0.25);
    let mut y = feet + 24.0;
    let outfit = c.outfit.as_ref().map(|s| (s.clone(), SOFT));
    let aura = c.look.aura.map(|k| (lang.get("ui.present.aura").replace("{a}", &crate::aura::name(lang, k)), with_alpha(crate::aura::tone(k, 0.0, 0.0), 1.0)));
    let made = (c.own_weapon || c.own_stats.is_some()).then(|| (lang.get("ui.present.custom").to_string(), GREEN));
    for (s, col) in std::iter::once((c.name.clone(), GOLD)).chain(outfit).chain(aura).chain(made) {
        for line in wrap(main, &s, half * 2.0, 1.0) {
            text(list, main, &line, Vec2::new(px, y), 1.0, with_alpha(col, u), Align::Center);
            y += LINE;
        }
    }

    // a droite, une ligne apres l'autre
    let (x0, x1) = ((view.x * 0.5).round(), (view.x - 16.0).round());
    let bottom = view.y - 40.0;
    // cadre sombre qui se deroule derriere elles, a la hauteur de ce qu'il montre ; caracteristiques sur deux colonnes si elles y tiennent
    let mut y = top + 18.0;
    let col = ((x1 - x0 - 8.0) * 0.5).floor();
    let cols = if c.stats.iter().all(|s| main.measure(s) as f32 <= col) { 2 } else { 1 };
    let lines = 3 + c.difficulty.is_some() as usize + !c.seals.is_empty() as usize + !c.relics.is_empty() as usize + c.stats.len().div_ceil(cols);
    let tall = (lines as f32 * LINE + 6.0).min(bottom - y);
    let open = ramp(t, ROW_AT - 0.25, 0.3);
    let (p, s) = (Vec2::new(x0 - 10.0, y - 8.0), Vec2::new(x1 - x0 + 18.0, ((tall + 12.0) * open).round()));
    if open > 0.0 {
        list.rect(white, p, s, BACK);
        frame_rect(list, white, p, s, with_alpha(GOLD, 0.4));
        list.probe_panel(p, s, "fiche du heros");
    }
    let mut n = 0.0;
    // apparition de la ligne suivante : elle tombe et rebondit d'un rien
    let mut next = || {
        let at = ROW_AT + ROW_STEP * n;
        n += 1.0;
        let u = ramp(t, at, 0.16);
        (u, ((1.0 - u) * -10.0).round() - hop(t, at + 0.16, 0.14, 2.0))
    };
    let mut row = |list: &mut DrawList, label: &str, value: Option<(&str, Color)>, icons: &[AnimId], y: f32| {
        let (u, dy) = next();
        let lw = text(list, main, label, Vec2::new(x0, y + dy), 1.0, with_alpha(SOFT, u), Align::Left);
        let vw = value.map_or(0.0, |(v, col)| text(list, main, v, Vec2::new(x1, y + dy), 1.0, with_alpha(col, u), Align::Right));
        let room = x1 - x0 - lw - vw - 14.0;
        let step = 20.0f32.min(room / icons.len().max(1) as f32);
        // dessins serres s'il y en a beaucoup ; un nom long passe avant le dessin de l'arme
        if step >= 9.0 && (icons.len() != 1 || room >= 20.0) {
            for (k, &a) in icons.iter().enumerate() {
                let x = x1 - vw - if vw > 0.0 { 6.0 } else { 0.0 } - 8.0 - step * (icons.len() - 1 - k) as f32;
                icon_at(list, atlas, a, Vec2::new(x.round(), (y + dy + main.line_height as f32 * 0.5).round()), 1.0, u);
            }
        }
    };
    row(list, lang.get("ui.stage"), Some((&c.stage, WHITE)), &[], y);
    y += LINE;
    if let Some(d) = &c.difficulty {
        row(list, lang.get("ui.difficulty"), Some((d, WHITE)), &[], y);
        y += LINE;
    }
    if !c.seals.is_empty() {
        row(list, lang.get("ui.present.seals"), None, &c.seals, y);
        y += LINE + 2.0;
    }
    let gold = |own: bool| if own { GOLD } else { WHITE };
    row(list, lang.get("ui.char_weapon"), Some((&c.weapon.0, gold(c.own_weapon))), c.weapon.1.as_slice(), y);
    y += LINE + 2.0;
    if !c.relics.is_empty() {
        row(list, lang.get("ui.tab.relics"), None, &c.relics, y);
        y += LINE + 2.0;
    }
    let set = c.own_stats.as_deref().unwrap_or_else(|| lang.get("ui.present.original"));
    row(list, lang.get("ui.custom.stats"), Some((set, gold(c.own_stats.is_some()))), &[], y);
    y += LINE;
    for (k, line) in c.stats.iter().enumerate() {
        let (r, side) = (k / cols, (k % cols) as f32);
        let ly = y + r as f32 * LINE;
        if ly + LINE > bottom {
            break;
        }
        let u = ramp(t, ROW_AT + ROW_STEP * (7 + r.min(4)) as f32, 0.16);
        text(list, main, line, Vec2::new(x0 + side * (col + 8.0), ly + ((1.0 - u) * -8.0).round()), 1.0, with_alpha(WHITE, u), Align::Left);
    }

    let u = ramp(t, SHOWN - 0.3, 0.2);
    let (p, s) = button(list, ctx, go, u);
    // le temps qui reste avant que la partie parte seule
    list.rect(white, p + Vec2::new(1.0, s.y - 3.0), Vec2::new(((s.x - 2.0) * ramp(t, SHOWN, SHOW - SHOWN)).round(), 2.0), with_alpha(GOLD, 0.6 * u));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dress_page_keys_and_clicks() {
        let view = Vec2::new(640.0, 360.0);
        let nav = NavIn::default;
        assert!(matches!(dress_input(&NavIn { left: true, ..nav() }, view, 4, 0, true), DressAct::Pick(3)));
        assert!(matches!(dress_input(&NavIn { right: true, ..nav() }, view, 4, 3, true), DressAct::Pick(0)));
        assert!(matches!(dress_input(&NavIn { back: true, ..nav() }, view, 4, 0, true), DressAct::Back));
        let (cells, back, go) = dress_rects(view, 7);
        let click = |(p, s): Rect, pick| dress_input(&NavIn { click: true, mouse: p + s * 0.5, ..nav() }, view, 7, pick, true);
        assert!(matches!(click(cells[2], 0), DressAct::Pick(2)));
        // la tenue deja montree : la prendre
        assert!(matches!(click(cells[2], 2), DressAct::Go));
        assert!(matches!(click(back, 0), DressAct::Back) && matches!(click(go, 0), DressAct::Go));
        assert!(matches!(dress_input(&NavIn { click: true, mouse: Vec2::ZERO, ..nav() }, view, 7, 0, true), DressAct::None));
        // l'aura : haut, bas et les deux fleches ; rien sans aura gagnee, ni a droite avec une seule tenue
        let down = || NavIn { down: true, ..nav() };
        assert!(matches!(dress_input(&NavIn { up: true, ..nav() }, view, 4, 0, true), DressAct::Aura(false)));
        assert!(matches!(dress_input(&down(), view, 1, 0, true), DressAct::Aura(true)) && matches!(dress_input(&down(), view, 1, 0, false), DressAct::None));
        assert!(matches!(dress_input(&NavIn { right: true, ..nav() }, view, 1, 0, true), DressAct::None));
        let [up, _, low] = aura_rects(view, &cells);
        assert!(matches!(click(up, 0), DressAct::Aura(false)) && matches!(click(low, 0), DressAct::Aura(true)));
    }

    /// Les tenues tiennent dans l'ecran, sans se toucher, au-dessus des boutons.
    #[test]
    fn dress_cells_fit() {
        for view in [Vec2::new(480.0, 270.0), Vec2::new(640.0, 360.0), Vec2::new(860.0, 360.0)] {
            let (cells, back, go) = dress_rects(view, 7);
            assert!(cells[0].0.x >= 4.0 && cells[6].0.x + CELL.x <= view.x - 4.0);
            assert!(cells.windows(2).all(|w| w[0].0.x + CELL.x < w[1].0.x));
            assert!(cells[0].0.y + CELL.y < back.0.y && back.0.x + back.1.x < go.0.x);
        }
    }
}
