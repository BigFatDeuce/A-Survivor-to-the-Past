//! 1.3.0 : roulette du Sceau du hasard. Au depart d'une partie avec ce sceau (hors defi du jour), le tirage
//! (un avantage, un defaut) est devoile par deux rouleaux ; le joueur le garde ou relance la roulette contre
//! des rubis rouges : un avantage et un defaut jamais encore sortis, et un prix qui double a chaque relance
//! (5 000, 10 000, 20 000...), remis a 5 000 au depart suivant. Plus c'est cher, plus c'est dramatique.
//! 1.5.3 : les caracteristiques du heros de chaque cote (`statview`) ; chaque rouleau qui s'arrete y montre ce qu'il change.
use crate::hud::{frame_rect, mid_y, text, wrap, GOLD};
use crate::hub::{focus_frame, GREEN, RED, SOFT};
use crate::lang::Lang;
use crate::menus::NavIn;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::defs::Stat;

pub type Draw = [(Stat, f32); 2];

/// Prix de la premiere relance (rubis rouges), double ensuite.
pub const BASE_PRICE: u64 = 5_000;

/// Boutons : jouer avec ce tirage, relancer.
pub const PLAY: usize = 0;
pub const SPIN: usize = 1;

/// Une visite de l'ecran (un depart) : relances payees, tirages deja sortis, tirage d'avant (rouleaux).
pub struct Roll {
    pub spins: u32,
    /// 1.4.5 : relances payees avant cette visite pour le meme tirage (`Profile::chance_spins`).
    pub paid: u32,
    pub seen: Vec<Draw>,
    /// Pas assez de rubis : message (temps restant).
    pub poor: f32,
}

impl Roll {
    pub fn new(first: Draw) -> Roll {
        Roll { spins: 0, paid: 0, seen: vec![first], poor: 0.0 }
    }

    /// Prix de la prochaine relance.
    pub fn price(&self) -> u64 {
        BASE_PRICE.saturating_mul(1u64 << (self.paid + self.spins).min(40))
    }
}

/// Nouvelle graine du sceau : un avantage et un defaut jamais sortis pendant cette visite (tant qu'il en
/// reste ; sinon au moins un tirage different du dernier).
pub fn reroll(s: &crate::meta::Seal, seed: u64, seen: &[Draw]) -> u64 {
    let mut n = seed;
    let mut other = None;
    for k in 0..2000u64 {
        n = n.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(k ^ 0x5851_F42D_4C95_7F2D);
        let Some(d) = crate::meta::chance_draw(s, n) else { break };
        if seen.iter().all(|x| x[0].0 != d[0].0 && x[1].0 != d[1].0) {
            return n;
        }
        if other.is_none() && seen.last() != Some(&d) {
            other = Some(n);
        }
    }
    other.unwrap_or(n)
}

/// Un tour, sans que deux sons se chevauchent : un temps de tension (relances seulement, plus long quand
/// c'est cher), le rouleau de l'avantage tourne et s'arrete, une pause, celui du defaut, une pause, la fanfare.
fn lead(spin: u32) -> f32 {
    if spin == 0 {
        0.2
    } else {
        0.9 + 0.3 * spin.min(4) as f32
    }
}

/// Duree de rotation d'un rouleau.
fn turn(spin: u32) -> f32 {
    if spin == 0 {
        0.9
    } else {
        1.3 + 0.15 * spin.min(5) as f32
    }
}

const PAUSE: f32 = 0.55;

/// Depart d'un rouleau.
fn start_at(spin: u32, reel: usize) -> f32 {
    lead(spin) + reel as f32 * (turn(spin) + PAUSE)
}

fn stop_at(spin: u32, reel: usize) -> f32 {
    start_at(spin, reel) + turn(spin)
}

/// Fanfare : le resultat est complet.
pub fn spin_time(spin: u32) -> f32 {
    stop_at(spin, 1) + PAUSE
}

/// Les boutons repondent une fois la fanfare jouee.
pub fn ready(spin: u32, t: f32) -> bool {
    t > spin_time(spin) + 0.4
}

/// Rouleaux deja arretes : autant du tirage est connu.
fn landed(spin: u32, t: f32) -> usize {
    (0..2).filter(|&r| t >= stop_at(spin, r)).count()
}

/// Cases qui defilent avant le resultat.
fn passes(spin: u32) -> f32 {
    if spin == 0 {
        9.0
    } else {
        14.0 + 2.0 * spin.min(5) as f32
    }
}

fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

/// Position du rouleau (cases passees, fractionnaire) ; le resultat est a la position `passes`.
fn reel_pos(spin: u32, reel: usize, t: f32) -> f32 {
    passes(spin) * ease_out((t - start_at(spin, reel)) / turn(spin))
}

/// Sons entre `t0` (exclu) et `t1` (inclus) : (evenement, hauteur). Un seul a la fois : le son de tension
/// au depart (plus lourd avec le prix paye), les cliquetis d'un seul rouleau, son arret, puis la fanfare.
pub fn sounds(spin: u32, price: u64, t0: f32, t1: f32) -> Vec<(&'static str, f32)> {
    let mut out = Vec::new();
    let hit = |t: f32| t0 < t && t <= t1;
    let deep = 1.0 - 0.06 * spin.min(5) as f32;
    // tension : un son selon le prix paye (5 000, 10 000, 20 000, 40 000 et plus), apres celui de l'achat
    let tension = match price {
        0 => None,
        p if p >= 40_000 => Some(("roll_thunder", 0.9)),
        p if p >= 20_000 => Some(("roll_charge", 0.9)),
        p if p >= 10_000 => Some(("roll_energy", 1.0)),
        _ => Some(("reroll", deep)),
    };
    // apres le son de l'achat (joue au clic)
    if let Some(s) = tension.filter(|_| hit(0.45)) {
        out.push(s);
    }
    for reel in 0..2 {
        // un cliquetis a chaque case qui passe, plus grave pour le defaut
        let (a, b) = (reel_pos(spin, reel, t0.max(0.0)), reel_pos(spin, reel, t1));
        if b.floor() > a.floor() && b < passes(spin) {
            out.push(("cursor", deep - 0.08 * reel as f32));
        }
        if hit(stop_at(spin, reel)) {
            out.push(("pick_big", deep - 0.1 * reel as f32));
        }
    }
    if hit(spin_time(spin)) {
        out.push((if price >= 40_000 { "roll_fanfare" } else { "fortune_win" }, if spin == 0 { 1.1 } else { 1.0 }));
    }
    out
}

/// Fenetre d'un rouleau : la case du milieu et un bout de ses voisines (ecran etroit : la case seule).
const REEL_H: f32 = 52.0;
const REEL_LOW: f32 = 36.0;
/// Ecart des colonnes de caracteristiques avec le cadre, et avec le bord de l'ecran au moins.
const SIDE: f32 = 6.0;

struct Lay {
    panel: (Vec2, Vec2),
    reels: [(Vec2, Vec2); 2],
    info_y: f32,
    buttons: [(Vec2, Vec2); 2],
    /// Bord gauche de chaque colonne de caracteristiques.
    sides: [f32; 2],
}

fn layout(view: Vec2) -> Lay {
    let col = crate::statview::CELL.x;
    let w = (view.x - 2.0 * (col + 2.0 * SIDE)).min(520.0);
    // ecran etroit (4:3) : rouleaux et boutons l'un sous l'autre
    let stacked = w < 360.0;
    let h = (view.y - 20.0).min(if stacked { 340.0 } else { 272.0 });
    let p = (((view.x - w) * 0.5).round(), ((view.y - h) * 0.5).round());
    let panel = (Vec2::new(p.0, p.1), Vec2::new(w, h));
    let sides = [p.0 - SIDE - col, p.0 + w + SIDE];
    let ry = p.1 + 74.0;
    if stacked {
        let one = |y: f32, h: f32| (Vec2::new(p.0 + 10.0, y), Vec2::new(w - 20.0, h));
        let low = ry + REEL_LOW + 18.0;
        let by = p.1 + h - 34.0;
        return Lay { panel, reels: [one(ry, REEL_LOW), one(low, REEL_LOW)], info_y: low + REEL_LOW + 8.0, buttons: [one(by - 26.0, 22.0), one(by, 22.0)], sides };
    }
    let rw = ((w - 48.0) / 2.0).floor();
    let reels = [(Vec2::new(p.0 + 16.0, ry), Vec2::new(rw, REEL_H)), (Vec2::new(p.0 + w - 16.0 - rw, ry), Vec2::new(rw, REEL_H))];
    let bw = ((w - 48.0) / 2.0).floor();
    let by = p.1 + h - 34.0;
    let buttons = std::array::from_fn(|k| (Vec2::new(p.0 + 16.0 + k as f32 * (bw + 16.0), by), Vec2::new(bw, 22.0)));
    Lay { panel, reels, info_y: ry + REEL_H + 12.0, buttons, sides }
}

/// Clavier, manette, souris : `sel` suit le curseur ; Some(bouton) quand un bouton est valide.
pub fn input(nav: &NavIn, view: Vec2, sel: &mut usize) -> (Option<usize>, bool) {
    let l = layout(view);
    let mut moved = false;
    if nav.left || nav.up {
        moved = *sel > 0;
        *sel = sel.saturating_sub(1);
    }
    if nav.right || nav.down {
        moved = *sel < SPIN;
        *sel = (*sel + 1).min(SPIN);
    }
    let inside = |m: Vec2, (p, s): (Vec2, Vec2)| m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y;
    if let Some(m) = nav.hover {
        if let Some(k) = l.buttons.iter().position(|&b| inside(m, b)) {
            moved |= k != *sel;
            *sel = k;
        }
    }
    if nav.confirm || (nav.click && l.buttons.iter().any(|&b| inside(nav.mouse, b))) {
        return (Some(*sel), moved);
    }
    (None, moved)
}

pub struct View<'a> {
    pub lang: &'a Lang,
    pub icon: Option<AnimId>,
    pub rupee: Option<AnimId>,
    pub good: &'a [(Stat, f32)],
    pub bad: &'a [(Stat, f32)],
    pub draw: Draw,
    pub rules: &'a sim::defs::RulesDef,
    /// Bonus du heros sans ce tirage.
    pub base: sim::upgrades::Bonus,
    pub roll: &'a Roll,
    pub rupees: u64,
    pub t: f32,
    pub sel: usize,
}

fn hash(n: u32) -> u32 {
    let mut x = n.wrapping_mul(0x9E37_79B1) ^ 0x7F4A_7C15;
    x ^= x >> 15;
    x.wrapping_mul(0x2C1B_3C6D) >> 8
}

pub fn draw(list: &mut DrawList, ctx: &Ctx, white: &assetkit::meta::Frame, v: &View) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    let l = v.lang;
    let spin = v.roll.spins;
    let end = spin_time(spin);
    // relance chere : l'ecran tremble quand les rouleaux ralentissent
    let shake = if spin >= 2 && v.t < end { (spin.min(5) as f32 - 1.0) * 0.6 * (1.0 - v.t / end) } else { 0.0 };
    let off = Vec2::new((v.t * 61.0).sin() * shake, (v.t * 47.0).cos() * shake).round();
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, 0.62]);
    let lay = layout(view);
    let (pp, ps) = (lay.panel.0 + off, lay.panel.1);
    // caracteristiques : celles du depart, puis ce que change chaque rouleau arrete
    let stats = crate::statview::View { lang: l, rules: v.rules, now: v.base, item: &v.draw[..landed(spin, v.t)] };
    for (x, side) in lay.sides.into_iter().zip(stats.sides()) {
        let h = crate::statview::CELL.y * side.len() as f32;
        stats.column(list, ctx, &side, Vec2::new(x, ((view.y - h) * 0.5).round()), 1.0);
    }
    list.rect(white, pp, ps, [0.05, 0.035, 0.09, 0.97]);
    frame_rect(list, white, pp, ps, GOLD);
    list.probe_panel(pp, ps, "roulette");
    // titre : icone du sceau et nom
    let title = l.get("seal.luck.name");
    let tw = main.measure(title) as f32 * 2.0;
    let cx = pp.x + ps.x * 0.5;
    if let Some(i) = v.icon {
        let f = ctx.atlas.frame(i, 0.0);
        let k = (20.0 / f.w.max(f.h).max(1) as f32).floor().max(1.0);
        let at = Vec2::new(cx - tw * 0.5 - 16.0, pp.y + 22.0) + Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5) * k;
        list.frame(f, at.round(), &Params::default().scale(Vec2::splat(k)));
    }
    text(list, main, title, Vec2::new(cx + if v.icon.is_some() { 8.0 } else { 0.0 }, mid_y(main, pp.y + 10.0, 24.0, 2.0)), 2.0, GOLD, Align::Center);
    let ask = if ready(spin, v.t) { l.get("ui.chance_ask") } else { l.get("ui.chance_spinning") };
    text(list, main, ask, Vec2::new(cx, mid_y(main, pp.y + 40.0, 14.0, 1.0)), 1.0, WHITE, Align::Center);
    // rouleaux
    for (reel, &(rp, rs)) in lay.reels.iter().enumerate() {
        let rp = rp + off;
        let (name, color, pool) = if reel == 0 { (l.get("ui.chance_good"), GREEN, v.good) } else { (l.get("ui.chance_bad"), crate::hud::MALUS, v.bad) };
        text(list, main, name, Vec2::new(rp.x + rs.x * 0.5, mid_y(main, rp.y - 14.0, 12.0, 1.0)), 1.0, color, Align::Center);
        list.rect(white, rp, rs, [0.0, 0.0, 0.0, 0.55]);
        list.probe_panel(rp, rs, "rouleau");
        let pos = reel_pos(spin, reel, v.t);
        let total = passes(spin);
        let stopped = v.t >= stop_at(spin, reel);
        // rouleau qui attend son tour : un point d'interrogation immobile
        let waiting = v.t < start_at(spin, reel);
        // texte et couleur une fois arrete : l'avantage dans la couleur de sa caracteristique (1.4.1), le defaut en rouge
        let item = |k: i32| -> (String, Color) {
            if waiting {
                return ("?".into(), color);
            }
            let k = k.max(0) as u32;
            let s = if k as f32 >= total { v.draw[reel] } else { pool[(hash(k * 7 + reel as u32 * 31 + spin * 131) as usize) % pool.len()] };
            let c = if reel == 0 { crate::hud::stat_col(crate::card::stat_code(s.0)).unwrap_or(color) } else { color };
            (crate::menus::stat_text(l, s.0, s.1), c)
        };
        let row = 17.0;
        let base = pos.floor() as i32;
        let frac = if stopped { 0.0 } else { pos - pos.floor() };
        // la case du milieu et ses voisines, qui descendent et s'effacent vers les bords
        for d in -1..=1 {
            let y = rp.y + rs.y * 0.5 + (d as f32 + frac) * row;
            let a = (1.0 - (y - rp.y - rs.y * 0.5).abs() / (rs.y * 0.5)).clamp(0.0, 1.0);
            if a <= 0.02 || ((stopped || waiting) && d != 0) {
                continue;
            }
            let (shown, landed) = item(base - d);
            let c = if stopped { landed } else { SOFT };
            text(list, main, &shown, Vec2::new(rp.x + rs.x * 0.5, mid_y(main, y - row * 0.5, row, 1.0)), 1.0, with_alpha(c, a * a), Align::Center);
        }
        // vitre du rouleau : ombre en haut et en bas, filets dores autour de la case du milieu
        for k in 0..4 {
            let a = 0.45 - k as f32 * 0.1;
            list.rect(white, rp + Vec2::new(0.0, k as f32 * 3.0), Vec2::new(rs.x, 3.0), [0.0, 0.0, 0.0, a]);
            list.rect(white, rp + Vec2::new(0.0, rs.y - 3.0 - k as f32 * 3.0), Vec2::new(rs.x, 3.0), [0.0, 0.0, 0.0, a]);
        }
        let mid = rp.y + (rs.y - row) * 0.5;
        for y in [mid - 1.0, mid + row] {
            list.rect(white, Vec2::new(rp.x + 4.0, y), Vec2::new(rs.x - 8.0, 1.0), with_alpha(GOLD, 0.35));
        }
        // arret : eclair sur le rouleau, puis bord a sa couleur
        let since = v.t - stop_at(spin, reel);
        if since >= 0.0 {
            let flash = (1.0 - since / 0.35).max(0.0);
            if flash > 0.0 {
                list.set(Space::Ui, Blend::Add);
                list.rect(white, rp, rs, with_alpha(color, 0.5 * flash));
                list.set(Space::Ui, Blend::Alpha);
            }
            frame_rect(list, white, rp, rs, color);
        } else {
            frame_rect(list, white, rp, rs, with_alpha(SOFT, 0.6));
        }
    }
    // explication et rubis
    let price = v.roll.price();
    let info = l.get("ui.chance_info").replace("{n}", &crate::scores::fmt_score(BASE_PRICE));
    let mut y = lay.info_y + off.y;
    for line in wrap(main, &info, ps.x - 32.0, 1.0) {
        text(list, main, &line, Vec2::new(cx, mid_y(main, y, crate::hud::LINE, 1.0)), 1.0, SOFT, Align::Center);
        y += crate::hud::LINE;
    }
    y += 6.0;
    let have = format!("{} {}", l.get("ui.chance_have"), crate::scores::fmt_score(v.rupees));
    text(list, main, &have, Vec2::new(cx, mid_y(main, y, 12.0, 1.0)), 1.0, WHITE, Align::Center);
    // pas assez de rubis, sinon un avantage qui ne servirait a rien (deja au maximum)
    if let Some(full) = stats.full(ctx, ps.x - 20.0).filter(|_| v.roll.poor <= 0.0) {
        text(list, main, &full, Vec2::new(cx, mid_y(main, y + crate::hud::LINE, 12.0, 1.0)), 1.0, crate::hud::MALUS, Align::Center);
    }
    if v.roll.poor > 0.0 {
        text(list, main, l.get("ui.not_enough"), Vec2::new(cx, mid_y(main, y + crate::hud::LINE, 12.0, 1.0)), 1.0, with_alpha(RED, v.roll.poor.min(1.0)), Align::Center);
    }
    // boutons ; relance : son prix, en rouge s'il manque des rubis
    let on = ready(spin, v.t);
    for (k, &(bp, bs)) in lay.buttons.iter().enumerate() {
        let bp = bp + off;
        list.rect(white, bp, bs, [0.1, 0.08, 0.16, 0.95]);
        list.probe_panel(bp, bs, "bouton");
        if on && k == v.sel {
            focus_frame(list, ctx, bp, bs);
        } else {
            frame_rect(list, white, bp, bs, with_alpha(SOFT, if on { 0.6 } else { 0.25 }));
        }
        let label = if k == PLAY { l.get("ui.chance_play").to_string() } else { l.get("ui.chance_spin").replace("{n}", &crate::scores::fmt_score(price)) };
        let c = if !on {
            with_alpha(SOFT, 0.4)
        } else if k == SPIN && v.rupees < price {
            RED
        } else if k == v.sel {
            GOLD
        } else {
            WHITE
        };
        let lx = bp.x + bs.x * 0.5;
        let w = text(list, main, &label, Vec2::new(lx, mid_y(main, bp.y, bs.y, 1.0)), 1.0, c, Align::Center);
        if k == SPIN {
            if let Some(r) = v.rupee {
                let f = ctx.atlas.frame(r, 0.0);
                list.frame(f, Vec2::new(lx + w * 0.5 + 3.0, bp.y + (bs.y - f.h as f32) * 0.5).round() + Vec2::new(f.px as f32, f.py as f32), &Params::default());
            }
        }
    }
    // resultat : eclair blanc sur tout l'ecran (plus fort quand c'etait cher)
    let since = v.t - end;
    if (0.0..0.5).contains(&since) {
        let k = (1.0 - since / 0.5) * (0.25 + 0.1 * spin.min(5) as f32);
        list.set(Space::Ui, Blend::Add);
        list.rect(white, Vec2::ZERO, view, with_alpha(WHITE, k));
        list.set(Space::Ui, Blend::Alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 1.3.0 : manette et tactile sur les deux boutons du Sceau du hasard
    #[test]
    fn buttons_pad_and_touch() {
        for v in [Vec2::new(640.0, 360.0), Vec2::new(480.0, 360.0), Vec2::new(853.0, 360.0)] {
            let rects = layout(v).buttons;
            crate::menus::pad_touch::check("hasard", &rects, |nav, sel| input(nav, v, sel).0);
        }
    }

    // 1.5.3 : les caracteristiques ne changent qu'a l'arret de chaque rouleau ; rien ne sort de l'ecran ni ne se touche
    #[test]
    fn stats_follow_reels() {
        for spin in 0..6 {
            assert_eq!(landed(spin, stop_at(spin, 0) - 0.01), 0);
            assert_eq!(landed(spin, stop_at(spin, 0)), 1);
            assert_eq!(landed(spin, stop_at(spin, 1)), 2);
        }
        for v in [Vec2::new(640.0, 360.0), Vec2::new(480.0, 360.0), Vec2::new(853.0, 360.0)] {
            let l = layout(v);
            let col = crate::statview::CELL.x;
            assert!(l.sides[0] >= 0.0 && l.sides[0] + col < l.panel.0.x, "{v}");
            assert!(l.sides[1] > l.panel.0.x + l.panel.1.x && l.sides[1] + col <= v.x, "{v}");
        }
    }

    #[test]
    fn price_doubles() {
        let mut r = Roll::new([(Stat::Might, 0.1), (Stat::Armor, -1.0)]);
        let prices: Vec<u64> = (0..4)
            .map(|_| {
                let p = r.price();
                r.spins += 1;
                p
            })
            .collect();
        assert_eq!(prices, [5_000, 10_000, 20_000, 40_000]);
        // 1.4.5 : quitter et revenir ne remet pas le prix a 5 000 (relances deja payees gardees dans le profil)
        let back = Roll { paid: 2, ..Roll::new([(Stat::Might, 0.1), (Stat::Armor, -1.0)]) };
        assert_eq!(back.price(), 20_000);
    }

    #[test]
    fn reroll_never_repeats() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = crate::meta::Meta::load(&root);
        let s = meta.luck.as_ref().expect("chance");
        let mut seed = 7;
        let mut seen = vec![crate::meta::chance_draw(s, seed).unwrap()];
        // tant qu'il reste des avantages et des defauts jamais sortis : tous nouveaux
        for _ in 0..8 {
            seed = reroll(s, seed, &seen);
            let d = crate::meta::chance_draw(s, seed).unwrap();
            assert!(seen.iter().all(|x| x[0].0 != d[0].0 && x[1].0 != d[1].0), "{d:?} deja vu");
            seen.push(d);
        }
        // ensuite : au moins different du dernier
        for _ in 0..10 {
            seed = reroll(s, seed, &seen);
            let d = crate::meta::chance_draw(s, seed).unwrap();
            assert_ne!(seen.last(), Some(&d));
            seen.push(d);
        }
    }

    #[test]
    fn spin_sounds_end_with_reveal() {
        let all = sounds(4, 40_000, -1.0, 10.0);
        assert!(all.first().is_some_and(|s| s.0 == "roll_thunder") && all.last().is_some_and(|s| s.0 == "roll_fanfare"));
        let first = sounds(0, 0, -1.0, 10.0);
        assert!(!first.iter().any(|s| s.0 == "reroll" || s.0 == "roll_energy") && first.last().is_some_and(|s| s.0 == "fortune_win"));
        // jamais deux sons a moins de 0,25 s, hors cliquetis (pas de melange)
        for spin in 0..6 {
            let mut big = Vec::new();
            let mut t = 0.0;
            while t < 12.0 {
                big.extend(sounds(spin, BASE_PRICE << spin.saturating_sub(1), t, t + 1.0 / 60.0).into_iter().filter(|s| s.0 != "cursor").map(|_| t));
                t += 1.0 / 60.0;
            }
            assert!(big.windows(2).all(|w| w[1] - w[0] > 0.25), "relance {spin} : {big:?}");
        }
    }
}
