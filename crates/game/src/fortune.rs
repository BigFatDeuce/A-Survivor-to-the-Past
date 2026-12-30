//! Diseuse de bonne aventure (0.6.3) : apparait a la place du grand coffre du boss final. Deux jeux,
//! une fois chacun (trois avec la benediction du jeu), pendant que la partie (et son chrono) est en pause :
//! - jeu des coffres : une mise prise dans la banque, trois coffres (x3, x1, rien) ;
//! - quitte ou double : les rubis que la partie mettra en banque sont doubles... ou divises par deux.
use crate::bignum::{self, Gem, Move};
use crate::hud::{frame_rect, text, wrap, GOLD};
use crate::lang::Lang;
use crate::scores::fmt_score;
use crate::hub::{RED, SOFT};
use crate::menus::{NavIn, OfferInfo, DIM};
use crate::visuals::Vis;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;

/// Mises possibles du jeu des coffres (rubis de la banque).
pub const STAKES: [u64; 3] = [500, 5000, 50_000];
/// Contenu des trois coffres, melange a chaque partie : esperance x1,33.
pub const CHEST_MULTS: [u32; 3] = [3, 1, 0];
/// Quitte ou double : une chance sur deux (x2 ou x0,5, esperance x1,25).
pub const DOUBLE_WIN: f32 = 0.5;
/// Delai avant d'accepter une touche apres un resultat ; un gain attend la fin de son compteur.
pub fn result_lock(win: bool) -> f32 {
    if win { COUNT_AT + COUNT + 0.3 } else { 1.0 }
}
/// Un gain se compte a l'ecran : debut apres l'ouverture, duree.
pub const COUNT_AT: f32 = 0.3;
pub const COUNT: f32 = 1.2;
/// Matiere des chiffres de chaque mise : celle de son coffre.
const GEMS: [Gem; 3] = [Gem::Emerald, Gem::Sapphire, Gem::Ruby];
const LIGHTS: [Color; 3] = [rgb(120, 172, 116), rgb(116, 144, 196), rgb(196, 104, 88)];
pub const PURPLE: Color = rgb(200, 150, 255);

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// Choix du jeu.
    Menu,
    /// Jeu des coffres : choix de la mise.
    Stake,
    /// Trois coffres fermes.
    Chests { stake: u64 },
    /// Coffres ouverts : contenu, coffre choisi.
    Opened { stake: u64, mults: [u32; 3], pick: usize },
    /// Quitte ou double : la boule de cristal s'eclaire, puis le resultat.
    Double { win: bool },
}

fn card(icon: AnimId, name: String, tag: String, ok: bool, desc: String) -> OfferInfo {
    OfferInfo { icon, name, tag, is_new: ok, desc, level: 0, max: 0, evo: Vec::new(), evo_label: String::new(), keep: false, fusion: 0, clash: String::new(), note: String::new(), prio: false, boosts: Vec::new(), stats: Vec::new() }
}

/// Cartes du menu : jeu des coffres, quitte ou double, partir. `left` : parties qui restent a chaque jeu, sur `plays` ; `bank` : rubis pour miser.
pub fn menu_infos(vis: &Vis, lang: &Lang, left: [u32; 2], plays: u32, bank: u64, run_bank: u64) -> Vec<OfferInfo> {
    let tag = |n: u32| match n {
        0 => lang.get("ui.fortune.played").to_string(),
        n if plays > 1 => lang.get("ui.fortune.tries").replace("{n}", &n.to_string()),
        _ => String::new(),
    };
    let chests = if left[0] > 0 && bank < STAKES[0] { lang.get("ui.fortune.too_poor").to_string() } else { tag(left[0]) };
    vec![
        card(vis.fortune_chest[2][0], lang.get("ui.fortune.chests").to_string(), chests, false, lang.get("ui.fortune.chests_desc").to_string()),
        card(
            vis.icon_rupees,
            lang.get("ui.fortune.double").to_string(),
            tag(left[1]),
            false,
            fmt_score(run_bank),
        ),
        card(vis.ui_arrow, lang.get("ui.fortune.leave").to_string(), String::new(), false, lang.get("ui.fortune.leave_desc").to_string()),
    ]
}

/// Cartes des mises (grisees si la banque ne suffit pas), puis Retour.
pub fn stake_infos(vis: &Vis, lang: &Lang, bank: u64) -> Vec<OfferInfo> {
    let mut out: Vec<OfferInfo> = STAKES
        .iter()
        .zip(vis.fortune_chest)
        .map(|(&s, chest)| {
            let ok = bank >= s;
            let tag = if ok { lang.get("ui.fortune.bank").replace("{n}", &fmt_score(bank)) } else { lang.get("ui.fortune.too_poor").to_string() };
            card(
                chest[0],
                fmt_score(s),
                tag,
                ok,
                fmt_score(s * CHEST_MULTS[0] as u64),
            )
        })
        .collect();
    out.push(card(vis.ui_arrow, lang.get("ui.fortune.back").to_string(), String::new(), false, lang.get("ui.fortune.back_desc").to_string()));
    out
}

/// Place du grand nombre sous les coffres : haut, bas.
fn amount_zone(view: Vec2) -> (f32, f32) {
    (chest_centers(view)[0].y + 73.0, view.y - 26.0)
}

/// Compteur d'un gain (`a` : secondes depuis l'ouverture) : vite, puis de plus en plus lentement jusqu'au compte rond.
pub fn counted(from: u64, to: u64, a: f32) -> u64 {
    let u = ((a - COUNT_AT) / COUNT).clamp(0.0, 1.0);
    if u >= 1.0 {
        return to;
    }
    from + ((to - from) as f32 * (1.0 - (1.0 - u).powi(3))) as u64
}

/// Ce que le grand nombre raconte : la mise en jeu (`tense` : le coffre tremble), ou le resultat depuis `a` secondes.
enum Tale {
    Stake { tense: f32 },
    /// `plus` : un gain (sinon une banque qui monte).
    Win { from: u64, a: f32, plus: bool },
    Even,
    /// `from` : une banque qui descend (sinon une perte, avec son signe).
    Lost { from: Option<u64>, a: f32 },
}

/// Le grand nombre et son rubis, avec sa petite legende au-dessus, entre `y0` et `y1`.
#[allow(clippy::too_many_arguments)]
fn draw_amount(list: &mut DrawList, ctx: &Ctx, vis: &Vis, caption: &str, n: u64, gem: Gem, light: Color, (y0, y1): (f32, f32), most: f32, t: f32, tale: Tale) {
    let main = ctx.atlas.font("main");
    let view = ctx.view;
    let cx = (view.x * 0.5).round();
    let lh = crate::hud::LINE;
    let room = y1 - y0;
    let caption = if room >= lh + bignum::HIGH + 4.0 { caption } else { "" };
    let top = if caption.is_empty() { y0 } else { y0 + lh };
    // la place est celle du nombre final : il ne change pas de taille en comptant
    let (sign, most_long) = match tale {
        Tale::Win { plus: true, .. } => ("+", format!("+{}", fmt_score(n))),
        Tale::Lost { from: None, .. } => ("-", format!("-{}", fmt_score(n))),
        Tale::Win { .. } => ("", fmt_score(n)),
        Tale::Lost { from: Some(b), .. } => ("", fmt_score(b)),
        _ => ("", format!("+{}", fmt_score(n * CHEST_MULTS[0] as u64))),
    };
    // (le signe et le rubis depassent a gauche : la meme place est gardee a droite)
    let sc = bignum::fit(ctx, gem, &most_long, Vec2::new(view.x - 120.0, y1 - top), most);
    let mut c = Vec2::new(cx, ((top + y1) * 0.5).round());
    let (mut gem, mut m, mut shown, mut punch) = (gem, Move { t, leap: ((y1 - top) * 0.5 / sc - bignum::HIGH * 0.5 - 1.5).clamp(1.0, 6.0), wave: 1.0, shine: 2.2, ..Move::STILL }, n, 1.0);
    let mut cap_col = SOFT;
    let mut glow = (light, 0.13);
    match tale {
        Tale::Stake { tense } => {
            m.shake = 1.6 * tense * tense;
            m.wave *= 1.0 - tense;
            m.shine = 2.2 - 1.8 * tense;
            glow.1 += 0.2 * tense;
        }
        Tale::Win { from, a, .. } => {
            (gem, cap_col) = (Gem::Gold, GOLD);
            shown = counted(from, n, a);
            let end = a - COUNT_AT - COUNT;
            if end < 0.0 {
                // chaque pas du compteur le fait battre
                punch = 1.0 + 0.06 * ((a - COUNT_AT) / TICK).rem_euclid(1.0);
                (m.wave, m.shake, m.shine, m.roll) = (0.0, 0.25, 0.0, true);
            } else {
                punch = 1.0 + 0.15 * (1.0 - end / 0.3).max(0.0).powi(2);
                (m.wave, m.shine, m.boom) = (1.2 * (end - 0.8).clamp(0.0, 1.0), 1.5, end);
            }
            glow = (GOLD, 0.6);
            crate::flourish::halo(list, ctx, c, Vec2::new(150.0, 40.0) * (sc * 0.5), GOLD, if end < 0.0 { 0.16 } else { 0.18 + 0.25 * (1.0 - end).max(0.0) });
            if (0.0..1.6).contains(&end) {
                // le compte est rond : onde de choc et gerbes d'or de chaque cote
                list.set(Space::Ui, Blend::Add);
                let q = end / 0.5;
                if q < 1.0 {
                    ring(list, vis, c, 20.0 + 170.0 * q, with_alpha(GOLD, 0.9 * (1.0 - q)));
                    ring(list, vis, c, 12.0 + 110.0 * q, with_alpha(WHITE, 0.6 * (1.0 - q)));
                }
                let side = bignum::width(ctx, Gem::Gold, &fmt_score(n)) * sc * 0.5 + 16.0;
                for (j, x) in [-side - 22.0 * sc, side].into_iter().enumerate() {
                    crate::flourish::fling(list, ctx, c + Vec2::new(x, 6.0), end, 60, Vec2::new(120.0, 170.0), 40 + j as u32, 1.0, |k| if k % 3 == 0 { WHITE } else { GOLD });
                }
                list.set(Space::Ui, Blend::Alpha);
            }
        }
        Tale::Even => {}
        Tale::Lost { from, a } => {
            if let Some(b) = from {
                shown = b - counted(0, b - n.min(b), a + COUNT_AT);
            }
            // la gemme devient pierre et s'affaisse
            (gem, cap_col, m.wave, m.shine) = (Gem::Stone, RED, 0.0, 0.0);
            m.shake = 1.4 * (1.0 - a / 0.3).max(0.0);
            m.fall = a;
            c.y += (3.0 * (a / 0.35).min(1.0)).round();
            glow.1 = 0.0;
        }
    }
    if glow.1 > 0.0 && !matches!(tale, Tale::Win { .. }) {
        crate::flourish::halo(list, ctx, c, Vec2::new(120.0, 30.0) * (sc * 0.5), glow.0, glow.1);
    }
    let s = format!("{sign}{}", fmt_score(shown));
    let left = c.x - (bignum::width(ctx, gem, &s) - bignum::width(ctx, gem, &fmt_score(shown)) * 0.5) * sc;
    let r = ctx.atlas.frame(vis.rupees[2], if gem == Gem::Stone { 0.0 } else { ctx.real_time as f32 });
    let tint = if gem == Gem::Stone { [0.55, 0.5, 0.6, 1.0] } else { WHITE };
    list.frame(r, Vec2::new(left - 7.0 * sc, c.y + 7.0 * sc).round(), &Params::default().scale(Vec2::splat(sc)).color(tint));
    bignum::draw(list, ctx, gem, &s, c, sc * punch, m);
    if !caption.is_empty() {
        text(list, main, caption, Vec2::new(cx, y0), 1.0, cap_col, Align::Center);
    }
}

/// Un battement du compteur.
pub const TICK: f32 = 0.075;

const CHEST_SCALE: f32 = 4.0;
/// Un coffre plus gros pour une plus grosse mise.
const CHEST_SIZES: [f32; 3] = [2.5, 3.5, 4.5];

/// Coffres : centre de chacun, sur une rangee.
fn chest_centers(view: Vec2) -> [Vec2; 3] {
    let gap = (view.x / 4.0).min(130.0).round();
    let y = (view.y * 0.55).round();
    [-1.0, 0.0, 1.0].map(|k| Vec2::new((view.x * 0.5 + k * gap).round(), y))
}

fn chest_box(c: Vec2) -> (Vec2, Vec2) {
    let s = Vec2::splat(16.0 * CHEST_SCALE + 12.0);
    (c - s * 0.5, s)
}

/// Choix d'un coffre : gauche/droite, souris, chiffres 1-3.
pub fn input_chests(nav: &NavIn, view: Vec2, sel: &mut usize, t: f32) -> (Option<usize>, bool) {
    // 1.4.2 : pendant le delai, ni choix ni deplacement du curseur (haut/bas involontaires)
    if t < crate::menus::LEVELUP_LOCK {
        return (None, false);
    }
    let mut moved = false;
    if nav.left && *sel > 0 {
        *sel -= 1;
        moved = true;
    }
    if nav.right && *sel < 2 {
        *sel += 1;
        moved = true;
    }
    let boxes = chest_centers(view).map(chest_box);
    if let Some(m) = nav.hover {
        for (k, (p, s)) in boxes.iter().enumerate() {
            if m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y && *sel != k {
                *sel = k;
                moved = true;
            }
        }
    }
    if t < crate::menus::LEVELUP_LOCK {
        return (None, moved);
    }
    if let Some(d) = nav.digit.filter(|&d| d < 3) {
        return (Some(d), moved);
    }
    if nav.click {
        for (k, (p, s)) in boxes.iter().enumerate() {
            if nav.mouse.x >= p.x && nav.mouse.y >= p.y && nav.mouse.x < p.x + s.x && nav.mouse.y < p.y + s.y {
                return (Some(k), moved);
            }
        }
    }
    (nav.confirm.then_some(*sel), moved)
}

/// 1.3.1 : haut des cartes de tarot (menu et mises), sous la ligne d'aide.
const ROW_TOP: f32 = TELLER_Y + 30.0;

/// 1.3.1 : cartes de tarot cote a cote sous la diseuse (menu et mises), de gauche a droite.
pub fn row_rects(view: Vec2, n: usize) -> Vec<(Vec2, Vec2)> {
    let gap = 10.0;
    let nf = n.max(1) as f32;
    let w = ((view.x - 20.0 - gap * (nf - 1.0)) / nf).min(150.0).floor();
    let h = (view.y - ROW_TOP - 8.0).min(204.0).floor();
    let x0 = ((view.x - (w * nf + gap * (nf - 1.0))) * 0.5).round();
    (0..n).map(|k| (Vec2::new(x0 + k as f32 * (w + gap), ROW_TOP), Vec2::new(w, h))).collect()
}

/// Choix d'une carte : gauche/droite, souris et doigt, chiffres.
pub fn input_row(nav: &NavIn, view: Vec2, n: usize, sel: &mut usize, t: f32) -> (Option<usize>, bool) {
    // 1.4.2 : pendant le delai, ni choix ni deplacement du curseur (haut/bas involontaires)
    if t < crate::menus::LEVELUP_LOCK {
        return (None, false);
    }
    let before = *sel;
    if nav.left && *sel > 0 {
        *sel -= 1;
    }
    if nav.right && *sel + 1 < n {
        *sel += 1;
    }
    let rects = row_rects(view, n);
    let hit = |m: Vec2| rects.iter().position(|&(p, s)| m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y);
    if let Some(k) = nav.hover.and_then(hit) {
        *sel = k;
    }
    let moved = *sel != before;
    if t < crate::menus::LEVELUP_LOCK {
        return (None, moved);
    }
    if let Some(d) = nav.digit.filter(|&d| d < n) {
        return (Some(d), moved);
    }
    if nav.click {
        if let Some(k) = hit(nav.mouse) {
            return (Some(k), moved);
        }
    }
    (nav.confirm.then_some(*sel), moved)
}

const CARD_GOLD: Color = rgb(232, 184, 72);

/// 1.3.1 : menu de la diseuse en cartes de tarot (dos violet, double bordure doree, medaillon) ;
/// `stakes` : les premieres cartes sont des mises, en grands chiffres ; `enabled` : jeu pas encore fait, mise que la banque couvre.
#[allow(clippy::too_many_arguments)]
pub fn draw_row(list: &mut DrawList, ctx: &Ctx, vis: &Vis, lang: &Lang, title: &str, sub: &str, infos: &[OfferInfo], stakes: usize, enabled: &[bool], sel: usize, t: f32) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    let white = &vis.white;
    let lh = crate::hud::LINE;
    let rt = ctx.real_time as f32;
    backdrop(list, ctx, vis, title, t, None);
    text(list, main, sub, Vec2::new(view.x * 0.5, TELLER_Y + 8.0), 1.0, WHITE, Align::Center);
    let twinkle = ctx.atlas.find("fx_twinkle", "0");
    for (k, (info, &(p0, s))) in infos.iter().zip(&row_rects(view, infos.len())).enumerate() {
        let on = enabled.get(k).copied().unwrap_or(true);
        let chosen = k == sel;
        // distribuees une a une depuis la table, la carte choisie flotte un peu plus haut
        let q = ((t - 0.07 * k as f32) / 0.25).clamp(0.0, 1.0);
        let lift = if chosen { -4.0 - (1.5 * (rt * 3.0).sin()).round() } else { 0.0 };
        let p = (p0 + Vec2::new(0.0, 24.0 * (1.0 - q) * (1.0 - q) + lift)).round();
        let a = q * if on { 1.0 } else { 0.5 };
        list.rect(white, p, s, [0.12, 0.04, 0.19, 0.95 * q]);
        list.rect(white, p + Vec2::splat(3.0), s - Vec2::splat(6.0), [0.2, 0.07, 0.3, 0.9 * q]);
        frame_rect(list, white, p, s, with_alpha(if on { CARD_GOLD } else { rgb(120, 100, 140) }, a));
        frame_rect(list, white, p + Vec2::splat(3.0), s - Vec2::splat(6.0), with_alpha(PURPLE, 0.6 * a));
        // losanges aux coins, comme sur un dos de carte
        for c in [p + Vec2::splat(8.0), p + Vec2::new(s.x - 8.0, 8.0), p + Vec2::new(8.0, s.y - 8.0), p + s - Vec2::splat(8.0)] {
            list.rect(white, c - Vec2::new(0.0, 2.0), Vec2::new(1.0, 5.0), with_alpha(CARD_GOLD, 0.8 * a));
            list.rect(white, c - Vec2::new(2.0, 0.0), Vec2::new(5.0, 1.0), with_alpha(CARD_GOLD, 0.8 * a));
        }
        if chosen {
            crate::hub::focus_frame(list, ctx, p - Vec2::splat(2.0), s + Vec2::splat(4.0));
        }
        let cx = (p.x + s.x * 0.5).round();
        // medaillon : disque violet cercle d'or, l'icone au milieu ; la carte choisie s'illumine
        let mc = Vec2::new(cx, p.y + 28.0);
        if chosen && on {
            list.set(Space::Ui, Blend::Add);
            disc(list, vis, mc, 23.0 + 2.0 * (rt * 4.0).sin(), with_alpha(PURPLE, 0.25 * a));
            list.set(Space::Ui, Blend::Alpha);
        }
        disc(list, vis, mc, 18.0, with_alpha([0.3, 0.12, 0.42, 1.0], a));
        ring(list, vis, mc, 18.0, with_alpha(CARD_GOLD, 0.85 * a));
        // coffre d'une mise : plus gros pour une plus grosse mise
        let sc = vis.fortune_chest.iter().position(|c| c[0] == info.icon).map_or(2.0, |k| [1.5, 2.0, 2.5][k]);
        list.frame(ctx.atlas.frame(info.icon, rt), mc, &Params::default().scale(Vec2::splat(sc)).color(with_alpha(WHITE, a)));
        list.probe_block(mc - Vec2::splat(18.0), Vec2::splat(36.0), "medaillon");
        if let (true, true, Some(tw)) = (chosen, on, twinkle) {
            for (j, d) in [Vec2::new(-17.0, -13.0), Vec2::new(16.0, 11.0)].into_iter().enumerate() {
                list.frame(ctx.atlas.frame(tw, rt * 1.3 + j as f32 * 0.5), mc + d, &Params::default());
            }
        }
        text(list, main, &(k + 1).to_string(), p + Vec2::new(6.0, 4.0), 1.0, with_alpha(SOFT, 0.6 * a), Align::Left);
        if k < stakes {
            draw_stake(list, ctx, lang, info, k, (p, s), (on, chosen), (t - 0.07 * k as f32 - 0.1, a));
            continue;
        }
        let mut y = mc.y + 22.0;
        for line in wrap(main, &info.name, s.x - 12.0, 1.0) {
            text(list, main, &line, Vec2::new(cx, y), 1.0, with_alpha(GOLD, a), Align::Center);
            y += lh;
        }
        y += 3.0;
        list.rect(white, Vec2::new(cx - 16.0, y), Vec2::new(32.0, 1.0), with_alpha(PURPLE, 0.7 * a));
        y += 5.0;
        // etiquette en bas (banque, deja joue, trop pauvre) ; la description s'arrete au-dessus
        let tags: Vec<String> = wrap(main, &info.tag, s.x - 10.0, 1.0).into_iter().take(2).collect();
        let tag_y = p.y + s.y - 7.0 - lh * tags.len().max(1) as f32;
        if info.icon == vis.icon_rupees {
            draw_wager(list, ctx, lang, &info.desc, (cx, y, tag_y - 2.0), s.x - 14.0, (on, chosen), (t - 0.07 * k as f32 - 0.1, a));
        }
        let desc = if info.icon == vis.icon_rupees { Vec::new() } else { wrap(main, &info.desc, s.x - 14.0, 1.0) };
        for line in desc {
            if y + lh > tag_y - 2.0 {
                break;
            }
            text(list, main, &line, Vec2::new(cx, y), 1.0, with_alpha(SOFT, a), Align::Center);
            y += lh;
        }
        for (j, tag) in tags.iter().enumerate() {
            text(list, main, tag, Vec2::new(cx, tag_y + j as f32 * lh), 1.0, with_alpha(if on { GOLD } else { RED }, q), Align::Center);
        }
    }
}

/// Carte d'une mise, sous son coffre : la mise en gemme de sa couleur, puis ce qu'elle peut rapporter, en or.
#[allow(clippy::too_many_arguments)]
fn draw_stake(list: &mut DrawList, ctx: &Ctx, lang: &Lang, info: &OfferInfo, k: usize, (p, s): (Vec2, Vec2), (on, chosen): (bool, bool), (t, a): (f32, f32)) {
    let main = ctx.atlas.font("main");
    let lh = crate::hud::LINE;
    let cx = (p.x + s.x * 0.5).round();
    let roomy = s.y > 170.0;
    let most = if roomy { 1.5 } else { 1.0 };
    let still = Move { t, alpha: if on { 1.0 } else { 0.6 }, ..Move::STILL };
    let lively = if chosen && on { Move { wave: 1.5, shine: 1.4, ..still } } else { still };
    let gem = if on { GEMS[k] } else { Gem::Stone };
    // la meme taille sur toutes les cartes : celle ou le plus long gain tient
    let longest = fmt_score(STAKES[2] * CHEST_MULTS[0] as u64);
    let sc = bignum::fit(ctx, gem, &longest, Vec2::new(s.x - 8.0, 99.0), most);
    let mut y = p.y + if roomy { 58.0 } else { 50.0 };
    let half = bignum::HIGH * sc * 0.5;
    if chosen && on {
        crate::flourish::halo(list, ctx, Vec2::new(cx, y + half), Vec2::new(62.0, 20.0), LIGHTS[k], 0.2);
    }
    bignum::draw(list, ctx, gem, &info.name, Vec2::new(cx, (y + half).round()), sc, lively);
    y += half * 2.0 + if roomy { 9.0 } else { 1.0 };
    if roomy {
        list.rect(&ctx.atlas.white, Vec2::new(cx - 16.0, y), Vec2::new(32.0, 1.0), with_alpha(PURPLE, 0.7 * a));
        y += 9.0;
    }
    if !on {
        for line in wrap(main, &info.tag, s.x - 10.0, 1.0).into_iter().take(2) {
            text(list, main, &line, Vec2::new(cx, y), 1.0, RED, Align::Center);
            y += lh;
        }
        return;
    }
    text(list, main, lang.get("ui.fortune.up_to"), Vec2::new(cx, y), 1.0, with_alpha(SOFT, a), Align::Center);
    y += lh + 1.0;
    bignum::draw(list, ctx, Gem::Gold, &info.desc, Vec2::new(cx, (y + half).round()), sc, Move { t: t - 0.25, ..lively });
    if roomy {
        text(list, main, &info.tag, Vec2::new(cx, p.y + s.y - 7.0 - lh), 1.0, with_alpha(SOFT, a), Align::Center);
    }
}

/// Les deux issues du quitte ou double.
const DOUBLE: &str = "x2";
const HALF: &str = "x1/2";

/// Carte du quitte ou double : la banque de la partie en rubis, puis ce qui l'attend, x2 en or ou x1/2 en pierre.
#[allow(clippy::too_many_arguments)]
fn draw_wager(list: &mut DrawList, ctx: &Ctx, lang: &Lang, bank: &str, (cx, y0, y1): (f32, f32, f32), w: f32, (on, chosen): (bool, bool), (t, a): (f32, f32)) {
    let main = ctx.atlas.font("main");
    let still = Move { t, alpha: if on { 1.0 } else { 0.6 }, ..Move::STILL };
    let lively = if chosen && on { Move { wave: 1.5, shine: 1.4, ..still } } else { still };
    let gem = |g: Gem| if on { g } else { Gem::Stone };
    let mut y = y0;
    for line in wrap(main, lang.get("ui.fortune.run_bank"), w, 1.0) {
        text(list, main, &line, Vec2::new(cx, y), 1.0, with_alpha(SOFT, a), Align::Center);
        y += crate::hud::LINE;
    }
    // deux rangees de chiffres dans la place qui reste
    let row = (y1 - y) * 0.5;
    let sc = bignum::fit(ctx, Gem::Ruby, bank, Vec2::new(w, row - 2.0), 2.0);
    let c = Vec2::new(cx, (y + row * 0.5).round());
    if chosen && on {
        crate::flourish::halo(list, ctx, c, Vec2::new(62.0, 20.0), LIGHTS[2], 0.2);
    }
    bignum::draw(list, ctx, gem(Gem::Ruby), bank, c, sc, lively);
    let c = Vec2::new(cx, (y + row * 1.5).round());
    let gap = 14.0;
    let (wa, wb) = (bignum::width(ctx, Gem::Gold, DOUBLE), bignum::width(ctx, Gem::Stone, HALF));
    let sc = bignum::fit(ctx, Gem::Gold, &format!("{DOUBLE}{HALF}"), Vec2::new(w - gap, row - 2.0), 1.5);
    let left = cx - ((wa + wb) * sc + gap) * 0.5;
    bignum::draw(list, ctx, gem(Gem::Gold), DOUBLE, Vec2::new((left + wa * sc * 0.5).round(), c.y), sc, Move { t: t - 0.25, ..lively });
    list.rect(&ctx.atlas.white, Vec2::new((left + wa * sc + gap * 0.5).round(), c.y - 9.0), Vec2::new(1.0, 18.0), with_alpha(PURPLE, 0.7 * a));
    bignum::draw(list, ctx, Gem::Stone, HALF, Vec2::new((left + wa * sc + gap + wb * sc * 0.5).round(), c.y), sc, Move { t: t - 0.4, ..still });
}

/// Les deux issues du quitte ou double, cote a cote sous la banque : la lumiere saute de l'une a l'autre au rythme du tambour, puis
/// s'arrete sur le resultat ; l'autre s'eteint. `age` : secondes depuis le resultat.
#[allow(clippy::too_many_arguments)]
fn draw_fates(list: &mut DrawList, ctx: &Ctx, vis: &Vis, before: u64, top: f32, t: f32, win: bool, age: Option<f32>) {
    let size = Vec2::new(128.0, 72.0);
    let cx = (ctx.view.x * 0.5).round();
    for (k, (mult, n)) in [(DOUBLE, before * 2), (HALF, before / 2)].into_iter().enumerate() {
        let p = Vec2::new(if k == 0 { cx - size.x - 6.0 } else { cx + 6.0 }, top);
        let kept = (k == 0) == win;
        let lit = match age {
            None => drumbeat(t, DOUBLE_GAZE) as usize % 2 == k,
            Some(_) => kept,
        };
        // l'issue perdue s'eteint
        let a = match age {
            Some(b) if !kept => 1.0 - 0.7 * (b / 0.4).min(1.0),
            _ => (t / 0.25).min(1.0),
        };
        let (gem, col) = if k == 0 { (Gem::Gold, GOLD) } else { (Gem::Stone, rgb(176, 176, 204)) };
        let white = &vis.white;
        list.set(Space::Ui, Blend::Alpha);
        list.rect(white, p, size, [0.12, 0.04, 0.19, 0.9 * a]);
        list.rect(white, p + Vec2::splat(3.0), size - Vec2::splat(6.0), if lit { [0.27, 0.11, 0.38, 0.95 * a] } else { [0.2, 0.07, 0.3, 0.9 * a] });
        frame_rect(list, white, p, size, with_alpha(if lit { col } else { CARD_GOLD }, a * if lit { 1.0 } else { 0.45 }));
        frame_rect(list, white, p + Vec2::splat(3.0), size - Vec2::splat(6.0), with_alpha(PURPLE, 0.6 * a));
        let mid = p + Vec2::new(size.x * 0.5, 0.0);
        if lit {
            crate::flourish::halo(list, ctx, mid + Vec2::new(0.0, 26.0), Vec2::new(56.0, 20.0), col, 0.2 * a);
        }
        let glad = win && kept && age.is_some();
        // l'issue eclairee bat a chaque coup de tambour
        let pop = if age.is_none() && lit { 0.14 * (1.0 - since_beat(t, DOUBLE_GAZE) / 0.14).max(0.0) } else { 0.0 };
        let fall = age.filter(|_| kept && !win).unwrap_or(-1.0);
        let boom = age.filter(|_| glad).unwrap_or(-1.0);
        let m = Move { t, fall, boom, wave: if glad { 1.5 } else { 0.0 }, shine: if glad { 1.3 } else { 0.0 }, alpha: a * if lit { 1.0 } else { 0.6 }, ..Move::STILL };
        let punch = age.filter(|_| kept).map_or(0.0, |b| 0.25 * (1.0 - b / 0.3).max(0.0).powi(2));
        bignum::draw(list, ctx, gem, mult, mid + Vec2::new(0.0, 27.0), 2.0 + punch + pop, m);
        let n = fmt_score(n);
        bignum::draw(list, ctx, gem, &n, mid + Vec2::new(0.0, 56.0), bignum::fit(ctx, gem, &n, Vec2::new(size.x - 12.0, 18.0), 1.0), Move { wave: 0.0, ..m });
    }
}

/// Fete (gain) ou tristesse (perte) apres un resultat ; `a` : secondes depuis le resultat, `c` : coffre ou boule ;
/// `aside` : les rubis perdus tombent au moins a cette distance de `c` (une legende est dessous).
pub fn draw_mood(list: &mut DrawList, ctx: &Ctx, vis: &Vis, win: bool, a: f32, c: Vec2, aside: f32) {
    let view = ctx.view;
    let rt = ctx.real_time as f32;
    if win {
        // fontaine de rubis des trois couleurs depuis les deux coins du bas, et etoiles partout
        if a < 3.0 {
            for i in 0..28u32 {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let start = 0.6 * h(i + 900);
                let b = a - start;
                if b <= 0.0 {
                    continue;
                }
                let o = Vec2::new(if side < 0.0 { 0.0 } else { view.x }, view.y);
                let ang = std::f32::consts::PI * (0.3 + 0.18 * h(i + 910));
                let v = 260.0 + 120.0 * h(i + 920);
                let pos = o + Vec2::new(-side * ang.cos() * v * b, -ang.sin() * v * b + 260.0 * b * b);
                // au-dessus du message du resultat seulement
                if pos.y + 16.0 < amount_zone(view).0 {
                    let r = ctx.atlas.frame(vis.rupees[(i % 3) as usize], rt);
                    list.frame(r, pos.round(), &Params::default().scale(Vec2::splat(2.0)));
                }
            }
        }
        if let Some(tw) = ctx.atlas.find("fx_twinkle", "0") {
            // sur les cotes, a hauteur de la diseuse : loin des textes et des coffres
            let side = (view.x * 0.5 - 170.0).max(24.0);
            for i in 0..10u32 {
                let ph = (a * 0.9 + h(i + 950)).fract();
                let x = 12.0 + (side - 24.0) * h(i + 960);
                let pos = Vec2::new(if i % 2 == 0 { x } else { view.x - x }, TELLER_Y - 40.0 + 70.0 * h(i + 970));
                list.frame(ctx.atlas.frame(tw, ph * 1.2), pos.round(), &Params::default().color(with_alpha(WHITE, 1.0 - ph)));
            }
        }
    } else {
        // l'ecran s'assombrit par les bords, les rubis perdus tombent et s'eteignent
        let k = (a / 1.2).min(1.0);
        for (y, hgt) in [(0.0, 60.0), (view.y - 60.0, 60.0)] {
            for j in 0..6 {
                let al = 0.28 * k * (1.0 - j as f32 / 6.0);
                let yy = if y == 0.0 { y + j as f32 * 10.0 } else { y + hgt - (j + 1) as f32 * 10.0 };
                list.rect(&vis.white, Vec2::new(0.0, yy), Vec2::new(view.x, 10.0), [0.05, 0.02, 0.1, al]);
            }
        }
        if a < 3.2 {
            let r = ctx.atlas.frame(vis.rupees[2], 0.0);
            for i in 0..7u32 {
                let b = a - 0.15 * i as f32;
                if b <= 0.0 {
                    continue;
                }
                let x = c.x + (h(i + 980) - 0.5) * 90.0 + aside * if i % 2 == 0 { -1.0 } else { 1.0 } + 6.0 * (b * 3.0 + i as f32).sin();
                let pos = Vec2::new(x, c.y + 18.0 + 70.0 * b * b);
                let fade = (1.0 - b / 2.2).max(0.0);
                if fade > 0.0 && pos.y + 16.0 < amount_zone(view).0 {
                    list.frame(r, pos.round(), &Params::default().scale(Vec2::splat(2.0)).color([0.55, 0.5, 0.6, fade]));
                }
            }
        }
    }
}

/// Fond violet, la diseuse en grand et le titre ; `mood` : resultat (gain ?, secondes depuis) : elle
/// saute de joie ou se tasse, tristounette.
fn backdrop(list: &mut DrawList, ctx: &Ctx, vis: &Vis, title: &str, t: f32, mood: Option<(bool, f32)>) {
    let view = ctx.view;
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(&vis.white, Vec2::ZERO, view, with_alpha(DIM, (t / 0.15).min(1.0)));
    list.rect(&vis.white, Vec2::ZERO, view, [0.25, 0.05, 0.35, 0.25]);
    let main = ctx.atlas.font("main");
    text(list, main, title, Vec2::new(view.x * 0.5, 8.0), crate::hud::title_scale(main, title, view.x, 2.0), PURPLE, Align::Center);
    let f = ctx.atlas.frame(vis.npc_fortune, ctx.real_time as f32);
    let (off, tint) = match mood {
        Some((true, a)) if a < 1.8 => (Vec2::new(0.0, -(9.0 * (a * 9.0).sin().abs() * (1.0 - a / 1.8)).round()), WHITE),
        Some((false, a)) => (Vec2::new((1.5 * (a * 2.2).sin()).round(), (3.0 * (a / 0.6).min(1.0)).round()), [0.7, 0.68, 0.85, 1.0]),
        _ => (Vec2::ZERO, WHITE),
    };
    list.frame(f, Vec2::new(view.x * 0.5, TELLER_Y) + off, &Params::default().scale(Vec2::splat(3.0)).color(tint));
    draw_table(list, vis, Vec2::new(view.x * 0.5, TELLER_Y + 3.0), 3.0, PURPLE);
}

/// Centre de la boule de cristal posee sur la table (`draw_table`).
fn table_ball(base: Vec2, s: f32) -> Vec2 {
    (base - Vec2::new(0.0, 7.5 * s)).round()
}

/// Pied de la diseuse dans les menus (sprite x3) : la pointe du chapeau sous le titre, sans le toucher (1.3.0).
const TELLER_Y: f32 = 110.0;

/// Table drapee et boule de cristal devant la diseuse (elle est assise derriere, comme dans le jeu
/// d'origine) ; `base` : milieu du bas de la nappe.
pub fn draw_table(list: &mut DrawList, vis: &Vis, base: Vec2, s: f32, glow: Color) {
    let w = &vis.white;
    let (tw, th) = (24.0 * s, 6.0 * s);
    let top = (base - Vec2::new(tw * 0.5, th)).round();
    list.rect(w, top, Vec2::new(tw, th), [0.24, 0.1, 0.36, 1.0]);
    list.rect(w, top, Vec2::new(tw, s), rgb(232, 184, 72));
    list.rect(w, top + Vec2::new(0.0, th - s), Vec2::new(tw, s), [0.14, 0.05, 0.22, 1.0]);
    let ball = table_ball(base, s);
    disc(list, vis, ball, 2.5 * s, with_alpha(glow, 0.95));
    disc(list, vis, ball, 1.8 * s, [0.85, 0.8, 1.0, 1.0]);
    list.rect(w, (ball - Vec2::splat(1.0 * s)).round(), Vec2::splat(s), WHITE);
}

/// Les trois coffres (fermes, ou ouverts avec leur contenu) et le resultat.
#[allow(clippy::too_many_arguments)]
pub fn draw_chests(list: &mut DrawList, ctx: &Ctx, vis: &Vis, lang: &Lang, stake: u64, opened: Option<([u32; 3], usize)>, sel: usize, t: f32) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    let mood = opened.filter(|_| t >= CHEST_SUSPENSE).and_then(|(m, k)| (m[k] != 1).then_some((m[k] > 1, t - CHEST_SUSPENSE)));
    backdrop(list, ctx, vis, lang.get("ui.fortune.chests"), t, mood);
    if let (Some((win, a)), Some((_, k))) = (mood, opened) {
        draw_mood(list, ctx, vis, win, a, chest_centers(view)[k], 0.0);
    }
    let rt = ctx.real_time as f32;
    let size = STAKES.iter().position(|&s| s == stake).unwrap_or(0);
    if opened.is_none() {
        text(list, main, lang.get("ui.fortune.pick"), Vec2::new(view.x * 0.5, TELLER_Y + 8.0), 1.0, WHITE, Align::Center);
    }
    let picked = opened.map(|o| o.1);
    // suspense : 0 -> 1 pendant que le coffre choisi tremble, puis il s'ouvre
    let s = if opened.is_some() { (t / CHEST_SUSPENSE).min(1.0) } else { 0.0 };
    let age = t - CHEST_SUSPENSE;
    for (k, c) in chest_centers(view).into_iter().enumerate() {
        let chosen = picked.map_or(k == sel, |p| p == k);
        // le coffre choisi s'ouvre au bout du suspense, les deux autres ensuite, l'un apres l'autre
        let open_at = if picked == Some(k) { CHEST_SUSPENSE } else { CHEST_SUSPENSE + 0.9 + 0.25 * k as f32 };
        let open = opened.is_some() && t > open_at;
        let mut off = Vec2::ZERO;
        if picked == Some(k) && !open {
            // tremble de plus en plus fort et decolle du sol
            let q = s * s;
            off = Vec2::new((3.0 * q * (rt * 53.0).sin()).round(), (-3.0 * q * (rt * 37.0).cos().abs() - 4.0 * q).round());
        } else if picked == Some(k) && age < 0.25 {
            off = Vec2::new(0.0, (-6.0 * (1.0 - age / 0.25)).round());
        } else if chosen && !open {
            off.y = (2.0 * (rt * 6.0).sin()).round();
        }
        let c = c + off;
        let (bp, bs) = chest_box(c);
        if picked == Some(k) && !open {
            // lumiere qui monte sous le couvercle
            list.set(Space::Ui, Blend::Add);
            let p = 0.5 + 0.5 * (t * (6.0 + 20.0 * s)).sin();
            for (r, a) in [(56.0, 0.16), (40.0, 0.26), (24.0, 0.45)] {
                disc(list, vis, c, r * (0.5 + 0.6 * s) * (0.85 + 0.25 * p), with_alpha(GOLD, a * s));
            }
            // la magie s'echappe par les fentes : eclairs mauves, poussiere d'or qui fuit
            crate::flourish::arcs(list, ctx, c, 20.0, 34.0 + 44.0 * s, rt, 4 + (12.0 * s) as u32, s, |k| if k % 3 == 0 { WHITE } else { rgb(214, 140, 255) });
            crate::flourish::motes(list, ctx, c - Vec2::new(26.0, 14.0), Vec2::new(52.0, 18.0), rt, 26, 24.0 + 30.0 * s, s, |_| GOLD);
            list.set(Space::Ui, Blend::Alpha);
        } else if chosen && opened.is_none() {
            let pulse = 0.6 + 0.4 * (rt * 6.0).sin();
            list.rect(&vis.white, bp, bs, [1.0, 0.85, 0.3, 0.12 * pulse]);
            frame_rect(list, &vis.white, bp, bs, with_alpha(GOLD, pulse));
        }
        // pendant le suspense, les autres coffres s'effacent dans l'ombre
        let dim = if picked.is_some() && picked != Some(k) && !open { 1.0 - 0.55 * s } else { 1.0 };
        let anim = vis.fortune_chest[size][open as usize];
        list.frame(ctx.atlas.frame(anim, 0.0), c, &Params::default().scale(Vec2::splat(CHEST_SIZES[size])));
        if dim < 1.0 {
            let (p, sz) = (c - Vec2::splat(8.0 * CHEST_SIZES[size]), Vec2::splat(16.0 * CHEST_SIZES[size]));
            list.rect(&vis.white, p, sz, [0.1, 0.03, 0.15, 1.0 - dim]);
        }
        let label = match opened {
            Some((mults, _)) if open => {
                let m = mults[k];
                let col = match m {
                    0 => rgb(150, 150, 170),
                    1 => WHITE,
                    _ => GOLD,
                };
                let a = t - open_at;
                if picked == Some(k) {
                    burst(list, ctx, vis, c, a, m, k as u32);
                }
                // contenu qui jaillit du coffre (plus haut pour le coffre choisi)
                let rise = (a / 0.35).clamp(0.0, 1.0);
                // le saut s'arrete sous la ligne de la mise (1.3.0 : les rubis passaient dessus)
                let h = (if picked == Some(k) { 34.0f32 } else { 10.0 }).min((c.y - 24.0 - 26.0 - (TELLER_Y + 8.0 + 16.0)).max(0.0));
                let jump = h * (1.0 - (1.0 - rise) * (1.0 - rise));
                if m > 0 {
                    let r = ctx.atlas.frame(vis.rupees[2], rt);
                    for j in 0..m {
                        let x = (j as f32 - (m - 1) as f32 * 0.5) * 12.0;
                        list.frame(r, c + Vec2::new(x, -24.0 - jump).round(), &Params::default().scale(Vec2::splat(2.0)));
                    }
                }
                (format!("x{m}"), col)
            }
            _ => (format!("{}", k + 1), with_alpha(WHITE, 0.7 * dim)),
        };
        let at = c + Vec2::new(0.0, bs.y * 0.5 + 4.0);
        match opened {
            // x3, x1, x0 : dans la meme matiere que les gains et les pertes
            Some((mults, _)) if open => {
                let gem = [Gem::Stone, GEMS[size], Gem::Gold][mults[k].min(2) as usize];
                let win = mults[k] > 1 && picked == Some(k);
                bignum::draw(list, ctx, gem, &label.0, at + Vec2::new(0.0, 13.0), 1.5, Move { t: t - open_at, wave: if win { 1.5 } else { 0.0 }, shine: if win { 1.3 } else { 0.0 }, ..Move::STILL });
            }
            _ => _ = text(list, main, &label.0, at, 2.0, label.1, Align::Center),
        }
    }
    // la mise en grand sous les coffres, puis ce qu'elle devient
    let (gem, light) = (GEMS[size], LIGHTS[size]);
    let zone = amount_zone(view);
    match opened.filter(|_| age > 0.0).map(|(m, k)| m[k]) {
        None => draw_amount(list, ctx, vis, lang.get("ui.fortune.stake"), stake, gem, light, zone, 2.5, if opened.is_some() { 9.0 } else { t }, Tale::Stake { tense: s }),
        Some(0) => draw_amount(list, ctx, vis, lang.get("ui.fortune.lost"), stake, gem, light, zone, 2.5, 9.0, Tale::Lost { from: None, a: age }),
        Some(1) => draw_amount(list, ctx, vis, lang.get("ui.fortune.even"), stake, gem, light, zone, 2.5, 9.0, Tale::Even),
        Some(m) => draw_amount(list, ctx, vis, lang.get("ui.fortune.won"), stake * m as u64, gem, light, zone, 2.5, 9.0, Tale::Win { from: stake, a: age, plus: true }),
    }
    if let Some((mults, pick)) = opened {
        continue_hint(list, ctx, lang, age, mults[pick] > 1);
    }
}

/// Duree du suspense : le coffre choisi tremble et brille avant de s'ouvrir.
pub const CHEST_SUSPENSE: f32 = 1.5;

/// Pas du roulement de tambour (`cursor`) pendant un suspense de `dur` secondes : de plus en plus
/// rapproches. Vrai quand un coup tombe entre `t - dt` et `t`.
pub fn drumroll(t: f32, dt: f32, dur: f32) -> bool {
    t < dur && drumbeat(t, dur) > drumbeat(t - dt, dur)
}

/// Secondes depuis le dernier coup.
fn since_beat(t: f32, dur: f32) -> f32 {
    t - (drumbeat(t, dur) / 9.0).powf(1.0 / 1.8) * dur
}

/// Coups deja tombes a l'instant `t`.
fn drumbeat(t: f32, dur: f32) -> f32 {
    (9.0 * (t / dur).clamp(0.0, 1.0).powf(1.8)).floor()
}

/// Bruit deterministe dans [0, 1) : les etincelles sont calculees a partir du temps, sans etat.
pub fn h(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65536.0
}

/// Anneau de pixels de rayon `r`.
pub fn ring(list: &mut DrawList, vis: &Vis, c: Vec2, r: f32, col: Color) {
    let n = (r * 0.8).max(12.0) as u32;
    for j in 0..n {
        let ang = j as f32 * std::f32::consts::TAU / n as f32;
        list.rect(&vis.white, (c + Vec2::new(ang.cos(), ang.sin()) * r).round(), Vec2::splat(2.0), col);
    }
}

/// Eclat a l'ouverture (`a` : secondes depuis) : onde de choc, gerbe et pluie de rubis pour un
/// gain, simple bouffee grise pour un coffre vide. `m` : multiplicateur (0, 1, 3...), `seed` : graine.
fn burst(list: &mut DrawList, ctx: &Ctx, vis: &Vis, c: Vec2, a: f32, m: u32, seed: u32) {
    if a > 2.5 {
        return;
    }
    let col = match m {
        0 => rgb(150, 150, 170),
        1 => WHITE,
        _ => GOLD,
    };
    list.set(Space::Ui, Blend::Add);
    // onde de choc
    let k = (a / 0.5).min(1.0);
    if k < 1.0 {
        ring(list, vis, c, 10.0 + 90.0 * k, with_alpha(col, 0.8 * (1.0 - k)));
        ring(list, vis, c, 6.0 + 55.0 * k, with_alpha(col, 0.5 * (1.0 - k)));
    }
    // colonne de lumiere et gerbe pour un gain
    if m > 0 {
        let f = (1.0 - a / 1.4).max(0.0);
        let w = 26.0 * f + 4.0;
        list.rect(&vis.white, Vec2::new((c.x - w * 0.5).round(), 0.0), Vec2::new(w.round(), c.y), with_alpha(col, 0.3 * f));
        crate::flourish::fling(list, ctx, c, a, if m > 1 { 90 } else { 34 }, Vec2::new(200.0, 190.0), seed, 1.0, |k| if k % 4 == 0 { WHITE } else { col });
        list.set(Space::Ui, Blend::Add);
    }
    // etincelles projetees qui retombent
    let n = if m > 1 { 40 } else { 18 };
    for i in 0..n {
        let s = seed * 997 + i;
        let ang = -std::f32::consts::PI * (0.1 + 0.8 * h(s));
        let v = 80.0 + 140.0 * h(s + 7);
        let life = 0.8 + 0.8 * h(s + 13);
        if a > life {
            continue;
        }
        let p = c + Vec2::new(ang.cos() * v * a, ang.sin() * v * a + 160.0 * a * a);
        list.rect(&vis.white, p.round(), Vec2::splat(2.0), with_alpha(col, 1.0 - a / life));
    }
    list.set(Space::Ui, Blend::Alpha);
    // pluie de rubis pour un gros gain
    if m > 1 {
        let r = ctx.atlas.frame(vis.rupees[2], ctx.real_time as f32);
        for i in 0..14u32 {
            let s = seed * 131 + i * 3;
            let ang = -std::f32::consts::PI * (0.2 + 0.6 * h(s));
            let v = 110.0 + 90.0 * h(s + 1);
            let p = c + Vec2::new(ang.cos() * v * a, ang.sin() * v * a + 220.0 * a * a);
            // ils s'effacent en passant sur la ligne de la mise et au-dessus du message du bas (1.3.0)
            let on_pick = (p.y - (TELLER_Y + 16.0)).abs() < 24.0;
            if !on_pick && p.y + 16.0 < amount_zone(ctx.view).0 {
                list.frame(r, p.round(), &Params::default().scale(Vec2::splat(2.0)));
            }
        }
    }
}

/// Quitte ou double : la boule de cristal brille de plus en plus fort, puis le resultat. `bank` : la banque de la partie, resultat compris.
#[allow(clippy::too_many_arguments)]
pub fn draw_double(list: &mut DrawList, ctx: &Ctx, vis: &Vis, lang: &Lang, bank: u64, win: bool, t: f32) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    let reveal = t > DOUBLE_GAZE;
    backdrop(list, ctx, vis, lang.get("ui.fortune.double"), t, reveal.then_some((win, t - DOUBLE_GAZE)));
    // boule de la table (voir `draw_table`, echelle 3)
    let c = table_ball(Vec2::new(view.x * 0.5, TELLER_Y + 3.0), 3.0);
    if reveal {
        draw_mood(list, ctx, vis, win, t - DOUBLE_GAZE, c, 148.0);
    }
    let col = if !reveal { PURPLE } else if win { GOLD } else { rgb(255, 110, 110) };
    // boule : disque de pixels, eclat additif qui pulse de plus en plus vite, comme un coeur qui s'emballe
    let k = (t / DOUBLE_GAZE).min(1.0);
    let pulse = 0.5 + 0.5 * (t * (4.0 + 22.0 * k * k)).sin();
    let a = t - DOUBLE_GAZE;
    let glow = if reveal { (1.0 - a / 1.5).max(0.35) } else { 0.5 + 0.5 * k };
    list.set(Space::Ui, Blend::Add);
    for (r, al) in [(46.0, 0.08), (34.0, 0.12), (22.0, 0.2), (13.0, 0.4)] {
        disc(list, vis, c, r * (0.8 + 0.3 * pulse * k), with_alpha(col, al * glow));
    }
    if !reveal {
        // l'energie converge vers la boule, de plus en plus vite
        for i in 0..24u32 {
            let ph = (t * (0.8 + 1.6 * k) + h(i)).fract();
            let ang = h(i + 50) * std::f32::consts::TAU + t * 0.7;
            let d = 90.0 * (1.0 - ph) + 10.0;
            list.rect(&vis.white, (c + Vec2::new(ang.cos(), ang.sin()) * d).round(), Vec2::splat(3.0), with_alpha(col, k * ph));
        }
        // la boule gresille, de plus en plus
        crate::flourish::arcs(list, ctx, c, 16.0, 36.0 + 44.0 * k, t, 3 + (15.0 * k) as u32, 0.4 + 0.6 * k, |j| if j % 3 == 0 { WHITE } else { col });
    } else if a < 2.5 {
        // revelation : onde de choc et bouquets, dores pour un gain ; eclats rouges pour une perte
        let q = (a / 0.6).min(1.0);
        if q < 1.0 {
            ring(list, vis, c, 12.0 + 140.0 * q, with_alpha(col, 0.9 * (1.0 - q)));
            ring(list, vis, c, 8.0 + 80.0 * q, with_alpha(col, 0.5 * (1.0 - q)));
        }
        if win {
            // trois bouquets d'or, l'un apres l'autre
            for (n, (at, x, y)) in [(0.0, 0.0, -30.0), (0.35, -96.0, -8.0), (0.65, 104.0, -22.0)].into_iter().enumerate() {
                let age = a - at;
                if (0.0..crate::flourish::WILLOW).contains(&age) {
                    crate::flourish::willow(list, ctx, c + Vec2::new(x, y), n as u32 + 3, age, |k| if k % 3 == 0 { WHITE } else { col });
                }
            }
            list.set(Space::Ui, Blend::Add);
        }
        for i in 0..36u32 {
            let ang = h(i * 3 + 1) * std::f32::consts::TAU;
            let v = 60.0 + 150.0 * h(i * 3 + 2);
            let life = 0.7 + 0.9 * h(i * 3 + 3);
            if a < life {
                let p = c + Vec2::new(ang.cos() * v * a, ang.sin() * v * a + 120.0 * a * a);
                list.rect(&vis.white, p.round(), Vec2::splat(if win { 2.0 } else { 3.0 }), with_alpha(col, 1.0 - a / life));
            }
        }
    }
    list.set(Space::Ui, Blend::Alpha);
    if reveal && !win {
        // la boule se ternit
        disc(list, vis, c, 2.6 * 3.0, [0.18, 0.12, 0.22, (a / 0.2).min(1.0) * 0.85]);
    }
    if reveal && win && a < 2.5 {
        // pluie de rubis
        let r = ctx.atlas.frame(vis.rupees[2], ctx.real_time as f32);
        for i in 0..20u32 {
            let ang = -std::f32::consts::PI * (0.15 + 0.7 * h(i + 300));
            let v = 120.0 + 110.0 * h(i + 400);
            let p = c + Vec2::new(ang.cos() * v * a, ang.sin() * v * a + 230.0 * a * a);
            // ils disparaissent au-dessus du message (1.3.0 : ils passaient dessous)
            let over = (p.y - (TELLER_Y + 24.0)).abs() < 28.0 && (p.x - c.x).abs() < 90.0;
            if !over && p.y + 16.0 < view.y - 62.0 {
                list.frame(r, p.round(), &Params::default().scale(Vec2::splat(2.0)));
            }
        }
    }
    // la banque de la partie en grand, au milieu : elle monte jusqu'au double, ou tombe a la moitie
    let fates = view.y - 138.0;
    let zone = (TELLER_Y + 16.0, fates - 4.0);
    let label = lang.get("ui.fortune.run_bank");
    let before = if win { bank / 2 } else { bank * 2 };
    match (reveal, win) {
        (false, _) => draw_amount(list, ctx, vis, label, before, Gem::Ruby, LIGHTS[2], zone, 2.5, t, Tale::Stake { tense: k }),
        (true, true) => draw_amount(list, ctx, vis, label, bank, Gem::Gold, GOLD, zone, 2.5, 9.0, Tale::Win { from: before, a, plus: false }),
        (true, false) => draw_amount(list, ctx, vis, label, bank, Gem::Stone, RED, zone, 2.5, 9.0, Tale::Lost { from: Some(before), a }),
    }
    draw_fates(list, ctx, vis, before, fates, t, win, reveal.then_some(a));
    let msg = if reveal {
        lang.get(if win { "ui.fortune.double_win" } else { "ui.fortune.double_lose" }).to_string()
    } else {
        lang.get("ui.fortune.gazing").to_string()
    };
    let size = if !reveal { 1.0 } else { crate::hud::title_scale(main, &msg, view.x, if a < 0.12 { 3.0 } else { 2.0 }) };
    text(list, main, &msg, Vec2::new(view.x * 0.5, view.y - 58.0), size, if reveal { col } else { WHITE }, Align::Center);
    if reveal {
        continue_hint(list, ctx, lang, t - DOUBLE_GAZE, win);
    }
}

/// Duree du suspense avant le resultat du quitte ou double.
pub const DOUBLE_GAZE: f32 = 2.6;

fn continue_hint(list: &mut DrawList, ctx: &Ctx, lang: &Lang, t: f32, win: bool) {
    if t < result_lock(win) {
        return;
    }
    let a = 0.6 + 0.4 * (ctx.real_time as f32 * 4.0).sin();
    text(list, ctx.atlas.font("main"), lang.get("ui.continue"), Vec2::new(ctx.view.x * 0.5, ctx.view.y - 22.0), 1.0, with_alpha(WHITE, a), Align::Center);
}

pub fn disc(list: &mut DrawList, vis: &Vis, c: Vec2, r: f32, col: Color) {
    let n = r.ceil() as i32;
    for dy in -n..=n {
        let w = (r * r - (dy as f32) * (dy as f32)).max(0.0).sqrt().round();
        if w > 0.0 {
            list.rect(&vis.white, Vec2::new((c.x - w).round(), c.y.round() + dy as f32), Vec2::new(w * 2.0, 1.0), col);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 1.3.0 : manette et tactile sur les trois coffres
    #[test]
    fn chests_pad_and_touch() {
        for v in [Vec2::new(640.0, 360.0), Vec2::new(480.0, 360.0), Vec2::new(853.0, 360.0)] {
            let rects = chest_centers(v).map(chest_box);
            crate::menus::pad_touch::check("coffres", &rects, |nav, sel| input_chests(nav, v, sel, 1.0).0);
        }
    }

    /// 1.3.1 : cartes de la diseuse en rangee (menu : 3, mises : 4) : manette, souris et doigt ; elles
    /// tiennent dans l'ecran sans se toucher.
    #[test]
    fn tarot_row_pad_and_touch() {
        for v in [Vec2::new(640.0, 360.0), Vec2::new(480.0, 360.0), Vec2::new(853.0, 360.0)] {
            for n in [3, STAKES.len() + 1] {
                let rects = row_rects(v, n);
                for w in rects.windows(2) {
                    assert!(w[0].0.x + w[0].1.x < w[1].0.x, "{v} {n}");
                }
                let (p, s) = rects[n - 1];
                assert!(rects[0].0.x >= 0.0 && p.x + s.x <= v.x && p.y + s.y <= v.y && s.x >= 90.0, "{v} {n}");
                crate::menus::pad_touch::check("diseuse", &rects, |nav, sel| input_row(nav, v, n, sel, 1.0).0);
            }
        }
    }

    #[test]
    fn games_favour_the_player_a_little() {
        let chests: f32 = CHEST_MULTS.iter().map(|&m| m as f32).sum::<f32>() / 3.0;
        assert!(chests > 1.0 && chests < 1.5);
        let double = DOUBLE_WIN * 2.0 + (1.0 - DOUBLE_WIN) * 0.5;
        assert!(double > 1.0 && double < 1.5);
        // le compteur part de la mise et finit sur le compte exact
        assert_eq!(counted(50_000, 150_000, 0.0), 50_000);
        assert!((50_001..150_000).contains(&counted(50_000, 150_000, COUNT_AT + 0.3)));
        assert_eq!(counted(50_000, 150_000, COUNT_AT + COUNT), 150_000);
    }
}
