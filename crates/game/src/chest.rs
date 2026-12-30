//! 1.6.0 : ouverture des coffres. Petit coffre : il tombe, tremble et s'ouvre, vite ; s'il reste un objet, il se referme et recommence plus fort. Coffre de boss : chute, trois
//! coups de plus en plus forts, explosion de lumiere, fontaine de rubis, puis un rouleau par objet qui s'arrete l'un apres l'autre.
//! Avec une fusion, la suite est `menus::draw_evolution`. Rien ici ne decide du contenu : il est deja tire.
use crate::flourish;
use crate::hud::{text, wrap, GOLD};
use crate::lang::Lang;
use crate::menus::{self, BACK, DIM};
use crate::visuals::Vis;
use crate::worldrec::{hash, rainbow, rainbow_text};
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::upgrades::{ChestReward, Offer};
use sim::World;
use std::f32::consts::{PI, TAU};

const SOFT: Color = rgb(200, 200, 230);
/// Instant ou le couvercle saute : petit coffre, coffre de boss.
pub const OPEN: [f32; 2] = [menus::CHEST_OPEN, 2.05];
/// Coffre de boss : il touche le sol, puis cogne trois fois.
const SLAM: f32 = 0.42;
const KNOCKS: [f32; 3] = [0.95, 1.35, 1.68];
/// Petit coffre : il touche le sol, puis tremble deux fois.
const DROP: f32 = 0.22;
const HOPS: [f32; 2] = [0.38, 0.54];
/// Vitesse des rouleaux (images par seconde) et duree de leur freinage : le dernier fait durer le suspense.
const SPIN: f32 = 17.0;
const BRAKE: [f32; 2] = [0.5, 1.1];

/// Retard de la fusion d'un coffre de boss sur celle d'un petit (`menus::EVO_MERGE`, `menus::EVO_DONE`).
pub fn shift(big: bool) -> f32 {
    OPEN[big as usize] - OPEN[0]
}

/// Petit coffre : il s'ouvre pour l'objet `k` ; avant chaque objet en plus il se referme et tremble pendant `AGAIN`.
fn gush(k: usize) -> f32 {
    OPEN[0] + 0.74 * k as f32
}
const AGAIN: f32 = 0.24;

/// Instant ou l'objet `k` sur `n` se pose.
fn stop(big: bool, n: usize, k: usize) -> f32 {
    if !big {
        return gush(k) + 0.42;
    }
    OPEN[1] + 1.15 + 0.6 * k as f32 + if k > 0 && k + 1 == n { 0.4 } else { 0.0 }
}

/// Avec une fusion : l'objet en plus `k` sur `n` jaillit d'en bas, puis se pose.
fn extra(n: usize, k: usize) -> (f32, f32) {
    let merge = menus::EVO_MERGE + shift(true);
    (merge + 0.95 + 0.1 * k as f32, merge + 1.7 + 0.34 * k as f32 + if k > 0 && k + 1 == n { 0.26 } else { 0.0 })
}

fn last(r: &ChestReward, big: bool) -> f32 {
    let n = r.upgrades.len().max(1);
    stop(big, n, n - 1)
}

/// On peut continuer.
pub fn done(r: &ChestReward, big: bool) -> f32 {
    match (r.evolution.is_some(), big) {
        (true, true) if !r.upgrades.is_empty() => extra(r.upgrades.len(), r.upgrades.len() - 1).1 + 0.5,
        (true, _) => menus::EVO_DONE + shift(big),
        (_, true) => last(r, true) + 0.9,
        _ => menus::CHEST_DONE.max(last(r, false) + 0.28),
    }
}

/// Un appui mene droit au dernier arret (ou a la fusion).
pub fn skip(r: &ChestReward, big: bool, t: f32) -> Option<f32> {
    let to = if r.evolution.is_some() {
        // d'abord la fusion, puis le dernier objet en plus
        let merge = menus::EVO_MERGE + shift(big);
        if t < merge || r.upgrades.is_empty() { merge } else { extra(r.upgrades.len(), r.upgrades.len() - 1).1 }
    } else {
        last(r, big)
    } - 0.02;
    let from = if big { SLAM + 0.3 } else { OPEN[0] };
    ((big || r.evolution.is_none()) && t > from && t < to).then_some(to)
}

pub enum Cue {
    /// Evenement de `audio.ron`, volume, hauteur.
    Sound(&'static str, f32, f32),
    /// Vibration : force, duree.
    Shake(f32, f32),
}

/// Tours qui restent au rouleau `k` avant son arret, en images : regulier, puis il freine.
fn turns(n: usize, k: usize, t: f32) -> f32 {
    reel(stop(true, n, k) - t, BRAKE[(k > 0 && k + 1 == n) as usize])
}

/// Images qui restent a un rouleau `x` secondes avant son arret, s'il freine pendant `brake`.
fn reel(x: f32, brake: f32) -> f32 {
    let x = x.max(0.0);
    if x > brake { SPIN * brake * 0.5 + (x - brake) * SPIN } else { SPIN * x * x / (2.0 * brake) }
}

/// Sons et vibrations entre `a` et `b`.
pub fn cues(r: &ChestReward, big: bool, a: f32, b: f32) -> Vec<Cue> {
    use Cue::{Shake, Sound};
    let mut out = Vec::new();
    let mut at = |t: f32, c: &mut dyn FnMut() -> Vec<Cue>| {
        if a < t && b >= t || (t == 0.0 && a == 0.0) {
            out.extend(c());
        }
    };
    let (open, n, evo) = (OPEN[big as usize], r.upgrades.len(), r.evolution.is_some());
    if big {
        at(0.0, &mut || vec![Sound("fortune_lose", 0.45, 1.3)]);
        at(SLAM, &mut || vec![Sound("hammer", 1.0, 0.8), Sound("quake", 0.7, 1.0), Shake(1.0, 0.35)]);
        for (k, t) in KNOCKS.into_iter().enumerate() {
            let u = k as f32;
            at(t, &mut || vec![Sound("land", 0.7 + 0.15 * u, 0.85 + 0.2 * u), Sound("swap_tink", 0.6, 0.9 + 0.2 * u), Shake(0.35 + 0.2 * u, 0.16)]);
        }
        at(KNOCKS[0] + 0.1, &mut || vec![Sound("roll_energy", 0.8, 1.0)]);
        at(KNOCKS[2], &mut || vec![Sound("roll_charge", 0.7, 1.3), Shake(0.5, 0.35)]);
        at(open, &mut || vec![Sound("chest_open", 1.0, 1.0), Sound("explosion", 0.7, 1.2), Sound("screen_clear", 0.6, 1.0), Sound("evolution", 1.0, 1.0), Shake(1.0, 0.6)]);
        at(open + 0.16, &mut || vec![Sound("arrive_burst", 0.8, 1.0)]);
    } else {
        at(DROP, &mut || vec![Sound("land", 0.8, 1.2), Shake(0.35, 0.1)]);
        for (k, t) in HOPS.into_iter().enumerate() {
            at(t, &mut || vec![Sound("swap_tink", 0.45, 1.0 + 0.25 * k as f32), Shake(0.2, 0.08)]);
        }
        at(open, &mut || vec![Sound("chest_open", 1.0, 1.0), Sound("arrive_twinkle", 0.7, 1.1), Sound("arrive_burst", 0.4, 0.9), Shake(0.5, 0.2)]);
        if evo {
            at(open, &mut || vec![Sound("evolution", 1.0, 1.0)]);
        } else {
            // il se referme, tremble, et recommence plus fort
            for k in 1..n {
                let u = k as f32;
                for q in 0..3 {
                    let v = q as f32;
                    at(gush(k) - AGAIN + 0.08 * v, &mut || vec![Sound("swap_tink", 0.5, 0.9 + 0.2 * u + 0.15 * v), Shake(0.2 + 0.1 * u, 0.06)]);
                }
                at(gush(k), &mut || vec![Sound("chest_open", 1.0, 1.0 + 0.12 * u), Sound("arrive_burst", 0.45 + 0.15 * u, 0.9 + 0.15 * u), Shake(0.55 + 0.2 * u, 0.22 + 0.06 * u)]);
            }
        }
    }
    if evo {
        at(menus::EVO_MERGE + shift(big), &mut || vec![Sound("evo_merge", 1.0, 1.0), Sound("chest_fanfare", 1.0, 1.0), Shake(1.0, 0.6)]);
        // les rubis de la fusion tintent
        let from = menus::EVO_MERGE + shift(big) + 0.1;
        for q in 0..12 {
            at(from + 0.075 * q as f32, &mut || vec![Sound("rupee", 0.3, 0.9 + 0.05 * q as f32)]);
        }
        // les objets en plus : ils jaillissent, puis se posent sur trois notes qui montent
        for k in 0..if big { n } else { 0 } {
            let (u, (go, end)) = (k as f32, extra(n, k));
            at(go, &mut || vec![Sound("swap_tink", 0.5, 0.9 + 0.15 * u), Shake(0.2, 0.06)]);
            at(end, &mut || vec![Sound("offering_reward", 0.75, 1.0 + 0.12 * u), Sound("land", 0.6, 1.2), Shake(0.4 + 0.15 * u, 0.16)]);
            if k + 1 == n {
                at(end, &mut || vec![Sound("arrive_twinkle", 0.7, 1.1)]);
            }
        }
        return out;
    }
    for k in 0..n {
        let u = k as f32;
        at(stop(big, n, k), &mut || match (big, k + 1 == n) {
            // le premier sonne pareil qu'il en reste ou non : la suite est une surprise
            (false, last) if !last || k == 0 => vec![Sound("offering_reward", 0.7, 1.0 + 0.12 * u), Sound("land", 0.5, 1.3), Shake(0.4, 0.12)],
            (false, _) if k < 2 => vec![Sound("chest_fanfare", 1.0, 1.0), Sound("land", 0.6, 1.2), Shake(0.4 + 0.2 * u, 0.14 + 0.1 * u)],
            (false, _) => vec![Sound("chest_fanfare", 1.0, 1.0), Sound("evo_merge", 0.5, 1.1), Sound("land", 0.7, 1.1), Shake(0.9, 0.4)],
            (_, false) => vec![Sound("offering_reward", 0.8, 1.0 + 0.12 * u), Sound("land", 0.8, 1.1), Shake(0.55 + 0.15 * u, 0.2)],
            _ => vec![Sound("chest_fanfare", 1.0, 1.0), Sound("evo_merge", 0.8, 1.0), Sound("explosion", 0.6, 1.1), Shake(1.0, 0.7)],
        });
    }
    if big && b > open + 0.3 {
        // cliquetis du prochain rouleau a s'arreter, de plus en plus aigu
        if let Some(k) = (0..n).find(|&k| b < stop(true, n, k)) {
            if turns(n, k, a).ceil() != turns(n, k, b).ceil() {
                out.push(Sound("cursor", 0.55, 0.9 + 0.5 * (b - open) / (last(r, true) - open)));
                out.push(Shake(0.22, 0.05));
            }
        }
    }
    if !big {
        // les rubis tintent, plus longtemps a chaque reouverture
        for k in 0..n {
            let (from, long) = (gush(k), 0.3 + 0.1 * k as f32);
            let step = |t: f32| ((t - from) / 0.085).floor();
            if b > from && b < from + long && step(a) != step(b) {
                out.push(Sound("rupee", 0.26, 0.9 + 0.12 * k as f32 + 0.5 * (b - from) / long));
            }
        }
    }
    if big {
        // rubis de la fontaine, puis de la gerbe finale
        for (from, long) in [(open, 1.2), (last(r, true), 1.0)] {
            let step = |t: f32| ((t - from) / 0.075).floor();
            if b > from && b < from + long && step(a) != step(b) {
                out.push(Sound("rupee", 0.32, 0.85 + 0.7 * (b - from) / long));
            }
        }
    }
    out
}

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// Ce qu'un objet gagne montre.
struct Item {
    icon: AnimId,
    name: String,
    /// Niveau atteint par CETTE amelioration (le meme objet peut revenir plusieurs fois) ; 0 : sans niveau.
    lv: u32,
    max: bool,
    /// Bourse : deux rubis cote a cote.
    pair: bool,
}

fn item(world: &World, vis: &Vis, lang: &Lang, r: &ChestReward, k: usize) -> Item {
    let (c, o) = (&world.content, r.upgrades[k]);
    let later = r.upgrades[k + 1..].iter().filter(|&&x| x == o).count() as u32;
    let weapon = |id: u16| lang.get(&format!("weapon.{}.name", c.weapon_ids[id as usize])).to_string();
    let (icon, name, lv, top) = match o {
        Offer::UpgradeWeapon(id) | Offer::NewWeapon(id) => (vis.weapons[id as usize].icon, weapon(id), world.weapon_level(id).unwrap_or(1).saturating_sub(later), c.weapons[id as usize].max_level()),
        Offer::UpgradePassive(id) | Offer::NewPassive(id) => (
            vis.passives[id as usize],
            lang.get(&format!("passive.{}.name", c.passive_ids[id as usize])).to_string(),
            world.passive_level(id).unwrap_or(1).saturating_sub(later),
            c.passives[id as usize].max_level(),
        ),
        Offer::Heal => (vis.specials[1], lang.get("ui.heal").to_string(), 0, 0),
        Offer::Rupees => (vis.icon_rupees, lang.get("ui.rupees").to_string(), 0, 0),
        Offer::Evolve(id) => (vis.weapons[id as usize].icon, weapon(id), 0, 0),
    };
    Item { icon, name, lv, max: lv > 0 && lv >= top, pair: o == Offer::Rupees }
}

/// Images qui defilent avant l'objet : celles que le joueur porte.
fn pool(world: &World, vis: &Vis) -> Vec<AnimId> {
    let mut v: Vec<AnimId> = world.weapons.iter().map(|w| vis.weapons[w.id as usize].icon).collect();
    v.extend(world.passives.iter().map(|p| vis.passives[p.id as usize]));
    v.extend([vis.icon_rupees, vis.specials[1]]);
    v
}

/// Coffre au sol : `lid` : temps depuis l'ouverture (negatif : ferme). Celui de The Minish Cap dans les stages du DLC.
#[allow(clippy::too_many_arguments)]
fn chest(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, big: bool, lid: f32, foot: Vec2, scale: Vec2, flash: f32) {
    let f = if big && world.map.dlc > 0 {
        ctx.atlas.frame(vis.mc_chest[1], if lid < 0.0 { 0.0 } else { (lid / 0.045).floor().min(4.0) + 0.5 })
    } else {
        ctx.atlas.frame(vis.chest_look(big, world.map.dlc > 0)[(lid >= 0.0) as usize], 0.0)
    };
    list.frame(f, foot, &Params::default().scale(scale).flash([1.0, 0.97, 0.8], flash));
}

/// Rubis jetes de `from` ; `throw` : vitesse la plus forte ; `lean` : de cote.
#[allow(clippy::too_many_arguments)]
fn rupees(list: &mut DrawList, ctx: &Ctx, vis: &Vis, from: Vec2, t: f32, (n, seed): (u32, u32), throw: Vec2, lean: f32, size: f32) {
    if t <= 0.0 {
        return;
    }
    list.set(Space::Ui, Blend::Alpha);
    for k in 0..n {
        let r = |j: u32| hash(seed.wrapping_add(k * 53 + j * 7_919));
        let age = t - k as f32 / n as f32 * 1.1 * r(5);
        if !(0.0..2.4).contains(&age) {
            continue;
        }
        let v = Vec2::new((r(0) + r(1) - 1.0) * throw.x + lean, -throw.y * (0.45 + 0.55 * r(2)));
        let p = from + v * age + Vec2::new(0.0, 260.0 * age * age);
        if p.y > ctx.view.y + 20.0 {
            continue;
        }
        // il tourne sur lui-meme comme une piece
        let turn = (age * (7.0 + 6.0 * r(3)) + r(4) * TAU).cos();
        let turn = if turn.abs() < 0.2 { 0.2 } else { turn };
        let kind = if r(6) < 0.5 { 0 } else if r(6) < 0.8 { 1 } else { 2 };
        list.frame(ctx.atlas.frame(vis.rupees[kind], age), p.round(), &Params::default().scale(Vec2::new(turn.abs(), 1.0) * size));
    }
}

/// Lumiere qui jaillit du coffre jusqu'en haut de l'ecran ; elle tremble, sans rayons.
fn beam(list: &mut DrawList, vis: &Vis, foot: Vec2, w: f32, t: f32, a: f32, col: Color) {
    list.set(Space::Ui, Blend::Add);
    let rows = (foot.y / 6.0).ceil() as i32;
    for (j, (wide, al)) in [(1.0, 0.10), (0.62, 0.13), (0.3, 0.2)].into_iter().enumerate() {
        for i in 0..rows {
            let u = i as f32 / rows as f32;
            let sway = 1.0 + 0.07 * (t * 11.0 + i as f32 * 0.35 + j as f32 * 2.0).sin();
            let half = (w * wide * (0.5 + 0.9 * u) * sway).round();
            let c = if j == 2 { WHITE } else { col };
            list.rect(&vis.white, Vec2::new(foot.x - half, foot.y - (i + 1) as f32 * 6.0), Vec2::new(half * 2.0, 6.0), with_alpha(c, a * al * (1.0 - u).powf(0.8)));
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Cadre carre qui s'agrandit et s'efface ; `k` : sa taille.
fn burst(list: &mut DrawList, vis: &Vis, c: Vec2, k: f32, u: f32, col: Color) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let (r, w) = (((24.0 + 46.0 * u) * k).round(), (4.0 * (1.0 - u)).ceil());
    let c = c.round();
    let col = with_alpha(col, 1.0 - u);
    list.set(Space::Ui, Blend::Add);
    for (p, s) in [
        (Vec2::new(-r, -r), Vec2::new(2.0 * r, w)),
        (Vec2::new(-r, r - w), Vec2::new(2.0 * r, w)),
        (Vec2::new(-r, w - r), Vec2::new(w, 2.0 * (r - w))),
        (Vec2::new(r - w, w - r), Vec2::new(w, 2.0 * (r - w))),
    ] {
        list.rect(&vis.white, c + p, s, col);
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Pied et echelle du coffre de boss : au centre avant l'ouverture, puis en bas, sous les objets.
fn seat(view: Vec2, t: f32) -> (Vec2, f32) {
    let low = view.y - 36.0;
    let k = ((low - 150.0) / 47.0).floor().clamp(2.0, 4.0);
    let u = 1.0 - (1.0 - ramp(t, OPEN[1], OPEN[1] + 0.25)).powi(2);
    (Vec2::new((view.x * 0.5).round(), (view.y * 0.72 + (low - view.y * 0.72) * u).round()), k + 1.0 - u)
}

/// Ecran d'un coffre.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, r: &ChestReward, big: bool, t: f32) {
    let view = ctx.view;
    if let Some(e) = r.evolution.filter(|_| !big || t >= OPEN[1]) {
        let at = if big { seat(view, OPEN[1] + 1.0) } else { (Vec2::new((view.x * 0.5).round(), (view.y * 0.5).round()), 3.0) };
        // la fontaine de rubis passe derriere les textes ; l'eclair de la fusion l'avale
        let merge = menus::EVO_MERGE + shift(big);
        let fountain = |list: &mut DrawList| {
            // 1.6.1 : la fusion rapporte des rubis : ils jaillissent de l'arme
            if world.fusion_gain() > 0 {
                rupees(list, ctx, vis, Vec2::new((view.x * 0.5).round(), 96.0), t - merge, (24, 23), Vec2::new(420.0, 190.0), 0.0, 2.0);
            }
            if big && t < menus::EVO_MERGE + shift(true) + 0.05 {
                rupees(list, ctx, vis, at.0 - Vec2::new(0.0, 14.0 * at.1), t - OPEN[1], (50, 11), Vec2::new(420.0, 470.0), 0.0, 2.0);
            }
        };
        let foot = menus::draw_evolution(list, ctx, world, vis, lang, big, t - shift(big), e, at, fountain);
        if big {
            draw_extras(list, ctx, world, vis, lang, r, t, foot);
            flash(list, vis, view, 1.0 - ramp(t, OPEN[1], OPEN[1] + 0.35));
        }
        go_on(list, ctx, vis, lang, r, big, t);
        return;
    }
    menus::dim(list, vis, view, with_alpha(DIM, (t / 0.2).min(1.0)));
    if big {
        draw_big(list, ctx, world, vis, lang, r, t);
    } else {
        draw_small(list, ctx, world, vis, lang, r, t);
    }
    go_on(list, ctx, vis, lang, r, big, t);
}

/// « Continuer », des qu'on peut.
fn go_on(list: &mut DrawList, ctx: &Ctx, vis: &Vis, lang: &Lang, r: &ChestReward, big: bool, t: f32) {
    let view = ctx.view;
    if t >= done(r, big) && (ctx.real_time * 2.0).fract() < 0.7 {
        let (main, go) = (ctx.atlas.font("main"), lang.get("ui.continue"));
        let w = main.measure(go) as f32 + 12.0;
        list.rect(&vis.white, Vec2::new((view.x * 0.5).round() - (w * 0.5).round(), view.y - 30.0), Vec2::new(w, 20.0), with_alpha(BACK, 0.8));
        text(list, main, go, Vec2::new((view.x * 0.5).round(), crate::hud::mid_y(main, view.y - 30.0, 20.0, 1.0)), 1.0, SOFT, Align::Center);
    }
}

fn flash(list: &mut DrawList, vis: &Vis, view: Vec2, a: f32) {
    if a > 0.0 {
        list.set(Space::Ui, Blend::Alpha);
        list.rect(&vis.white, Vec2::ZERO, view, [1.0, 1.0, 1.0, 0.9 * a]);
    }
}

/// Coffre de boss avec une fusion : les objets en plus jaillissent de la ou etait le coffre, defilent, et se posent un par un
/// sous le texte (qui finit en `foot`) : ils ne passent devant aucune ligne.
#[allow(clippy::too_many_arguments)]
fn draw_extras(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, r: &ChestReward, t: f32, foot: f32) {
    let (view, main, white, n) = (ctx.view, ctx.atlas.font("main"), &vis.white, r.upgrades.len());
    if n == 0 || t < extra(n, 0).0 {
        return;
    }
    let cx = (view.x * 0.5).round();
    let col = ((view.x - 16.0) / n as f32).min(170.0);
    let row = (foot + 21.0).min(view.y - 64.0).round();
    let pics = pool(world, vis);
    let items: Vec<Item> = (0..n).map(|k| item(world, vis, lang, r, k)).collect();
    let label = |it: &Item, full: bool| match (it.lv > 0, full) {
        (true, true) => format!("{}  {} {}", it.name, lang.get("ui.level"), it.lv),
        (true, _) => format!("{} {}", lang.get("ui.level"), it.lv),
        _ => it.name.clone(),
    };
    // le nom entier si les trois tiennent cote a cote, sinon le niveau seul
    let full = items.iter().all(|it| main.measure(&label(it, true)) as f32 <= col - 14.0);
    for (k, it) in items.iter().enumerate() {
        let (go, end) = extra(n, k);
        if t < go {
            continue;
        }
        let spot = Vec2::new((cx + (k as f32 - (n as f32 - 1.0) * 0.5) * col).round(), row);
        let from = Vec2::new(cx, view.y + 20.0);
        let way = |u: f32| Vec2::new(from.x + (spot.x - from.x) * u, from.y + (spot.y - from.y) * (1.0 - (1.0 - u).powi(3)));
        let u = ramp(t, go, go + 0.45);
        let c = way(u).round();
        let hue = if it.max { GOLD } else { [rgb(90, 200, 255), rgb(120, 255, 140), rgb(255, 130, 240)][k % 3] };
        let (since, hot) = (t - end, t >= end);
        // trainee d'etincelles pendant le vol
        if u < 1.0 {
            list.set(Space::Ui, Blend::Add);
            for q in 1..12 {
                menus::spark(list, white, way((u - q as f32 * 0.03).max(0.0)), 4.0 - q as f32 * 0.25, with_alpha(hue, 0.7 * (1.0 - q as f32 / 12.0)));
            }
            list.set(Space::Ui, Blend::Alpha);
        }
        if hot {
            flourish::halo(list, ctx, c, Vec2::splat(30.0), hue, 0.3 + 0.05 * (t * 4.0 + k as f32).sin());
        }
        let half = if (0.0..0.1).contains(&since) { 17.0 } else { 13.0 };
        let edge = if hot { hue } else { rainbow(t * 1.4 + k as f32 * 0.33) };
        for (e, col) in [(half, edge), (half - 1.0, rgb(16, 12, 30)), (half - 2.0, rgb(34, 28, 58))] {
            list.rect(white, c - Vec2::splat(e), Vec2::splat(2.0 * e), col);
        }
        if !hot {
            let left = reel(end - t, 0.4);
            for step in [left.floor(), left.floor() + 1.0] {
                let off = step - left;
                let pic = if step == 0.0 && !it.pair { it.icon } else { pics[(hash(k as u32 * 577 + step as u32 * 31) * pics.len() as f32) as usize % pics.len()] };
                list.frame(ctx.atlas.frame(pic, 0.0), (c - Vec2::new(0.0, off * 13.0)).round(), &Params::default().color([1.0, 1.0, 1.0, 1.0 - off.abs()]));
            }
            continue;
        }
        let new = 1.0 - ramp(since, 0.0, 0.3);
        if it.pair {
            menus::rupee_pair(list, ctx, vis, c - Vec2::new(0.5, 0.0), 1.0, 1.0);
        } else {
            list.frame(ctx.atlas.frame(it.icon, 0.0), c, &Params::default().scale(Vec2::splat(if since < 0.12 { 2.0 } else { 1.0 })).flash([1.0, 1.0, 1.0], new));
        }
        burst(list, vis, c, 0.6, since / 0.35, hue);
        flourish::fling(list, ctx, c, since, if k + 1 == n { 46 } else { 28 }, Vec2::new(150.0, 130.0), 60 + k as u32, 1.0, |q| if q % 3 == 0 { WHITE } else { hue });
        let line = label(it, full);
        text(list, main, &line, Vec2::new(spot.x, row + 17.0), 1.0, with_alpha(if it.max { GOLD } else { WHITE }, ramp(since, 0.05, 0.25)), Align::Center);
    }
}

fn draw_small(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, r: &ChestReward, t: f32) {
    let (view, main, white, n) = (ctx.view, ctx.atlas.font("main"), &vis.white, r.upgrades.len());
    let seat = Vec2::new((view.x * 0.5).round(), (view.y * 0.4).round() + 20.0);
    // `j` : combien de fois il s'est deja rouvert ; chaque fois plus fort, et d'une autre couleur
    let j = (1..n).filter(|&k| t >= gush(k)).count();
    let since = t - gush(j);
    let heat = j as f32;
    let tint = |j: usize| [GOLD, rgb(110, 210, 255), rainbow(t * 0.6)][j.min(2)];
    let tone = tint(j);
    let hit = |at: f32, long: f32, a: f32| if t >= at && t < at + long { a * (1.0 - (t - at) / long) } else { 0.0 };
    let mut amp = hit(DROP, 0.16, 3.0);
    amp += (0..n).map(|k| hit(gush(k), 0.28, 3.0 + 2.5 * k as f32) + hit(stop(false, n, k), 0.16, 1.5 + k as f32)).sum::<f32>();
    let shake = (Vec2::new((t * 97.0).sin(), (t * 83.0).cos()) * amp).round();
    let foot = seat + shake;
    let mouth = foot - Vec2::new(0.0, 26.0);
    // de la lumiere filtre avant l'ouverture ; il se referme et recommence s'il en reste
    let shut = j + 1 < n && t > gush(j + 1) - AGAIN;
    let leak = if shut { ramp(t, gush(j + 1) - AGAIN, gush(j + 1)) } else if since < 0.0 { ramp(t, HOPS[0], OPEN[0]) } else { 0.0 };
    let glow = if shut { tint(j + 1) } else { tone };
    let u = if shut { 0.4 } else { ramp(since, 0.0, 0.2) };
    if since > 0.0 && j > 0 {
        list.rect(white, Vec2::ZERO, view, with_alpha(tone, 0.02 * heat + 0.09 * heat * (1.0 - ramp(since, 0.0, 0.5))));
    }
    flourish::halo(list, ctx, mouth + Vec2::new(0.0, 10.0), Vec2::new(60.0 + (50.0 + 35.0 * heat) * u, 34.0 + (34.0 + 18.0 * heat) * u), glow, 0.22 * leak + (0.28 + 0.06 * heat) * u);
    if leak > 0.0 {
        let k = if shut { heat + 1.0 } else { 0.0 };
        flourish::comets(list, ctx, mouth, 60.0 + 40.0 * k, t, (24.0 + 20.0 * k) as u32, leak, |q| if q.is_multiple_of(3) { WHITE } else { glow });
    }
    for k in 0..=j {
        let (age, h, col) = (t - gush(k), k as f32, tint(k));
        if age <= 0.0 {
            continue;
        }
        beam(list, vis, foot - Vec2::new(0.0, 22.0), 22.0 + 9.0 * h, t, (1.0 - ramp(age, 0.3, 0.7 + 0.2 * h)) * (0.95 + 0.2 * h), col);
        flourish::fling(list, ctx, mouth, age, 60 + 40 * k as u32, Vec2::new(220.0 + 70.0 * h, 210.0 + 40.0 * h), 7 + k as u32, 1.0, |q| if q.is_multiple_of(4) { WHITE } else { col });
        rupees(list, ctx, vis, mouth, age, (18 + 8 * k as u32, 3 + 90 * k as u32), Vec2::new(300.0 + 60.0 * h, 350.0 + 60.0 * h), 0.0, if k > 0 { 2.0 } else { 1.0 });
        burst(list, vis, foot - Vec2::new(0.0, 22.0), 1.2 + 0.4 * h, age / 0.4, col);
    }
    if since > 0.0 {
        flourish::motes(list, ctx, mouth - Vec2::new(38.0, 6.0), Vec2::new(76.0, 16.0), since + 1.2, 36 + 14 * j as u32, 30.0, u, |q| if q.is_multiple_of(4) { WHITE } else { tone });
    }
    // trois objets : deux gerbes de cote quand le dernier se pose
    let win = t - stop(false, n.max(1), n.max(1) - 1);
    if n > 2 {
        for (x, lean, seed) in [(-6.0, 170.0, 400), (view.x + 6.0, -170.0, 800)] {
            rupees(list, ctx, vis, Vec2::new(x, view.y * 0.85), win, (9, seed), Vec2::new(180.0, 460.0), lean, 2.0);
        }
    }
    // il tombe, s'ecrase, sautille, puis le couvercle saute ; il bondit a chaque reouverture
    list.set(Space::Ui, Blend::Alpha);
    let fall = ramp(t, 0.0, DROP);
    let wave = |at: f32, long: f32, a: f32| {
        let u = ramp(t, at, at + long);
        if u > 0.0 && u < 1.0 { (u * PI).sin() * a } else { 0.0 }
    };
    let hop: f32 = HOPS.iter().map(|&h| wave(h, 0.12, 7.0)).sum::<f32>() + (1..n).map(|k| wave(gush(k), 0.26, 12.0 + 6.0 * k as f32)).sum::<f32>();
    let mut s = wave(DROP, 0.16, 0.36) - if fall < 1.0 { 0.16 * fall } else { 0.0 };
    s += (0..n.max(1)).map(|k| wave(gush(k) - 0.1, 0.1, 0.24) + wave(gush(k), 0.18, -0.32 - 0.06 * k as f32)).sum::<f32>();
    s += (0..n).map(|k| wave(stop(false, n, k), 0.12, 0.08)).sum::<f32>();
    let buzz = if shut || HOPS.iter().any(|&h| wave(h, 0.12, 1.0) > 0.0) { (t * 100.0).sin().round() * (1.0 + leak * heat) } else { 0.0 };
    let half = (24.0 * (0.4 + 0.6 * fall)).round();
    list.rect(white, Vec2::new(foot.x - half, seat.y - 2.0), Vec2::new(2.0 * half, 5.0), [0.0, 0.0, 0.0, 0.4 * fall]);
    let up = Vec2::new(buzz, -(1.0 - fall * fall) * (seat.y + 20.0) - hop);
    let white_hot = 0.6 * leak + 0.8 * (1.0 - ramp(since.abs(), 0.0, 0.14)) * (since > 0.0) as u32 as f32;
    chest(list, ctx, world, vis, false, if shut { -1.0 } else { since }, (foot + up).round(), Vec2::new(1.0 + s, 1.0 - s) * 3.0, white_hot.min(0.9));
    if t > DROP && t < DROP + 0.45 {
        let u = ramp(t, DROP, DROP + 0.45);
        let dust = ctx.atlas.frame(vis.dust, u * 0.3);
        for q in 0..8u32 {
            let side = if q % 2 == 0 { 1.0 } else { -1.0 };
            let p = seat + Vec2::new(side * (22.0 + (20.0 + 40.0 * hash(q + 40)) * (1.0 - (1.0 - u).powi(2))), -3.0 - 14.0 * u * hash(q + 60));
            list.frame(dust, p.round(), &Params::default().color([1.0, 1.0, 1.0, 0.8 * (1.0 - u)]));
        }
    }
    let title = lang.get("ui.chest");
    let size = crate::hud::title_scale(main, title, view.x, if j > 0 && since < 0.12 { 3.0 } else { 2.0 });
    // les rubis passent derriere le titre : voulu
    list.probe_veil(Vec2::new(0.0, 40.0), Vec2::new(view.x, 2.0 * (7.0 + 7.0 * size) - if j > 1 { 2.0 } else { 0.0 }));
    let at = Vec2::new((view.x * 0.5).round(), 46.0);
    if j > 1 {
        rainbow_text(list, main, title, at, size, t, 1.0);
    } else {
        text(list, main, title, at, size, tone, Align::Center);
    }
    if since < 0.0 {
        return;
    }
    // une rangee par objet : son cadre a gauche, son nom et son niveau a droite
    let pics = pool(world, vis);
    let items: Vec<(Item, String)> = (0..n)
        .map(|k| {
            let it = item(world, vis, lang, r, k);
            let level = if it.lv > 0 { format!("{} {}", lang.get("ui.level"), it.lv) } else { String::new() };
            (it, level)
        })
        .collect();
    let wide = items.iter().map(|(it, lv)| main.measure(&it.name).max(main.measure(lv))).max().unwrap_or(0) as f32;
    let x = ((view.x - wide - 46.0) * 0.5).round();
    let spot = |k: usize| Vec2::new(x + 18.0, seat.y + 34.0 + 38.0 * k as f32);
    // ceux qui volent passent derriere les rangees deja posees
    for k in 0..n {
        let end = stop(false, n, k);
        let u = ramp(t, end - 0.34, end);
        if u > 0.0 && t < end {
            let (to, hue) = (spot(k), tint(k));
            let bend = Vec2::new(to.x - 90.0, mouth.y - 60.0);
            let way = |u: f32| mouth * ((1.0 - u) * (1.0 - u)) + bend * (2.0 * u * (1.0 - u)) + to * (u * u);
            list.set(Space::Ui, Blend::Add);
            for q in 1..12 {
                menus::spark(list, white, way((u - q as f32 * 0.035).max(0.0)), 5.0 - q as f32 * 0.3, with_alpha(hue, 0.8 * (1.0 - q as f32 / 12.0)));
            }
            list.set(Space::Ui, Blend::Alpha);
            // il change sans cesse jusqu'a ce qu'il se pose
            let pic = pics[(hash(k as u32 * 71 + (t * 24.0) as u32) * pics.len() as f32) as usize % pics.len()];
            list.frame(ctx.atlas.frame(pic, 0.0), way(u).round(), &Params::default().scale(Vec2::splat(if u < 0.6 { 3.0 } else { 2.0 })).flash([1.0, 1.0, 1.0], 0.25));
        }
    }
    // les eclats passent derriere les noms
    for (k, (it, _)) in items.iter().enumerate() {
        let (age, hue) = (t - stop(false, n, k), if it.max { GOLD } else { tint(k) });
        burst(list, vis, spot(k), 0.9, age / 0.35, hue);
        flourish::fling(list, ctx, spot(k), age, 40 + 20 * k as u32, Vec2::new(250.0, 170.0), 60 + k as u32, 1.0, |q| if q % 3 == 0 { WHITE } else { hue });
    }
    for (k, (it, level)) in items.iter().enumerate() {
        let age = t - stop(false, n, k);
        if age < 0.0 {
            continue;
        }
        let hue = if it.max { GOLD } else { tint(k) };
        // les rangees deja la sautent quand la suivante arrive
        let c = spot(k) - Vec2::new(0.0, (k + 1..n).map(|q| wave(stop(false, n, q), 0.16, 4.0)).sum::<f32>().round());
        flourish::halo(list, ctx, c, Vec2::splat(34.0), hue, 0.3 + 0.05 * (t * 4.0 + k as f32).sin());
        let slide = ((1.0 - ramp(age, 0.0, 0.12)) * 14.0).round();
        let (left, w) = (c.x + 18.0, wide + 14.0);
        list.rect(white, Vec2::new(left, c.y - 17.0), Vec2::new(w, 34.0), with_alpha(BACK, 0.85));
        let half = if age < 0.09 { 21.0 } else { 18.0 };
        for (e, col) in [(half, hue), (half - 1.0, rgb(16, 12, 30)), (half - 2.0, rgb(34, 28, 58))] {
            list.rect(white, c - Vec2::splat(e), Vec2::splat(2.0 * e), col);
        }
        let new = 1.0 - ramp(age, 0.0, 0.3);
        if it.pair {
            menus::rupee_pair(list, ctx, vis, c, 1.5, 1.0);
        } else {
            list.frame(ctx.atlas.frame(it.icon, 0.0), c, &Params::default().scale(Vec2::splat(if age < 0.1 { 3.0 } else { 2.0 })).flash([1.0, 1.0, 1.0], new));
        }
        let (a, tx) = (ramp(age, 0.03, 0.15), left + 7.0 + slide);
        if level.is_empty() {
            text(list, main, &it.name, Vec2::new(tx, crate::hud::mid_y(main, c.y - 17.0, 34.0, 1.0)), 1.0, with_alpha(WHITE, a), Align::Left);
        } else {
            text(list, main, &it.name, Vec2::new(tx, crate::hud::mid_y(main, c.y - 17.0, 18.0, 1.0)), 1.0, with_alpha(WHITE, a), Align::Left);
            text(list, main, level, Vec2::new(tx, crate::hud::mid_y(main, c.y - 1.0, 18.0, 1.0)), 1.0, with_alpha(hue, a), Align::Left);
        }
        if new > 0.0 {
            list.set(Space::Ui, Blend::Add);
            list.rect(white, Vec2::new(left, c.y - 17.0), Vec2::new(w, 34.0), with_alpha(hue, 0.7 * new));
            list.set(Space::Ui, Blend::Alpha);
        }
    }
    let blink = (1..n).map(|k| hit(gush(k), 0.14, 0.16 * k as f32)).sum::<f32>();
    flash(list, vis, view, blink);
}

/// Place de chaque objet : cote a cote (nom dessous), ou l'un sous l'autre dans une vue etroite (nom a droite).
fn places(view: Vec2, n: usize) -> (Vec<Vec2>, Option<f32>) {
    let col = ((view.x - 24.0) / n.max(1) as f32).min(190.0);
    if col >= 140.0 {
        let x0 = view.x * 0.5 - col * (n as f32 - 1.0) * 0.5;
        return ((0..n).map(|k| Vec2::new((x0 + col * k as f32).round(), 84.0)).collect(), Some(col));
    }
    ((0..n).map(|k| Vec2::new(38.0, 92.0 + 54.0 * k as f32)).collect(), None)
}

fn draw_big(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, r: &ChestReward, t: f32) {
    let (view, main, white) = (ctx.view, ctx.atlas.font("main"), &vis.white);
    let n = r.upgrades.len();
    let (open, end) = (OPEN[1], last(r, true));
    let (since, win) = (t - open, t - end);
    // chaque choc secoue l'image
    let hit = |at: f32, long: f32, a: f32| if t >= at && t < at + long { a * (1.0 - (t - at) / long) } else { 0.0 };
    let mut amp = hit(SLAM, 0.35, 7.0) + hit(open, 0.5, 8.0);
    amp += KNOCKS.iter().enumerate().map(|(k, &at)| hit(at, 0.2, 2.0 + k as f32)).sum::<f32>();
    amp += (0..n).map(|k| hit(stop(true, n, k), 0.3, if k + 1 == n { 7.0 } else { 3.0 })).sum::<f32>();
    let shake = (Vec2::new((t * 97.0).sin(), (t * 83.0).cos()) * amp).round();
    // le fond s'assombrit, puis change doucement de couleur tant que les rouleaux tournent
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.02, 0.45 * ramp(t, 0.0, 0.4)]);
    let (seat, k) = seat(view, t);
    let foot = seat + shake;
    let mouth = foot - Vec2::new(0.0, 17.0 * k);
    let charge = ramp(t, KNOCKS[0], open);
    let light = |j: u32| if j.is_multiple_of(4) { WHITE } else if j.is_multiple_of(3) { rgb(255, 170, 70) } else { rgb(255, 226, 120) };
    if since > 0.0 {
        let calm = ramp(win, 0.0, 0.8);
        list.rect(white, Vec2::ZERO, view, with_alpha(rainbow(t * 0.35), 0.12 * (1.0 - calm) + 0.05));
        flourish::halo(list, ctx, mouth, Vec2::new(view.x * 0.46, 120.0), GOLD, 0.38 + 0.05 * (t * 6.0).sin());
        beam(list, vis, foot - Vec2::new(0.0, 15.0 * k), 15.0 * k, t, 0.75 + 0.6 * (1.0 - ramp(since, 0.0, 0.5)) + 0.5 * hit(end, 0.8, 1.0), if win > 0.0 { GOLD } else { rainbow(t * 0.35) });
        flourish::motes(list, ctx, Vec2::new(view.x * 0.12, mouth.y - 60.0), Vec2::new(view.x * 0.76, 90.0), since + 2.0, 70, 46.0, 0.9, light);
    } else {
        // elle s'accumule dans le coffre, et finit par en deborder
        flourish::halo(list, ctx, mouth, Vec2::new(70.0 + 130.0 * charge, 44.0 + 70.0 * charge), GOLD, 0.42 * charge * charge);
        flourish::comets(list, ctx, mouth, 90.0 + 190.0 * charge, t, (90.0 * charge) as u32, charge, light);
        flourish::arcs(list, ctx, mouth, 12.0 * k * 0.5, 26.0 + 70.0 * charge, t, (12.0 * charge * charge) as u32, charge, light);
    }
    // ombre, puis le coffre : il s'etire en tombant, s'ecrase, et bondit a chaque coup
    list.set(Space::Ui, Blend::Alpha);
    let fall = ramp(t, 0.0, SLAM);
    let wave = |at: f32, long: f32, a: f32| {
        let u = ramp(t, at, at + long);
        if u > 0.0 && u < 1.0 { (u * PI).sin() * a } else { 0.0 }
    };
    let hop: f32 = KNOCKS.iter().enumerate().map(|(j, &at)| wave(at - 0.09, 0.18, 7.0 + 5.0 * j as f32)).sum();
    let mut s = wave(SLAM, 0.2, 0.34) + wave(open - 0.16, 0.16, 0.26) + wave(open, 0.22, -0.34) - if fall < 1.0 { 0.18 * fall } else { 0.0 };
    s += KNOCKS.iter().map(|&at| wave(at + 0.08, 0.12, 0.16)).sum::<f32>();
    s += (0..n).map(|j| wave(stop(true, n, j), 0.16, 0.1)).sum::<f32>();
    let half = (17.0 * k * (0.4 + 0.6 * fall)).round();
    for (j, a) in [(0.0, 0.35), (3.0, 0.35)] {
        list.rect(white, Vec2::new(foot.x - half + j * 2.0, seat.y - 3.0 + j), Vec2::new(2.0 * (half - j * 2.0), 5.0), [0.0, 0.0, 0.0, a * fall]);
    }
    let buzz = if t > KNOCKS[2] && since < 0.0 { (t * 110.0).sin().round() * 2.0 } else { 0.0 };
    let up = -(1.0 - fall * fall) * (seat.y + 60.0) - hop;
    chest(list, ctx, world, vis, true, since, (foot + Vec2::new(buzz, up)).round(), Vec2::new(1.0 + s, 1.0 - s) * k, if since < 0.0 { 0.75 * charge.powi(3) } else { 0.0 });
    // poussiere du choc
    if t > SLAM && t < SLAM + 0.6 {
        let u = ramp(t, SLAM, SLAM + 0.6);
        let dust = ctx.atlas.frame(vis.dust, u * 0.3);
        for j in 0..14u32 {
            let side = if j % 2 == 0 { 1.0 } else { -1.0 };
            let p = seat + Vec2::new(side * (13.0 * k + (40.0 + 90.0 * hash(j + 40)) * (1.0 - (1.0 - u).powi(2))), -4.0 - 22.0 * u * hash(j + 60));
            list.frame(dust, p.round(), &Params::default().scale(Vec2::splat(2.0)).color([1.0, 1.0, 1.0, 0.8 * (1.0 - u)]));
        }
    }
    if since <= 0.0 {
        return;
    }
    rupees(list, ctx, vis, mouth, since, (80, 1), Vec2::new(430.0, 540.0), 0.0, 2.0);
    flourish::fling(list, ctx, mouth, since, 130, Vec2::new(420.0, 330.0), 7, 1.0, light);
    // deux gerbes de cote quand le dernier objet se pose
    for (x, lean, seed) in [(-6.0, 190.0, 400), (view.x + 6.0, -190.0, 800)] {
        rupees(list, ctx, vis, Vec2::new(x, view.y * 0.85), win, (36, seed), Vec2::new(200.0, 520.0), lean, 2.0);
    }
    flourish::fling(list, ctx, Vec2::new(view.x * 0.5, 84.0), win, 120, Vec2::new(520.0, 200.0), 9, 1.0, light);

    let title = lang.get("ui.chest");
    let size = crate::hud::title_scale(main, title, view.x, if since < 0.12 || (0.0..0.12).contains(&win) { 4.0 } else { 3.0 });
    // les rubis passent derriere ce grand titre : voulu
    list.probe_veil(shake, Vec2::new(view.x, 2.0 * (14.0 + 7.0 * size)));
    rainbow_text(list, main, title, Vec2::new((view.x * 0.5).round(), 14.0) + shake, size, t, ramp(since, 0.0, 0.1));

    let pics = pool(world, vis);
    let (spots, col) = places(view, n);
    for (j, &spot) in spots.iter().enumerate() {
        // le cadre sort du coffre et prend sa place
        let u = ramp(since, 0.12 + 0.07 * j as f32, 0.5 + 0.07 * j as f32);
        if u <= 0.0 {
            continue;
        }
        let ease = 1.0 - (1.0 - u).powi(3);
        let c = (mouth.lerp(spot, ease) - Vec2::new(0.0, (u * PI).sin() * 24.0) + shake * 0.5).round();
        let it = item(world, vis, lang, r, j);
        let stopped = t - stop(true, n, j);
        let hue = if it.max { GOLD } else { [rgb(90, 200, 255), rgb(120, 255, 140), rgb(255, 130, 240)][j % 3] };
        let hot = stopped >= 0.0;
        let edge = if hot { hue } else { rainbow(t * 1.4 + j as f32 * 0.33) };
        if hot {
            flourish::halo(list, ctx, c, Vec2::splat(46.0), hue, 0.34 + 0.06 * (t * 4.0 + j as f32).sin());
        }
        let half = if (0.0..0.1).contains(&stopped) { 28.0 } else { 23.0 };
        for (e, col) in [(half, edge), (half - 2.0, rgb(16, 12, 30)), (half - 4.0, rgb(34, 28, 58))] {
            list.rect(white, c - Vec2::splat(e), Vec2::splat(2.0 * e), col);
        }
        if hot {
            let pop = 2.0 + (1.0 - ramp(stopped, 0.0, 0.14)) + if (0.0..0.8).contains(&win) { ((win * 16.0).sin() * 0.2).max(0.0) } else { 0.0 };
            let new = 1.0 - ramp(stopped, 0.0, 0.3);
            if it.pair {
                menus::rupee_pair(list, ctx, vis, c, 2.0, 1.0);
            } else {
                list.frame(ctx.atlas.frame(it.icon, 0.0), c, &Params::default().scale(Vec2::splat(pop)).flash([1.0, 1.0, 1.0], new));
            }
            burst(list, vis, c, 1.0, stopped / 0.4, hue);
            burst(list, vis, c, 1.0, (stopped - 0.08) / 0.4, WHITE);
            flourish::fling(list, ctx, c, stopped, 40, Vec2::new(200.0, 170.0), 20 + j as u32, 1.0, |q| if q % 3 == 0 { WHITE } else { hue });
        } else {
            // deux images du rouleau, celle qui sort et celle qui entre, fondues au bord du cadre
            let left = turns(n, j, t);
            for step in [left.floor(), left.floor() + 1.0] {
                let off = step - left;
                let pic = if step == 0.0 && !it.pair { it.icon } else { pics[(hash(j as u32 * 919 + step as u32 * 31) * pics.len() as f32) as usize % pics.len()] };
                let a = 1.0 - off.abs();
                list.frame(ctx.atlas.frame(pic, 0.0), (c - Vec2::new(0.0, off * 24.0)).round(), &Params::default().scale(Vec2::splat(2.0)).color([1.0, 1.0, 1.0, a]));
            }
            // le dernier fait attendre : son cadre bat de plus en plus vite
            if j + 1 == n && j > 0 && t > stop(true, n, j - 1) {
                let u = ramp(t, stop(true, n, j - 1), end);
                burst(list, vis, c, 1.0, (t * (2.0 + 2.5 * u)).fract(), edge);
            }
        }
        if !hot {
            continue;
        }
        let a = ramp(stopped, 0.05, 0.25);
        let level = if it.lv > 0 { format!("{} {}", lang.get("ui.level"), it.lv) } else { String::new() };
        let tone = if it.max { GOLD } else { hue };
        let (wide, x, mut y, align) = match col {
            Some(w) => (w - 10.0, c.x, spot.y + 32.0, Align::Center),
            None => (view.x - 90.0, c.x + 34.0, spot.y - 14.0, Align::Left),
        };
        // fond sombre : les rubis qui volent ne genent pas la lecture
        let lines = wrap(main, &it.name, wide, 1.0);
        let w = lines.iter().map(|l| main.measure(l)).chain([main.measure(&level)]).max().unwrap_or(0) as f32 + 12.0;
        let h = crate::hud::LINE * (lines.len() + !level.is_empty() as usize) as f32 + 5.0;
        let left = if col.is_some() { x - (w * 0.5).round() } else { x - 6.0 };
        list.rect(white, Vec2::new(left, y - 4.0), Vec2::new(w, h), with_alpha(BACK, 0.8 * a));
        for l in lines {
            text(list, main, &l, Vec2::new(x, y), 1.0, with_alpha(WHITE, a), align);
            y += crate::hud::LINE;
        }
        text(list, main, &level, Vec2::new(x, y), 1.0, with_alpha(tone, a), align);
    }
    flash(list, vis, view, (1.0 - ramp(since, 0.0, 0.35)).max(0.55 * hit(end, 0.25, 1.0)));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reward(n: usize) -> ChestReward {
        ChestReward { evolution: None, upgrades: vec![Offer::Rupees; n] }
    }

    /// Le petit coffre reste rapide ; celui du boss prend son temps, mais un appui le termine.
    #[test]
    fn small_is_quick_and_big_can_be_skipped() {
        for n in 1..=3 {
            assert!(done(&reward(n), false) <= 0.7 + 0.8 * n as f32, "petit, {n} objets");
            let (r, end) = (reward(n), done(&reward(n), true));
            assert!((3.0..6.5).contains(&end), "boss, {n} objets : {end}");
            assert_eq!(skip(&r, true, 0.2), None, "un appui du combat ne passe rien");
            let to = skip(&r, true, 1.0).unwrap();
            assert!(to < end && skip(&r, true, to).is_none());
        }
        assert_eq!(skip(&reward(3), false, 0.3), None);
        assert!(skip(&reward(3), false, 0.9).unwrap() > stop(false, 3, 1));
        let evo = ChestReward { evolution: Some((0, 1)), upgrades: vec![] };
        assert!(done(&evo, true) > done(&evo, false) && done(&evo, false) == menus::EVO_DONE);
    }

    /// Les rouleaux ralentissent sans reculer et s'arretent pile sur l'objet, l'un apres l'autre.
    #[test]
    fn reels_stop_on_time() {
        for k in 0..3 {
            let mut before = f32::MAX;
            for i in 0..600 {
                let left = turns(3, k, OPEN[1] + i as f32 * 0.01);
                assert!(left <= before && left >= 0.0);
                before = left;
            }
            assert_eq!(turns(3, k, stop(true, 3, k)), 0.0);
            assert!(k == 0 || stop(true, 3, k) > stop(true, 3, k - 1) + 0.5);
        }
    }

    /// Chaque son existe, l'ouverture d'un boss vibre a fond, et la vibration finale est la plus longue.
    #[test]
    fn cues_exist_and_the_boss_chest_shakes_most() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let audio = std::fs::read_to_string(root.join("data/audio.ron")).unwrap();
        let play = |r: &ChestReward, big: bool| {
            let (mut shakes, mut sounds) = (0.0, 0);
            for i in 0..(done(r, big) * 60.0) as u32 {
                for c in cues(r, big, i as f32 / 60.0, (i + 1) as f32 / 60.0) {
                    match c {
                        Cue::Sound(s, g, p) => {
                            assert!(audio.contains(&format!("\"{s}\":")), "{s}");
                            assert!((0.0..=1.0).contains(&g) && (0.5..2.0).contains(&p), "{s} {g} {p}");
                            sounds += 1;
                        }
                        Cue::Shake(p, s) => shakes += p * s,
                    }
                }
            }
            (shakes, sounds)
        };
        let (small, big) = (play(&reward(1), false), play(&reward(3), true));
        // chaque objet en plus se sent nettement, sans atteindre le coffre de boss
        let (two, three) = (play(&reward(2), false).0, play(&reward(3), false).0);
        assert!(two > 1.8 * small.0 && three > 1.5 * two && three < big.0, "{small:?} {two} {three} {big:?}");
        assert!(big.0 > 4.0 * small.0 && small.0 > 0.0 && big.1 > 40 && small.1 < 16, "{small:?} {big:?}");
        play(&ChestReward { evolution: Some((0, 1)), upgrades: vec![Offer::Rupees; 3] }, true);
    }
}
